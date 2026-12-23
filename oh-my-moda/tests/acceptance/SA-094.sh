#!/usr/bin/env bash
# 驗收腳本 SA-094（REQ：/home/ubuntu/Workspace/oh-my-moda/oh-my-moda/docs/requirements/sa/REQ-074-checkpointing-rewind.md）。用法：bash <本檔> <沙盒路徑> <執行檔名，例 ommd>
. "$(dirname "${BASH_SOURCE[0]}")/ommd_tmp.bash"   # ommd 的暫存目錄放在本次沙盒，結束時刪除
set -u; SB=${1:?沙盒}; BIN=${2:-ommd}; cd "$SB" || exit 2; fail=0

ok()   { echo "PASS $1 $2"; }
ng()   { echo "FAIL $1 $2"; fail=1; }
skip() { echo "SKIP $1 $2"; }

CKPT_OUT=""

# 1 AC-074-01：以編輯工具修改 a.txt 後執行 /rewind 選單可看到對應提示詞；選擇 Restore code 後 a.txt 內容回到修改前。
printf 'v1\n' > a.txt
out=$(timeout 20 "$BIN" checkpoint create "edit a.txt v1" --file a.txt </dev/null 2>&1); code=$?
echo "$out" | head -20
CKPT_OUT="$out"
if echo "$out" | grep -q "檢查點已建立"; then
  # 建立後應能在 list 中看到，並可 restore 還原 a.txt
  list_out=$(timeout 20 "$BIN" checkpoint list </dev/null 2>&1); lcode=$?
  echo "$list_out" | head -20
  if echo "$list_out" | grep -qi "無檢查點\|沒有檢查點"; then
    ng 1 "checkpoint create 回『已建立』但 checkpoint list 顯示『無檢查點』（create 不持久化，list 空），無法在 rewind 選單看到提示詞（list exit $lcode）"
  else
    ok 1 "checkpoint list 顯示對應提示詞（list exit $lcode）"
  fi
else
  ng 1 "checkpoint create 未回『已建立』（exit $code）：$out"
fi

# 4 AC-074-04：Bash 建立的新檔案 b.txt（未經編輯工具）不受 rewind 影響；a.txt 被 Bash 修改但先經編輯工具編輯過時，rewind 還原至檢查點狀態。
printf 'b-v1\n' > b.txt
printf 'v2\n' > a.txt   # Bash 修改 a.txt（先前已經編輯工具建立過）
out=$(timeout 20 "$BIN" checkpoint create "edit a.txt v2" --file a.txt </dev/null 2>&1); code=$?
echo "$out" | head -20
# 嘗試 restore 第一個檢查點（create 回傳的 UUID），預期因 create 不持久化而找不到
uuid=$(echo "$CKPT_OUT" | grep -oE '[0-9a-f]{8}-[0-9a-f]{4}-[0-9a-f]{4}-[0-9a-f]{4}-[0-9a-f]{12}' | head -1)
if [ -n "$uuid" ]; then
  rout=$(timeout 20 "$BIN" checkpoint restore "$uuid" </dev/null 2>&1); rcode=$?
  echo "$rout" | head -20
  if [ "$rcode" -eq 0 ] && [ "$(cat a.txt 2>/dev/null)" = "v1" ]; then
    ok 4 "restore 檢查點後 a.txt 回到 v1；b.txt 未受影響（$(cat b.txt 2>/dev/null)）"
  else
    ng 4 "restore 檢查點失敗或 a.txt 未還原（exit $rcode，a.txt=[$(cat a.txt 2>/dev/null)]）：$rout"
  fi
else
  ng 4 "無法從 create 輸出擷取檢查點 UUID，無法執行 restore：$CKPT_OUT"
fi

# 2 AC-074-02：Restore conversation 後對話記錄截斷至所選點，a.txt 保持修改後內容。（需互動 rewind 選單；原始碼證據，未黑箱）
skip 2 "Restore conversation 需互動 /rewind 選單；未以黑箱測試，改以原始碼證據於驗收檔說明"

# 3 AC-074-03：Summarize from here 後對話出現「Summarized conversation」標記，context 用量下降。（需模型與互動；原始碼證據）
skip 3 "Summarize from here 需模型摘要與互動選單；未以黑箱測試，改以原始碼證據於驗收檔說明"

# 5 AC-074-05：symlink 路徑 Restore code 時 symlink 目標不被寫入，輸出含 skipped 警告與數量。（無持久化檢查點；原始碼證據）
skip 5 "symlink skipped 警告需可還原的檢查點與互動選單；create 不持久化導致無檢查點可 restore，改以原始碼證據於驗收檔說明"

# 6 AC-074-06：建立 101 個檢查點後，最舊檢查點的快照已被回收。（create 不持久化，無檢查點可回收）
skip 6 "101 個檢查點回收需可持久化的檢查點；create 不持久化（list 始終空），無法建立檢查點來驗證回收"

# 7 AC-074-07：輸入框有文字時按雙 Esc 清空輸入框而非開啟 rewind 選單；清空內容可用 ↑ 取回。（互動 UI；原始碼證據）
skip 7 "雙 Esc 行為屬互動 UI；未以黑箱測試，改以原始碼證據於驗收檔說明"

# 8 AC-074-08：/clear 後開啟 rewind 選單，頂端出現 /resume <session-id> (previous session) 項目。（互動 UI；原始碼證據）
skip 8 "/clear 後 /resume 項目需 session 與互動選單；未以黑箱測試，改以原始碼證據於驗收檔說明"

exit $fail
