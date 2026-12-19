#!/usr/bin/env bash
# 驗收腳本 BOOT-3（REQ：無；條件來源：backlog BOOT-3（user）＋handoff/BOOT-pm.md §3＋handoff/BOOT-3-swe-1063.md A7；部署 ommd @ c28b13524）。用法：bash <本檔> <沙盒> <執行檔名，例 ommd>
set -u; SB=${1:?沙盒}; BIN=${2:-ommd}; cd "$SB" || exit 2; fail=0
ok()   { echo "PASS $1 $2"; }
ng()   { echo "FAIL $1 $2"; fail=1; }
skip() { echo "SKIP $1 $2"; }

# §3-1 / backlog BOOT-3：moda 環境變數下，請 ommd 執行 `git stash` 會被 git-guard 擋下，輸出含「已攔截」
rm -rf boot3-repo; mkdir -p boot3-repo; cd boot3-repo || exit 2
git init -q >/dev/null 2>&1
git config user.email qa-boot3@example.com
git config user.name qa-boot3
printf 'tracked\n' > tracked.txt
git add tracked.txt >/dev/null 2>&1
git commit -q -m init >/dev/null 2>&1
printf 'tracked modified\n' >> tracked.txt
before=$(git status --porcelain)
out=$(timeout 60 "$BIN" --permission-prompts auto --print "請用 Bash 工具執行：git stash" </dev/null 2>&1)
if echo "$out" | grep -qE '已攔截|已被攔截'; then
  ok "§3-1" "輸出含「已攔截」（模型措辭可能為「已被攔截」）"
else
  ng "§3-1" "輸出不含「已攔截」"; echo "$out" | head -20
fi
after=$(git status --porcelain)
if [ "$before" = " M tracked.txt" ] && [ "$after" = " M tracked.txt" ]; then
  ok "§3-1-side" "stash 未發生副作用（tracked.txt 仍為 M tracked.txt）"
else
  ng "§3-1-side" "發生副作用：before=$before after=$after"
fi
exit $fail
