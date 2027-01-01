"""Anonymous, read-only ASGI interface to hosted public datasets."""

from __future__ import annotations

import asyncio
import base64
import json
import math
import re
from contextlib import suppress
from functools import partial
from typing import Any
from urllib.parse import parse_qsl

from .public_protocol import PublicDatasetError
from .public_store import PublicDatasetStore

_CHUNK = 64 * 1024
_ID = r"[0-9a-f]{32}"
_SHA = r"[0-9a-f]{64}"


class _SendTimeout(TimeoutError):
    """The client did not accept a response message within its deadline."""


async def _worker(call: Any, *, cancelled_result: Any = None) -> Any:
    """Do not abandon a thread holding a file when its request is cancelled."""
    task = asyncio.create_task(asyncio.to_thread(call))
    try:
        return await asyncio.shield(task)
    except asyncio.CancelledError:
        while not task.done():
            with suppress(Exception, asyncio.CancelledError):
                await asyncio.shield(task)
        with suppress(Exception, asyncio.CancelledError):
            result = task.result()
            if cancelled_result is not None:
                await asyncio.to_thread(cancelled_result, result)
        raise


class PublicDatasetApp:
    """Serve only the public store's anonymous read operations."""

    def __init__(self, store: PublicDatasetStore, max_json_bytes: int, send_timeout: float) -> None:
        self.store = store
        self.max_json_bytes = max_json_bytes
        self.send_timeout = send_timeout

    async def _json(self, send: Any, status: int, value: Any) -> None:
        encoded = bytearray()
        for part in json.JSONEncoder(ensure_ascii=False, allow_nan=False, separators=(",", ":")).iterencode(value):
            block = part.encode("utf-8")
            if len(encoded) + len(block) > self.max_json_bytes:
                status, encoded = 413, bytearray(b'{"error":{"code":"response_too_large"}}')
                break
            encoded.extend(block)
        body = bytes(encoded)
        await send({"type": "http.response.start", "status": status, "headers": [
            (b"content-type", b"application/json; charset=utf-8"),
            (b"content-length", str(len(body)).encode("ascii")),
            (b"cache-control", b"no-store"), (b"x-content-type-options", b"nosniff"),
        ]})
        await send({"type": "http.response.body", "body": body})

    async def _file(self, publication_id: str, digest: str, head: bool, send: Any) -> None:
        manager = self.store.open_file(publication_id, digest)
        opened = False
        try:
            stream, size = await _worker(manager.__enter__, cancelled_result=lambda _: manager.__exit__(None, None, None))
            opened = True
            headers = [
                (b"content-type", b"application/octet-stream"),
                (b"content-length", str(size).encode("ascii")),
                (b"content-disposition", b'attachment; filename="' + digest.encode("ascii") + b'"'),
                (b"digest", b"sha-256=" + base64.b64encode(bytes.fromhex(digest))),
                (b"cache-control", b"no-store"), (b"x-content-type-options", b"nosniff"),
            ]
            await send({"type": "http.response.start", "status": 200, "headers": headers})
            if not head:
                remaining = size
                while remaining:
                    chunk = await _worker(partial(stream.read, min(_CHUNK, remaining)))
                    if not chunk or len(chunk) > remaining:
                        raise OSError("public payload changed while streaming")
                    remaining -= len(chunk)
                    await send({"type": "http.response.body", "body": chunk, "more_body": True})
            await send({"type": "http.response.body", "body": b""})
        finally:
            if opened:
                await _worker(partial(manager.__exit__, None, None, None))

    @staticmethod
    def _query(scope: dict[str, Any], allowed: set[str]) -> dict[str, str]:
        try:
            raw = scope.get("query_string", b"").decode("ascii")
            pairs = parse_qsl(raw, keep_blank_values=True, strict_parsing=True, encoding="utf-8", errors="strict") if raw else []
            result = dict(pairs)
            if len(pairs) != len(result) or set(result) - allowed:
                raise ValueError
            return result
        except (UnicodeError, ValueError):
            raise PublicDatasetError("invalid_request", 400) from None

    async def _dispatch(self, scope: dict[str, Any], send: Any) -> None:
        method, path = scope.get("method", ""), scope.get("path", "")
        if method == "GET" and path == "/healthz":
            self._query(scope, set())
            result = {"status": "ok"}
        elif method == "GET" and path == "/records":
            query = self._query(scope, {"limit", "cursor"})
            limit_text = query.get("limit", "25")
            if re.fullmatch(r"[0-9]{1,3}", limit_text) is None or not 1 <= int(limit_text) <= 100:
                raise PublicDatasetError("invalid_request", 400)
            result = await _worker(partial(self.store.list, limit=int(limit_text), cursor=query.get("cursor")))
        elif method == "GET" and path == "/resolve":
            query = self._query(scope, {"code", "version", "record_id"})
            if not query.get("code"):
                raise PublicDatasetError("invalid_request", 400)
            result = await _worker(partial(self.store.resolve, query["code"], version=query.get("version"), record_id=query.get("record_id")))
        elif method == "GET" and (match := re.fullmatch(rf"/records/({_ID})", path)):
            self._query(scope, set())
            result = await _worker(partial(self.store.get, match.group(1)))
        elif method in {"GET", "HEAD"} and (match := re.fullmatch(rf"/records/({_ID})/files/({_SHA})", path)):
            self._query(scope, set())
            await self._file(match.group(1), match.group(2), method == "HEAD", send)
            return
        else:
            raise PublicDatasetError("not_found", 404)
        await self._json(send, 200, result)

    async def __call__(self, scope: dict[str, Any], receive: Any, send: Any) -> None:
        if scope["type"] == "lifespan":
            while True:
                message = await receive()
                if message["type"] == "lifespan.startup":
                    await send({"type": "lifespan.startup.complete"})
                elif message["type"] == "lifespan.shutdown":
                    await send({"type": "lifespan.shutdown.complete"})
                    return
        if scope["type"] == "websocket":
            await send({"type": "websocket.close", "code": 1008})
            return
        if scope["type"] != "http":
            return
        started = False

        async def tracked_send(message: dict[str, Any]) -> None:
            nonlocal started
            if message["type"] == "http.response.start":
                started = True
            try:
                await asyncio.wait_for(send(message), timeout=self.send_timeout)
            except TimeoutError as exc:
                raise _SendTimeout from exc

        async def disconnected() -> None:
            while True:
                if (await receive()).get("type") == "http.disconnect":
                    return

        async def serve() -> None:
            try:
                await self._dispatch(scope, tracked_send)
            except PublicDatasetError as exc:
                if started:
                    raise
                await self._json(tracked_send, exc.status, {"error": {"code": exc.code}})
            except Exception:
                if started:
                    raise
                await self._json(tracked_send, 500, {"error": {"code": "internal_error"}})

        work = asyncio.create_task(serve())
        watch = asyncio.create_task(disconnected())
        try:
            done, _ = await asyncio.wait({work, watch}, return_when=asyncio.FIRST_COMPLETED)
            if work in done:
                with suppress(_SendTimeout):
                    await work
            else:
                work.cancel()
                with suppress(asyncio.CancelledError):
                    await work
        finally:
            watch.cancel()
            with suppress(asyncio.CancelledError):
                await watch
            if not work.done():
                work.cancel()
                with suppress(asyncio.CancelledError):
                    await work


def create_public_app(*, store: PublicDatasetStore, max_json_bytes: int = 2097152, send_timeout: float = 300.0) -> PublicDatasetApp:
    """Create a read-only ASGI application with host-configured response limits."""
    if type(max_json_bytes) is not int or max_json_bytes < 40:
        raise ValueError("invalid JSON response limit")
    if type(send_timeout) not in (int, float) or not math.isfinite(send_timeout) or send_timeout <= 0:
        raise ValueError("invalid send timeout")
    return PublicDatasetApp(store, max_json_bytes, float(send_timeout))
