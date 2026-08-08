from __future__ import annotations

from typing import Protocol

from models import ScrobbleRequest

class ScrobbleMode(Protocol):
    async def initialize(self, available_tracks: list[str], configuration: dict[str, str]) -> None:
        ...

    def next_request(self) -> ScrobbleRequest | None:
        ...

    def reset(self) -> None:
        ...
