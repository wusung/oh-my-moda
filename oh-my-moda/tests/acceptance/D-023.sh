#!/usr/bin/env bash
# 驗收腳本 D-023（依據 docs/requirements/sa/REQ-200-interactive-tool-rendering.md）。用法：bash <本檔> <沙盒路徑> <執行檔，例 ommd>。約 20 秒。
# 條號與 AC 對應：1＝AC-200-01、2＝AC-200-02、3＝AC-200-03、4＝AC-200-04、5＝AC-200-05、6＝AC-200-06、7＝AC-200-07、9＝AC-200-09（同一條的不同情境加後綴）。
# AC-200-08（cargo test --workspace）由 CI 的 build-test 驗，不在本檔。
# 假端點與判定在 tool_render_lib.py，與 SA-200.sh 共用；本檔的主要自動放行旗標是 --permission-mode bypassPermissions。
set -u; SB=$(realpath "${1:?沙盒}") || exit 2; BIN=$(command -v "${2:-ommd}") || { echo "找不到 ${2:-ommd}"; exit 2; }
HERE=$(cd "$(dirname "${BASH_SOURCE[0]}")" && pwd); cd "$SB" || exit 2
SHELL=/bin/bash exec python3 -I - "$SB" "$BIN" "$HERE" D-023 <<'PY'
import sys
sys.path.insert(0, sys.argv[3])
from tool_render_lib import main
main("--permission-mode bypassPermissions".split())
PY
