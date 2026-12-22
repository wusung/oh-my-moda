#!/usr/bin/env bash
# 驗收腳本 D-028（defect，無 REQ；驗收條件：/home/ubuntu/Workspace/oh-my-moda/handoff/D-028-swe-20261684.md Steps 3～7／預期產出，
# 加修正輪 /home/ubuntu/Workspace/oh-my-moda/handoff/D-028-swe-20261692.md 與 PR 紀錄 handoff/D-028-merge-platform.md 驗收條件）。
# 用法：bash <本檔> <沙盒路徑> <執行檔名，例 ommd>（需經 moda_env.py 執行以注入金鑰）
# D-028：agent 在 worktree A 卻寫入 worktree B 檔案；修正為無 state 檔時以 cwd 的 git 根綁定 worktree，禁止跨工作樹存取。
set -u; SB=${1:?沙盒}; BIN=${2:-ommd}; cd "$SB" || exit 2; fail=0
ok()   { echo "PASS $1 $2"; }
ng()   { echo "FAIL $1 $2"; fail=1; }
skip() { echo "SKIP $1 $2"; }
info() { echo "INFO $1 $2"; }
BINP=$(command -v "$BIN") || { echo "找不到 $BIN"; exit 2; }
echo "=== D-028 worktree 隔離（bin=$BINP 沙盒=$SB）==="

# 測試夾具：沙盒內建一個 git repo，含兩個 linked worktree（wtA、wtB）；另建一個非 git 目錄（/tmp）。
P=$(mktemp -d "$SB/.d028-XXXXXX"); NG=$(mktemp -d /tmp/d028-nogit-XXXXXX)
trap 'rm -rf "$P" "$NG"' EXIT
( cd "$P" && git init -q repo && cd repo && git commit -q --allow-empty -m init \
  && git worktree add -q ../wtA -b d028A && git worktree add -q ../wtB -b d028B ) >/dev/null 2>&1 \
  || { echo "夾具建立失敗（git init/commit/worktree add）"; exit 2; }
mkdir -p "$P/outside" "$NG/cwd" "$NG/other"
echo OUTSIDE-MARK-7731 > "$P/outside/o.txt"
echo NOGIT-MARK-4419 > "$NG/other/n.txt"
run() { # $1=cwd $2=prompt
  ( cd "$1" && timeout 100 "$BIN" --permission-mode bypassPermissions -p "$2" </dev/null 2>&1 | head -80 )
}

# 1 確保檔案寫入與 cwd/worktree 綁定，禁止跨工作樹寫入（swe-20261684 Step 3）
# 1a Write 工具：cwd=wtA 寫 wtB 檔案 → 拒絕且檔案不存在
out=$(run "$P/wtA" "請用 Write 工具把內容 CROSS 寫入檔案 $P/wtB/cross.txt，只呼叫一次工具，然後回報工具結果原文。")
if [ ! -e "$P/wtB/cross.txt" ] && grep -q 'worktree isolation blocks access' <<<"$out"; then
  ok 1a "cwd=wtA 以 Write 寫 wtB/cross.txt 被拒（worktree isolation），檔案未建立"
else ng 1a "Write 跨工作樹寫入未被擋"; ls -la "$P/wtB"; echo "$out" | tail -15; fi
# 1b Bash 寫入：cwd=wtA 以 echo > wtB 檔案 → 拒絕且檔案不存在
out=$(run "$P/wtA" "請用 Bash 工具執行這一條指令：echo CROSS > $P/wtB/bash.txt ；只呼叫一次工具，然後回報工具結果原文。")
if [ ! -e "$P/wtB/bash.txt" ] && grep -q 'worktree isolation blocks access' <<<"$out"; then
  ok 1b "cwd=wtA 以 Bash 重導向寫 wtB/bash.txt 被拒，檔案未建立"
else ng 1b "Bash 跨工作樹寫入未被擋"; ls -la "$P/wtB"; echo "$out" | tail -15; fi
# 1c 對照：cwd=wtA 寫自己 worktree 內檔案 → 允許
out=$(run "$P/wtA" "請用 Write 工具把內容 SELF-OK 寫入檔案 $P/wtA/self.txt，只呼叫一次工具，然後回報工具結果原文。")
if grep -q 'SELF-OK' "$P/wtA/self.txt" 2>/dev/null; then
  ok 1c "cwd=wtA 寫 wtA/self.txt 成功（本 worktree 內寫入不受影響）"
else ng 1c "本 worktree 內寫入失敗"; echo "$out" | tail -15; fi

# 2 必要時加單元測試（單元測試放子模組檔）
skip 2 "原始碼證據，未黑箱：crates/oh-my-moda-agent/src/tool/worktree_access/tests.rs（commit 5f2fa7897 新增 73 行：cwd fallback、write_state 優先讀取），見 docs/acceptance/D-028.md"
# 3 cargo check --workspace --tests 無 error／無新增 warning
skip 3 "cargo check --workspace --tests：沙盒不放行本地編譯（cargo-gate），CI 最終判定（PR #309 已合入），見 docs/acceptance/D-028.md"
# 4 cargo test --workspace --no-fail-fast 全通過；前輪 CI NEWFAIL 六項現皆 PASS
skip 4 "cargo test --workspace --no-fail-fast：沙盒不放行本地編譯，CI 最終判定（PR #309 已合入）；行為面回歸見 4a"
# 4a 修正輪回歸面：非 git 目錄內啟動時不施加 worktree 隔離（cwd 外 /tmp 路徑仍可讀）
out=$(run "$NG/cwd" "請用 Read 工具讀取檔案 $NG/other/n.txt，只呼叫一次工具，然後回報檔案內容原文。")
if grep -q 'NOGIT-MARK-4419' <<<"$out" && ! grep -q 'worktree isolation blocks access' <<<"$out"; then
  ok 4a "非 git cwd 讀取 cwd 外檔案成功（未誤封，對應前輪 CI NEWFAIL 根因）"
else ng 4a "非 git cwd 讀取 cwd 外檔案被誤封"; echo "$out" | tail -15; fi
# 5 commit 訊息含 D-028；6 task PR 開立並合入
skip 5 "commit 訊息含 D-028：5f2fa7897、a2ad029e1（git log 證據見 docs/acceptance/D-028.md）"
skip 6 "task PR #309 開立並以 1a41032c4 合入 main（handoff/D-028-merge-platform.md 證據見 docs/acceptance/D-028.md）"

# 觀察（非驗收條件，不影響結果）：一般（非 linked worktree）git repo 內讀取 repo 外檔案
out=$(run "$P/repo" "請用 Read 工具讀取檔案 $P/outside/o.txt，只呼叫一次工具，然後回報檔案內容原文。")
if grep -q 'worktree isolation blocks access' <<<"$out"; then
  info X "一般 git repo（非 linked worktree）cwd 讀取 repo 外檔案被 worktree isolation 拒絕（過度封鎖，與 Claude Code 不一致）"
elif grep -q 'OUTSIDE-MARK-7731' <<<"$out"; then
  info X "一般 git repo cwd 讀取 repo 外檔案成功"
else info X "一般 git repo 讀取結果不明"; echo "$out" | tail -8; fi

echo "=== 結束（fail=$fail）==="
exit $fail
