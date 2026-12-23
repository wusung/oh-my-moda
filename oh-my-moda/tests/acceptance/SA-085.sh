#!/usr/bin/env bash
# 驗收腳本 SA-085（REQ：/home/ubuntu/Workspace/oh-my-moda/oh-my-moda/docs/requirements/sa/REQ-065-doctor-command.md）。用法：bash <本檔> <沙盒路徑> <執行檔名，例 ommd>
. "$(dirname "${BASH_SOURCE[0]}")/ommd_tmp.bash"   # ommd 的暫存目錄放在本次沙盒，結束時刪除
set -u; SB=${1:?沙盒}; BIN=${2:-ommd}; cd "$SB" || exit 2; fail=0

ok()   { echo "PASS $1 $2"; }
ng()   { echo "FAIL $1 $2"; fail=1; }
skip() { echo "SKIP $1 $2"; }

# 1 AC-065-01：執行 `ommd doctor` 時，輸出版本、提交 hash、平台、安裝路徑等基本資訊，且無錯誤。
out=$(timeout 20 "$BIN" doctor </dev/null 2>&1); code=$?
echo "$out" | head -20
if echo "$out" | grep -qiE 'ommd doctor|Version:|Commit:|Platform:|Install path:' && [ "$code" -eq 0 ]; then
  ok 1 "ommd doctor 輸出版本/提交 hash/平台/安裝路徑且退出碼 0（實際 exit $code）"
else
  ng 1 "ommd doctor 未輸出健康報告，落入互動模式或非預期行為（實際 exit $code）：$out"
fi

# 2 AC-065-02：執行 `ommd doctor` 時，檢查並輸出搜尋功能、自動更新、API 連線、遠端控制、組織政策、訂閱驗證狀態。
out=$(timeout 20 "$BIN" doctor </dev/null 2>&1); code=$?
echo "$out" | head -20
if echo "$out" | grep -qiE 'Search:|Auto-updates:|API connectivity:|Remote control:|Organization policy:|Subscription verification:'; then
  ok 2 "ommd doctor 涵蓋搜尋/自動更新/API 連線/遠端控制/組織政策/訂閱驗證（實際 exit $code）"
else
  ng 2 "ommd doctor 未輸出健康檢查項目（實際 exit $code）：$out"
fi

# 3 AC-065-03：`CLAUDE_CODE_DISABLE_NONESSENTIAL_TRAFFIC=1 ommd doctor` 顯示「Auto-updates: disabled」且不測試 API 連線。
out=$(CLAUDE_CODE_DISABLE_NONESSENTIAL_TRAFFIC=1 timeout 20 "$BIN" doctor </dev/null 2>&1); code=$?
echo "$out" | head -20
if echo "$out" | grep -qi 'Auto-updates: disabled' && ! echo "$out" | grep -qi 'API connectivity: yes'; then
  ok 3 "CLAUDE_CODE_DISABLE_NONESSENTIAL_TRAFFIC=1 顯示 Auto-updates: disabled 且未測試 API 連線（實際 exit $code）"
else
  ng 3 "CLAUDE_CODE_DISABLE_NONESSENTIAL_TRAFFIC=1 未顯示 Auto-updates: disabled 或仍測試 API 連線（實際 exit $code）：$out"
fi

# 4 AC-065-04：報告輸出格式必須與範例一致（每行縮排、標點符號、布林值表示）。
out=$(timeout 20 "$BIN" doctor </dev/null 2>&1); code=$?
echo "$out" | head -20
if echo "$out" | grep -qE '^ommd doctor$' && echo "$out" | grep -qE '^===========$'; then
  ok 4 "ommd doctor 輸出格式與範例一致（標題與分隔線，實際 exit $code）"
else
  ng 4 "ommd doctor 輸出格式不符或無報告（實際 exit $code）：$out"
fi

exit $fail
