from __future__ import annotations

from dataclasses import dataclass
from pathlib import Path
import os

SESSION_FILE_NAME = "lastfm_session.txt"
API_ENDPOINT = "https://ws.audioscrobbler.com/2.0/"
DEFAULT_TRACK_POOL = 50
DEFAULT_DELAY = 1.0
DEFAULT_MODE = "random"
DEFAULT_TIMESTAMP = "current"


@dataclass(frozen=True)
class AppConfig:
    api_key: str
    api_secret: str
    endpoint: str = API_ENDPOINT
    session_file: Path = Path(SESSION_FILE_NAME)
    default_track_pool: int = DEFAULT_TRACK_POOL
    default_delay: float = DEFAULT_DELAY
    default_mode: str = DEFAULT_MODE
    default_timestamp: str = DEFAULT_TIMESTAMP


def load_config() -> AppConfig:
    from dotenv import load_dotenv

    load_dotenv()
    api_key = os.getenv("API_KEY", "").strip()
    api_secret = os.getenv("API_SECRET", "").strip()
    if not api_key or not api_secret:
        missing = []
        if not api_key:
            missing.append("API_KEY")
        if not api_secret:
            missing.append("API_SECRET")
        raise RuntimeError(
            f"Missing environment values: {', '.join(missing)}. Add them to .env."
        )
    return AppConfig(api_key=api_key, api_secret=api_secret)
