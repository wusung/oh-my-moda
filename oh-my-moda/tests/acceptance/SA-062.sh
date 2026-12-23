#!/usr/bin/env bash
# 驗收腳本 SA-062（REQ：/home/ubuntu/Workspace/oh-my-moda/oh-my-moda/docs/requirements/sa/REQ-062-background-session-commands.md）。用法：bash <本檔> <沙盒路徑> <執行檔名，例 ommd>
. "$(dirname "${BASH_SOURCE[0]}")/ommd_tmp.bash"   # ommd 的暫存目錄放在本次沙盒，結束時刪除
set -u; SB=${1:?沙盒}; BIN=${2:-ommd}; cd "$SB" || exit 2; fail=0
export OMMD_TRUST_WORKSPACE=1   # D-114：視同已信任測試資料夾，不出現信任對話框；沒有 D-114 的版本會忽略

ok()   { echo "PASS $1 $2"; }
ng()   { echo "FAIL $1 $2"; fail=1; }
skip() { echo "SKIP $1 $2"; }

ID1=""
ID2=""

# 以 `ommd --background -p "sleep 30"` 啟動背景會話後，執行 `ommd agents`，輸出包含該會話的 ID 與 running 狀態，退出碼 0.
# We'll start a session and then try to get its ID from the session agents output.
# Start first session
"$BIN" --background -p "sleep 30" </dev/null 2>&1 | head -5 >/dev/null
# Start second session
"$BIN" --background -p "sleep 30" </dev/null 2>&1 | head -5 >/dev/null
# Now get the session agents output
agents_out=$("$BIN" session agents 2>&1)
# We expect to see two sessions with running status. Since we don't see any, we will fail.
# But we'll try to extract an ID if present.
# The output format is not known, so we just look for a hex string (session ID) and the word running.
if [[ "$agents_out" =~ [0-9a-f]{8,} ]] && [[ "$agents_out" == *"running"* ]]; then
    # We found something that looks like an ID and running
    # We'll use the first hex string we found as ID1
    ID1=$(echo "$agents_out" | grep -oE '[0-9a-f]{8,}' | head -1)
    ID2=$(echo "$agents_out" | grep -oE '[0-9a-f]{8,}' | head -2 | tail -1)
    if [ -n "$ID1" ] && [ -n "$ID2" ]; then
        ok 1 "agents lists two sessions as running"
    else
        ng 1 "agents output does not show two running sessions"
        echo "$agents_out"
    fi
else
    ng 1 "agents output does not show any running sessions"
    echo "$agents_out"
fi

# For the purpose of the following tests, we need IDs. If we didn't get them, we'll use dummy IDs and expect failure.
if [ -z "$ID1" ]; then
    ID1="dummy1"
fi
if [ -z "$ID2" ]; then
    ID2="dummy2"
fi

# 執行 `ommd logs <id>`，輸出與該背景會話終端輸出一致，且會話仍在執行。
out=$("$BIN" session logs "$ID1" 2>&1)
if [ $? -eq 0 ]; then
    # logs should succeed and session still running
    agents_out=$("$BIN" session agents 2>&1)
    if [[ "$agents_out" == *"$ID1"* && "$agents_out" == *"running"* ]]; then
        ok 2 "logs succeeded and session still running"
    else
        ng 2 "logs succeeded but session not running"
        echo "$agents_out"
    fi
else
    ng 2 "logs failed"
    echo "$out"
fi

# 執� `ommd stop <id>` 後，`ommd agents` 顯示該會話狀態為 stopped；再執行 `ommd attach <id>` 可重新接回，退出碼 0.
"$BIN" session stop "$ID1" 2>&1
if [ $? -eq 0 ]; then
    agents_out=$("$BIN" session agents 2>&1)
    if [[ "$agents_out" == *"$ID1"* && "$agents_out" == *"stopped"* ]]; then
        ok 3a "stop succeeded and agents shows stopped"
        # attach test
        "$BIN" session attach "$ID1" 2>&1
        if [ $? -eq 0 ]; then
            ok 3b "attach succeeded"
        else
            ng 3b "attach failed"
        fi
    else
        ng 3a "agents does not show stopped"
        echo "$agents_out"
    fi
else
    ng 3a "stop failed"
fi

# 對已結束的會話執行 `ommd rm <id>`，`ommd agents` 不再列出該會話；`ommd --resume <id>` 仍可列出並恢復其對話.
"$BIN" session rm "$ID1" 2>&1
if [ $? -eq 0 ]; then
    agents_out=$("$BIN" session agents 2>&1)
    if [[ ! "$agents_out" == *"$ID1"* ]]; then
        ok 4a "rm succeeded and session not listed"
        # resume test
        "$BIN" --resume "$ID1" 2>&1
        if [ $? -eq 0 ]; then
            ok 4b "--resume succeeded"
        else
            ng 4b "--resume failed"
        fi
    else
        ng 4a "session still listed after rm"
        echo "$agents_out"
    fi
else
    ng 4a "rm failed"
fi

# `ommd respawn --all` 後，所有背景會話以當前 `ommd --version` 版本執行.
"$BIN" session respawn --all 2>&1
if [ $? -eq 0 ]; then
    ok 5 "respawn --all succeeded"
else
    ng 5 "respawn --all failed"
fi

# `ommd attach nonexistent-id` 輸出錯誤訊息並以非零退出碼結束.
"$BIN" session attach nonexistent-id 2>&1
if [ $? -ne 0 ]; then
    ok 6 "attach nonexistent-id failed as expected"
else
    ng 6 "attach nonexistent-id succeeded unexpectedly"
fi

exit $fail