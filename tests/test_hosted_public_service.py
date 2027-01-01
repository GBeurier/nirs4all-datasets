"""Source-level coverage of the anonymous hosted-dataset ASGI routes."""

import asyncio
import base64
import hashlib
import io
from contextlib import contextmanager
from urllib.parse import urlencode

from nirs4all_datasets.public_protocol import PublicDatasetError
from nirs4all_datasets.public_service import create_public_app

PUBLICATION = "a" * 32
DATA = b"dataset bytes" * 10000
DIGEST = hashlib.sha256(DATA).hexdigest()


class Store:
    def __init__(self):
        self.closed = False
        self.calls = []

    def list(self, *, limit, cursor):
        self.calls.append((limit, cursor))
        return {"items": [], "next_cursor": None}

    def get(self, publication_id):
        if publication_id != PUBLICATION:
            raise PublicDatasetError("not_found", 404)
        return {"publication_id": publication_id}

    def resolve(self, code, *, version, record_id):
        return {"code": code, "version": version, "record_id": record_id}

    @contextmanager
    def open_file(self, publication_id, digest):
        if publication_id != PUBLICATION or digest != DIGEST:
            raise PublicDatasetError("not_found", 404)
        try:
            yield io.BytesIO(DATA), len(DATA)
        finally:
            self.closed = True


def request(app, path, *, method="GET", query=None, fail_send=False, disconnect=False, send_delay=0):
    async def run():
        messages = []
        first = True

        async def receive():
            nonlocal first
            if first:
                first = False
                return {"type": "http.request", "body": b"", "more_body": False}
            if disconnect:
                return {"type": "http.disconnect"}
            await asyncio.Event().wait()

        async def send(message):
            if send_delay:
                await asyncio.sleep(send_delay)
            messages.append(message)
            if fail_send and message["type"] == "http.response.body":
                raise OSError("disconnected")

        scope = {"type": "http", "method": method, "path": path, "query_string": urlencode(query or {}).encode()}
        try:
            await app(scope, receive, send)
        except OSError:
            pass
        return messages

    return asyncio.run(run())


def body(messages):
    return b"".join(m.get("body", b"") for m in messages)


def test_list_and_resolve_reject_unrecognized_or_duplicate_selectors():
    store = Store()
    app = create_public_app(store=store)
    messages = request(app, "/records", query={"limit": 5, "cursor": "next"})
    assert messages[0]["status"] == 200
    assert store.calls == [(5, "next")]
    assert request(app, "/resolve", query={"code": "x", "project_id": "secret"})[0]["status"] == 400
    assert request(app, "/records", query={"limit": 101})[0]["status"] == 400
    assert request(app, "/records", method="POST")[0]["status"] == 404


def test_get_and_resolve_delegate_and_errors_are_safe():
    app = create_public_app(store=Store())
    assert PUBLICATION.encode() in body(request(app, f"/records/{PUBLICATION}"))
    assert b'"version":"v1"' in body(request(app, "/resolve", query={"code": "x", "version": "v1"}))
    messages = request(app, f"/records/{'b' * 32}")
    assert messages[0]["status"] == 404
    assert body(messages) == b'{"error":{"code":"not_found"}}'


def test_stream_and_head_have_verified_identity_and_close():
    path = f"/records/{PUBLICATION}/files/{DIGEST}"
    store = Store()
    messages = request(create_public_app(store=store), path)
    headers = dict(messages[0]["headers"])
    assert headers[b"content-length"] == str(len(DATA)).encode()
    assert headers[b"digest"] == b"sha-256=" + base64.b64encode(bytes.fromhex(DIGEST))
    assert headers[b"content-disposition"].startswith(b"attachment;")
    assert headers[b"cache-control"] == b"no-store"
    assert body(messages) == DATA
    assert max(len(m.get("body", b"")) for m in messages) <= 65536
    assert store.closed
    store = Store()
    messages = request(create_public_app(store=store), path, method="HEAD")
    assert body(messages) == b""
    assert dict(messages[0]["headers"])[b"content-length"] == str(len(DATA)).encode()
    assert store.closed


def test_failed_send_closes_file_and_never_starts_a_second_response():
    store = Store()
    messages = request(create_public_app(store=store), f"/records/{PUBLICATION}/files/{DIGEST}", fail_send=True)
    assert sum(m["type"] == "http.response.start" for m in messages) == 1
    assert store.closed


def test_json_limit_and_no_store():
    app = create_public_app(store=Store(), max_json_bytes=40)
    messages = request(app, "/resolve", query={"code": "x" * 100})
    assert messages[0]["status"] == 413
    assert body(messages) == b'{"error":{"code":"response_too_large"}}'
    assert dict(messages[0]["headers"])[b"cache-control"] == b"no-store"


def test_disconnect_during_stream_closes_file():
    async def run():
        store = Store()
        app = create_public_app(store=store)
        started = asyncio.Event()
        messages = []

        async def receive():
            await started.wait()
            return {"type": "http.disconnect"}

        async def send(message):
            messages.append(message)
            if message["type"] == "http.response.start":
                started.set()
                await asyncio.Event().wait()

        await app({"type": "http", "method": "GET", "path": f"/records/{PUBLICATION}/files/{DIGEST}", "query_string": b""}, receive, send)
        assert store.closed
        assert sum(m["type"] == "http.response.start" for m in messages) == 1

    asyncio.run(run())


def test_send_deadline_closes_file():
    async def run():
        store = Store()
        app = create_public_app(store=store, send_timeout=0.01)
        messages = []

        async def receive():
            await asyncio.Event().wait()

        async def send(message):
            messages.append(message)
            if message["type"] == "http.response.start":
                await asyncio.Event().wait()

        await app({"type": "http", "method": "GET", "path": f"/records/{PUBLICATION}/files/{DIGEST}", "query_string": b""}, receive, send)
        assert store.closed
        assert sum(m["type"] == "http.response.start" for m in messages) == 1

    asyncio.run(run())


def test_send_deadline_allows_a_slow_progressing_download():
    store = Store()
    app = create_public_app(store=store, send_timeout=0.15)
    messages = request(app, f"/records/{PUBLICATION}/files/{DIGEST}", send_delay=0.06)
    assert body(messages) == DATA
    assert messages[-1] == {"type": "http.response.body", "body": b""}
    assert store.closed
