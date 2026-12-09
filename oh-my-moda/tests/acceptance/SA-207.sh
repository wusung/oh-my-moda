#!/usr/bin/env bash
# 驗收腳本 SA-207（REQ：/home/ubuntu/Workspace/oh-my-moda/oh-my-moda/docs/requirements/sa/REQ-103-cloud.md）。用法：bash <本檔> <沙盒路徑> <執行檔名，例 ommd>
set -u; SB=${1:?沙盒}; BIN=${2:-ommd}; cd "$SB" || exit 2; fail=0
ok()   { echo "PASS $1 $2"; }
ng()   { echo "FAIL $1 $2"; fail=1; }
skip() { echo "SKIP $1 $2"; }

# Helper to extract session ID from output
extract_session_id() {
  # Look for line like "Session: xxxxxxxx-xxxx-xxxx-xxxx-xxxxxxxxxxxx (created for cloud)"
  # or "Session: xxxxxxxx-xxxx-xxxx-xxxx-xxxxxxxxxxxx (attached to cloud)"
  echo "$1" | grep -oE 'Session: [0-9a-f]{8}-[0-9a-f]{4}-[0-9a-f]{4}-[0-9a-f]{4}-[0-9a-f]{12}' | head -1 | cut -d' ' -f2
}

# 1 AC-103-01: 執行 `ommd --cloud "test session" --print "hello"` 時，系統應建立新雲端會話並輸出會話 ID
out1=$(timeout 30 "$BIN" --cloud "test session" --print "hello" </dev/null 2>&1 | head -100)
session_id_1=$(extract_session_id "$out1")
if [ -n "$session_id_1" ]; then
  ok 1 "cloud session created with ID: $session_id_1"
else
  ng 1 "cloud session creation failed or no session ID"
  echo "$out1" | head -20
fi

# 2 AC-103-02: 執行 `ommd --cloud "<existing session ID>" --print "test"` 時，系統應附加至指定會話並正常回應
if [ -n "$session_id_1" ]; then
  out2=$(timeout 30 "$BIN" --cloud "$session_id_1" --print "test" </dev/null 2>&1 | head -100)
  session_id_2=$(extract_session_id "$out2")
  # Check if the output indicates attachment (maybe "attached to cloud") and that the session ID is the same.
  if echo "$out2" | grep -q "attached to cloud" && [ "$session_id_2" = "$session_id_1" ]; then
    ok 2 "attached to existing session with same ID"
  else
    ng 2 "failed to attach to existing session"
    echo "$out2" | head -20
  fi
else
  skip 2 "no session ID from previous test"
fi

# 3 AC-103-03: 執行 `ommd --cloud "<valid cloud URL>" --print "test"` 時，系統應解析 URL 並附加至該會話
# We don't have a real cloud URL to test with. We'll skip.
skip 3 "attachment via URL (requires real cloud URL)"

# 4 AC-103-04: 當提供無效 session ID 或 URL 時，系統應回傳明確錯誤訊息而非崩潰
# Test with a clearly invalid session ID (random string that is not a UUID)
out4=$(timeout 30 "$BIN" --cloud "invalid-session-id" --print "test" </dev/null 2>&1 | head -100)
if echo "$out4" | grep -i -E 'error|invalid|not found' | grep -i -E 'session'; then
  ok 4 "invalid session ID properly rejected with error message"
else
  ng 4 "invalid session ID not properly handled"
  echo "$out4" | head -20
fi

exit $fail
