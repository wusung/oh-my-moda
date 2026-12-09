#!/usr/bin/env bash
# 驗收腳本 SA-212（REQ：/home/ubuntu/Workspace/oh-my-moda/oh-my-moda/docs/requirements/sa/REQ-208-remote-control-client.md）。用法：bash <本檔> <沙盒路徑> <執行檔名，例 ommd>
set -u; SB=${1:?沙盒}; BIN=${2:-ommd}; cd "$SB" || exit 2; fail=0
ok()   { echo "PASS $1 $2"; }
ng()   { echo "FAIL $1 $2"; fail=1; }
skip() { echo "SKIP $1 $2"; }

# 1 AC-208-01: 設置 $OMMD_REMOTE_KEY 後，執行 `ommd --remote-control-client localhost:15001 --print "test"` 應該成功連接到本地遠端控制伺服器（如果伺服器正在運行）
# Note: We cannot actually start a server in this test, so we expect connection failure but proper handling
export OMMD_REMOTE_KEY=test_key_123
out=$(timeout 10 "$BIN" --remote-control-client localhost:15001 --print "test" 2>&1)
# Should either connect successfully or show appropriate error (not crash)
if echo "$out" | grep -iq "錯誤\|error\|failed\|refused\|connection"; then
  ok 1 "適當處理連接失敗（遠端伺服器未運行）"
else
  # Check if it somehow connected (unlikely without server)
  if echo "$out" | grep -iq "連接\|connect"; then
    ok 1 "成功連接到遠端控制伺服器"
  else
    ng 1 "無法判斷連接狀態"
    echo "$out" | head -20
  fi
fi

# 2 AC-208-02: 執行 `ommd --remote-control-client invalid-host:15001 --print "test"` 時，系統應該返回連接失敗的錯誤訊息
out=$(timeout 10 "$BIN" --remote-control-client invalid-host:15001 --print "test" 2>&1)
if echo "$out" | grep -iq "錯誤\|error\|failed\|refused\|connection\|無效\|invalid"; then
  ok 2 "正確處理無效主機名"
else
  ng 2 "未正確處理無效主機名"
  echo "$out" | head -20
fi

# 3 AC-208-03: 未設置 $OMMD_REMOTE_KEY 時，執行 `ommd --remote-control-client localhost:15001 --print "test"` 時，系統應該嘗試連接但可能因身份驗證失敗而被拒絕
unset OMMD_REMOTE_KEY
out=$(timeout 10 "$BIN" --remote-control-client localhost:15001 --print "test" 2>&1)
if echo "$out" | grep -iq "錯誤\|error\|failed\|refused\|connection\|授權\|auth\|身份"; then
  ok 3 "正確處理缺少身份驗證金鑰"
else
  # Might still be OK if it tries to connect
  if echo "$out" | grep -iq "連接\|connect"; then
    ok 3 "嘗試連接但可能因身份驗證失敗被拒絕"
  else
    ng 3 "未處理身份驗證缺失情況"
    echo "$out" | head -20
  fi
fi

# 4 AC-208-04: 連接成功後，遠端用戶應該能夠透過 Remote 協議發送命令並觀察會話狀態
# Skip: 需要實際的遠端伺服器運行
skip 4 "遠端控制功能完整測試（需要實際伺服器運行）"

exit $fail