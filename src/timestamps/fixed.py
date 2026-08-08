from __future__ import annotations

from .base import TimestampStrategy


class FixedTimestampStrategy(TimestampStrategy):
    def initialize(self, count: int, interval: float, start: int | None = None) -> None:
        if start is None:
            raise RuntimeError("Fixed timestamp strategy requires a start timestamp.")
        self.timestamp = int(start)

    def next_timestamp(self) -> int:
        return self.timestamp

    def preview(self, count: int) -> list[int]:
        return [self.timestamp] * count
