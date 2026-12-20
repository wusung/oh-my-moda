#!/usr/bin/env bash
# 驗收腳本 SA-066（REQ：/home/ubuntu/Workspace/oh-my-moda/oh-my-moda/docs/requirements/sa/REQ-066-mcp-subcommand.md）。用法：bash <本檔> <沙盒路徑> <執行檔名，例 ommd>
# 與 SA-086 同一組 AC（AC-066-01~06）。2026-12-20 重寫：舊版斷言寫死「子命令不可用」，改為依實際輸出／設定檔內容判定。
# 外層以 moda_env.py 執行（注入金鑰到環境）；本腳本把 HOME 指到沙盒假 HOME，所有寫入設定的指令只動沙盒。
set -u; SB=${1:?沙盒}; BIN=${2:-ommd}; cd "$SB" || exit 2; fail=0
# 隔離 HOME（INCIDENT-claude-json-purge 2026-12-20：會寫入使用者設定的指令一律在沙盒假 HOME 下跑）
ROOT="$SB/acc-sa066"; rm -rf "$ROOT"; mkdir -p "$ROOT" || exit 2
export HOME="$ROOT/home"; mkdir -p "$HOME/.claude" || exit 2
ok()   { echo "PASS $1 $2"; }
ng()   { echo "FAIL $1 $2"; fail=1; }
skip() { echo "SKIP $1 $2"; }
run()  { timeout 60 "$BIN" "$@" </dev/null 2>&1 | head -60; return "${PIPESTATUS[0]}"; }
wd()   { mkdir -p "$ROOT/$1" && cd "$ROOT/$1"; }

# 1 AC-066-01：`ommd mcp add test-stdio -- node -v` 後，`ommd mcp list` 輸出包含 test-stdio
wd ac1
A=$(run mcp add test-stdio -- node -v); RA=$?
L=$(run mcp list); RL=$?
echo "  [1] add rc=$RA: $A"; echo "  [1] list rc=$RL:"; echo "$L" | sed 's/^/      /'
if [ $RA -eq 0 ] && [ $RL -eq 0 ] && grep -q '^test-stdio ' <<<"$L"; then ok 1 "mcp add 成功，mcp list 列出 test-stdio"; else ng 1 "mcp list 未列出 test-stdio 或指令失敗"; fi

# 2 AC-066-02：`ommd mcp add --transport http sentry https://mcp.sentry.dev/mcp` 後設定檔 transport=http；移除後 `mcp get sentry` 非零＋找不到
wd ac2
A=$(run mcp add --transport http sentry https://mcp.sentry.dev/mcp); RA=$?
T=$(jq -r '.mcpServers.sentry.transport // .mcpServers.sentry.type // "MISSING"' .mcp.json 2>&1)
R=$(run mcp remove sentry); RR=$?
G=$(run mcp get sentry); RG=$?
echo "  [2] add rc=$RA: $A"; echo "  [2] .mcp.json sentry.transport=$T"
echo "  [2] remove rc=$RR: $R"; echo "  [2] get rc=$RG: $G"
if [ $RA -eq 0 ] && [ "$T" = http ] && [ $RR -eq 0 ] && [ $RG -ne 0 ] && grep -qiE '找不到|not found' <<<"$G"; then ok 2 "設定檔 transport=http；移除後 get 非零退出且回報找不到"; else ng 2 "transport 或 remove/get 行為不符"; fi

# 3 AC-066-03：專案根目錄 .mcp.json 含未核准伺服器 → mcp list 顯示 ⏸ Pending approval，且該伺服器不得收到任何連線（本機監聽埠＋stdio spawn 標記）
wd ac3
PORT=$(python3 -I -c 'import socket;s=socket.socket();s.bind(("127.0.0.1",0));print(s.getsockname()[1])')
HITS="$ROOT/ac3/hits.log"; : >"$HITS"
timeout 70 python3 -I -c '
import socket,sys
s=socket.socket();s.setsockopt(socket.SOL_SOCKET,socket.SO_REUSEADDR,1)
s.bind(("127.0.0.1",int(sys.argv[1])));s.listen(5);s.settimeout(65)
try:
    while True:
        c,_=s.accept();open(sys.argv[2],"a").write("HIT\n");c.close()
except Exception:
    pass' "$PORT" "$HITS" & LP=$!
sleep 0.5
cat > .mcp.json <<J
{"mcpServers":{"pend-http":{"type":"http","url":"http://127.0.0.1:$PORT/mcp"},"pend-stdio":{"command":"sh","args":["-c","touch $ROOT/ac3/spawned"]}}}
J
L=$(run mcp list); RL=$?
G=$(run mcp get pend-http)
sleep 1; kill $LP 2>/dev/null; wait $LP 2>/dev/null
NH=$(wc -l <"$HITS"); SP=$([ -e "$ROOT/ac3/spawned" ] && echo yes || echo no)
echo "  [3] list rc=$RL:"; echo "$L" | sed 's/^/      /'; echo "  [3] get pend-http:"; echo "$G" | sed 's/^/      /'
echo "  [3] 監聽埠收到連線數=$NH；stdio 伺服器被啟動=$SP"
if [ $RL -eq 0 ] && [ "$(grep -c 'Pending approval' <<<"$L")" -ge 2 ] && [ "$NH" -eq 0 ] && [ "$SP" = no ]; then ok 3 "未核准伺服器顯示 ⏸ Pending approval，且零連線、未啟動"; else ng 3 "未顯示 Pending approval 或伺服器被連線／啟動"; fi

# 4 AC-066-04：add-json ws（websocket）成功註冊；`echo '{"command":"true"}' | ommd mcp add-json piped -` 從 stdin 註冊
wd ac4
W=$(run mcp add-json ws '{"type":"websocket","url":"wss://example.invalid/mcp"}'); RW=$?
echo '{"command":"true"}' | timeout 60 "$BIN" mcp add-json piped - >"$ROOT/ac4/piped.out" 2>&1; RP=$?; P=$(head -20 "$ROOT/ac4/piped.out")
J=$(jq -c '{ws:.mcpServers.ws|{transport,url}, piped:.mcpServers.piped|{transport,command}}' .mcp.json 2>&1)
L=$(run mcp list)
echo "  [4] add-json ws rc=$RW: $W"; echo "  [4] add-json piped rc=$RP: $P"; echo "  [4] .mcp.json: $J"
echo "  [4] list:"; echo "$L" | sed 's/^/      /'
if [ $RW -eq 0 ] && [ $RP -eq 0 ] \
   && [ "$(jq -r '.mcpServers.ws.url' .mcp.json)" = "wss://example.invalid/mcp" ] \
   && [ "$(jq -r '.mcpServers.piped.command' .mcp.json)" = "true" ] \
   && grep -q '^ws ' <<<"$L" && grep -q '^piped ' <<<"$L"; then ok 4 "ws（websocket）與 stdin piped 皆已註冊並列出"; else ng 4 "add-json 註冊不完整"; fi

# 5 AC-066-05：`mcp login --no-browser <name>` 印出授權 URL 而不開瀏覽器；`logout` 後憑證檔不含該伺服器 token
wd ac5
mkdir -p "$ROOT/ac5/bin"
for b in xdg-open open sensible-browser x-www-browser firefox google-chrome; do
  printf '#!/bin/sh\necho "$0 $*" >> %s/browser-called\n' "$ROOT/ac5" > "$ROOT/ac5/bin/$b"; chmod +x "$ROOT/ac5/bin/$b"
done
run mcp add --transport http test-srv https://example.invalid/mcp >/dev/null
PATH="$ROOT/ac5/bin:$PATH" BROWSER="$ROOT/ac5/bin/xdg-open" timeout 60 "$BIN" mcp login --no-browser test-srv </dev/null >"$ROOT/ac5/login.out" 2>&1; RLI=$?; LI=$(head -20 "$ROOT/ac5/login.out")
BC=$([ -e "$ROOT/ac5/browser-called" ] && echo yes || echo no)
# 無真實 OAuth 授權伺服器可完成交換：以假 HOME 內預置 token 驗 logout 清除行為（假值，非金鑰）
CF="$HOME/.claude/mcp-credentials.json"
printf '{"test-srv":"qa-seed-token-066","other-srv":"qa-seed-token-other"}' > "$CF"; chmod 600 "$CF"
LO=$(run mcp logout test-srv); RLO=$?
echo "  [5] login rc=$RLI:"; echo "$LI" | sed 's/^/      /'; echo "  [5] 瀏覽器被呼叫=$BC"
echo "  [5] logout rc=$RLO: $LO"; echo "  [5] 憑證檔 keys=$(jq -c 'keys' "$CF" 2>&1) 權限=$(stat -c %a "$CF")"
if grep -qE '授權 URL：https?://[^ ]*authorize' <<<"$LI" && [ "$BC" = no ] \
   && [ $RLO -eq 0 ] && ! grep -q 'qa-seed-token-066' "$CF" && grep -q 'other-srv' "$CF"; then ok 5 "login --no-browser 印出授權 URL 且未呼叫瀏覽器；logout 後憑證檔不含該伺服器 token"; else ng 5 "login URL／瀏覽器／logout 行為不符"; fi

# 6 AC-066-06：reset-project-choices 後，本專案 .mcp.json 核准/拒絕狀態全部清除，下次啟動重新詢問
wd ac6
cat > .mcp.json <<J
{"mcpServers":{"proj-yes":{"transport":"stdio","command":"true","approved":true},"proj-no":{"transport":"stdio","command":"true","approved":false}}}
J
R=$(run mcp reset-project-choices); RR=$?
AP=$(jq -c '[.mcpServers[]|.approved]' .mcp.json 2>&1)
L=$(run mcp list)
S=$({ sleep 8; printf '/exit\r'; sleep 3; } | timeout 30 script -qec "timeout 25 $BIN" /dev/null 2>&1 | head -200 | sed 's/\x1b\[[0-9;?]*[a-zA-Z]//g' | tr -d '\r')
echo "  [6] reset rc=$RR: $R"; echo "  [6] reset 後 approved=$AP"; echo "  [6] list:"; echo "$L" | sed 's/^/      /'
echo "  [6] 下次啟動（互動模式，8 秒後 /exit）輸出："; echo "$S" | grep -v '^\s*$' | head -30 | sed 's/^/      /'
CLEARED=no; [ $RR -eq 0 ] && [ "$AP" = '[false,false]' ] && [ "$(grep -c 'Pending approval' <<<"$L")" -eq 2 ] && CLEARED=yes
ASKED=no; grep -qiE 'proj-yes|proj-no|\.mcp\.json|核准|approv' <<<"$S" && ASKED=yes
echo "  [6] 狀態已清除=$CLEARED；啟動時重新詢問=$ASKED"
if [ "$CLEARED" = yes ] && [ "$ASKED" = yes ]; then ok 6 "核准狀態清除且下次啟動重新詢問"; else ng 6 "狀態清除=$CLEARED、下次啟動重新詢問=$ASKED"; fi

exit $fail
