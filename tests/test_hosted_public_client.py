"""Anonymous HTTP acquisition through the actual public owner store/service.

Synthetic payloads only. These sources are not execution evidence while the
six-author gate remains closed.
"""
from __future__ import annotations

import asyncio
import hashlib
import json
import netrc
import shutil
import ssl
import subprocess
import threading
from contextlib import contextmanager
from copy import deepcopy
from http.server import BaseHTTPRequestHandler, ThreadingHTTPServer
from urllib.parse import urlsplit

import pytest

from nirs4all_datasets.private_store import PrivateStore, StoreContext
from nirs4all_datasets.project_client import IO_DATASET_PROFILE, ProjectClientError
from nirs4all_datasets.public_client import PublicClient, PublicClientError, PublicMaterializedDataset, platform_public_service_url
from nirs4all_datasets.public_protocol import public_record_sha256
from nirs4all_datasets.public_service import create_public_app
from nirs4all_datasets.public_store import PublicDatasetStore


def _descriptor(version="1.0.0"):
    return {
        "id": "hosted_example", "name": "Synthetic public cohort", "description": "Explicit publisher assertion",
        "tier": "private", "sources": [{"source_id": "nir"}], "versions": {"content": version},
        "provenance": {"contributor": "Synthetic test"}, "governance": {"license": "NOASSERTION"},
    }


def _publish(private, public, context, *, files=None, descriptor=None):
    files = {"payload/first.bin": b"Synthetic first bytes", "notes.txt": b"Synthetic notes"} if files is None else files
    descriptor = _descriptor() if descriptor is None else descriptor
    manifest = {"descriptor": descriptor, "files": [
        {"path": path, "sha256": hashlib.sha256(data).hexdigest(), "size": len(data), "byte_source": "user_provided"}
        for path, data in files.items()
    ]}
    result = private.begin(context, manifest)
    if result["status"] == "pending":
        for data in files.values():
            private.put_file(context, result["submission_id"], hashlib.sha256(data).hexdigest(), [data])
        result = private.commit(context, result["submission_id"])
    release = deepcopy(descriptor)
    release["tier"] = "public"
    release["governance"] = {
        "license": "CC0-1.0", "owner_steward": "Synthetic publisher", "redistribution_rights": "Publisher-created synthetic bytes",
        "consent_ethics_status": "No human subjects", "anonymization_status": "Synthetic only", "permitted_use": "Any use", "access_policy": "Open",
    }
    return public.publish(private, context, result["record"]["record_id"], release, public_release=True)["publication"]


@pytest.fixture
def public_owner(tmp_path):
    private = PrivateStore(tmp_path / "private-store")
    public = PublicDatasetStore(tmp_path / "public-store")
    context = StoreContext("project-a", "publisher")
    return private, public, context


@contextmanager
def _host(app, *, fault=None, tls=None):
    calls = []

    class Handler(BaseHTTPRequestHandler):
        def log_message(self, *args):
            pass

        def do_GET(self):
            calls.append((self.path, dict(self.headers.items())))
            if fault == "redirect":
                self.send_response(307)
                self.send_header("Location", "/credential-sink")
                self.send_header("Content-Length", "0")
                self.end_headers()
                return
            parsed = urlsplit(self.path)
            mount = "/platform/api/public/datasets"
            if not parsed.path.startswith(mount + "/"):
                self.send_error(404)
                return
            messages = []

            async def receive():
                await asyncio.Event().wait()

            async def send(message):
                messages.append(message)

            scope = {"type": "http", "http_version": "1.1", "method": "GET", "path": parsed.path[len(mount):],
                     "query_string": parsed.query.encode("ascii"), "headers": [(k.lower().encode(), v.encode()) for k, v in self.headers.items()]}
            asyncio.run(app(scope, receive, send))
            body = b"".join(message.get("body", b"") for message in messages)
            status = messages[0]["status"]
            headers = dict(messages[0]["headers"])
            if status == 200 and "/files/" in parsed.path:
                if fault == "corrupt":
                    body = bytes([body[0] ^ 1]) + body[1:]
                elif fault == "truncated":
                    body = body[:len(body) // 2]
            if status == 200 and parsed.path.endswith("/resolve") and fault in {"metadata", "profile", "path", "private_identity", "pin"}:
                record = json.loads(body)
                if fault == "metadata":
                    record["descriptor"]["name"] = "Unhashed substitution"
                elif fault == "profile":
                    record["schema"] = "unknown-profile"
                elif fault == "path":
                    record["files"][0]["path"] = "../escape.bin"
                    record["record_id"] = public_record_sha256(record["descriptor"], record["files"])
                elif fault == "private_identity":
                    record["project_id"] = "private-project-must-not-appear"
                elif fault == "pin":
                    record["descriptor"]["versions"]["content"] = "changed-version"
                    record["record_id"] = public_record_sha256(record["descriptor"], record["files"])
                body = json.dumps(record).encode()
                headers[b"content-length"] = str(len(body)).encode()
            self.send_response(status)
            for key, value in headers.items():
                self.send_header(key.decode(), value.decode())
            # The anonymous client must never retain or resend this cookie.
            self.send_header("Set-Cookie", "synthetic=must-not-be-replayed")
            self.end_headers()
            self.wfile.write(body)
            self.close_connection = True

    server = ThreadingHTTPServer(("127.0.0.1", 0), Handler)
    if tls is not None:
        context = ssl.SSLContext(ssl.PROTOCOL_TLS_SERVER)
        context.load_cert_chain(tls[0], tls[1])
        server.socket = context.wrap_socket(server.socket, server_side=True)
    thread = threading.Thread(target=server.serve_forever, daemon=True)
    thread.start()
    try:
        scheme = "http" if tls is None else "https"
        yield f"{scheme}://127.0.0.1:{server.server_port}/platform/api/public/datasets", calls
    finally:
        server.shutdown()
        server.server_close()
        thread.join(timeout=5)


def test_actual_anonymous_http_all_files_no_credential_proxy_cookie_or_fallback(public_owner, tmp_path, monkeypatch):
    import nirs4all_datasets as datasets
    import nirs4all_datasets.access as access
    import nirs4all_datasets.project_client as private_client

    private, public, context = public_owner
    publication = _publish(private, public, context)
    for variable in ("NIRS4ALL_PROJECT_TOKEN", "NIRS4ALL_DATAVERSE_TOKEN"):
        monkeypatch.setenv(variable, "must-never-be-read-or-sent")
    for variable in ("HTTP_PROXY", "HTTPS_PROXY", "http_proxy", "https_proxy", "ALL_PROXY", "all_proxy"):
        monkeypatch.setenv(variable, "http://127.0.0.1:1")
    monkeypatch.setenv("NO_PROXY", "")
    monkeypatch.setenv("no_proxy", "")
    monkeypatch.setattr(private_client, "_credential", lambda *a: pytest.fail("Anonymous request read private credentials"))
    monkeypatch.setattr(netrc, "netrc", lambda *a: pytest.fail("Anonymous request read netrc"))
    monkeypatch.setattr(access, "get", lambda *a, **k: pytest.fail("Anonymous request used private/catalog acquisition"))
    with _host(create_public_app(store=public)) as (url, calls):
        platform = url.removesuffix("/api/public/datasets")
        assert platform_public_service_url(platform + "/") == url
        result = datasets.get_public("hosted_example", server_url=platform, cache_dir=tmp_path / "cache")
        assert isinstance(result, PublicMaterializedDataset)
        assert result.record_id == result.content_sha256 == publication["record_id"]
        assert result.publication_id == publication["publication_id"]
        assert result.code == result.name == "hosted_example"
        assert not hasattr(result, "project_id")
        assert result.record == publication
        result.record["descriptor"]["name"] = "Mutated copy"
        assert result.record == publication
        assert (result.directory / "payload/first.bin").read_bytes() == b"Synthetic first bytes"
        assert (result.directory / "notes.txt").read_bytes() == b"Synthetic notes"
        again = datasets.fetch_public("hosted_example", server_url=platform, record_id=result.record_id, content_sha256=result.record_id, cache_dir=tmp_path / "cache")
        assert again.directory == result.directory
        assert len([path for path, _ in calls if "/files/" in path]) == 2
        for path, headers in calls:
            assert path.startswith("/platform/api/public/datasets/")
            assert not {"authorization", "cookie", "proxy-authorization"} & {key.lower() for key in headers}
        with pytest.raises(PublicClientError, match="unsupported_payload_profile"):
            result.load()


@pytest.mark.parametrize("fault", ["corrupt", "truncated", "metadata", "profile", "path", "private_identity", "pin"])
def test_corrupt_transfer_or_manifest_never_promotes_cache(public_owner, tmp_path, fault):
    private, public, context = public_owner
    _publish(private, public, context)
    with _host(create_public_app(store=public), fault=fault) as (url, _):
        with pytest.raises(PublicClientError):
            PublicClient(url).get("hosted_example", version="1.0.0", cache_dir=tmp_path / "cache")
    assert not list((tmp_path / "cache").rglob("*.bin"))
    assert not list((tmp_path / "cache").rglob(".staging-*"))
    assert not (tmp_path / "escape.bin").exists()


def test_redirect_refused_and_response_body_never_reflected(public_owner, tmp_path):
    _, public, _ = public_owner
    with _host(create_public_app(store=public), fault="redirect") as (url, calls):
        with pytest.raises(PublicClientError) as refused:
            PublicClient(url).get("hosted_example", cache_dir=tmp_path / "cache")
        assert refused.value.status == 307
        assert len(calls) == 1
        assert str(refused.value) == "request_refused"


def test_real_https_trust_and_distinct_service_cache(public_owner, tmp_path):
    openssl = shutil.which("openssl")
    if openssl is None:
        pytest.skip("Positive TLS qualification requires openssl")
    tls_root = tmp_path / "synthetic-tls"
    tls_root.mkdir(mode=0o700)
    ca, ca_key, cert, key, csr = [tls_root / name for name in ("ca.pem", "ca.key", "server.pem", "server.key", "server.csr")]
    extension = tls_root / "extensions.txt"
    extension.write_text("subjectAltName=IP:127.0.0.1\nbasicConstraints=critical,CA:FALSE\nkeyUsage=digitalSignature,keyEncipherment\nextendedKeyUsage=serverAuth\n")
    for command in [
        [openssl, "req", "-x509", "-newkey", "rsa:2048", "-nodes", "-keyout", str(ca_key), "-out", str(ca), "-days", "1", "-subj", "/CN=Synthetic test CA", "-addext", "basicConstraints=critical,CA:TRUE"],
        [openssl, "req", "-newkey", "rsa:2048", "-nodes", "-keyout", str(key), "-out", str(csr), "-subj", "/CN=127.0.0.1"],
        [openssl, "x509", "-req", "-in", str(csr), "-CA", str(ca), "-CAkey", str(ca_key), "-CAcreateserial", "-out", str(cert), "-days", "1", "-extfile", str(extension)],
    ]:
        subprocess.run(command, check=True, capture_output=True)
    private, public, context = public_owner
    _publish(private, public, context)
    app = create_public_app(store=public)
    with _host(app, tls=(cert, key)) as (url, _):
        result = PublicClient(url, ca_file=ca).get("hosted_example", cache_dir=tmp_path / "cache")
        assert (result.directory / "notes.txt").read_bytes() == b"Synthetic notes"
        with pytest.raises(PublicClientError, match="transport_failure"):
            PublicClient(url).resolve("hosted_example")
    with _host(app) as (other_url, _):
        other = PublicClient(other_url).get("hosted_example", cache_dir=tmp_path / "cache")
        assert other.directory != result.directory
        assert other.record_id == result.record_id


def test_no_guessed_latest_and_pins_are_checked(public_owner, tmp_path):
    private, public, context = public_owner
    one = _publish(private, public, context)
    two = _publish(private, public, context, descriptor=_descriptor("2.0.0"))
    with _host(create_public_app(store=public)) as (url, _):
        client = PublicClient(url)
        with pytest.raises(PublicClientError) as ambiguous:
            client.get("hosted_example", cache_dir=tmp_path / "cache")
        assert ambiguous.value.status == 409
        assert client.get("hosted_example", version="2.0.0", record_id=two["record_id"], cache_dir=tmp_path / "cache").record_id == two["record_id"]
        assert client.materialize(one["publication_id"], content_sha256=one["record_id"], cache_dir=tmp_path / "cache").record_id == one["record_id"]
        with pytest.raises(PublicClientError):
            client.get("hosted_example", version="2.0.0", record_id=one["record_id"], cache_dir=tmp_path / "cache")
        with pytest.raises(PublicClientError, match="invalid_record"):
            client.get("hosted_example", version="2.0.0", content_sha256="0" * 64, cache_dir=tmp_path / "cache")


def test_withdrawn_requests_refuse_even_when_cached(public_owner, tmp_path):
    private, public, context = public_owner
    publication = _publish(private, public, context)
    with _host(create_public_app(store=public)) as (url, calls):
        client = PublicClient(url)
        result = client.get("hosted_example", cache_dir=tmp_path / "cache")
        public.withdraw(context, publication["publication_id"])
        for operation in (lambda: client.get("hosted_example", cache_dir=tmp_path / "cache"),
                          lambda: client.materialize(publication["publication_id"], cache_dir=tmp_path / "cache")):
            with pytest.raises(PublicClientError) as refused:
                operation()
            assert refused.value.status == 404
        assert (result.directory / "notes.txt").read_bytes() == b"Synthetic notes"
        assert len([path for path, _ in calls if "/files/" in path]) == 2


@pytest.mark.parametrize("damage", ["bytes", "extra", "missing", "symlink"])
def test_public_cache_exact_files_and_integrity_rechecked(public_owner, tmp_path, damage):
    private, public, context = public_owner
    _publish(private, public, context)
    with _host(create_public_app(store=public)) as (url, _):
        client = PublicClient(url)
        result = client.get("hosted_example", cache_dir=tmp_path / "cache")
        assert "hosted-public" in result.directory.parts
        if damage == "bytes":
            (result.directory / "notes.txt").write_bytes(b"Incorrect notes")
        elif damage == "extra":
            (result.directory / "unexpected.txt").write_bytes(b"Unlisted")
        elif damage == "missing":
            (result.directory / "notes.txt").unlink()
        else:
            (result.directory / "notes.txt").unlink()
            (result.directory / "notes.txt").symlink_to(result.directory / "payload/first.bin")
        with pytest.raises(PublicClientError, match="cache_integrity_failure"):
            client.get("hosted_example", cache_dir=tmp_path / "cache")


def test_private_entrypoint_remains_token_required(tmp_path, monkeypatch):
    import nirs4all_datasets as datasets

    monkeypatch.delenv("NIRS4ALL_PROJECT_TOKEN", raising=False)
    with pytest.raises(ProjectClientError, match="invalid_credential"):
        datasets.get("hosted_example", server_url="http://127.0.0.1:1", cache_dir=tmp_path / "cache")


def test_real_declared_io_loading_preserves_owner_metadata(public_owner, tmp_path):
    nio = pytest.importorskip("nirs4all_io")
    np = pytest.importorskip("numpy")
    if not hasattr(nio, "Dataset"):
        pytest.skip("Installed IO owner lacks declared Dataset profile")
    source = nio.TensorSource(np.array([[3.5, 4.5], [1.25, 2.25]], dtype=np.float64), ["s2", "s1"], representation_id="signal_1d",
                              axis_units={"wavelength": "nm"}, axis_coordinates={"wavelength": [1100.0, 1102.0]}, presence_mask=[False, True])
    cohort = nio.Dataset.from_sources({"nir": source}, sample_ids=["s1", "s2"], y=np.array([2.5, np.nan]), target_mask=[True, False],
                                     target_names=["protein"], task_type="regression", groups=["g1", "g2"], partitions=["train", "test"],
                                     origin_ids=["origin-1", "origin-2"], fold_ids=["fold-a", None], independent_unit_ids=["unit-1", "unit-2"], repetition_ids=["rep-1", "rep-2"])
    document = cohort.to_dict()
    desc = _descriptor()
    desc["reproducibility"] = {"payload_profile": IO_DATASET_PROFILE, "payload_path": "payload/cohort.json"}
    private, public, context = public_owner
    _publish(private, public, context, descriptor=desc, files={"payload/cohort.json": json.dumps(document, allow_nan=False).encode()})
    with _host(create_public_app(store=public)) as (url, _):
        result = PublicClient(url).get("hosted_example", cache_dir=tmp_path / "cache")
        loaded = result.load()
    assert isinstance(loaded, nio.Dataset)
    assert loaded.to_dict() == document
    assert loaded.origin_ids == ("origin-1", "origin-2")
    assert loaded.fold_ids == ("fold-a", None)
    # IO omits the opaque buffer of an absent row from the public record.
    nir = loaded.multimodal.sources["nir"]
    assert tuple(nir.sample_ids) == ("s1", "s2")
    np.testing.assert_array_equal(nir.presence_mask, [True, False])
    np.testing.assert_array_equal(nir.values[nir.presence_mask], [[1.25, 2.25]])
    np.testing.assert_array_equal(nir.values, nio.Dataset.from_dict(document).multimodal.sources["nir"].values)
    np.testing.assert_array_equal(loaded.multimodal.target_mask, [True, False])


@pytest.mark.parametrize("url", ["http://example.org", "http://localhost:8000", "https://u:p@example.org", "https://example.org/?token=x", "https://example.org/#x",
                                  "https://example.org/a/../b", "https://example.org/%2e%2e", "https://example.org/\\evil"])
def test_unsafe_url_refusal(url):
    with pytest.raises(PublicClientError, match="invalid_service_url"):
        PublicClient(url)


@pytest.mark.parametrize("timeout", [0, -1, True, float("nan"), float("inf"), "30"])
def test_invalid_timeout_refusal(timeout):
    with pytest.raises(PublicClientError, match="invalid_timeout"):
        PublicClient("https://example.org", timeout=timeout)
