#!/usr/bin/env bash
# Launch a local comparison session without changing Cutmary's saved settings.
set -euo pipefail
ulimit -c 0
root="$(cd "$(dirname "${BASH_SOURCE[0]}")/.." && pwd)"
runner="${ROSEMARY_BIN:-$root/work/rosemary-src/target/release/rosemary}"
if [[ -z "${ROSEMARY_BIN:-}" && ! -x "$runner" ]]; then
    runner="$root/../rosemary-src/target/release/rosemary"
fi
app="${CAPCUT_APP:-${XDG_DATA_HOME:-$HOME/.local/share}/cutmary/CapCut.app}"
case "${1:-hardware}" in
    hardware) export ROSEMARY_VT_DECODE=1 ;;
    baseline) export ROSEMARY_VT_DECODE=0 ;;
    *) echo "Usage: $0 [hardware|baseline]" >&2; exit 2 ;;
esac
[[ -x "$runner" && -d "$app" ]] || { echo "Check ROSEMARY_BIN and CAPCUT_APP." >&2; exit 1; }
for exe in /proc/[0-9]*/exe; do
    path="$(readlink "$exe" 2>/dev/null)" || continue
    if [[ "${path% (deleted)}" == */rosemary ]] && grep -azqE 'CapCut[.]app(/Contents/MacOS/CapCut)?$' "${exe%/exe}/cmdline"; then
        echo "Close the existing CapCut session first." >&2
        exit 1
    fi
done
export ROSEMARY_DECORATIONS=server ROSEMARY_MENU=none ROSEMARY_KEEP_FAULT_HANDLER=1
export ROSEMARY_VT_STATS=1 ROSEMARY_METAL_STATS=1
exec "$runner" run --new-instance "$app"
