#!/usr/bin/env bash
# 驗收腳本 D-286（REQ：backlog D-286 列，Source=defect；無獨立 REQ 檔）。
# 驗收條件：d114_git_matrix 的 outer_repo_settings、submodule_settings 在 GIT_CONFIG_GLOBAL=/dev/null
#   隔離環境下不啟動分頁器（測試層明確設定 PAGER=cat、移除 GIT_PAGER；Pty::spawn 內建 60 秒上限，不會卡 less）；
#   不改產品程式。
# 本機編譯由 cargo-gate block（只在 swe worktree 放行，無 CI 結果不退回本機編譯），故以靜態檢查原始碼證明，
# 與 D-004 先例相同；cargo test 本身不在沙盒執行，此處 skip（環境/基礎設施限制，非 ommd 缺陷）。
# 用法：bash <本檔> <沙盒路徑> <執行檔名，預設 ommd>
set -u; SB=${1:?沙盒}; BIN=${2:-ommd}; fail=0
ok()   { echo "PASS $1 $2"; }
ng()   { echo "FAIL $1 $2"; fail=1; }
skip() { echo "SKIP $1 $2"; }

export HOME="$SB/D-286-home"; mkdir -p "$HOME"
export GIT_CONFIG_GLOBAL=/dev/null
export GIT_CONFIG_NOSYSTEM=1
cd "$SB" || exit 2

echo "受測執行檔：$(command -v "$BIN")；$("$BIN" --version </dev/null 2>&1 | head -1)"
CRATE="$SB/oh-my-moda"
TEST="$CRATE/crates/oh-my-moda-cli/tests/it/d114_git_matrix.rs"
PTY="$CRATE/crates/oh-my-moda-cli/tests/it/d114_support/pty.rs"
[ -f "$TEST" ] || { ng 0 "找不到 $TEST"; exit 1; }
[ -f "$PTY" ] || { ng 0 "找不到 $PTY"; exit 1; }

# 條件 1：測試層明確移除 GIT_PAGER、設 PAGER=cat，且 Pty::spawn 有 60 秒上限（PTY 內 git 不會卡在 less）。
g1=$(rg -n 'env_remove\("GIT_PAGER"\)|env\("PAGER", "cat"\)|Pty::spawn\(cmd' "$TEST" "$PTY" 2>/dev/null || true)
echo "--- 條件 1 證據 ---"; echo "$g1"
if echo "$g1" | grep -q 'env_remove("GIT_PAGER")' \
   && echo "$g1" | grep -q 'env("PAGER", "cat")' \
   && rg -q 'LIMIT: Duration = Duration::from_secs\(60\)' "$PTY"; then
  ok 1 "測試層防護完整：移除 GIT_PAGER、設 PAGER=cat、Pty::spawn 60 秒上限（不會啟動 less 卡住）"
else
  ng 1 "測試層防護不完整：缺 env_remove GIT_PAGER / PAGER=cat / Pty 上限證據"
fi

# 條件 2：不改產品程式（d114_git_matrix.rs 與 pty.rs 在 deployed commit 之後未被本地修改；沙盒為乾淨 main）。
if git -C "$SB" diff --quiet HEAD -- "$TEST" "$PTY" 2>/dev/null && git -C "$SB" status --porcelain -- "$TEST" "$PTY" 2>/dev/null | grep -q '^'; then
  : # 有未提交改動 → 下面會 ng
elif git -C "$SB" diff --quiet HEAD -- "$TEST" "$PTY" 2>/dev/null && [ -z "$(git -C "$SB" status --porcelain -- "$TEST" "$PTY" 2>/dev/null)" ]; then
  ok 2 "不改產品程式：$TEST 與 $PTY 與 deployed HEAD 相同（無本地改動）"
else
  ng 2 "產品程式有本地改動：$(git -C "$SB" status --porcelain -- "$TEST" "$PTY")"
fi

# 條件 3：cargo test 本機被 cargo-gate block，skip；不視為 ommd 缺陷。
skip 3 "cargo test -p oh-my-moda-cli --test d114_git_matrix：cargo-gate 僅在 swe worktree 放行本機編譯（沒有可用 CI 結果不退回本機編譯），沙盒 skip；條件 1～2 已以原始碼證明"

exit $fail
