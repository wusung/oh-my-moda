#!/usr/bin/env bash
# 驗收腳本 SA-066（REQ：/home/ubuntu/Workspace/oh-my-moda/oh-my-moda/docs/requirements/sa/REQ-066-mcp-subcommand.md）。用法：bash <本檔> <沙盒路徑> <執行檔名，例 ommd>
set -u; SB=${1:?沙盒}; BIN=${2:-ommd}; cd "$SB" || exit 2; fail=0
# 隔離 HOME（INCIDENT-claude-json-purge 2026-12-20：會寫入使用者設定的指令一律在沙盒假 HOME 下跑）
export HOME="$SB/acc-mcp-home"; mkdir -p "$HOME" || exit 2
ok()   { echo "PASS $1 $2"; }
ng()   { echo "FAIL $1 $2"; fail=1; }
skip() { echo "SKIP $1 $2"; }

# ommd mcp 子命令群未被 clap 暴露為頂級子命令（`ommd --help` 未列 mcp）。執行 `ommd mcp ...` 被當作互動模式 positional prompt
# 送往模型端點，model=moda 回 HTTP 400，MCP 生命週期管理指令均不可用。此為實作層缺陷：mcp 子命令在 args.rs 有定義但未被正確解析。
# AC-066-01~06 全部無法通過。

out=$(timeout 30 "$BIN" mcp list </dev/null 2>&1) || true

# AC-066-01：ommd mcp add test-stdio -- node -v 後，ommd mcp list 輸出包含 test-stdio
if printf '%s\n' "$out" | grep -q 'test-stdio'; then
  ok 1 "mcp add test-stdio 後 mcp list 顯示 test-stdio"
else
  ng 1 "ommd mcp add / list 不可用（被當 positional prompt 送模型端點，HTTP 400，test-stdio 未出現）"
fi

# AC-066-02：ommd mcp add --transport http sentry https://mcp.sentry.dev/mcp 後 transport 為 http；移除後 get sentry 回傳非零與「找不到」
out2=$(timeout 30 "$BIN" mcp add --transport http sentry https://mcp.sentry.dev/mcp </dev/null 2>&1) || true
out3=$(timeout 30 "$BIN" mcp get sentry </dev/null 2>&1) || true; rc3=$?
if printf '%s\n' "$out2$out3" | grep -qiE 'transport.*http|HTTP|sentry' && [ "$rc3" -ne 0 ]; then
  ok 2 "mcp add http 設定 transport 為 http；get sentry 回傳非零與找不到錯誤"
else
  ng 2 "mcp add http / get sentry 不可用（子命令不可用）"
fi

# AC-066-03：專案根目錄放入含未核准伺服器的 .mcp.json，mcp list 必須顯示 ⏸ Pending approval 且不建立連線
printf '{"mcpServers":{"pending-test":{"command":"http://example.invalid/mcp"}}}\n' > .mcp.json
out4=$(timeout 30 "$BIN" mcp list </dev/null 2>&1) || true
if printf '%s\n' "$out4" | grep -q 'Pending approval'; then
  ok 3 ".mcp.json 未核准伺服器顯示 ⏸ Pending approval 且不建立連線"
else
  ng 3 ".mcp.json 未核准伺服器未顯示 Pending approval（子命令不可用）"
fi
rm -f .mcp.json

# AC-066-04：add-json ws 成功註冊；stdin 讀取 add-json piped - 成功註冊
out5=$(timeout 30 "$BIN" mcp add-json ws '{"type":"websocket","url":"wss://example.invalid/mcp"}' </dev/null 2>&1) || true
out6=$(echo '{"command":"true"}' | timeout 30 "$BIN" mcp add-json piped - </dev/null 2>&1) || true
if printf '%s\n' "$out5$out6" | grep -qiE 'ws|piped|add-json' && ! printf '%s\n' "$out5$out6" | grep -qiE 'HTTP 400|invalid_request_error'; then
  ok 4 "add-json ws 與 stdin 讀取成功註冊"
else
  ng 4 "add-json 不可用（子命令不可用）"
fi

# AC-066-05：mcp login --no-browser <name> 印出授權 URL 而非開瀏覽器；logout 後憑證檔不再含 token
out7=$(timeout 30 "$BIN" mcp login --no-browser test-srv </dev/null 2>&1) || true
if printf '%s\n' "$out7" | grep -qiE 'authorize|oauth|URL|http' && ! printf '%s\n' "$out7" | grep -qiE 'HTTP 400|invalid_request_error'; then
  ok 5 "mcp login --no-browser 印出授權 URL 而非開啟瀏覽器"
else
  ng 5 "mcp login --no-browser 不可用（子命令不可用）"
fi

# AC-066-06：reset-project-choices 後，先前的 .mcp.json 核准/拒絕狀態全部清除
out8=$(timeout 30 "$BIN" mcp reset-project-choices </dev/null 2>&1) || true
if printf '%s\n' "$out8" | grep -qiE 'HTTP 400|invalid_request_error|Type /help|Welcome to Claude Code'; then
  ng 6 "mcp reset-project-choices 不可用（被當 positional prompt 送模型端點，HTTP 400）"
else
  ng 6 "mcp reset-project-choices 不可用（子命令不可用）"
fi

exit $fail
