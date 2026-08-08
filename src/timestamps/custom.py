from __future__ import annotations

from datetime import datetime, timezone

from .base import TimestampStrategy


class CustomTimestampStrategy(TimestampStrategy):
    def __init__(self) -> None:
        self.start_time: int | None = None
        self.interval = 0.0

    def initialize(self, count: int, interval: float, start: int | None = None) -> None:
        if start is None:
            raise RuntimeError(
                "Custom timestamp strategy requires a start timestamp or date conversion."
            )
        self.start_time = int(start)
        self.interval = interval

    def next_timestamp(self) -> int:
        if self.start_time is None:
            raise RuntimeError("Custom timestamp strategy has not been initialized.")
        value = self.start_time
        self.start_time = int(self.start_time + self.interval)
        return value

    def preview(self, count: int) -> list[int]:
        if self.start_time is None:
            raise RuntimeError("Custom timestamp strategy has not been initialized.")
        return [int(self.start_time + i * self.interval) for i in range(count)]

    @staticmethod
    def parse_date(value: str) -> int:
        try:
            return int(value)
        except ValueError:
            dt = datetime.fromisoformat(value.strip())
            if dt.tzinfo is None:
                dt = dt.replace(tzinfo=timezone.utc)
            return int(dt.timestamp())
