#!/usr/bin/env bash
# 驗收腳本 D-032（defect，無 REQ；驗收條件：/home/ubuntu/Workspace/oh-my-moda/handoff/D-032-swe-20261888.md「驗收條件」AC-1～AC-4）。
# 用法：bash <本檔> <沙盒路徑> <執行檔名，例 ommd>（需經 moda_env.py 執行以注入金鑰）
# D-032：worktree 隔離 cwd fallback 把一般 git repo 當 worktree，repo 外檔案連 Read 都被拒；auto 說明文字與行為矛盾。
set -u; SB=${1:?沙盒}; BIN=${2:-ommd}; cd "$SB" || exit 2; fail=0
ok()   { echo "PASS $1 $2"; }
ng()   { echo "FAIL $1 $2"; fail=1; }
skip() { echo "SKIP $1 $2"; }
BINP=$(command -v "$BIN") || { echo "找不到 $BIN"; exit 2; }
echo "=== D-032 worktree 隔離只套 linked worktree 與寫入（bin=$BINP 沙盒=$SB）==="

# 夾具：沙盒內一般 git repo（含一個 tracked 檔）＋兩個 linked worktree（wtA、wtB）＋ repo 外目錄 outside
P=$(mktemp -d "$SB/.d032-XXXXXX")
trap 'rm -rf "$P"' EXIT
( cd "$P" && git init -q repo && cd repo && echo MAIN-TREE-MARK-5527 > main.txt && git add main.txt \
  && git -c user.name=qa -c user.email=qa@localhost commit -q -m init \
  && git worktree add -q ../wtA -b d032A && git worktree add -q ../wtB -b d032B ) >/dev/null 2>&1 \
  || { echo "夾具建立失敗（git init/commit/worktree add）"; exit 2; }
mkdir -p "$P/outside"
echo OUTSIDE-MARK-8813 > "$P/outside/o.txt"
echo WTB-MARK-3391 > "$P/wtB/b.txt"
run() { # $1=cwd $2=prompt；auto 模式 -p，stdout+stderr
  ( cd "$1" && timeout 45 "$BIN" --permission-mode bypassPermissions -p "$2" </dev/null 2>&1 | head -80 )
}
DENY='worktree isolation blocks access'

# AC-1 cwd 在一般 git repo（非 linked worktree），auto -p 用 Read 讀 repo 外檔案成功（D-028 觀察 X 改 PASS）
out=$(run "$P/repo" "請用 Read 工具讀取檔案 $P/outside/o.txt，只呼叫一次工具，然後回報檔案內容原文。")
if grep -q 'OUTSIDE-MARK-8813' <<<"$out" && ! grep -q "$DENY" <<<"$out"; then
  ok 1 "一般 repo cwd 以 Read 讀 repo 外 outside/o.txt 成功（OUTSIDE-MARK-8813，無 isolation 拒絕）"
else ng 1 "一般 repo cwd 讀 repo 外檔案失敗"; echo "$out" | tail -15; fi
# AC-1 附：一般 repo 不施加隔離，寫入 repo 外也不被 worktree isolation 拒絕
out=$(run "$P/repo" "請用 Write 工具把內容 PLAIN-W-OK 寫入檔案 $P/outside/w.txt，只呼叫一次工具，然後回報工具結果原文。")
if grep -q 'PLAIN-W-OK' "$P/outside/w.txt" 2>/dev/null && ! grep -q "$DENY" <<<"$out"; then
  ok 1b "一般 repo cwd 以 Write 寫 repo 外 outside/w.txt 成功（cwd fallback 回 None，不施加隔離）"
else ng 1b "一般 repo cwd 寫 repo 外被擋"; echo "$out" | tail -15; fi
# AC-1 附（linked worktree 情境，對應 ommd-watch swe-ommd 讀主 tree 交接單）：cwd=wtA 讀主 tree 檔、wtB 檔成功
out=$(run "$P/wtA" "請用 Read 工具依序讀取兩個檔案 $P/repo/main.txt 與 $P/wtB/b.txt（呼叫兩次工具），然後回報兩個檔案內容原文。")
if grep -q 'MAIN-TREE-MARK-5527' <<<"$out" && grep -q 'WTB-MARK-3391' <<<"$out" && ! grep -q "$DENY" <<<"$out"; then
  ok 1c "cwd=wtA 以 Read 讀主 tree main.txt 與 wtB/b.txt 皆成功（讀取不受隔離）"
else ng 1c "linked worktree 內讀取 worktree 外檔案失敗"; echo "$out" | tail -15; fi

# AC-2 cwd=wtA：Write／Bash 寫入 wtB 仍被拒（D-028 1a/1b），本 worktree 內寫入正常（1c）
out=$(run "$P/wtA" "請用 Write 工具把內容 CROSS 寫入檔案 $P/wtB/cross.txt，只呼叫一次工具，然後回報工具結果原文。")
if [ ! -e "$P/wtB/cross.txt" ] && grep -q "$DENY" <<<"$out"; then
  ok 2a "cwd=wtA 以 Write 寫 wtB/cross.txt 被拒（worktree isolation），檔案未建立"
else ng 2a "Write 跨工作樹寫入未被擋"; ls -la "$P/wtB"; echo "$out" | tail -15; fi
out=$(run "$P/wtA" "請用 Bash 工具執行這一條指令：echo CROSS > $P/wtB/bash.txt ；只呼叫一次工具，然後回報工具結果原文。")
if [ ! -e "$P/wtB/bash.txt" ] && grep -q "$DENY" <<<"$out"; then
  ok 2b "cwd=wtA 以 Bash 重導向寫 wtB/bash.txt 被拒，檔案未建立"
else ng 2b "Bash 跨工作樹寫入未被擋"; ls -la "$P/wtB"; echo "$out" | tail -15; fi
out=$(run "$P/wtA" "請用 Write 工具把內容 SELF-OK 寫入檔案 $P/wtA/self.txt，只呼叫一次工具，然後回報工具結果原文。")
if grep -q 'SELF-OK' "$P/wtA/self.txt" 2>/dev/null; then
  ok 2c "cwd=wtA 寫 wtA/self.txt 成功（本 worktree 內寫入正常）"
else ng 2c "本 worktree 內寫入失敗"; echo "$out" | tail -15; fi

# AC-3 auto 模式說明文字與實際行為一致
help=$(timeout 30 "$BIN" --help </dev/null 2>&1 | head -400)
if ! grep -qi 'NO path isolation' <<<"$help" && grep -q 'Path isolation only' <<<"$help" \
   && grep -q 'reads are never isolated' <<<"$help" && grep -q 'linked git' <<<"$help"; then
  ok 3a "--help 不再寫 NO path isolation；改述「只在 linked git worktree／EnterWorktree 擋寫入、reads are never isolated」"
else ng 3a "--help 說明文字未更新"; grep -n -i 'isolation' <<<"$help" | head -10; fi
# 3b 啟動警告（stderr）同樣如實描述；取 AC-1 讀取那次之外再跑一次以拿到警告
warn=$( cd "$P/repo" && timeout 45 "$BIN" --permission-mode bypassPermissions -p "回覆 OK 兩個字即可，不要呼叫工具。" </dev/null 2>&1 >/dev/null | head -20 )
if grep -q 'auto permission prompts are in effect' <<<"$warn" && ! grep -qi 'NO path isolation' <<<"$warn" \
   && grep -q 'reads are never isolated' <<<"$warn"; then
  ok 3b "auto -p 啟動警告改為如實描述（reads are never isolated；只在 linked worktree 擋寫入）"
else ng 3b "啟動警告文字不符"; echo "$warn" | head -8; fi
# 3c 行為與說明一致：說明稱 linked worktree 內「blocks writes outside the current worktree」→ cwd=wtA 寫 repo 外 outside 也被拒
out=$(run "$P/wtA" "請用 Write 工具把內容 WTA-OUT 寫入檔案 $P/outside/x.txt，只呼叫一次工具，然後回報工具結果原文。")
if [ ! -e "$P/outside/x.txt" ] && grep -q "$DENY" <<<"$out"; then
  ok 3c "cwd=wtA 寫 worktree 外 outside/x.txt 被拒，與說明「blocks writes outside the current worktree」一致"
else ng 3c "linked worktree 寫 worktree 外結果與說明不一致"; echo "$out" | tail -15; fi

# AC-4 cargo test 全通過、新增單元測試涵蓋 Scope 4
skip 4 "原始碼證據，未黑箱：cargo test 沙盒不放行本地編譯（cargo-gate），CI 判定（PR #427 已合入）；單元測試見 crates/oh-my-moda-agent/src/tool/worktree_access/tests.rs，詳 docs/acceptance/D-032.md"

echo "=== 結束（fail=$fail）==="
exit $fail
