#!/usr/bin/env bash
# 驗收腳本 D-053（defect，無 REQ；依據：/home/ubuntu/Workspace/oh-my-moda/oh-my-moda/docs/requirements/backlog.md D-053 列「修正範圍」＋lead 技術裁決
#   ＋/home/ubuntu/Workspace/oh-my-moda/handoff/D-053-swe-20261922.md 裁決 1–5）。
# 用法：bash <本檔> <沙盒路徑> <執行檔名，例 ommd>
# 黑箱：mcp add/add-json/list/get/reset-project-choices/login；OAuth metadata 由 127.0.0.1 stub 提供（記錄每個 GET）；
#   xdg-open 以 PATH 上的假命令攔截（記錄被呼叫的 URL）。不需模型請求。HOME＝沙盒假 HOME；不讀不印金鑰。約 20 秒。
. "$(dirname "${BASH_SOURCE[0]}")/ommd_tmp.bash"   # ommd 的暫存目錄放在本次沙盒，結束時刪除
. "$(dirname "${BASH_SOURCE[0]}")/mcp_ask.bash"    # mcp_ask：啟動時實際回答 .mcp.json 核准詢問
set -u; SB=${1:?沙盒}; BIN=${2:-ommd}; cd "$SB" || exit 2; fail=0
ok()   { echo "PASS $1 $2"; }
ng()   { echo "FAIL $1 $2"; fail=1; }
skip() { echo "SKIP $1 $2"; }
command -v jq >/dev/null || { echo "需要 jq"; exit 2; }
for v in $(env | sed -n 's/^\(\(OMMD\|MODA\|ANTHROPIC\|CLAUDE_CODE\)_[A-Za-z0-9_]*\)=.*/\1/p'); do unset "$v"; done
# 版本閘：印出受測執行檔完整路徑與版本；設 QA_EXPECT_VER（例 0.9.0-rc.5）時版本不符即停止
VER=$(timeout 60 "$BIN" --version </dev/null 2>&1 | head -200 | head -1); echo "受測執行檔：$(command -v "$BIN")；$VER"
[ -z "${QA_EXPECT_VER:-}" ] || python3 -I /home/ubuntu/Workspace/oh-my-moda/scripts/py/ommd_version.py check "$QA_EXPECT_VER" <<<"$VER" || { echo "版本不符：預期 $QA_EXPECT_VER，停止"; exit 2; }

ROOT="$SB/acc-d053-$$"; mkdir -p "$ROOT/out" "$ROOT/bin" || exit 2
export HOME="$SB/D-053-home-$$"; mkdir -p "$HOME"
export OMMD_API_KEY="d053-$(head -c12 /dev/urandom | od -An -tx1 | tr -d ' \n')"
oneline() { tr '\n' ' ' | sed 's/  */ /g' | cut -c1-${1:-200}; }
newproj() { P="$ROOT/p-$1"; mkdir -p "$P"; cd "$P" || exit 2; P=$(pwd -P); }
echo "  HOME=$HOME；$(timeout 30 "$BIN" --version </dev/null 2>&1 | head -200 | head -1)"

# ---- 假 xdg-open：記錄被呼叫的 URL ----
cat > "$ROOT/bin/xdg-open" <<SH
#!/bin/sh
echo "\$1" >> "$ROOT/out/xdg-open.log"
SH
chmod +x "$ROOT/bin/xdg-open"

# ---- OAuth metadata stub：/mcp-ok 走 RFC 9728→8414；/mcp-404 全部 404 ----
cat > "$ROOT/oauth_stub.py" <<'PY'
import json, sys, http.server
PORTF, LOG = sys.argv[1], sys.argv[2]
class H(http.server.BaseHTTPRequestHandler):
    def log_message(self, *a): pass
    def _j(self, code, obj):
        b = json.dumps(obj).encode(); self.send_response(code)
        self.send_header("content-type", "application/json"); self.send_header("content-length", str(len(b)))
        self.end_headers(); self.wfile.write(b)
    def do_GET(self):
        open(LOG, "a").write("GET " + self.path + "\n")
        base = "http://127.0.0.1:%d" % self.server.server_address[1]
        if self.path == "/.well-known/oauth-protected-resource/mcp-ok":
            return self._j(200, {"resource": base + "/mcp-ok", "authorization_servers": [base + "/as1"]})
        if self.path == "/.well-known/oauth-authorization-server/as1":
            return self._j(200, {"issuer": base + "/as1", "authorization_endpoint": base + "/as1/D053-DISCOVERED-authorize",
                                 "token_endpoint": base + "/as1/token", "response_types_supported": ["code"]})
        self._j(404, {"error": "not_found"})
    def do_POST(self):
        open(LOG, "a").write("POST " + self.path + "\n"); self._j(404, {"error": "not_found"})
s = http.server.ThreadingHTTPServer(("127.0.0.1", 0), H); open(PORTF, "w").write(str(s.server_address[1])); s.serve_forever()
PY
timeout 300 python3 -I "$ROOT/oauth_stub.py" "$ROOT/port" "$ROOT/out/oauth.log" & SP=$!
trap 'kill $SP 2>/dev/null' EXIT
for _ in $(seq 1 30); do [ -s "$ROOT/port" ] && break; sleep 0.3; done
OB="http://127.0.0.1:$(cat "$ROOT/port")"

# 1 local scope 改存使用者設定的專案區（lead 裁決：~/.ommd.json projects.<cwd>.mcpServers；不寫 ./.mcp.json；不碰 ~/.claude.json；保留其他鍵；0600）
newproj local
echo '{"keepMe":{"x":1}}' > "$HOME/.ommd.json"
A1=$(timeout 30 "$BIN" mcp add --scope local loc1 -- echo hi </dev/null 2>&1 | head -200)
A2=$(timeout 30 "$BIN" mcp add loc2 -- echo hi2 </dev/null 2>&1 | head -200)   # 預設 scope
E1=$(jq -c --arg p "$P" '[.projects[$p].mcpServers.loc1.command, .projects[$p].mcpServers.loc2.command, .keepMe.x]' "$HOME/.ommd.json" 2>&1)
PERM=$(stat -c %a "$HOME/.ommd.json")
MCPJ=$([ -e "$P/.mcp.json" ] && echo 存在 || echo 不存在)
CJ=$([ -e "$HOME/.claude.json" ] && echo 存在 || echo 不存在)
L1=$(timeout 30 "$BIN" mcp list </dev/null 2>&1 | head -200 | grep -E '^loc[12] ' | oneline)
if [ "$E1" = '["echo","echo",1]' ] && [ "$PERM" = 600 ] && [ "$MCPJ" = 不存在 ] && [ "$CJ" = 不存在 ] && grep -q 'loc1 *local' <<<"$L1" && grep -q 'loc2 *local' <<<"$L1"; then
  ok 1 "add --scope local／預設 → ~/.ommd.json projects[cwd].mcpServers.{loc1,loc2}（keepMe 保留=$E1，perm=$PERM）；./.mcp.json $MCPJ；~/.claude.json $CJ；list：$L1"
else ng 1 "ommd.json=$E1 perm=$PERM .mcp.json=$MCPJ ~/.claude.json=$CJ｜add=$(oneline 160 <<<"$A1")｜list=$L1"; fi

# 2 reset-project-choices 只影響 .mcp.json 的 project server，不把 local server 改回 Pending
#   D-086 起核准不看也不寫 .mcp.json 的 approved；先在啟動詢問時核准 prj1（list 為 ✓），reset 才有東西可清。判定看 mcp list 與 local 條目本身。
timeout 30 "$BIN" mcp add --scope project prj1 -- echo p </dev/null 2>&1 | head -200 >/dev/null
export OMMD_TRUST_WORKSPACE=1 OMMD_BASE_URL=http://127.0.0.1:9 OMMD_MODEL=qa-d053
st() { timeout 30 "$BIN" mcp list </dev/null 2>&1 | head -200 | grep -E "^$1 " | oneline 120; }
locent() { jq -cS --arg p "$P" '.projects[$p].mcpServers' "$HOME/.ommd.json"; }
Q=$(mcp_ask "$BIN" prj1); PRJ0=$(st prj1); LE0=$(locent)
R=$(timeout 30 "$BIN" mcp reset-project-choices </dev/null 2>&1 | head -200)
LOCST=$(st loc1); LOC2=$(st loc2); PRJST=$(st prj1); LE1=$(locent)
if [ "$Q" = '["prj1"]' ] && grep -q '✓' <<<"$PRJ0" && grep -q Pending <<<"$PRJST" && grep -q '✓' <<<"$LOCST" && grep -q '✓' <<<"$LOC2" && [ -n "$LE0" ] && [ "$LE0" = "$LE1" ]; then
  ok 2 "啟動時核准 prj1（$PRJ0）；reset「$(oneline 70 <<<"$R")」後 list：$LOCST｜$LOC2｜$PRJST；local 條目不變"
else ng 2 "啟動詢問=$Q；reset 前 prj1=$PRJ0；reset 後 loc1=$LOCST loc2=$LOC2 prj1=$PRJST；local 條目相同=$([ "$LE0" = "$LE1" ] && echo 是 || echo 否)｜reset=$(oneline 150 <<<"$R")"; fi
unset OMMD_TRUST_WORKSPACE OMMD_BASE_URL OMMD_MODEL

# 3 .mcp.json 以 type 為準：寫入用 type（無 transport）；手寫 type 與舊 transport 都能在 list/get 讀出傳輸欄
newproj field
timeout 30 "$BIN" mcp add --scope project --transport http wh "$OB/x" </dev/null 2>&1 | head -200 >/dev/null
W=$(jq -c '.mcpServers.wh | {type, transport}' .mcp.json 2>&1)
jq '.mcpServers += {"hand-type":{"type":"http","url":"http://127.0.0.1:9/a"},"hand-legacy":{"transport":"sse","url":"http://127.0.0.1:9/b"}}' .mcp.json > m.tmp && mv m.tmp .mcp.json
L3=$(timeout 30 "$BIN" mcp list </dev/null 2>&1 | head -200)
LT=$(grep -E '^hand-type ' <<<"$L3" | awk '{print $3}'); LL=$(grep -E '^hand-legacy ' <<<"$L3" | awk '{print $3}')
GT=$(timeout 30 "$BIN" mcp get hand-type </dev/null 2>&1 | head -200 | sed -n 's/^ *傳輸：//p')
GL=$(timeout 30 "$BIN" mcp get hand-legacy </dev/null 2>&1 | head -200 | sed -n 's/^ *傳輸：//p')
if [ "$W" = '{"type":"http","transport":null}' ] && [ "$LT" = http ] && [ "$LL" = sse ] && [ "$GT" = http ] && [ "$GL" = sse ]; then
  ok 3 "add --transport http 寫入 $W；手寫 {type:http}→list=$LT get=$GT；舊 {transport:sse}→list=$LL get=$GL"
else ng 3 "寫入=$W；type:http→list='$LT' get='$GT'；transport:sse→list='$LL' get='$GL'"; fi

# 4 --no-browser 生效（只印 URL、不開瀏覽器）；未帶時開瀏覽器
newproj login
timeout 30 "$BIN" mcp add --scope project --transport http srvok "$OB/mcp-ok" </dev/null 2>&1 | head -200 >/dev/null
timeout 30 "$BIN" mcp add --scope project --transport http srv404 "$OB/mcp-404" </dev/null 2>&1 | head -200 >/dev/null
: > "$ROOT/out/oauth.log"
N1=$(PATH="$ROOT/bin:$PATH" timeout 30 "$BIN" mcp login srvok --no-browser </dev/null 2>&1 | head -200)
X1=$(cat "$ROOT/out/xdg-open.log" 2>/dev/null | wc -l)
N2=$(PATH="$ROOT/bin:$PATH" timeout 30 "$BIN" mcp login srvok </dev/null 2>&1 | head -200)
sleep 0.5; X2=$(cat "$ROOT/out/xdg-open.log" 2>/dev/null | wc -l); XURL=$(tail -1 "$ROOT/out/xdg-open.log" 2>/dev/null)
U1=$(sed -n 's/^授權 URL：//p' <<<"$N1" | head -1)
if [ -n "$U1" ] && [ "$X1" = 0 ] && [ "$X2" = 1 ] && [ "$XURL" = "$(sed -n 's/^授權 URL：//p' <<<"$N2" | head -1)" ]; then
  ok 4 "--no-browser：印授權 URL、xdg-open 呼叫 0 次；未帶：xdg-open 呼叫 1 次，參數＝授權 URL（$(grep -m1 已嘗試 <<<"$N2" | cut -c1-40)…）"
else ng 4 "--no-browser xdg-open 次數=$X1 URL='$U1'；未帶 次數=$X2 參數='$XURL'｜out=$(oneline 200 <<<"$N2")"; fi

# 5 OAuth 走 metadata discovery（RFC 9728→8414）；discovery 失敗才退回 <server>/oauth/authorize 並註明
GETS=$(grep '^GET /.well-known' "$ROOT/out/oauth.log" | sort -u | oneline 300)
N3=$(PATH="$ROOT/bin:$PATH" timeout 30 "$BIN" mcp login srv404 --no-browser </dev/null 2>&1 | head -200)
U3=$(sed -n 's/^授權 URL：//p' <<<"$N3" | head -1); NOTE3=$(grep -m1 'discovery 失敗' <<<"$N3" | cut -c1-120)
if [[ "$U1" == "$OB/as1/D053-DISCOVERED-authorize?"* ]] && grep -q 'oauth-protected-resource/mcp-ok' <<<"$GETS" && grep -q 'oauth-authorization-server/as1' <<<"$GETS" \
   && [[ "$U3" == "$OB/mcp-404/oauth/authorize?"* ]] && [ -n "$NOTE3" ]; then
  ok 5 "stub GET：$GETS；授權 URL 取自 authorization_endpoint：${U1%%\?*}；404 伺服器退回 ${U3%%\?*}，stderr「$NOTE3」"
else ng 5 "成功案例 URL='$U1'；GET=$GETS｜404 案例 URL='$U3' 註明='$NOTE3'"; fi

# 6 websocket（REQ-066 FR-066-04、AC-066-04(a)～(d)；D-087 PR #1068 合入後 add-json 接受 "ws"，"websocket" 與 --transport ws 仍拒絕）
newproj ws
inall() { jq -e --arg n "$1" '[.. | objects | select(has($n))] | length > 0' "$HOME/.ommd.json" .mcp.json 2>/dev/null | grep -q true && echo 有 || echo 無; }
aj() { local n=$1 j=$2; timeout 30 "$BIN" mcp add-json "$n" "$j" </dev/null > "$ROOT/out/aj-$n.txt" 2>&1; RC=$?; MSG=$(head -200 "$ROOT/out/aj-$n.txt" | oneline 260); INCFG=$(inall "$n"); }
timeout 30 "$BIN" mcp add --transport ws w1 ws://127.0.0.1:9/x </dev/null > "$ROOT/out/ws1.txt" 2>&1; C1=$?; R1=$(head -200 "$ROOT/out/ws1.txt")
timeout 30 "$BIN" mcp add w2 wss://127.0.0.1:9/x </dev/null > "$ROOT/out/ws2.txt" 2>&1; C2=$?
if [ "$C1" != 0 ] && [ "$C2" != 0 ] && grep -q 'stdio、sse、http' <<<"$R1" && [ "$(inall w1)$(inall w2)" = 無無 ]; then
  ok 6 "mcp add --transport ws rc=$C1、add wss:// rc=$C2，皆未寫入設定（「$(oneline 90 <<<"$R1")」）"
else ng 6 "mcp add --transport ws rc=$C1、add wss:// rc=$C2；設定含 w1=$(inall w1) w2=$(inall w2)"; fi
# (a) websocket：exit 1、設定沒有 bad（a1）；訊息含 unknown "type" 與 "ws"（a2）
aj bad '{"type":"websocket","url":"wss://example.invalid/mcp"}'
{ [ "$RC" = 1 ] && [ "$INCFG" = 無 ]; } && ok 6a1 "add-json websocket rc=1、設定沒有 bad" || ng 6a1 "add-json websocket rc=$RC、設定含 bad=$INCFG"
{ grep -qF 'unknown "type"' <<<"$MSG" && grep -qF '"ws"' <<<"$MSG"; } && ok 6a2 "訊息含 unknown \"type\" 與 \"ws\"：$MSG" || ng 6a2 "訊息缺 unknown \"type\" 或 \"ws\"，實際：$MSG"
# (b) REQ-066 AC-066-04(b)（D-087 合入後）：exit 0 並註冊（b1）；mcp list 顯示 ws（大小寫不拘）（b2）。對照＝(a) 的 "websocket" 同一指令被拒絕且不寫入
aj ws1 '{"type":"ws","url":"wss://example.invalid/mcp"}'
{ [ "$RC" = 0 ] && [ "$INCFG" = 有 ]; } && ok 6b1 "add-json ws rc=0、設定有 ws1" || ng 6b1 "add-json ws rc=$RC、設定含 ws1=$INCFG：$MSG"
LW=$(timeout 30 "$BIN" mcp list </dev/null 2>&1 | head -200 | grep -E '^ws1 ' | oneline 160)
grep -qiw ws <<<"$LW" && ok 6b2 "mcp list 顯示 ws：$LW" || ng 6b2 "mcp list 沒有顯示 ws1 為 ws：'$LW'"
# (c) stdin
echo '{"command":"true"}' | timeout 30 "$BIN" mcp add-json piped - > "$ROOT/out/aj-piped.txt" 2>&1; RC=${PIPESTATUS[1]}
LP=$(timeout 30 "$BIN" mcp list </dev/null 2>&1 | head -200 | grep -E '^piped ' | oneline 100)
{ [ "$RC" = 0 ] && [ "$(inall piped)" = 有 ] && [ -n "$LP" ]; } && ok 6c "stdin 註冊 rc=0；list：$LP" || ng 6c "stdin rc=$RC 設定含=$(inall piped) list=$LP｜$(oneline 160 <"$ROOT/out/aj-piped.txt")"
# (d) http／streamable-http／sse
R6D=""; B6D=0
for t in http streamable-http sse; do n="d-$t"; aj "$n" "{\"type\":\"$t\",\"url\":\"http://127.0.0.1:9/mcp\"}"
  G=$(timeout 30 "$BIN" mcp get "$n" </dev/null 2>&1 | head -200 | sed -n 's/^ *傳輸：//p'); w=${t#streamable-}
  R6D="$R6D $t：rc=$RC 設定=$INCFG get 傳輸=$G；"; { [ "$RC" = 0 ] && [ "$INCFG" = 有 ] && [ "$G" = "$w" ]; } || B6D=1; done
[ $B6D = 0 ] && ok 6d "$R6D" || ng 6d "$R6D"

# 觀察（非本單 AC，lead 裁決 user scope 位置不在 D-053）：user scope 寫入位置
newproj user
timeout 30 "$BIN" mcp add --scope user usr -- echo u </dev/null 2>&1 | head -200 >/dev/null
UW=$(for f in .claude/mcp.json .claude.json .ommd.json; do jq -e '.. | objects | select(has("usr"))' "$HOME/$f" >/dev/null 2>&1 && echo "~/$f"; done | paste -sd,)
echo "INFO user scope：mcp add --scope user 寫入 ${UW:-未找到}；~/.claude.json $([ -e "$HOME/.claude.json" ] && echo 存在 || echo 不存在)；-s 短旗標：$(timeout 30 "$BIN" mcp add -s user u2 -- echo u </dev/null 2>&1 | head -200 | head -1 | cut -c1-80)"

exit $fail
