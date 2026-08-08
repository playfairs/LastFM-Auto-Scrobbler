from __future__ import annotations

import time

from .base import TimestampStrategy


class CurrentTimestampStrategy(TimestampStrategy):
    def initialize(self, count: int, interval: float, start: int | None = None) -> None:
        self.next_ts = time.time()
        self.interval = interval

    def next_timestamp(self) -> int:
        value = int(self.next_ts)
        self.next_ts += self.interval
        return value

    def preview(self, count: int) -> list[int]:
        now = time.time()
        return [int(now + i * self.interval) for i in range(count)]
