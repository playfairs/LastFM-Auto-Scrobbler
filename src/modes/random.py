from __future__ import annotations

import random
from typing import Any

from .base import ScrobbleMode
from models import ScrobbleRequest


class RandomMode(ScrobbleMode):
    def __init__(self) -> None:
        self.pool: list[str] = []
        self.index = 0

    async def initialize(
        self, available_tracks: list[str], configuration: dict[str, Any]
    ) -> None:
        if not available_tracks:
            raise RuntimeError("No tracks available for random mode.")
        self.pool = available_tracks.copy()
        self.index = 0

    def next_request(self) -> ScrobbleRequest:
        track = random.choice(self.pool)
        return ScrobbleRequest(artist="", track=track, timestamp=0)

    def reset(self) -> None:
        self.index = 0
