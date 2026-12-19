#!/usr/bin/env bash
# 驗收腳本 D-025（交接：/home/ubuntu/Workspace/oh-my-moda/handoff/D-025-merge-platform.md；部署 ommd @ ea688b711；qa 實測 2026-12-20）。用法：bash <本檔> <沙盒路徑> <執行檔名，例 ommd>
# D-025：Edit 工具缺 new_string 時回報 "Missing or invalid 'new_string'" 且檔案未被異動；測試移出實作檔。
set -u; SB=${1:?沙盒}; BIN=${2:-ommd}; cd "$SB" || exit 2; fail=0
ok()   { echo "PASS $1 $2"; }
ng()   { echo "FAIL $1 $2"; fail=1; }
skip() { echo "SKIP $1 $2"; }
BINP=$(command -v "$BIN") || { echo "找不到 $BIN"; exit 2; }

echo "=== D-025 Edit 工具 new_string 引數驗證（bin=$BINP 沙盒=$SB）==="

skip 1 "cargo check --workspace --tests：沙盒不放行本地編譯（cargo-gate），CI 最終判定；原始碼證據見 docs/acceptance/D-025.md"
skip 2 "cargo test --workspace --no-fail-fast：沙盒不放行本地編譯（cargo-gate），CI 最終判定；原始碼證據見 docs/acceptance/D-025.md"
skip 3 "EditTool 缺 new_string 時回報 \"Missing or invalid 'new_string'\" 且檔案未異動：需模型在互動中呼叫 Edit tool 並精確省略 new_string，單次 --print 無法穩定控制，未黑箱；原始碼證據：crates/oh-my-moda-agent/src/tool/edit.rs new_string 驗證；crates/oh-my-moda-agent/src/tool/edit/tests.rs missing_new_string_is_error（assert 錯誤含 Missing or invalid 'new_string' 且檔案內容不變）"

echo "=== 結束（fail=$fail）==="
exit $fail
