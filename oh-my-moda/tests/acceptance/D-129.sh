#!/usr/bin/env bash
# 驗收腳本 D-129（defect，無 REQ；條件來源：backlog D-129 Notes、handoff/D-129-swe-20262223.md 驗收條件 2～3）。用法：bash <本檔> <沙盒路徑> <執行檔名，例 ommd>。
# 本項不是 ommd 黑箱行為：測試程式碼的穩定性只能以 cargo test 驗證，qa 本機 cargo 受 cargo-gate 限制（使用者 2026-12-10／2026-12-14），
# 故腳本只輸出 SKIP；原始碼證據寫在驗收檔（git show 與 git diff），不放進腳本。
set -u; SB=${1:?沙盒}; BIN=${2:-ommd}; cd "$SB" || exit 2
skip() { echo "SKIP $1 $2"; }
skip 1 "95 輪 cargo test（mcp 與 plugin install 同跑，0 次失敗）：環境限制，qa 本機 cargo 被 cargo-gate 擋下（CARGO-GATE BLOCK），未執行"
skip 2 "PR 無產品碼變更：原始碼證據，未黑箱；git diff --name-only 8ff2ba27d^1 8ff2ba27d（見驗收檔）"
exit 0
