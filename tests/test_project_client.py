"""Synthetic private acquisition through the actual owner service and public IO."""
from __future__ import annotations

import asyncio
import hashlib
import json
import shutil
import ssl
import subprocess
import threading
from contextlib import contextmanager
from http.server import BaseHTTPRequestHandler, ThreadingHTTPServer

import pytest

from nirs4all_datasets.private_store import PrivateStore, PrivateStoreError, StoreContext, record_content_sha256
from nirs4all_datasets.project_client import IO_DATASET_PROFILE, MaterializedDataset, ProjectClient, ProjectClientError, _base_url


def descriptor(code="private_example", version=None):
    value = {"id": code, "name": "Private synthetic cohort", "description": "Asserted synthetic owner content",
             "sources": [{"source_id": "nir"}], "provenance": {"contributor": "Synthetic test"}, "governance": {"license": "NOASSERTION"}}
    if version is not None:
        value["versions"] = {"content": version}
    return value


def commit(store, context, desc, files=None):
    files = {} if files is None else files
    manifest = {"descriptor": desc, "files": [{"path": path, "sha256": hashlib.sha256(data).hexdigest(), "size": len(data), "byte_source": "user_provided"}
                                               for path, data in files.items()]}
    result = store.begin(context, manifest)
    if result["status"] == "pending":
        for data in files.values():
            store.put_file(context, result["submission_id"], hashlib.sha256(data).hexdigest(), [data])
        result = store.commit(context, result["submission_id"])
    return result["record"]


def test_exact_lookup_does_not_depend_on_bounded_list(tmp_path):
    store = PrivateStore(tmp_path / "private-store")
    context = StoreContext("project-a", "author")
    for index in range(4):
        commit(store, context, descriptor(f"unrelated_{index}"))
    record = commit(store, context, descriptor())
    with pytest.raises(PrivateStoreError, match="response_too_large"):
        store.list_records(context, max_records=2)
    assert store.resolve_record(context, "private_example") == record
    assert "versions" not in record["descriptor"]
    assert record_content_sha256(record) == record["record_id"]
    changed_stamp = {**record, "submitted_at": "operator stamp changed"}
    assert record_content_sha256(changed_stamp) == record["record_id"]


def test_blob_read_checks_only_the_selected_payload_but_whole_record_reads_check_all(tmp_path):
    store = PrivateStore(tmp_path / "private-store")
    context = StoreContext("project-a", "author")
    record = commit(store, context, descriptor(), {"a.bin": b"first", "b.bin": b"second"})
    first, second = [item["sha256"] for item in record["files"]]
    next(store.root.rglob(second)).write_bytes(b"damage")
    with store.open_file(context, record["record_id"], first) as (stream, count):
        assert count == 5 and stream.read() == b"first"
    assert store.read_file(context, record["record_id"], first) == b"first"
    with pytest.raises(PrivateStoreError, match="corrupt_record"):
        store.get_record(context, record["record_id"])
    with pytest.raises(PrivateStoreError, match="corrupt_record"), store.open_file(context, record["record_id"], second):
        pytest.fail("damaged payload reached the caller")


def test_blob_reads_still_enforce_membership_project_and_record_identity(tmp_path):
    store = PrivateStore(tmp_path / "private-store")
    context = StoreContext("project-a", "author")
    record = commit(store, context, descriptor(), {"a.bin": b"first"})
    sibling = commit(store, context, descriptor("sibling"), {"b.bin": b"second"})
    declared, undeclared = record["files"][0]["sha256"], sibling["files"][0]["sha256"]

    def refused(code, who, digest):
        with pytest.raises(PrivateStoreError, match=code):
            store.read_file(who, record["record_id"], digest)
        with pytest.raises(PrivateStoreError, match=code), store.open_file(who, record["record_id"], digest):
            pytest.fail("refused payload reached the caller")

    # The sibling blob exists in this project but is not part of this record.
    refused("not_found", context, undeclared)
    refused("not_found", StoreContext("project-b", "reader"), declared)
    path = store.root / "projects" / hashlib.sha256(b"project-a").hexdigest() / "records" / (record["record_id"] + ".json")
    for change in ({"descriptor": {**record["descriptor"], "name": "Tampered"}}, {"project_id": "project-b"}, {"files": record["files"] + sibling["files"]}):
        path.write_text(json.dumps({**record, **change}))
        refused("corrupt_record", context, declared)


def test_busy_metadata_routes_are_not_retried(monkeypatch):
    import io
    from urllib.error import HTTPError

    from nirs4all_datasets import project_client

    client = ProjectClient("https://example.test", token="synthetic")
    calls = []

    def busy(request, timeout):
        calls.append(request.full_url)
        raise HTTPError(request.full_url, 503, "busy", {"Retry-After": "1"}, io.BytesIO())

    monkeypatch.setattr(client._opener, "open", busy)
    monkeypatch.setattr(project_client.time, "sleep", lambda seconds: pytest.fail("metadata request was retried"))
    for request in (client.principal, lambda: client._json("POST", "/v1/resolve", {"code": "private_example"})):
        with pytest.raises(ProjectClientError) as caught:
            request()
        assert caught.value.status == 503
    assert len(calls) == 2


@pytest.mark.parametrize(("retry_after", "expected_waits", "success"), [
    ("2", [2], True), ("5", [5, 5, 5], False), ("0", [0] * 15, False), ("99", [], False), ("invalid", [], False),
])
def test_project_retry_only_reopens_the_busy_file(tmp_path, monkeypatch, retry_after, expected_waits, success):
    import io
    from urllib.error import HTTPError

    from nirs4all_datasets import project_client

    record = commit(PrivateStore(tmp_path / "store"), StoreContext("project-a", "author"), descriptor(), {"one.bin": b"one", "two.bin": b"two"})
    first, second = [item["sha256"] for item in record["files"]]
    client = ProjectClient("https://example.test", token="synthetic")
    calls, waits = [], []

    def open_request(request, timeout):
        digest = request.full_url.rsplit("/", 1)[-1]
        calls.append(digest)
        if digest == second and (not success or calls.count(second) == 1):
            raise HTTPError(request.full_url, 503, "busy", {"Retry-After": retry_after}, io.BytesIO())
        response = io.BytesIO(b"one" if digest == first else b"two")
        response.status, response.headers = 200, {}
        return response

    monkeypatch.setattr(client._opener, "open", open_request)
    monkeypatch.setattr(project_client.time, "sleep", waits.append)
    cache = tmp_path / "cache"
    if success:
        result = client._materialize(record, cache)
        assert (result.directory / "one.bin").read_bytes() == b"one"
        assert (result.directory / "two.bin").read_bytes() == b"two"
    else:
        with pytest.raises(ProjectClientError) as caught:
            client._materialize(record, cache)
        assert caught.value.status == 503
        assert not list(cache.rglob("*.bin"))
    assert waits == expected_waits
    assert calls == [first] + [second] * (len(expected_waits) + 1)
    assert not list(cache.rglob(".staging-*"))


def test_exact_versions_missing_ambiguous_and_foreign(tmp_path):
    store = PrivateStore(tmp_path / "private-store")
    context = StoreContext("project-a", "author")
    first = commit(store, context, descriptor(version="1.0.0"))
    second = commit(store, context, descriptor(version="2.0.0"))
    with pytest.raises(PrivateStoreError, match="ambiguous_selection"):
        store.resolve_record(context, "private_example")
    assert store.resolve_record(context, "private_example", version="2.0.0") == second
    assert store.resolve_record(context, "private_example", record_id=first["record_id"]) == first
    for who, code, options in [(context, "absent", {}), (context, "private_example", {"version": "3.0.0"}),
                               (context, "other", {"record_id": first["record_id"]}),
                               (StoreContext("project-b", "reader"), "private_example", {"record_id": first["record_id"]})]:
        with pytest.raises(PrivateStoreError, match="not_found"):
            store.resolve_record(who, code, **options)


@pytest.fixture
def service(tmp_path):
    leaf = pytest.importorskip("nirs4all_access")
    from nirs4all_datasets.project_service import create_app

    tokens, records = {}, []
    for name, project, rights in [("reader", "project-a", ["datasets.read"]), ("writer", "project-a", ["datasets.add"]),
                                  ("foreign", "project-b", ["datasets.read"])]:
        principal = leaf.ProjectPrincipal(project, name, frozenset({"datasets"}), frozenset(rights))
        tokens[name], record = leaf.issue_credential(principal)
        records.append(record)
    credentials = tmp_path / "synthetic-credentials.json"
    leaf.write_credential_store(credentials, records)
    app = create_app(store=tmp_path / "private-store", credential_store=credentials)
    try:
        yield app, tokens
    finally:
        app.close()


@contextmanager
def mounted_service(app, *, tls=None, fault=None):
    calls = []

    class Handler(BaseHTTPRequestHandler):
        def log_message(self, *args):
            pass

        def do_GET(self):
            self.dispatch()

        def do_POST(self):
            self.dispatch()

        def dispatch(self):
            calls.append(self.path)
            if fault == "redirect":
                self.send_response(307)
                self.send_header("Location", "/credential-sink")
                self.end_headers()
                return
            if not self.path.startswith("/platform/api/datasets/"):
                self.send_error(404)
                return
            body = self.rfile.read(int(self.headers.get("Content-Length", "0")))
            output = []

            async def receive():
                return {"type": "http.request", "body": body}

            async def send(message):
                output.append(message)

            scope = {"type": "http", "http_version": "1.1", "method": self.command, "path": self.path[len("/platform/api/datasets"):],
                     "query_string": b"", "headers": [(key.lower().encode(), value.encode()) for key, value in self.headers.items()]}
            asyncio.run(app(scope, receive, send))
            status = output[0]["status"]
            content = b"".join(item.get("body", b"") for item in output[1:])
            headers = dict(output[0]["headers"])
            if fault == "corrupt" and "/files/" in self.path:
                content = bytes([content[0] ^ 1]) + content[1:]
            if fault == "truncated" and "/files/" in self.path:
                content = content[:len(content) // 2]
            if fault == "metadata" and "/v1/resolve" in self.path and status == 200:
                value = json.loads(content)
                value["descriptor"]["name"] = "Changed without content identity"
                content = json.dumps(value).encode()
                headers[b"content-length"] = str(len(content)).encode()
            self.send_response(status)
            for key, value in headers.items():
                self.send_header(key.decode(), value.decode())
            self.end_headers()
            self.wfile.write(content)
            self.close_connection = True

    server = ThreadingHTTPServer(("127.0.0.1", 0), Handler)
    if tls is not None:
        context = ssl.SSLContext(ssl.PROTOCOL_TLS_SERVER)
        context.load_cert_chain(tls[0], tls[1])
        server.socket = context.wrap_socket(server.socket, server_side=True)
    thread = threading.Thread(target=server.serve_forever, daemon=True)
    thread.start()
    scheme = "http" if tls is None else "https"
    try:
        yield f"{scheme}://127.0.0.1:{server.server_port}/platform/api/datasets", calls
    finally:
        server.shutdown()
        server.server_close()
        thread.join(timeout=5)


@pytest.fixture
def test_ca(tmp_path):
    openssl = shutil.which("openssl")
    if openssl is None:
        pytest.skip("Positive TLS qualification requires the openssl test executable")
    root = tmp_path / "synthetic-tls"
    root.mkdir(mode=0o700)
    ca, cakey, cert, key, csr = [root / name for name in ("ca.pem", "ca.key", "server.pem", "server.key", "server.csr")]
    extension = root / "extensions.txt"
    extension.write_text("subjectAltName=IP:127.0.0.1\nbasicConstraints=critical,CA:FALSE\nkeyUsage=digitalSignature,keyEncipherment\nextendedKeyUsage=serverAuth\n")
    commands = [
        [openssl, "req", "-x509", "-newkey", "rsa:2048", "-nodes", "-keyout", str(cakey), "-out", str(ca), "-days", "1", "-subj", "/CN=Synthetic test CA", "-addext", "basicConstraints=critical,CA:TRUE"],
        [openssl, "req", "-newkey", "rsa:2048", "-nodes", "-keyout", str(key), "-out", str(csr), "-subj", "/CN=127.0.0.1"],
        [openssl, "x509", "-req", "-in", str(csr), "-CA", str(ca), "-CAkey", str(cakey), "-CAcreateserial", "-out", str(cert), "-days", "1", "-extfile", str(extension)],
    ]
    for command in commands:
        subprocess.run(command, check=True, capture_output=True)
    return cert, key, ca


def test_authenticated_tls_mounted_base_and_untrusted_ca_refusal(service, test_ca, tmp_path, monkeypatch):
    app, tokens = service
    record = commit(app.store, StoreContext("project-a", "author"), descriptor(), {"data/opaque.bin": b"Synthetic bytes"})
    monkeypatch.setenv("HTTPS_PROXY", "http://127.0.0.1:1")
    monkeypatch.setenv("https_proxy", "http://127.0.0.1:1")
    monkeypatch.setenv("NO_PROXY", "")
    monkeypatch.setenv("no_proxy", "")
    with mounted_service(app, tls=test_ca[:2]) as (url, calls):
        client = ProjectClient(url, token=tokens["reader"], ca_file=test_ca[2])
        result = client.get("private_example", cache_dir=tmp_path / "cache")
        assert isinstance(result, MaterializedDataset)
        assert result.record_id == result.content_sha256 == record["record_id"]
        assert (result.directory / "data/opaque.bin").read_bytes() == b"Synthetic bytes"
        assert result.project_id == "project-a"
        assert result.name == "private_example"
        result.record["descriptor"]["name"] = "Mutated copy"
        assert result.record == record
        assert all(path.startswith("/platform/api/datasets/") for path in calls)
        with pytest.raises(ProjectClientError, match="transport_failure"):
            ProjectClient(url, token=tokens["reader"]).principal()


@pytest.mark.parametrize("fault", ["corrupt", "truncated", "metadata"])
def test_bad_transfer_never_publishes_partial_cache(service, tmp_path, fault):
    app, tokens = service
    commit(app.store, StoreContext("project-a", "author"), descriptor(), {"first.bin": b"First file", "second.bin": b"Second file"})
    with mounted_service(app, fault=fault) as (url, _):
        with pytest.raises(ProjectClientError):
            ProjectClient(url, token=tokens["reader"]).get("private_example", cache_dir=tmp_path / "cache")
    assert not list((tmp_path / "cache").rglob("*.bin"))
    assert not list((tmp_path / "cache").rglob(".staging-*"))


def test_redirect_denied_missing_and_explicit_no_fallback(service, tmp_path, monkeypatch):
    import nirs4all_datasets as datasets
    import nirs4all_datasets.access as access

    app, tokens = service
    record = commit(app.store, StoreContext("project-a", "author"), descriptor())
    monkeypatch.setattr(access, "_read_descriptor", lambda *args: pytest.fail("Explicit private request fell back to catalogue/local"))
    with mounted_service(app) as (url, _):
        platform = url.removesuffix("/api/datasets")
        for token, status in [(tokens["writer"], 403), (tokens["foreign"], 404), ("not-a-credential", 401)]:
            with pytest.raises(ProjectClientError) as refusal:
                datasets.get("private_example", server_url=platform, token=token, cache_dir=tmp_path / "cache")
            assert refusal.value.status == status
            assert token not in str(refusal.value)
        result = datasets.fetch("private_example", server_url=platform, token=tokens["reader"], record_id=record["record_id"], cache_dir=tmp_path / "cache")
        assert result.record_id == record["record_id"]
        with pytest.raises(ProjectClientError, match="unsupported_payload_profile"):
            result.load()
    with mounted_service(app, fault="redirect") as (url, calls):
        with pytest.raises(ProjectClientError) as refusal:
            ProjectClient(url, token=tokens["reader"]).principal()
        assert refusal.value.status == 307
        assert calls == ["/platform/api/datasets/v1/principal"]


def test_owner_code_selection_ambiguity_version_and_pin(service, tmp_path):
    app, tokens = service
    first = commit(app.store, StoreContext("project-a", "author"), descriptor(version="1.0.0"))
    second = commit(app.store, StoreContext("project-a", "author"), descriptor(version="2.0.0"))
    with mounted_service(app) as (url, _):
        client = ProjectClient(url, token=tokens["reader"])
        with pytest.raises(ProjectClientError) as refusal:
            client.get("private_example", cache_dir=tmp_path / "cache")
        assert refusal.value.status == 409
        assert client.get("private_example", version="2.0.0", cache_dir=tmp_path / "cache").record_id == second["record_id"]
        assert client.materialize(first["record_id"], code="private_example", content_sha256=first["record_id"], cache_dir=tmp_path / "cache").record_id == first["record_id"]
        with pytest.raises(ProjectClientError) as refusal:
            client.resolve("private_example", version="2.0.0", record_id=first["record_id"])
        assert refusal.value.status == 404
        with pytest.raises(ProjectClientError, match="invalid_record"):
            client.get("private_example", version="2.0.0", content_sha256="0" * 64, cache_dir=tmp_path / "cache")


@pytest.mark.parametrize(("method", "path"), [("GET", "/v1/principal"), ("POST", "/v1/resolve")])
def test_owner_read_right_is_checked_before_body(service, method, path):
    app, tokens = service
    messages = []

    async def receive():
        pytest.fail("Owner read denial must precede body reads")

    async def send(message):
        messages.append(message)

    scope = {"type": "http", "method": method, "path": path, "query_string": b"", "headers": [(b"authorization", ("Bearer " + tokens["writer"]).encode())]}
    asyncio.run(app(scope, receive, send))
    assert messages[0]["status"] == 403


def test_cache_identity_is_service_project_and_record_and_reverified(service, tmp_path):
    app, tokens = service
    context = StoreContext("project-a", "author")
    one = commit(app.store, context, descriptor(), {"data.bin": b"Same bytes"})
    commit(app.store, StoreContext("project-b", "author"), descriptor(), {"data.bin": b"Same bytes"})
    with mounted_service(app) as (url, _):
        a = ProjectClient(url, token=tokens["reader"]).get("private_example", cache_dir=tmp_path / "cache")
        b = ProjectClient(url, token=tokens["foreign"]).get("private_example", cache_dir=tmp_path / "cache")
        assert a.directory != b.directory
        assert a.record_id == b.record_id == one["record_id"]
        (a.directory / "data.bin").write_bytes(b"Bad bytes!")
        with pytest.raises(ProjectClientError, match="cache_integrity_failure"):
            ProjectClient(url, token=tokens["reader"]).get("private_example", cache_dir=tmp_path / "cache")
    with mounted_service(app) as (other_url, _):
        c = ProjectClient(other_url, token=tokens["reader"]).get("private_example", cache_dir=tmp_path / "cache")
        assert c.directory not in {a.directory, b.directory}


def test_declared_io_profile_preserves_actual_owner_dataset(service, tmp_path):
    nio = pytest.importorskip("nirs4all_io")
    np = pytest.importorskip("numpy")
    if not hasattr(nio, "Dataset"):
        pytest.skip("Installed public IO artifact lacks Dataset profile")
    source = nio.TensorSource(np.array([[3.5, 4.5], [1.25, 2.25]], dtype=np.float64), ["s2", "s1"], representation_id="signal_1d",
                              axis_units={"wavelength": "nm"}, axis_coordinates={"wavelength": [1100.0, 1102.0]}, presence_mask=[False, True])
    cohort = nio.Dataset.from_sources({"nir": source}, sample_ids=["s1", "s2"], y=np.array([2.5, np.nan]), target_mask=[True, False],
                                     target_names=["protein"], task_type="regression", groups=["g1", "g2"], partitions=["train", "test"],
                                     origin_ids=["origin-1", "origin-2"], fold_ids=["fold-a", None], independent_unit_ids=["unit-1", "unit-2"], repetition_ids=["rep-1", "rep-2"])
    raw = cohort.to_dict()
    desc = descriptor()
    desc["reproducibility"] = {"payload_profile": IO_DATASET_PROFILE, "payload_path": "payload/cohort.json"}
    app, tokens = service
    commit(app.store, StoreContext("project-a", "author"), desc, {"payload/cohort.json": json.dumps(raw, allow_nan=False).encode()})
    with mounted_service(app) as (url, _):
        materialized = ProjectClient(url, token=tokens["reader"]).get("private_example", cache_dir=tmp_path / "cache")
        loaded = materialized.load()
        import nirs4all_datasets as bank

        cfg = {"server_url": url.removesuffix("/api/datasets"), "cache_dir": tmp_path / "other"}
        with pytest.raises(ValueError, match="max_total_bytes"):
            bank.get("private_example", token=tokens["reader"], max_total_bytes=1, **cfg)
        assert bank.get("private_example", token=tokens["reader"], output="io", **cfg).to_dict() == raw
        files = bank.get("private_example", token=tokens["reader"], output="raw", max_total_bytes=0, **cfg)
        assert json.loads(files[0].read_text()) == raw
        exported = bank.get("private_example", token=tokens["reader"], output="standard", out_dir=tmp_path / "export", **cfg)
        assert "origin_ids" in (exported / "samples.csv").read_text()
        with pytest.raises(ProjectClientError) as refusal:
            bank.get("private_example", token=tokens["writer"], output="raw", **cfg)
        assert refusal.value.status == 403
    assert isinstance(loaded, nio.Dataset)
    assert loaded.to_dict() == raw
    assert loaded.origin_ids == ("origin-1", "origin-2")
    assert loaded.fold_ids == ("fold-a", None)
    # IO omits the opaque buffer of an absent row from the public record.
    nir = loaded.multimodal.sources["nir"]
    assert tuple(nir.sample_ids) == ("s1", "s2")
    np.testing.assert_array_equal(nir.presence_mask, [True, False])
    np.testing.assert_array_equal(nir.values[nir.presence_mask], [[1.25, 2.25]])
    np.testing.assert_array_equal(nir.values, nio.Dataset.from_dict(raw).multimodal.sources["nir"].values)
    np.testing.assert_array_equal(loaded.multimodal.target_mask, [True, False])


@pytest.mark.parametrize("url", ["http://example.org", "http://localhost:8000", "https://u:p@example.org", "https://example.org/?token=x", "https://example.org/#x", "https://example.org/a/../b", "https://example.org/%2e%2e", "https://example.org/\\evil"])
def test_unsafe_url_refusal(url):
    with pytest.raises(ProjectClientError, match="invalid_service_url"):
        _base_url(url)


def test_explicit_credentials_precedence_and_private_file(tmp_path, monkeypatch):
    path = tmp_path / "token"
    path.write_text("file-token\n")
    path.chmod(0o600)
    monkeypatch.setenv("NIRS4ALL_PROJECT_TOKEN", "environment-token")
    monkeypatch.setenv("NIRS4ALL_DATAVERSE_TOKEN", "dataverse-token")
    assert ProjectClient("https://example.org/mount", token="explicit-token", token_file=path)._token == "explicit-token"
    assert ProjectClient("https://example.org/mount", token_file=path)._token == "file-token"
    assert ProjectClient("https://example.org/mount")._token == "environment-token"
    with pytest.raises(ProjectClientError, match="invalid_credential"):
        ProjectClient("https://example.org/mount", token="", token_file=path)
    path.chmod(0o644)
    with pytest.raises(ProjectClientError, match="invalid_token_file"):
        ProjectClient("https://example.org/mount", token_file=path)
    link = tmp_path / "link"
    link.symlink_to(path)
    with pytest.raises(ProjectClientError, match="invalid_token_file"):
        ProjectClient("https://example.org/mount", token_file=link)
    monkeypatch.delenv("NIRS4ALL_PROJECT_TOKEN")
    with pytest.raises(ProjectClientError, match="invalid_credential"):
        ProjectClient("https://example.org/mount")


def test_cli_project_download_verifies_files_and_refuses_mixed_options(service, tmp_path, monkeypatch):
    from typer.testing import CliRunner

    from nirs4all_datasets.cli import app

    owner, tokens = service
    record = commit(owner.store, StoreContext("project-a", "author"), descriptor(), {"payload.bin": b"private fixture"})
    token_file = tmp_path / "reader.token"
    token_file.write_text(tokens["reader"])
    token_file.chmod(0o600)
    monkeypatch.delenv("NIRS4ALL_PROJECT_TOKEN", raising=False)
    monkeypatch.setenv("NIRS4ALL_DATAVERSE_TOKEN", tokens["reader"])
    runner = CliRunner()
    with mounted_service(owner) as (url, calls):
        args = ["get", "private_example", "--server-url", url.removesuffix("/api/datasets"), "--cache-dir", str(tmp_path / "cache")]
        failed = runner.invoke(app, args)
        assert failed.exit_code != 0 and "NIRS4ALL_PROJECT_TOKEN" in failed.output
        assert runner.invoke(app, args + ["--source", "X"]).exit_code != 0
        assert runner.invoke(app, ["get", "private_example", "--token-file", str(token_file)]).exit_code != 0
        assert calls == []
        result = runner.invoke(app, args + ["--token-file", str(token_file), "--record-id", record["record_id"]])
        assert result.exit_code == 0, result.output
        assert record["record_id"] in result.output
        assert tokens["reader"] not in result.output + failed.output
        assert next((tmp_path / "cache").rglob("payload.bin")).read_bytes() == b"private fixture"
