from __future__ import annotations

import random
from typing import Any

from .base import ScrobbleMode
from models import ScrobbleRequest


class UniqueMode(ScrobbleMode):
    def __init__(self) -> None:
        self.pool: list[str] = []
        self.remaining: list[str] = []

    async def initialize(
        self, available_tracks: list[str], configuration: dict[str, Any]
    ) -> None:
        if not available_tracks:
            raise RuntimeError("No tracks available for unique mode.")
        self.pool = available_tracks.copy()
        self.remaining = self.pool.copy()
        random.shuffle(self.remaining)

    def next_request(self) -> ScrobbleRequest:
        if not self.remaining:
            self.remaining = self.pool.copy()
            random.shuffle(self.remaining)
        track = self.remaining.pop()
        return ScrobbleRequest(artist="", track=track, timestamp=0)

    def reset(self) -> None:
        self.remaining = self.pool.copy()
        random.shuffle(self.remaining)
