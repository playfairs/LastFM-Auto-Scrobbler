# LFAS (Last.fm Auto Scrobbler)

**LFAS** is a Rust CLI for Last.fm authentication, metadata lookup, scrobble planning, and scrobble submission.

## Setup

Copy `.env.example` to `.env` and add a Last.fm API key and secret:

you can obtain these at **https://www.last.fm/api/account/create**, Last.fm sucks and doesn't
make this clear, you can also veiw existing apps at **https://www.last.fm/api/accounts**, but this
doesn't show API Secrets, only API Keys, so make sure you copy BOTH of them, the callback URL can be empty, and the homepage URL can be anything, it doesn't matter.

```env
API_KEY=ur_api_key
API_SECRET=ur_api_secret
```

Build and run with Cargo:

```bash
cargo run -- auth
cargo run -- track --artist "Artist" --track "Track" --count 10 --preview --yes
```

## Commands

- `lfas auth`: authorize and save a session key
- `lfas session [--clear]`: inspect or clear the session
- `lfas config`: show configured paths and credential status
- `lfas track --artist ... --track ... [--album ...] --count ...`: scrobble a specific track
- `lfas album --artist ... --album ... [--tracks 1 3] [--repetitions ...] [--shuffle]`: scrobble an album
- `lfas artist --artist ... [--count ...] [--shuffle] [--unique]`: scrobble tracks from an artist
- `lfas random [--artist ...] [--album ...] [--artists ...] [--tracks "Artist - Track"] [--count ...]`: random discovery
- `lfas queue create|preview|run`: create, preview, or execute JSON queues
- `lfas lookup track|album|artist ...`: inspect Last.fm metadata

When using `lfas track` interactively, leave the track prompt blank to randomly pick a top track by the specified artist for each play. Picks may repeat, matching the legacy v2 behavior.

Global options include `--verbose`, `--quiet`, `--json`, `--dry-run`, `--yes`, and `--help`.

All submitted scrobbles get random, unique timestamps within the previous seven days, but at least three minutes old. Timestamps are submitted in chronological order. This behavior is automatic and is not configurable.

## Development

Use the workspace Nox build and automation system for development tasks:

```bash
nox task build
nox task check
nox test
nox task format
nox task lint
nox task cli
nox run lfas -- track --artist "Artist" --track "Song" --count 1 --dry-run --yes
nox task release
nox clean
```

The Nix development shell provides Rust, Cargo, Clippy, rustfmt, Nix tooling, and Nox:

```bash
nix develop
nix build
nix fmt
```

Session keys are stored with owner-only permissions on Unix systems. The session path can be overridden with `LFAS_SESSION_FILE`; queue and cache directories can be overridden with `LFAS_QUEUE_DIR` and `LFAS_CACHE_DIR`.
