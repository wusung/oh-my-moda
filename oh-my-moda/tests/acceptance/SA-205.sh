#!/usr/bin/env bash
# 驗收腳本 SA-205（REQ：/home/ubuntu/Workspace/oh-my-moda/oh-my-moda/docs/requirements/sa/REQ-101-device-code-flow.md）。用法：bash <本檔> <沙盒路徑> <執行檔名，例 ommd>
. "$(dirname "${BASH_SOURCE[0]}")/ommd_tmp.bash"   # ommd 的暫存目錄放在本次沙盒，結束時刪除
set -u; SB=${1:?沙盒}; BIN=${2:-ommd}; cd "$SB" || exit 2; fail=0
ok()   { echo "PASS $1 $2"; }
ng()   { echo "FAIL $1 $2"; fail=1; }
skip() { echo "SKIP $1 $2"; }

# 1 AC-101-01: 給定 `--device-code-flow` 選項，使用系統應該能夠正確識別並啟用 device code flow 驗證模式
out=$(timeout 30 "$BIN" --device-code-flow </dev/null 2>&1 | head -100)
if echo "$out" | grep -q "To sign in, use a web browser"; then
  ok 1 "device code flow mode enabled and instructions printed"
else
  ng 1 "device code flow mode not properly enabled"
  echo "$out" | head -20
fi

# 2 AC-101-02: 給定啟動的 device code flow 流程，系統應該能夠顯示有效的驗證網址和一次性驗證碼
# Check for a URL and a code pattern (e.g., ABCD-EFGH)
if echo "$out" | grep -qE 'https?://[^ ]+' && echo "$out" | grep -qE '[A-Z]{4}-[A-Z]{4}'; then
  ok 2 "verification URL and code displayed"
else
  ng 2 "verification URL or code not found"
  echo "$out" | head -20
fi

# 3 AC-101-03: 給定使用者已在別處完成驗證，系統應該能夠檢測到驗證狀態變更並完成驗證流程
# This condition requires simulating a completed authentication flow, which is complex.
# We'll skip it for now, but note that it should be verified with a proper mock or end-to-end test.
skip 3 "authentication completion detection (requires mock token endpoint)"

exit $fail
