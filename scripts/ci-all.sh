#!/bin/bash
# ci-all — full-sweep health check (D23 batch 4): run EVERY check-class task,
# never exit early, print one table (anti hand-picked subsets — the check set
# is DISCOVERED from `pixi task list`, not hand-listed here; command bodies
# live in pixi.toml only — single source).
#
# Check-class naming convention: tasks named gate-*, rule-ref, or language-gate.
# Every new check-class task MUST be named gate-* — discovery reads that regex,
# so an unprefixed check is invisible to the sweep (T0.0, GOV-PARITY).
# Exit: 0 all green, 1 any red, 2 the discovered set does not match `ci`.
set -u
cd "$(dirname "$0")/.."

# per-task notes (descriptions only; commands stay in pixi.toml)
note_for() {
    case "$1" in
        *) echo "" ;;
    esac
}

mapfile -t GATES < <(pixi task list 2>/dev/null | tail -n +2 | awk '{print $1}' | grep -E '^gate-|^rule-ref$|^language-gate$' | sort)
if [ "${#GATES[@]}" -eq 0 ]; then
    echo "ci-all: no check-class tasks discovered (pixi task list parsing broken?)"
    exit 2
fi

# Denominator assert (T0.0): the discovered set must equal the `ci` chain exactly.
# Two failure modes it kills: a new check task whose name the regex cannot see
# (silently never swept), and a member declared in `ci` that no task provides.
depends=$(sed -n 's/^ci *= *{ *depends-on *= *\[\([^]]*\)\].*/\1/p' pixi.toml \
    | tr ',' '\n' | tr -d '" ' | grep -v '^$' | sort)
gates=$(printf '%s\n' "${GATES[@]}" | sort)
if [ "$gates" != "$depends" ]; then
    echo "ci-all: discovered check set != pixi.toml 'ci' depends-on"
    diff <(printf '%s\n' "$depends") <(printf '%s\n' "$gates") \
        | grep -E '^[<>]' \
        | sed -e 's/^< /  declared in ci, not discovered: /' \
              -e 's/^> /  discovered, not in ci: /'
    echo "  fix: name check tasks gate-* , or add/remove the member in pixi.toml [tasks] ci"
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
