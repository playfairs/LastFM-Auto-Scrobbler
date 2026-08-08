from __future__ import annotations

from typing import Protocol

class TimestampStrategy(Protocol):
    def initialize(self, count: int, interval: float, start: int | None = None) -> None:
        ...

    def next_timestamp(self) -> int:
        ...

    def preview(self, count: int) -> list[int]:
        ...
