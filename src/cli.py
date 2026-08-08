from __future__ import annotations

import asyncio
import sys
from datetime import datetime, timezone
from pathlib import Path
from typing import Any

import typer

from api import LastFmApiError, LastFmClient
from auth import AuthManager
from config import AppConfig, load_config
from models import ConfigSummary, ScrobbleConfiguration
from modes.random import RandomMode
from modes.sequential import SequentialMode
from modes.unique import UniqueMode
from modes.single import SingleMode
from modes.safe import SafeMode
from scrobbler import ScrobbleEngine
from timestamps.backdated import BackdatedTimestampStrategy
from timestamps.current import CurrentTimestampStrategy
from timestamps.custom import CustomTimestampStrategy
from timestamps.fixed import FixedTimestampStrategy

app = typer.Typer()

MODE_MAP: dict[str, Any] = {
    "random": RandomMode,
    "sequential": SequentialMode,
    "unique": UniqueMode,
    "single": SingleMode,
    "safe": SafeMode,
}

TIMESTAMP_MAP: dict[str, Any] = {
    "current": CurrentTimestampStrategy,
    "backdated": BackdatedTimestampStrategy,
    "fixed": FixedTimestampStrategy,
    "custom": CustomTimestampStrategy,
}


def print_error(message: str) -> None:
    typer.secho(message, fg=typer.colors.RED, err=True)


def _resolve_mode(name: str) -> Any:
    mode_cls = MODE_MAP.get(name)
    if not mode_cls:
        raise typer.BadParameter(
            f"Unknown mode '{name}'. Available: {', '.join(MODE_MAP)}"
        )
    return mode_cls()


def _resolve_timestamp(name: str) -> Any:
    ts_cls = TIMESTAMP_MAP.get(name)
    if not ts_cls:
        raise typer.BadParameter(
            f"Unknown timestamp strategy '{name}'. Available: {', '.join(TIMESTAMP_MAP)}"
        )
    return ts_cls()


def _confirm_configuration(config: ScrobbleConfiguration) -> bool:
    if config.yes or config.preview:
        return True
    typer.echo("You are about to submit scrobbles with the following settings:")
    typer.echo(f"Artist: {config.artist}")
    typer.echo(f"Mode: {config.mode}")
    typer.echo(f"Count: {config.count}")
    typer.echo(f"Track pool: {config.track_pool}")
    typer.echo(f"Timestamp strategy: {config.timestamp_strategy}")
    typer.echo(f"Delay: {config.delay}s")
    return typer.confirm("Continue?", default=False)


def _parse_datetime(value: str) -> int:
    try:
        return int(value)
    except ValueError:
        dt = datetime.fromisoformat(value.strip())
        if dt.tzinfo is None:
            dt = dt.replace(tzinfo=timezone.utc)
        return int(dt.timestamp())


@app.command()
def auth() -> None:
    try:
        config = load_config()
        client = LastFmClient(config)
        manager = AuthManager(client, config)
        asyncio.run(manager.authenticate())
    except Exception as exc:
        print_error(str(exc))
        raise typer.Exit(code=1)


@app.command()
def session(
    clear: bool = typer.Option(
        False, "--clear", help="Clear the saved Last.fm session."
    )
) -> None:
    try:
        config = load_config()
        client = LastFmClient(config)
        if clear:
            client.clear_session()
            typer.echo("Session cleared.")
            raise typer.Exit()
        saved = client.load_session_key()
        if saved:
            typer.echo(f"Session file exists: {config.session_file}")
        else:
            typer.echo("No saved Last.fm session found.")
    except Exception as exc:
        print_error(str(exc))
        raise typer.Exit(code=1)


@app.command()
def config() -> None:
    try:
        config = load_config()
        summary = ConfigSummary(
            endpoint=config.endpoint,
            session_file=str(config.session_file),
            default_track_pool=config.default_track_pool,
            default_delay=config.default_delay,
            modes=list(MODE_MAP.keys()),
            timestamp_strategies=list(TIMESTAMP_MAP.keys()),
        )
        typer.echo("Configuration")
        typer.echo(f"API endpoint: {summary.endpoint}")
        typer.echo(f"Session file: {summary.session_file}")
        typer.echo(f"Default track pool: {summary.default_track_pool}")
        typer.echo(f"Default delay: {summary.default_delay}s")
        typer.echo(f"Available modes: {', '.join(summary.modes)}")
        typer.echo(
            f"Available timestamp strategies: {', '.join(summary.timestamp_strategies)}"
        )
    except Exception as exc:
        print_error(str(exc))
        raise typer.Exit(code=1)


@app.command()
def scrobble(
    artist: str = typer.Option(..., "--artist", help="Artist name for scrobbling."),
    count: int = typer.Option(10, "--count", help="Number of scrobbles to submit."),
    mode: str = typer.Option("random", "--mode", help="Scrobbling mode."),
    track_pool: int = typer.Option(
        50, "--track-pool", help="Number of top tracks to fetch."
    ),
    delay: float = typer.Option(
        1.0, "--delay", help="Seconds between scrobble timestamps."
    ),
    timestamp: str = typer.Option("current", "--timestamp", help="Timestamp strategy."),
    track: str | None = typer.Option(
        None, "--track", help="Track name for single mode."
    ),
    preview: bool = typer.Option(
        False, "--preview", help="Preview scrobbles without submitting."
    ),
    yes: bool = typer.Option(False, "--yes", help="Skip confirmation prompts."),
    verbose: bool = typer.Option(
        False, "--verbose", help="Enable more verbose output."
    ),
    custom_date: str | None = typer.Option(
        None,
        "--custom-date",
        help="Custom ISO date/time or Unix timestamp for custom/fixed strategy.",
    ),
) -> None:
    if count <= 0:
        print_error("Count must be a positive integer.")
        raise typer.Exit(code=1)
    if track_pool <= 0:
        print_error("Track pool must be a positive integer.")
        raise typer.Exit(code=1)
    if delay < 0:
        print_error("Delay must not be negative.")
        raise typer.Exit(code=1)
    try:
        config = load_config()
        if verbose:
            typer.echo(f"Using Last.fm endpoint: {config.endpoint}")
        configuration = ScrobbleConfiguration(
            artist=artist,
            count=count,
            mode=mode,
            timestamp_strategy=timestamp,
            track_pool=track_pool,
            delay=delay,
            track_override=track,
            preview=preview,
            yes=yes,
            verbose=verbose,
        )
        if not _confirm_configuration(configuration):
            typer.echo("Canceled.")
            raise typer.Exit()

        client = LastFmClient(config)
        auth_manager = AuthManager(client, config)
        session_key = client.load_session_key()
        if not session_key:
            typer.echo("No saved session found. Starting authentication.")
            session_key = asyncio.run(auth_manager.authenticate())
        else:
            client.save_session_key(session_key)

        mode_impl = _resolve_mode(mode)
        ts_impl = _resolve_timestamp(timestamp)
        if timestamp in {"fixed", "custom"}:
            if not custom_date:
                print_error(
                    "Fixed and custom timestamp strategies require --custom-date."
                )
                raise typer.Exit(code=1)
            start_timestamp = _parse_datetime(custom_date)
        else:
            start_timestamp = None

        configuration = ScrobbleConfiguration(
            artist=artist,
            count=count,
            mode=mode,
            timestamp_strategy=timestamp,
            track_pool=track_pool,
            delay=delay,
            track_override=track,
            preview=preview,
            yes=yes,
            verbose=verbose,
        )

        engine = ScrobbleEngine(client, mode_impl, ts_impl, configuration)
        tracks = asyncio.run(engine.build_track_pool(artist, track_pool))
        if preview:
            requests = asyncio.run(engine.preview(tracks, start_timestamp))
            typer.echo("Scrobble Preview")
            typer.echo("─" * 40)
            typer.echo(f"Artist: {artist}")
            typer.echo(f"Mode: {mode}")
            typer.echo(f"Track pool: {len(tracks)}")
            typer.echo(f"Count: {count}")
            typer.echo(f"Timestamp strategy: {timestamp}")
            typer.echo(f"Delay: {delay}s")
            typer.echo("")
            for index, req in enumerate(requests, start=1):
                typer.echo(f"{index}. {req.track} ({req.timestamp})")
            typer.echo("\nNo scrobbles were submitted.")
            raise typer.Exit()

        results = asyncio.run(engine.scrobble_all(tracks, start_timestamp))
        accepted = sum(1 for result in results if result.success)
        ignored = sum(1 for result in results if result.ignored)
        failed = sum(1 for result in results if result.error is not None)

        for index, result in enumerate(results, start=1):
            status = (
                "accepted"
                if result.accepted
                else "ignored" if result.ignored else "failed"
            )
            line = f"[{index}/{count}] {result.request.artist} - {result.request.track} | timestamp: {result.request.timestamp} | {status}"
            if result.ignored_message:
                line += f" | reason: {result.ignored_message}"
            if result.error:
                line += f" | error: {result.error}"
            typer.echo(line)

        typer.echo("\nScrobbling complete.")
        typer.echo(f"Total: {count}")
        typer.echo(f"Accepted: {accepted}")
        typer.echo(f"Ignored: {ignored}")
        typer.echo(f"Failed: {failed}")
    except LastFmApiError as exc:
        print_error(f"Last.fm API error {exc.code}: {exc.message}")
        raise typer.Exit(code=1)
    except Exception as exc:
        print_error(str(exc))
        raise typer.Exit(code=1)
