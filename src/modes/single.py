from __future__ import annotations

from typing import Any

from .base import ScrobbleMode
from models import ScrobbleRequest


class SingleMode(ScrobbleMode):
    def __init__(self) -> None:
        self.track: str | None = None

    async def initialize(
        self, available_tracks: list[str], configuration: dict[str, Any]
    ) -> None:
        track = configuration.get("track")
        if not track:
            raise RuntimeError("Single mode requires a track name.")
        self.track = track

    def next_request(self) -> ScrobbleRequest:
        if not self.track:
            raise RuntimeError("Single mode has no track defined.")
        return ScrobbleRequest(artist="", track=self.track, timestamp=0)

    def reset(self) -> None:
        pass
