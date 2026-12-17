#!/usr/bin/env bash
# Console logical backup/restore (D38 card 2).
# Usage:
#   scripts/console_backup.sh backup <database-url> <out-file>
#   scripts/console_backup.sh restore <database-url> <in-file>
set -euo pipefail

usage() {
  echo "usage: $0 backup <database-url> <out-file> | restore <database-url> <in-file>" >&2
  exit 2
}

[ "$#" -eq 3 ] || usage
mode="$1"
url="$2"
file="$3"

case "$mode" in
  backup)
    pg_dump "$url" --no-owner --no-privileges -f "$file"
    ;;
  restore)
    if [ ! -f "$file" ]; then
      echo "backup file missing: $file" >&2
      exit 2
    fi
    psql "$url" -v ON_ERROR_STOP=1 -q -f "$file"
    ;;
  *)
    usage
    ;;
esac
