from __future__ import annotations

import asyncio
import logging
from typing import Any

from api import LastFmApiError, LastFmClient
from models import ScrobbleConfiguration, ScrobbleRequest, ScrobbleResult
from modes.base import ScrobbleMode
from timestamps.base import TimestampStrategy


class ScrobbleEngine:
    def __init__(
        self,
        client: LastFmClient,
        mode: ScrobbleMode,
        timestamp_strategy: TimestampStrategy,
        configuration: ScrobbleConfiguration,
    ) -> None:
        self.client = client
        self.mode = mode
        self.timestamp_strategy = timestamp_strategy
        self.configuration = configuration
        self.logger = logging.getLogger(__name__)

    async def build_track_pool(self, artist: str, pool_size: int) -> list[str]:
        tracks = await self.client.get_top_tracks(artist, limit=pool_size)
        if not tracks:
            raise RuntimeError(f"No top tracks found for artist '{artist}'.")
        return tracks[:pool_size]

    async def preview(
        self, tracks: list[str], start_timestamp: int | None = None
    ) -> list[ScrobbleRequest]:
        count = self.configuration.count
        self.timestamp_strategy.initialize(
            count, self.configuration.delay, start_timestamp
        )
        await self.mode.initialize(
            tracks,
            {
                "track": self.configuration.track_override,
                "count": count,
                "delay": self.configuration.delay,
            },
        )
        requests: list[ScrobbleRequest] = []
        for _ in range(count):
            request = self.mode.next_request()
            if request.timestamp:
                timestamp = request.timestamp
            else:
                timestamp = self.timestamp_strategy.next_timestamp()
            requests.append(
                ScrobbleRequest(
                    artist=self.configuration.artist,
                    track=request.track,
                    timestamp=timestamp,
                )
            )
        return requests

    async def scrobble_all(
        self, tracks: list[str], start_timestamp: int | None = None
    ) -> list[ScrobbleResult]:
        count = self.configuration.count
        self.timestamp_strategy.initialize(
            count, self.configuration.delay, start_timestamp
        )
        await self.mode.initialize(
            tracks,
            {
                "track": self.configuration.track_override,
                "count": count,
                "delay": self.configuration.delay,
            },
        )
        results: list[ScrobbleResult] = []
        for index in range(count):
            request = self.mode.next_request()
            if request.timestamp:
                timestamp = request.timestamp
            else:
                timestamp = self.timestamp_strategy.next_timestamp()
            scrobble_request = ScrobbleRequest(
                artist=self.configuration.artist,
                track=request.track,
                timestamp=timestamp,
            )
            result = await self._submit(scrobble_request)
            results.append(result)
            await asyncio.sleep(self.configuration.delay)
        return results

    async def _submit(self, request: ScrobbleRequest) -> ScrobbleResult:
        try:
            payload = await self.client.scrobble(
                self.client.load_session_key() or "",
                request.artist,
                request.track,
                request.timestamp,
            )
            accepted = False
            ignored = False
            ignored_message: str | None = None
            error: str | None = None
            scrobbles = payload.get("scrobbles")
            if scrobbles and isinstance(scrobbles, dict):
                scrobble = scrobbles.get("scrobble")
                if isinstance(scrobble, dict):
                    accepted = bool(int(scrobble.get("accepted", 0)))
                    ignored = (
                        bool(int(scrobble.get("ignored", 0)))
                        if scrobble.get("ignored") is not None
                        else False
                    )
                    ignored_message = scrobble.get("ignoredMessage")
            return ScrobbleResult(
                request=request,
                accepted=accepted,
                ignored=ignored,
                ignored_message=ignored_message,
                error=error,
            )
        except LastFmApiError as exc:
            return ScrobbleResult(
                request=request,
                accepted=False,
                ignored=False,
                ignored_message=None,
                error=f"Last.fm API: {exc.message}",
            )
        except Exception as exc:
            return ScrobbleResult(
                request=request,
                accepted=False,
                ignored=False,
                ignored_message=None,
                error=str(exc),
            )
