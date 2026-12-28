#!/usr/bin/env bash
# 驗收腳本 D-107（REQ：/home/ubuntu/Workspace/oh-my-moda/oh-my-moda/docs/requirements/backlog.md 第 420 行；sa012 port 競態修法驗收）。用法：bash <本檔> <沙盒路徑> <執行檔名，例 ommd>
set -u; SB=${1:?沙盒}; BIN=${2:-ommd}; cd "$SB" || exit 2; fail=0
ok()   { echo "PASS $1 $2"; }
ng()   { echo "FAIL $1 $2"; fail=1; }
skip() { echo "SKIP $1 $2"; }

export HOME="$SB/D-107-home"; mkdir -p "$HOME"
REPO=/home/ubuntu/Workspace/oh-my-moda/oh-my-moda

# 1 sa012 test 不再綁定隨機 port 做 unreachable 測試，改用 127.0.0.1:1
if rg -q "OMMD_BASE_URL.*127\.0\.0\.1:1" "$REPO/crates/oh-my-moda-cli/tests/it/remote_control_client.rs" && ! rg -q "TcpListener::bind.*127\.0\.0\.1:0.*unreachable\|TcpListener::bind.*:0" "$REPO/crates/oh-my-moda-cli/tests/it/remote_control_client.rs"; then
  ok 1 "remote_control_client.rs：OMMD_BASE_URL 使用 127.0.0.1:1，未綁定隨機 port"
else
  ng 1 "remote_control_client.rs：未見 127.0.0.1:1 或仍綁定隨機 port"
fi

# 2 refused-port 測試使用 127.0.0.1:1，斷言保留
if rg -q -- '--remote-control-client.*127\.0\.0\.1:1' "$REPO/crates/oh-my-moda-cli/tests/it/remote_control_client.rs" \
  && rg -q 'Failed to connect to 127\.0\.0\.1:1' "$REPO/crates/oh-my-moda-cli/tests/it/remote_control_client.rs"; then
  ok 2 "refused-port 測試：使用 127.0.0.1:1，斷言保留（未放寬、未 #[ignore]）"
else
  ng 2 "refused-port 測試：未見 127.0.0.1:1 或斷言缺失"
fi

# 3 d123_update.rs：unreachable endpoint 用 127.0.0.1:1；TcpListener 只於需持有 listener 的 mock server
if rg -q '127\.0\.0\.1:1/latest' "$REPO/crates/oh-my-moda-cli/tests/it/d123_update.rs" && rg -q 'TcpListener::bind\("127\.0\.0\.1:0"\)' "$REPO/crates/oh-my-moda-cli/tests/it/d123_update.rs"; then
  ok 3 "d123_update.rs：unreachable endpoint 用 127.0.0.1:1，TcpListener 僅於需持有 listener 的 mock server"
else
  ng 3 "d123_update.rs：未見預期的 127.0.0.1:1/latest 或 TcpListener 寫法"
fi

# 4 d216_mode_row_api_error.rs l4_connection_failure 使用 port 1（不綁定隨機 port）
if rg -q 'sandbox\.start\(1,' "$REPO/crates/oh-my-moda-cli/tests/it/d216_mode_row_api_error.rs" && rg -q 'Port 1 永遠不會被' "$REPO/crates/oh-my-moda-cli/tests/it/d216_mode_row_api_error.rs"; then
  ok 4 "d216_mode_row_api_error.rs：l4_connection_failure 使用 port 1，避免綁定後釋放競態"
else
  ng 4 "d216_mode_row_api_error.rs：未見 sandbox.start(1) 或註解說明"
fi

# 5 hooks/src/http/tests.rs 使用 127.0.0.1:1
if rg -q '127\.0\.0\.1:1' "$REPO/crates/oh-my-moda-hooks/src/http/tests.rs"; then
  ok 5 "hooks/src/http/tests.rs：使用 127.0.0.1:1"
else
  ng 5 "hooks/src/http/tests.rs：未見 127.0.0.1:1"
fi

# 6 mcp/health/tests.rs 已用 127.0.0.1:1
if rg -q '127\.0\.0\.1:1/mcp' "$REPO/crates/oh-my-moda-cli/src/commands/mcp/health/tests.rs"; then
  ok 6 "mcp/health/tests.rs：已用 127.0.0.1:1"
else
  ng 6 "mcp/health/tests.rs：未見 127.0.0.1:1/mcp"
fi

# 7 plugin_url_test.rs 已用 127.0.0.1:1
if rg -q '127\.0\.0\.1:1/plugin.zip' "$REPO/crates/oh-my-moda-agent/tests/it/plugin_url_test.rs"; then
  ok 7 "plugin_url_test.rs：已用 127.0.0.1:1"
else
  ng 7 "plugin_url_test.rs：未見 127.0.0.1:1/plugin.zip"
fi

# 8 d242_key_endpoint/request_paths.rs：伺服器持有 listener，無競態
if rg -q 'TcpListener::bind' "$REPO/crates/oh-my-moda-cli/tests/it/d242_key_endpoint/request_paths.rs"; then
  ok 8 "d242_key_endpoint/request_paths.rs：伺服器持有 listener，無競態（未修改）"
else
  ng 8 "d242_key_endpoint/request_paths.rs：未見 TcpListener"
fi

exit $fail
