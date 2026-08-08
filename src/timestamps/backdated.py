from __future__ import annotations

import time

from .base import TimestampStrategy


class BackdatedTimestampStrategy(TimestampStrategy):
    def initialize(self, count: int, interval: float, start: int | None = None) -> None:
        now = time.time()
        self.interval = interval
        if start is not None:
            self.current = float(start)
        else:
            self.current = now - interval * (count - 1)

    def next_timestamp(self) -> int:
        value = int(self.current)
        self.current += self.interval
        return value

    def preview(self, count: int) -> list[int]:
        now = time.time()
        start = now - self.interval * (count - 1)
        return [int(start + i * self.interval) for i in range(count)]
