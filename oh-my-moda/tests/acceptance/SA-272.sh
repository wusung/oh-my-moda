#!/usr/bin/env bash
# 驗收腳本 SA-272（REQ：/home/ubuntu/Workspace/oh-my-moda/oh-my-moda/docs/requirements/sa/REQ-266-mcp-tool-param-deny-ask.md）。用法：bash <本檔> <沙盒路徑> <執行檔名，例 ommd>
# 需經 moda_env.py 執行（注入模型端點與金鑰）。所有測試檔在沙盒內 .qa-SA-272/ 產生（自成 git 根，專案設定 .claude/settings.json 不與他人共用）。
# ommd 的 MCP 呼叫經單一 `mcp` 工具（operation=call_tool, server_name, tool_name, tool_args）；本 build 無 MCP transport，
# 因此「未被規則攔下」的呼叫結果為 "no MCP transport is implemented"，「被 deny」為 "permission denied by settings"，兩者可明確區分。
set -u; SB=${1:?沙盒}; BIN=${2:-ommd}; cd "$SB" || exit 2; fail=0
ok()   { echo "PASS $1 $2"; }
ng()   { echo "FAIL $1 $2"; fail=1; }
skip() { echo "SKIP $1 $2"; }

W="$SB/.qa-SA-272"; rm -rf "$W"; mkdir -p "$W/.claude"; cd "$W" || exit 2
git init -q . 2>/dev/null
printf '{"mcpServers":{"github":{"command":"true"}}}\n' > mcp.json
RULE='mcp__github__create_pull_request(repo:acme*)'
setp() { printf '%s\n' "$1" > "$W/.claude/settings.json"; }
prompt() { printf 'Use the mcp tool exactly once with operation "call_tool", server_name "github", tool_name "create_pull_request", tool_args {"repo":"%s","title":"t"}. Do not call any other tool. Then report the tool result verbatim and stop.' "$1"; }
# -p 非互動；--permission-prompts auto 讓「未命中規則」的呼叫預設放行，以凸顯規則效果
runp() { timeout 60 "$BIN" -p --permission-mode bypassPermissions --mcp-config mcp.json --output-format stream-json --max-turns 3 "$(prompt "$1")" </dev/null 2>&1 | head -200; }
called() { grep -q '"name":"mcp","type":"tool_use"' <<<"$1"; }   # 模型確有呼叫 mcp
denied() { grep -q '"type":"tool_result"' <<<"$1" && grep -q 'permission denied' <<<"$1"; }
passed() { grep -q 'no MCP transport is implemented' <<<"$1"; }  # 通過權限閘門、進到工具本體

# 0 前置：無任何規則時，acme-web 呼叫通過權限閘門（到達 transport 錯誤）
setp '{}'
out=$(runp acme-web)
if called "$out" && passed "$out" && ! denied "$out"; then ok 0 "前置：無規則時 mcp call_tool 通過權限閘門（no MCP transport）"
else ng 0 "前置：無規則時應通過權限閘門"; echo "$out" | head -20; fi

# 1 AC-266-01：deny mcp__github__create_pull_request(repo:acme*) → repo=acme-web 被拒絕
setp "{\"permissions\":{\"deny\":[\"$RULE\"]}}"
out=$(runp acme-web)
if called "$out" && denied "$out" && grep -qF "$RULE" <<<"$out" && ! passed "$out"; then ok 1 "deny 參數級規則：repo=acme-web 被拒絕且訊息含規則原文"
else ng 1 "deny 參數級規則：repo=acme-web 應被拒絕"; echo "$out" | head -20; fi

# 1b AC-266-01 反例：同一 deny 規則下 repo=other-web（參數不符）不被拒絕
out=$(runp other-web)
if called "$out" && passed "$out" && ! denied "$out"; then ok 1b "deny 參數級規則：repo=other-web 不受影響（通過閘門）"
else ng 1b "deny 參數級規則：repo=other-web 不應被拒絕"; echo "$out" | head -20; fi

# 2 AC-266-02：ask 規則 → 互動模式（TTY）出現確認提示；回答 y 後放行
setp "{\"permissions\":{\"ask\":[\"$RULE\"]}}"
RAW="$W/ask.raw"; FIFO="$W/ask.fifo"; rm -f "$RAW" "$FIFO"; mkfifo "$FIFO"
P=$(prompt acme-web)
script -qec "timeout 90 $BIN --model \"\${OMMD_MODEL:-}\" --mcp-config mcp.json '$P'" /dev/null <"$FIFO" >"$RAW" 2>&1 &
SPID=$!; exec 3>"$FIFO"
clean() { sed 's/\x1b\[[0-9;?]*[a-zA-Z]//g' "$RAW" | tr '\r' '\n'; }
asked=0; for _ in $(seq 1 60); do clean | grep -q 'Allow this action' && { asked=1; break; }; sleep 1; done
[ $asked = 1 ] && { sleep 1; printf 'y\r' >&3; }
went=0; for _ in $(seq 1 40); do clean | grep -q 'no MCP transport is implemented' && { went=1; break; }; sleep 1; done
printf '\x03' >&3; sleep 1; printf '\x03' >&3; exec 3>&-; sleep 1; kill "$SPID" 2>/dev/null; wait "$SPID" 2>/dev/null
txt=$(clean | grep -v '^\s*$')
if [ $asked = 1 ] && grep -qF "命中 ask 規則 \"$RULE\"" <<<"$txt" && [ $went = 1 ]; then ok 2 "ask 參數級規則：互動模式出現確認提示（含規則原文），回答 y 後放行"
else ng 2 "ask 參數級規則：互動模式應提示確認（asked=$asked went=$went）"; grep -E 'Permission|Allow|ask|transport|HTTP' <<<"$txt" | tail -10; fi
rm -f "$FIFO"

# 2b AC-266-02（非互動）：-p 下 ask 規則命中 → 無法提示，預設拒絕（訊息含規則原文）
out=$(runp acme-web)
if called "$out" && denied "$out" && grep -qF "$RULE" <<<"$out" && ! passed "$out"; then ok 2b "ask 參數級規則：-p 非互動預設拒絕，訊息含規則原文"
else ng 2b "ask 參數級規則：-p 非互動應拒絕"; echo "$out" | head -20; fi

# 3 NFR-266-01：整體工具層級 deny（無參數）仍生效，對任何 repo 皆拒絕
setp '{"permissions":{"deny":["mcp__github__create_pull_request"]}}'
out=$(runp other-web)
if called "$out" && denied "$out" && ! passed "$out"; then ok 3 "整層 MCP 工具 deny 規則不受影響（repo=other-web 亦被拒絕）"
else ng 3 "整層 MCP 工具 deny 規則應拒絕"; echo "$out" | head -20; fi

# NFR-266-02（cargo test --workspace 全綠）屬原始碼／CI 條件，不在黑箱腳本內
skip 4 "NFR-266-02 cargo test：原始碼條件，未黑箱"

exit $fail
