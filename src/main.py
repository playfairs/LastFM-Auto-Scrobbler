from __future__ import annotations

import sys
from typing import Any

from cli import app, auth, session, config as show_config, scrobble


def _prompt(prompt: str, default: Any = None) -> str:
    raw = input(f"{prompt}" + (f" [{default}]" if default is not None else "") + ": ")
    return raw.strip() if raw.strip() else (str(default) if default is not None else "")


def _interactive_scrobble() -> None:
    artist = _prompt("Artist")
    if not artist:
        print("Artist is required.")
        return
    count = int(_prompt("Count", 10))
    mode = _prompt("Mode", "random")
    track_pool = int(_prompt("Track pool", 50))
    delay = float(_prompt("Delay (seconds)", 1.0))
    timestamp = _prompt("Timestamp strategy (current/backdated/fixed/custom)", "current")
    track = _prompt("Track override (optional)", "") or None
    preview = _prompt("Preview only? (y/N)", "N").lower().startswith("y")
    yes = _prompt("Skip confirmation? (y/N)", "N").lower().startswith("y")
    verbose = _prompt("Verbose? (y/N)", "N").lower().startswith("y")
    custom_date = None
    if timestamp in {"fixed", "custom"}:
        custom_date = _prompt("Custom date (ISO or unix timestamp)")
        if not custom_date:
            print("Custom date required for fixed/custom strategy.")
            return

    scrobble(
        artist=artist,
        count=count,
        mode=mode,
        track_pool=track_pool,
        delay=delay,
        timestamp=timestamp,
        track=track,
        preview=preview,
        yes=yes,
        verbose=verbose,
        custom_date=custom_date,
    )


def _interactive() -> None:
    print("Last.fm Scrobbler — interactive mode")
    print("1) Scrobble")
    print("2) Auth")
    print("3) Session")
    print("4) Config")
    print("q) Quit")
    choice = input("Select an option: ").strip()
    if choice == "1":
        _interactive_scrobble()
    elif choice == "2":
        auth()
    elif choice == "3":
        clear = input("Clear session? (y/N): ").lower().startswith("y")
        session(clear=clear)
    elif choice == "4":
        show_config()
    else:
        print("Goodbye.")


def run(argv: list[str] | None = None) -> None:
    args = argv if argv is not None else sys.argv
    if len(args) > 1:
        app()
    else:
        try:
            _interactive()
        except Exception as exc:
            print(f"Error: {exc}")


if __name__ == "__main__":
    run()
