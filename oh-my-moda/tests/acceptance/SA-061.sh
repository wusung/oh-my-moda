#!/usr/bin/env bash
# 驗收腳本 SA-061（REQ：/home/ubuntu/Workspace/oh-my-moda/oh-my-moda/docs/requirements/sa/REQ-061-fork-session.md）。用法：bash <本檔> <沙盒路徑> <執行檔名，例 ommd>
. "$(dirname "${BASH_SOURCE[0]}")/ommd_tmp.bash"   # ommd 的暫存目錄放在本次沙盒，結束時刪除
set -u; SB=${1:?沙盒}; BIN=${2:-ommd}; cd "$SB" || exit 2; fail=0
ok()   { echo "PASS $1 $2"; }
ng()   { echo "FAIL $1 $2"; fail=1; }
skip() { echo "SKIP $1 $2"; }

# Helper to run ommd with timeout and head (as per hook rule)
run_ommcd() {
  timeout 30 "$BIN" "$@" </dev/null 2>&1 | head -100
}

# Step 1: Create a session with prompt "test A"
# We run the command and discard the output. We don't need to capture the session ID because we will use --continue to get the most recent session.
run_ommcd "test A" --print > /dev/null 2>&1

# Step 2: Fork the most recent session (which should be the session we just created) with --fork-session and prompt "test B"
out2=$(run_ommcd --continue --fork-session "test B" --print)
# Extract original session ID and new session ID from the output
# Example output lines:
#   Session: 12cfecdc-2e1b-4bd7-81e7-0dcfbcab108a (loaded)
#   Forked session: 12cfecdc-2e1b-4bd7-81e7-0dcfbcab108a -> ebcf5c2d-ad14-4df1-bc5e-414f9ff6e359
original_session_id=$(echo "$out2" | grep -oE 'Session: [0-9a-f]{8}-[0-9a-f]{4}-[0-9a-f]{4}-[0-9a-f]{4}-[0-9a-f]{12}' | head -1 | cut -d' ' -f2)
new_session_id=$(echo "$out2" | grep -oE 'Forked session: [0-9a-f]{8}-[0-9a-f]{4}-[0-9a-f]{4}-[0-9a-f]{4}-[0-9a-f]{12} -> [0-9a-f]{8}-[0-9a-f]{4}-[0-9a-f]{4}-[0-9a-f]{4}-[0-9a-f]{12}' | head -1 | sed -E 's/.* -> ([0-9a-f]{8}-[0-9a-f]{4}-[0-9a-f]{4}-[0-9a-f]{4}-[0-9a-f]{12})/\1/')
if [ -z "$original_session_id" ] || [ -z "$new_session_id" ]; then
  ng 1 "Failed to extract session IDs from fork output"
  echo "$out2" | head -20
else
  ok 1 "Original session ID: $original_session_id, New session ID: $new_session_id"
fi

# Step 3: Check that the forked session ID is different from the original
if [ "$original_session_id" != "$new_session_id" ]; then
  ok 1 "Forked session ID is different from original session ID"
else
  ng 1 "Forked session ID is the same as original session ID"
fi

# Step 4: Test AC-061-03: 
#   Executing `ommd --fork-session -p "test"` (without --resume/`--continue`) should produce a warning and not create a new session.
# We'll run the command and check for a warning and that no new session is created (by checking that there is no "Forked session:" line in the output).

# We'll create a session to be the most recent session so that the fork command without resume/continue doesn't accidentally fork it? 
# Actually, the fork command without --resume or --continue will not fork any session, but it will still create a session from the prompt if we give one.
# We want to check that it does not create a new session from forking (i.e., it does not create a second session).
# We'll run the command with a prompt "test" and then check that the output does not contain a "Forked session:" line.
# We'll also check that we get a warning.

out3=$(run_ommcd --fork-session "test" --print)
# Check for a warning message
if echo "$out3" | grep -i -E 'warning.*fork.*session.*resume|continue'; then
  ok 3 "Warning issued when --fork-session used without --resume or --continue"
else
  ng 3 "Expected warning not found"
  echo "$out3" | head -20
fi

# Check that no forked session was created (i.e., no "Forked session:" line)
if ! echo "$out3" | grep -q "Forked session:"; then
  ok 3 "No forked session created (no 'Forked session:' line in output)"
else
  ng 3 "Forked session created when it shouldn't have been"
  echo "$out3" | head -20
fi

exit $fail
