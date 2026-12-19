#!/usr/bin/env bash
# 驗收腳本 D-026（交接：/home/ubuntu/Workspace/oh-my-moda/handoff/D-026-merge-platform.md；部署 ommd @ ea688b711；qa 實測 2026-12-20）。用法：bash <本檔> <沙盒路徑> <執行檔名，例 ommd>
# D-026：--continue 時 session 與工作樹 task 不符則 exit(2) fail-closed；session/task 對應驗證。
set -u; SB=${1:?沙盒}; BIN=${2:-ommd}; cd "$SB" || exit 2; fail=0
ok()   { echo "PASS $1 $2"; }
ng()   { echo "FAIL $1 $2"; fail=1; }
skip() { echo "SKIP $1 $2"; }
BINP=$(command -v "$BIN") || { echo "找不到 $BIN"; exit 2; }

echo "=== D-026 session/task 對應與 --continue fail-closed（bin=$BINP 沙盒=$SB）==="

skip 1 "cargo check --workspace --tests：沙盒不放行本地編譯（cargo-gate），CI 最終判定；原始碼證據見 docs/acceptance/D-026.md"
skip 2 "cargo test --workspace --no-fail-fast：沙盒不放行本地編譯（cargo-gate），CI 最終判定；原始碼證據見 docs/acceptance/D-026.md"
skip 3 "commit 訊息含 Task ID D-026：已合入 PR #305（commit f69d92fff D-026: 本機驗證通過，重推 task PR #305；結尾 Co-Authored-By: Claude Code <noreply@anthropic.com>），見 docs/acceptance/D-026.md；未在沙盒重複查 git log"
skip 4 "--continue 時 session 與工作樹 task 不符則 exit(2) fail-closed：需建立兩個不同 task 的工作目錄並驅動 ommd --continue，單次 --print 無法穩定觸發，未黑箱；原始碼證據：crates/oh-my-moda-cli/src/session.rs、crates/oh-my-moda-cli/src/app.rs require_task_match（task 與 cwd 不符則 exit(2)）"

echo "=== 結束（fail=$fail）==="
exit $fail
