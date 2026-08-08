# Last.fm Auto Scrobbler

A CLI autoscrobbler for Last.fm that automates play submissions and can be used to bot plays, not just manually submit tracks.

>[!WARNING]
> This tool is NOT made for farming scrobbles, using it as such will get your account, API Key and IP Rate Limited (Speaking from experience 😭), additionally, LastFM's API is not designed for such abuse and it **WILL** slow down or even crash the API, I know this because I crashed the API on 09/03/2025 3:54 PM - 09/03/2025 4:10 PM GMT-5, please don't make the same mistake as I did 😭

This project is designed for automated Last.fm scrobbling with reusable authentication, track discovery, multiple scrobbling modes, and timestamp strategies.

## Requirements

- Python 3.10+
- `aiohttp`
- `python-dotenv`
- `typer`

## Installation

```bash
cd "LastFM Auto Scrobbler"
python -m pip install .
```

For development:

```bash
python -m pip install -e .
```

## Easy run with Just

If you have `just` installed, use the provided `justfile`:

```bash
just install
just auth
just scrobble -- --artist "$uicideboy$" --count 10
```

You can also run any command through the project module:

```bash
just run scrobble -- --artist "$uicideboy$" --count 10
```

## Configuration

Create a `.env` file in the project root with your Last.fm credentials:

```env
API_KEY=your_api_key
API_SECRET=your_api_secret
```

Do not commit `.env`.

## Authentication

Authenticate once with the Last.fm API:

```bash
python -m lastfm_scrobbler auth
```

or once installed:

```bash
lastfm-scrobbler auth
```

This stores a session key in `lastfm_session.txt`.

## Usage

```bash
python -m lastfm_scrobbler scrobble --artist "$uicideboy$" --count 20
```

or installed:

```bash
lastfm-scrobbler scrobble --artist "$uicideboy$" --count 20
```

### Options

- `--artist`: Artist name to fetch top tracks for.
- `--count`: Number of scrobbles to submit.
- `--mode`: Scrobbling mode (`random`, `sequential`, `unique`, `single`).
- `--track-pool`: Number of top tracks to fetch.
- `--delay`: Seconds between generated timestamps.
- `--timestamp`: Timestamp strategy (`current`, `backdated`, `fixed`, `custom`).
- `--track`: Track name for `single` mode.
- `--preview`: Preview planned scrobbles without submitting.
- `--yes`: Skip confirmation prompts.
- `--verbose`: Show extra details.
- `--custom-date`: ISO date/time or Unix timestamp for `fixed`/`custom` strategies.

## Scrobbling modes

- `random`: Randomly select one top track for each scrobble.
- `sequential`: Scrobble tracks in order and wrap.
- `unique`: Use each track once per cycle, then reshuffle.
- `single`: Submit the same track for every scrobble.

### Examples

Random top tracks:

```bash
lastfm-scrobbler scrobble --artist "$uicideboy$" --count 30 --mode random
```

Sequential order:

```bash
lastfm-scrobbler scrobble --artist "$uicideboy$" --count 20 --mode sequential
```

Unique cycle:

```bash
lastfm-scrobbler scrobble --artist "$uicideboy$" --count 60 --mode unique
```

Single track:

```bash
lastfm-scrobbler scrobble --artist "$uicideboy$" --track "Thorns" --mode single --count 50
```

## Timestamp strategies

- `current`: Start at the current time and advance by `--delay`.
- `backdated`: Generate timestamps backwards from now, spaced by `--delay`.
- `fixed`: Use the same Unix timestamp for every scrobble.
- `custom`: Use a provided date/time and advance by `--delay`.

Example fixed timestamp:

```bash
lastfm-scrobbler scrobble --artist "$uicideboy$" --count 10 --timestamp fixed --custom-date 1750000000
```

Example custom date:

```bash
lastfm-scrobbler scrobble --artist "$uicideboy$" --count 10 --timestamp custom --custom-date "2026-08-08T12:00:00Z"
```

## Preview mode

```bash
lastfm-scrobbler scrobble --artist "$uicideboy$" --count 5 --preview
```

## Session management

Check session status:

```bash
lastfm-scrobbler session
```

Clear the saved session:

```bash
lastfm-scrobbler session --clear
```

## Configuration command

```bash
lastfm-scrobbler config
```

Shows endpoint, session file, default values, and available modes.

## Troubleshooting

- Ensure `.env` contains both `API_KEY` and `API_SECRET`.
- Remove `lastfm_session.txt` and re-run `auth` to refresh authentication.
- Use `--preview` to verify planned scrobbles before submitting.
- Increase `--delay` if requests are rejected or rate limited.

## Notes

This tool uses a shared Last.fm API client, a session file, and independent scrobble modes and timestamp strategies for maintainability and future extension.

## Contributing

Pull requests are welcome. For major changes, please open an issue first to discuss what you would like to change, honestly, I don't see any reason to make this tool better considering what it is..

>[!NOTE]
> If for some reason the warning at the top didn't convince you enough to back away, I do not recommend doing this on your primary account, this includes both running it ON your account, but also using the API Key from your primary account, if you want to first test it, I suggest making a new LastFM account and a new LastFM Developer Account, just to be safe.
