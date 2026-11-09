#!/bin/bash
# ci-all — full-sweep health check (D23 batch 4): run EVERY check-class task,
# never exit early, print one table (anti hand-picked subsets — the check set
# is DISCOVERED from `pixi task list`, not hand-listed here; command bodies
# live in pixi.toml only — single source).
#
# Check-class naming convention: tasks named gate-* or rule-ref.
# Exit: 0 all green, 1 any red (the table is printed regardless).
set -u
cd "$(dirname "$0")/.."

# known-pending notes (descriptions only; commands stay in pixi.toml)
note_for() {
    case "$1" in
        gate-skills) echo "KNOWN-RED until TRIGGERS.md lands (batch 5)" ;;
        *) echo "" ;;
    esac
}

mapfile -t GATES < <(pixi task list 2>/dev/null | tail -n +2 | awk '{print $1}' | grep -E '^gate-|^rule-ref$' | sort)
if [ "${#GATES[@]}" -eq 0 ]; then
    echo "ci-all: no check-class tasks discovered (pixi task list parsing broken?)"
    exit 2
fi

fail=0
printf "%-14s %-4s %s\n" "TASK" "RC" "NOTES"
printf "%-14s %-4s %s\n" "----" "--" "-----"
for g in "${GATES[@]}"; do
    pixi run "$g" > /dev/null 2>&1
    rc=$?
    [ "$rc" -ne 0 ] && fail=$((fail + 1))
    printf "%-14s %-4s %s\n" "$g" "$rc" "$(note_for "$g")"
done
printf "%-14s %-4s\n" "----" "--"
echo "ci-all: $fail red / ${#GATES[@]} check tasks (no early exit)"
[ "$fail" -eq 0 ] || exit 1
