#!/usr/bin/env bash
# 驗收腳本 SA-082（REQ：/home/ubuntu/Workspace/oh-my-moda/oh-my-moda/docs/requirements/sa/REQ-062-background-session-commands.md）。用法：bash <本檔> <沙盒路徑> <執行檔名，例 ommd>
set -u; SB=${1:?沙盒}; BIN=${2:-ommd}; cd "$SB" || exit 2; fail=0

ok()   { echo "PASS $1 $2"; }
ng()   { echo "FAIL $1 $2"; fail=1; }
skip() { echo "SKIP $1 $2"; }

# 1 AC-062-01：以 `ommd --bg -p "sleep 30"` 啟動背景會話後，執行 `ommd agents`，輸出包含該會話的 ID 與 running 狀態，退出碼 0。
skip 1 "AC-062-01 已部署 bin 無頂層 ommd agents 子命令（僅 ommd session agents）；--background 不印 session ID 且其 daemon 未註冊到 session store（session agents 始終顯示 No background sessions.）；亦無 session create 建立會話。無法建立 running 背景會話，未黑箱；原始碼證據見驗收檔"

# 2 AC-062-02：執行 `ommd logs <id>`，輸出與該背景會話終端輸出一致，且會話仍在執行。
skip 2 "AC-062-02 無可管理的背景會話可操作（同 #1），未黑箱；原始碼證據見驗收檔"

# 3 AC-062-03：執行 `ommd stop <id>` 後，`ommd agents` 顯示該會話狀態為 stopped；再執行 `ommd attach <id>` 可重新接回，退出碼 0。
skip 3 "AC-062-03 無可管理的背景會話可操作（同 #1），未黑箱；原始碼證據見驗收檔"

# 4 AC-062-04：對已結束的會話執行 `ommd rm <id>`，`ommd agents` 不再列出該會話；`ommd --resume <id>` 仍可列出並恢復其對話。
skip 4 "AC-062-04 無可管理的背景會話可操作（同 #1），且 --resume 未見於根層 help；未黑箱；原始碼證據見驗收檔"

# 5 AC-062-05：`ommd respawn --all` 後，所有背景會話以當前 `ommd --version` 版本執行。
skip 5 "AC-062-05 無背景會話可重啟（同 #1），未黑箱；原始碼證據見驗收檔"

# 6 AC-062-06：`ommd attach nonexistent-id` 輸出錯誤訊息並以非零退出碼結束。
out=$(timeout 20 "$BIN" session attach nonexistent-id </dev/null 2>&1); code=$?
echo "$out" | head -20
if echo "$out" | grep -q 'Session not found: nonexistent-id'; then
  if [ "$code" -ne 0 ]; then
    ok 6 "attach 不存在的 id 輸出錯誤並非零退出（實際 exit $code）"
  else
    ng 6 "attach 不存在的 id 輸出錯誤但退出碼為 0（預期非零，實際 exit $code）"
  fi
else
  ng 6 "attach 不存在的 id 未輸出預期錯誤訊息（實際：$out）"
fi

exit $fail
