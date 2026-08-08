from __future__ import annotations

from dataclasses import dataclass
from typing import Any


@dataclass(frozen=True)
class ScrobbleRequest:
    artist: str
    track: str
    timestamp: int


@dataclass(frozen=True)
class ScrobbleResult:
    request: ScrobbleRequest
    accepted: bool
    ignored: bool
    ignored_message: str | None
    error: str | None

    @property
    def success(self) -> bool:
        return self.accepted and not self.ignored and self.error is None


@dataclass(frozen=True)
class ScrobbleConfiguration:
    artist: str
    count: int
    mode: str
    timestamp_strategy: str
    track_pool: int
    delay: float
    track_override: str | None = None
    preview: bool = False
    yes: bool = False
    verbose: bool = False


@dataclass(frozen=True)
class ConfigSummary:
    endpoint: str
    session_file: str
    default_track_pool: int
    default_delay: float
    modes: list[str]
    timestamp_strategies: list[str]
