#!/usr/bin/env bash
set -e

if [ "$#" -eq 0 ]; then
  echo "Usage: $0 <command> [args...]"
  echo "Example: $0 scrobble -- --artist \"Artist\" --count 10"
  exit 1
fi

python3 -m main "$@"
