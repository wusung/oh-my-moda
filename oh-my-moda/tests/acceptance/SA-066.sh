#!/usr/bin/env bash
# 驗收腳本 SA-066（REQ：/home/ubuntu/Workspace/oh-my-moda/oh-my-moda/docs/requirements/sa/REQ-066-mcp-subcommand.md）。用法：bash <本檔> <沙盒路徑> <執行檔名，例 ommd>
# 與 SA-086 同一組 AC（AC-066-01~06）。2026-12-20 重寫：舊版斷言寫死「子命令不可用」，改為依實際輸出／設定檔內容判定。
# 2026-12-22：local scope 自 D-053 起存 ~/.ommd.json 的專案區（與 CC 一致），改讀實際設定檔；#4 改依 2026-12-20 改寫後的 AC-066-04 (a)～(d)；
#   #6 補「實際回答過核准／拒絕 → 重啟不再問 → reset → 重啟再問」。模型端點固定為無人監聽的 127.0.0.1:9 與假金鑰，不需 moda_env.py。
# 本腳本把 HOME 指到沙盒假 HOME，所有寫入設定的指令只動沙盒。
. "$(dirname "${BASH_SOURCE[0]}")/ommd_tmp.bash"   # ommd 的暫存目錄放在本次沙盒，結束時刪除
set -u; SB=${1:?沙盒}; BIN=${2:-ommd}; cd "$SB" || exit 2; fail=0
# 隔離 HOME（INCIDENT-claude-json-purge 2026-12-20：會寫入使用者設定的指令一律在沙盒假 HOME 下跑）
ROOT="$SB/acc-sa066"; rm -rf "$ROOT"; mkdir -p "$ROOT" || exit 2
export HOME="$ROOT/home"; mkdir -p "$HOME/.claude" || exit 2
ok()   { echo "PASS $1 $2"; }
ng()   { echo "FAIL $1 $2"; fail=1; }
skip() { echo "SKIP $1 $2"; }
for v in $(env | sed -n 's/^\(\(OMMD\|OMD\|MODA\|ANTHROPIC\|CLAUDE_CODE\)_[A-Za-z0-9_]*\)=.*/\1/p'); do unset "$v"; done
export OMMD_TRUST_WORKSPACE=1   # D-114：視同已信任測試資料夾，不出現信任對話框；沒有 D-114 的版本會忽略
export OMMD_MODEL=stub-model OMMD_AUTH_TOKEN=sa066-fake-key OMMD_BASE_URL=http://127.0.0.1:9
echo "=== SA-066（$(timeout 30 "$BIN" --version </dev/null 2>&1 | head -1)；$ROOT）==="
# srv <名稱> <jq 路徑>：從目前目錄的設定（./.mcp.json 或 ~/.ommd.json 專案區）取該伺服器的欄位；沒有這個伺服器時印 MISSING
srv()  { { cat .mcp.json 2>/dev/null; jq -c --arg d "$PWD" '.projects[$d] // {}' "$HOME/.ommd.json" 2>/dev/null; } | jq -rs --arg n "$1" "[.[] | .mcpServers[\$n]? // empty] | if length == 0 then \"MISSING\" else (.[0] | $2) end"; }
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
T=$(srv sentry '.transport // .type')
R=$(run mcp remove sentry); RR=$?
G=$(run mcp get sentry); RG=$?
echo "  [2] add rc=$RA: $A"; echo "  [2] 設定檔 sentry 的 transport=$T"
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

# 4 AC-066-04（2026-12-20 改寫）：(a) "websocket" 拒絕；(b) "ws" 在 D-087 前明確拒絕（合入後改為註冊成功）；(c) stdin；(d) http／streamable-http／sse
wd ac4
W=$(run mcp add-json bad '{"type":"websocket","url":"wss://example.invalid/mcp"}'); RW=$?; SW=$(srv bad .type)
echo "  [4a] websocket rc=$RW：$W；設定檔：$SW"
if [ $RW -eq 1 ] && grep -q 'unknown "type"' <<<"$W" && grep -q '"ws"' <<<"$W" && [ "$SW" = MISSING ]; then ok 4a "websocket 被拒絕，設定檔沒有 bad"; else ng 4a "websocket 未依 AC 拒絕：rc=$RW、設定檔 $SW"; fi
W=$(run mcp add-json ws1 '{"type":"ws","url":"wss://example.invalid/mcp"}'); RW=$?; SW=$(srv ws1 .type); L=$(run mcp list | grep '^ws1 ')
echo "  [4b] ws rc=$RW：$W；設定檔：$SW；list：$L"
if [ $RW -eq 1 ] && grep -q ws1 <<<"$W" && grep -qi 'websocket' <<<"$W" && [ "$SW" = MISSING ]; then ok 4b "過渡期：ws 明確拒絕，設定檔沒有 ws1"
elif [ $RW -eq 0 ] && [ "$SW" = ws ] && grep -qi 'ws' <<<"${L#ws1}"; then ok 4b "ws 註冊成功並列為 WS"; else ng 4b "ws：rc=$RW、設定檔 $SW"; fi
P=$(echo '{"command":"true"}' | timeout 60 "$BIN" mcp add-json piped - 2>&1); RP=$?; SP=$(srv piped .command)
echo "  [4c] stdin rc=$RP：$P；設定檔 command=$SP"
if [ $RP -eq 0 ] && [ "$SP" = true ] && run mcp list | grep -q '^piped '; then ok 4c "從 stdin 註冊並列出"; else ng 4c "stdin 註冊失敗：rc=$RP、command=$SP"; fi
D=""; BAD=0
for t in http streamable-http sse; do run mcp add-json "s-$t" "{\"type\":\"$t\",\"url\":\"https://example.invalid/mcp\"}" >"$ROOT/ac4/$t.out"; r=$?; g=$(srv "s-$t" '.type // .transport'); D="$D $t→rc=$r,$g"; { [ $r -eq 0 ] && [ "$g" != MISSING ]; } || { BAD=1; sed 's/^/      /' "$ROOT/ac4/$t.out"; }; done
if [ $BAD -eq 0 ]; then ok 4d "http／streamable-http／sse 都註冊成功：$D"; else ng 4d "$D"; fi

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

# 6r AC-066-06 完整流程：啟動時實際回答（proj-no 答 N、proj-yes 答 y）→ 重啟不再問 → reset → 重啟再問
wd ac6r
echo '{"mcpServers":{"proj-yes":{"type":"stdio","command":"true"},"proj-no":{"type":"stdio","command":"true"}}}' > .mcp.json
cat > "$ROOT/ask.py" <<'PY'
import json, os, pty, re, select, subprocess, sys, time
m, s = pty.openpty(); p = subprocess.Popen(["timeout", "25", sys.argv[1]], stdin=s, stdout=s, stderr=s, close_fds=True, start_new_session=True); os.close(s)
buf = ""; asked = []; pos = 0; end = time.time() + 20
while time.time() < end and p.poll() is None:
    if select.select([m], [], [], 0.2)[0]:
        try: buf += os.read(m, 65536).decode("utf-8", "replace")
        except OSError: break
    q = re.compile(r"'(proj-\w+)'.*?\[y/a/N\]: ?", re.S).search(buf, pos)
    if q: asked.append(q[1]); pos = q.end(); os.write(m, (b"y\r" if q[1] == "proj-yes" else b"N\r"))
    if "/help" in buf[pos:] and "\n> " in re.sub(r"\x1b\[[0-9;?]*[A-Za-z]|\r", "", buf[pos:]): break
os.write(m, b"/exit\r"); time.sleep(1); p.poll() is None and p.terminate(); print(json.dumps(sorted(asked)))
PY
ask() { timeout 40 python3 -I "$ROOT/ask.py" "$BIN" 2>&1 | tail -1; }
Q1=$(ask); L1=$(run mcp list | grep '^proj-'); Q2=$(ask); R=$(run mcp reset-project-choices); RR=$?; L2=$(run mcp list | grep '^proj-'); Q3=$(ask)
echo "  [6r] 首次啟動詢問=$Q1；回答後 list：$(tr -s ' ' <<<"$L1" | tr '\n' '|')"; echo "  [6r] 重啟詢問=$Q2；reset rc=$RR：$R"; echo "  [6r] reset 後 list：$(tr -s ' ' <<<"$L2" | tr '\n' '|')；再啟動詢問=$Q3"
ALL='["proj-no", "proj-yes"]'
if [ "$Q1" = "$ALL" ] && [ "$Q2" = '[]' ] && [ $RR -eq 0 ] && [ "$(grep -c 'Pending approval' <<<"$L2")" = 2 ] && [ "$Q3" = "$ALL" ]; then ok 6r "回答過的核准與拒絕都會記住；reset 後全部清除，下次啟動重新詢問兩個伺服器"
else ng 6r "首次=$Q1、重啟=$Q2、reset 後=$Q3"; fi

exit $fail
