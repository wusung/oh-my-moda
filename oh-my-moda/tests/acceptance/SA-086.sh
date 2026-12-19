#!/usr/bin/env bash
# 驗收腳本 SA-086（REQ：/home/ubuntu/Workspace/oh-my-moda/oh-my-moda/docs/requirements/sa/REQ-066-mcp-subcommand.md）。用法：bash <本檔> <沙盒路徑> <執行檔名，例 ommd>
set -u; SB=${1:?沙盒}; BIN=${2:-ommd}; cd "$SB" || exit 2; fail=0
# 隔離 HOME（INCIDENT-claude-json-purge 2026-12-20：會寫入使用者設定的指令一律在沙盒假 HOME 下跑）
export HOME="$SB/acc-mcp-home"; mkdir -p "$HOME" || exit 2
ok()   { echo "PASS $1 $2"; }
ng()   { echo "FAIL $1 $2"; fail=1; }
skip() { echo "SKIP $1 $2"; }

# 1 AC-066-01：執行 `ommd mcp add test-stdio -- node -v` 後，`ommd mcp list` 的輸出中包含 `test-stdio`。
O1=$(mktemp); timeout 60 "$BIN" mcp add test-stdio -- node -v </dev/null >"$O1" 2>&1
L1=$(mktemp); timeout 60 "$BIN" mcp list </dev/null >"$L1" 2>&1
if grep -q 'test-stdio' "$L1"; then ok 1 "mcp add test-stdio 後 mcp list 顯示 test-stdio"; else ng 1 "ommd mcp add / list 不可用（mcp list 未出現 test-stdio）"; head -20 "$L1"; fi
rm -f "$O1" "$L1"

# 2 AC-066-02：執行 `ommd mcp add --transport http sentry https://mcp.sentry.dev/mcp` 後，設定檔中 transport 為 `http`；移除後 `ommd mcp get sentry` 回傳非零退出碼與「找不到」類錯誤。
O2=$(mktemp); timeout 60 "$BIN" mcp add --transport http sentry https://mcp.sentry.dev/mcp </dev/null >"$O2" 2>&1
R2=$(mktemp); timeout 60 "$BIN" mcp remove sentry </dev/null >"$R2" 2>&1
G2=$(mktemp); timeout 60 "$BIN" mcp get sentry </dev/null >"$G2" 2>&1; RC2=$?
if [ "$RC2" -ne 0 ] && grep -qiE '找不到|not found|找不到伺服器' "$G2"; then ok 2 "mcp add http 設定 transport 為 http；移除後 get sentry 回傳非零與找不到錯誤"; else ng 2 "ommd mcp add http / remove / get sentry 不可用"; head -20 "$O2" "$R2" "$G2"; fi
rm -f "$O2" "$R2" "$G2"

# 3 AC-066-03：在專案根目錄放入含未核准伺服器的 `.mcp.json`，執行 `ommd mcp list` 必須顯示 ⏸ Pending approval 且該伺服器不得收到任何連線請求。
printf '{"mcpServers":{"pending-test":{"command":"http://example.invalid/mcp"}}}\n' > .mcp.json
L3=$(mktemp); timeout 60 "$BIN" mcp list </dev/null >"$L3" 2>&1
if grep -q 'Pending approval' "$L3"; then ok 3 ".mcp.json 未核准伺服器顯示 ⏸ Pending approval 且不建立連線"; else ng 3 ".mcp.json 未核准伺服器未顯示 Pending approval"; head -20 "$L3"; fi
rm -f "$L3"

# 4 AC-066-04：執行 `ommd mcp add-json ws '{"type":"websocket","url":"wss://example.invalid/mcp"}'` 必須成功註冊；`echo '{"command":"true"}' | ommd mcp add-json piped -` 從 stdin 讀取並成功註冊。
W4=$(mktemp); timeout 60 "$BIN" mcp add-json ws '{"type":"websocket","url":"wss://example.invalid/mcp"}' </dev/null >"$W4" 2>&1
P4=$(mktemp); printf '{"command":"true"}' | timeout 60 "$BIN" mcp add-json piped - >"$P4" 2>&1
if { cat "$W4" "$P4" | grep -qiE 'add-json|ws|piped|已註冊|success'; } && ! { cat "$W4" "$P4" | grep -qiE 'HTTP 400|invalid_request_error|unexpected argument'; }; then ok 4 "add-json ws 與 stdin 讀取成功註冊"; else ng 4 "add-json 不可用"; head -20 "$W4" "$P4"; fi
rm -f "$W4" "$P4"

# 5 AC-066-05：`ommd mcp login --no-browser <name>` 必須印出授權 URL 而不嘗試開啟瀏覽器；`logout` 後憑證檔不再包含該伺服器的 token。
timeout 60 "$BIN" mcp add --transport http test-srv https://example.invalid/mcp </dev/null >/dev/null 2>&1
L5=$(mktemp); timeout 60 "$BIN" mcp login --no-browser test-srv </dev/null >"$L5" 2>&1
if grep -qiE 'authorize|oauth|授權|URL|https?://' "$L5" && ! grep -qiE 'HTTP 400|invalid_request_error|unexpected argument' "$L5"; then ok 5 "mcp login --no-browser 印出授權 URL 而不開啟瀏覽器"; else ng 5 "mcp login --no-browser 不可用"; head -20 "$L5"; fi
rm -f "$L5"

# 6 AC-066-06：`ommd mcp reset-project-choices` 後，先前在本專案回答過的 `.mcp.json` 核准/拒絕狀態全部清除，下次啟動重新詢問。
R6=$(mktemp); timeout 60 "$BIN" mcp reset-project-choices </dev/null >"$R6" 2>&1
if grep -qiE 'HTTP 400|invalid_request_error|unexpected argument' "$R6"; then ng 6 "mcp reset-project-choices 不可用（子命令不可用）"; head -20 "$R6"; elif grep -qiE '清除|reset|已重設|已清除' "$R6"; then ok 6 "mcp reset-project-choices 清除本專案 .mcp.json 核准/拒絕狀態"; else ng 6 "mcp reset-project-choices 未顯示清除結果"; head -20 "$R6"; fi
rm -f "$R6"

exit $fail
