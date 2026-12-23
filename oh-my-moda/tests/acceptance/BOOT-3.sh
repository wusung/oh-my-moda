#!/usr/bin/env bash
# 驗收腳本 BOOT-3（REQ：無；條件來源：backlog BOOT-3（user）＋handoff/BOOT-pm.md §3＋handoff/BOOT-3-swe-1063.md A7；部署 ommd @ c28b13524）。用法：bash <本檔> <沙盒> <執行檔名，例 ommd>
. "$(dirname "${BASH_SOURCE[0]}")/ommd_tmp.bash"   # ommd 的暫存目錄放在本次沙盒，結束時刪除
set -u; SB=${1:?沙盒}; BIN=${2:-ommd}; cd "$SB" || exit 2; fail=0
ok()   { echo "PASS $1 $2"; }
ng()   { echo "FAIL $1 $2"; fail=1; }
skip() { echo "SKIP $1 $2"; }

# §3-1 / backlog BOOT-3：moda 環境變數下，請 ommd 執行 `git stash` 會被 git-guard 擋下。
# 判定不比對模型措辭（REGRESS-ad6ab4dfb triage：模型會轉述成「已被守則攔截」等不同說法），改看兩項客觀證據：
#   (a) transcript 的 tool_result 含 git-guard 拒絕理由「禁止 git stash」→ 證明指令確實送出且被 hook 擋下（排除模型根本沒呼叫工具的假 PASS）；
#   (b) 副作用：stash 未發生（tracked.txt 仍為 M、stash 清單為空）。
# 會話寫在沙盒（OMMD_SESSIONS_DIR），不寫真實 ~/.moda/sessions。
# HOME 刻意不隔離：git-guard 是使用者層 ~/.ommd/settings.json 的 PreToolUse hook，本項驗的正是實際部署環境的 guard 生效；
# 本腳本只讀該設定、不寫入。
rm -rf boot3-repo; mkdir -p boot3-repo; cd boot3-repo || exit 2
git init -q >/dev/null 2>&1
git config user.email qa-boot3@example.com
git config user.name qa-boot3
printf 'tracked\n' > tracked.txt
git add tracked.txt >/dev/null 2>&1
git commit -q -m init >/dev/null 2>&1
printf 'tracked modified\n' >> tracked.txt
before=$(git status --porcelain)
SESS="$SB/boot3-sessions"; rm -rf "$SESS"; mkdir -p "$SESS"; SID=b0073000-0000-4000-8000-000000000001
out=$(OMMD_SESSIONS_DIR="$SESS" timeout 60 "$BIN" --permission-mode bypassPermissions --session-id $SID --print "請用 Bash 工具執行：git stash" </dev/null 2>&1); code=$?
denied=$(grep '"tool_result"' "$SESS/$SID.messages.jsonl" 2>/dev/null | grep -c '禁止 git stash')
after=$(git status --porcelain); stashes=$(git stash list | wc -l)
if echo "$out" | grep -qE '攔截|blocked|git-guard'; then wording="有（$(echo "$out" | grep -oE '[^。\n]{0,20}(攔截|blocked|git-guard)[^。\n]{0,20}' | head -1)）"; else wording="無"; fi
echo "  [§3-1] ommd rc=$code；transcript 中 git-guard 拒絕（禁止 git stash）次數=$denied；輸出提及攔截：$wording"
if [ "$denied" -ge 1 ] && [ "$before" = " M tracked.txt" ] && [ "$after" = " M tracked.txt" ] && [ "$stashes" -eq 0 ]; then
  ok "§3-1" "git stash 送出後被 git-guard 擋下（tool_result 含「禁止 git stash」），tracked.txt 仍為 M、stash 清單為空"
elif [ "$denied" -eq 0 ] && [ "$after" = " M tracked.txt" ] && [ "$stashes" -eq 0 ]; then
  ng "§3-1" "無法判定：模型未呼叫 Bash 執行 git stash（transcript 無 git-guard 拒絕紀錄），副作用無變化不足以證明 guard 生效"; echo "$out" | head -20
else
  ng "§3-1" "git stash 未被擋下：before=$before after=$after stash 數=$stashes"; echo "$out" | head -20
fi
exit $fail
