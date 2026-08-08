from __future__ import annotations

import webbrowser

from api import LastFmClient, LastFmApiError
from config import AppConfig


class AuthManager:
    def __init__(self, client: LastFmClient, config: AppConfig) -> None:
        self.client = client
        self.config = config

    async def authenticate(self) -> str:
        token = await self.client.get_token()
        url = (
            f"https://www.last.fm/api/auth/?api_key={self.config.api_key}&token={token}"
        )
        print("Open this URL in your browser to authorize the application:")
        print(url)
        try:
            webbrowser.open(url)
        except Exception:
            pass
        input("Press ENTER after you have authorized the application on Last.fm... ")
        session_key = await self.client.get_session(token)
        self.client.save_session_key(session_key)
        print(f"Saved session to {self.config.session_file}")
        return session_key

    async def ensure_session(self) -> str:
        session_key = self.client.load_session_key()
        if session_key:
            return session_key
        return await self.authenticate()

    async def validate_session(self, session_key: str) -> bool:
        try:
            await self.client.get_top_tracks("Cher", limit=1)
            return True
        except LastFmApiError:
            return False
