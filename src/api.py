from __future__ import annotations

import asyncio
import hashlib
import json
from pathlib import Path
from typing import Any

import aiohttp
from aiohttp import ClientResponseError, ClientConnectorError, ServerTimeoutError

from config import AppConfig


class LastFmApiError(Exception):
    def __init__(self, code: int, message: str) -> None:
        super().__init__(f"Last.fm API error {code}: {message}")
        self.code = code
        self.message = message


class LastFmClient:
    def __init__(self, config: AppConfig) -> None:
        self.config = config
        self.session_file = config.session_file
        self.api_key = config.api_key
        self.api_secret = config.api_secret
        self.endpoint = config.endpoint

    def _generate_signature(self, params: dict[str, str]) -> str:
        items = sorted(params.items())
        sig_payload = ""
        for key, value in items:
            if key in {"format", "callback"}:
                continue
            sig_payload += f"{key}{value}"
        sig_payload += self.api_secret
        return hashlib.md5(sig_payload.encode("utf-8")).hexdigest()

    async def _request(
        self,
        method: str,
        params: dict[str, str],
        post: bool = False,
        sign: bool = False,
    ) -> dict[str, Any]:
        params = {"method": method, "api_key": self.api_key, "format": "json", **params}
        if sign:
            params["api_sig"] = self._generate_signature(params)
        try:
            async with aiohttp.ClientSession() as session:
                if post:
                    async with session.post(
                        self.endpoint, data=params, raise_for_status=True
                    ) as resp:
                        return await resp.json()
                async with session.get(
                    self.endpoint, params=params, raise_for_status=True
                ) as resp:
                    return await resp.json()
        except ClientResponseError as exc:
            text = exc.message or str(exc)
            raise RuntimeError(f"HTTP error {exc.status}: {text}") from exc
        except (ClientConnectorError, ServerTimeoutError, asyncio.TimeoutError) as exc:
            raise RuntimeError(f"Network failure: {exc}") from exc
        except json.JSONDecodeError as exc:
            raise RuntimeError(f"Malformed JSON response: {exc}") from exc

    async def _call(
        self,
        method: str,
        params: dict[str, str],
        post: bool = False,
        sign: bool = False,
    ) -> dict[str, Any]:
        response = await self._request(method, params, post=post, sign=sign)
        if "error" in response:
            raise LastFmApiError(
                int(response.get("error", 0)),
                str(response.get("message", "Unknown error")),
            )
        return response

    async def get_token(self) -> str:
        response = await self._call("auth.getToken", {})
        token = response.get("token")
        if not token:
            raise RuntimeError("Missing auth token in Last.fm response.")
        return token

    async def get_session(self, token: str) -> str:
        response = await self._call("auth.getSession", {"token": token}, sign=True)
        session = response.get("session")
        if not session or not isinstance(session, dict) or not session.get("key"):
            raise RuntimeError("Could not obtain a valid session from Last.fm.")
        return session["key"]

    async def get_top_tracks(self, artist: str, limit: int = 50) -> list[str]:
        response = await self._call(
            "artist.getTopTracks",
            {"artist": artist, "autocorrect": "1", "limit": str(limit)},
        )
        toptracks = response.get("toptracks")
        if not toptracks or not isinstance(toptracks, dict):
            raise RuntimeError("Unexpected Last.fm response: missing toptracks.")
        tracks = toptracks.get("track")
        if not tracks:
            return []
        if isinstance(tracks, dict):
            tracks = [tracks]
        result: list[str] = []
        for item in tracks:
            if isinstance(item, dict) and item.get("name"):
                result.append(str(item["name"]))
        return result

    async def scrobble(
        self, session_key: str, artist: str, track: str, timestamp: int
    ) -> dict[str, Any]:
        response = await self._call(
            "track.scrobble",
            {
                "artist": artist,
                "track": track,
                "timestamp": str(timestamp),
                "sk": session_key,
            },
            post=True,
            sign=True,
        )
        return response

    def load_session_key(self) -> str | None:
        if not self.session_file.exists():
            return None
        try:
            content = self.session_file.read_text(encoding="utf-8").strip()
            return content if content else None
        except OSError:
            return None

    def save_session_key(self, key: str) -> None:
        self.session_file.write_text(key, encoding="utf-8")

    def clear_session(self) -> None:
        if self.session_file.exists():
            self.session_file.unlink()
