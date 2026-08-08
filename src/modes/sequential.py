from __future__ import annotations

from typing import Any

from .base import ScrobbleMode
from models import ScrobbleRequest


class SequentialMode(ScrobbleMode):
    def __init__(self) -> None:
        self.pool: list[str] = []
        self.position = 0

    async def initialize(
        self, available_tracks: list[str], configuration: dict[str, Any]
    ) -> None:
        if not available_tracks:
            raise RuntimeError("No tracks available for sequential mode.")
        self.pool = available_tracks.copy()
        self.position = 0

    def next_request(self) -> ScrobbleRequest:
        if not self.pool:
            raise RuntimeError("Sequential mode has no track pool.")
        track = self.pool[self.position]
        self.position = (self.position + 1) % len(self.pool)
        return ScrobbleRequest(artist="", track=track, timestamp=0)

    def reset(self) -> None:
        self.position = 0
