from __future__ import annotations

import random
import time
from typing import Any

from models import ScrobbleRequest
from modes.base import ScrobbleMode


class SafeMode(ScrobbleMode):
    """Safe mode mirrors old/v2.py behavior.

    This is mostly just because I have always preferred random timestamps to be saf
    so by doing this it's less likely to be limited on Last.fm or whatever..
    """

    def __init__(self) -> None:
        self.pool: list[str] = []
        self.index = 0
        self.count = 0
        self.base = int(time.time())
        self.interval = 60

    async def initialize(self, available_tracks: list[str], configuration: dict[str, Any]) -> None:
        if not available_tracks:
            raise RuntimeError("No tracks available for safe mode.")
        self.pool = available_tracks.copy()
        self.index = 0
        self.count = int(configuration.get("count", 0))
        now = int(time.time())
        self.interval = int(configuration.get("interval", 60))
        if self.count > 0:
            self.base = now - self.count * self.interval
        else:
            self.base = now - self.interval

    def next_request(self) -> ScrobbleRequest:
        track = random.choice(self.pool)
        timestamp = int(self.base + self.index * self.interval)
        self.index += 1
        return ScrobbleRequest(artist="", track=track, timestamp=timestamp)

    def reset(self) -> None:
        self.index = 0
