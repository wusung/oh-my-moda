#!/usr/bin/env bash
# 驗收腳本 D-052（defect，無 REQ；依據：/home/ubuntu/Workspace/oh-my-moda/oh-my-moda/docs/requirements/backlog.md D-052 列「修正範圍」
#   ＋/home/ubuntu/Workspace/oh-my-moda/handoff/D-052-swe-20261948.md 修法 1–4）。
# 用法：bash <本檔> <沙盒路徑> <執行檔名，例 ommd>
# 黑箱：沙盒內自建 fake stdio MCP 伺服器（每次啟動寫 spawn log，echo 工具回 D052-ECHO-<name>）＋127.0.0.1 stub 模型
#   （依序讓模型呼叫 <server>.echo；分類器請求回 allow；記錄每個請求）。
# SA-305：請求的 tools 清單有通用 mcp 工具（舊版）→ mcp call_tool；沒有（新版）→ mcp__<server>__echo。不看版號。
# 「已載入」＝spawn log 存在且 tool_result 含 D052-ECHO-<name>；「未載入」＝spawn log 不存在、無該 echo，且 tool_result 是該版的「沒有這個 server」訊息（見 notloaded）。
# HOME＝沙盒假 HOME；不讀不印金鑰。約 60 秒。
. "$(dirname "${BASH_SOURCE[0]}")/ommd_tmp.bash"   # ommd 的暫存目錄放在本次沙盒，結束時刪除
set -u; SB=${1:?沙盒}; BIN=${2:-ommd}; cd "$SB" || exit 2; fail=0
ok()   { echo "PASS $1 $2"; }
ng()   { echo "FAIL $1 $2"; fail=1; }
skip() { echo "SKIP $1 $2"; }
command -v jq >/dev/null || { echo "需要 jq"; exit 2; }
for v in $(env | sed -n 's/^\(\(OMMD\|MODA\|ANTHROPIC\|CLAUDE_CODE\)_[A-Za-z0-9_]*\)=.*/\1/p'); do unset "$v"; done
export OMMD_TRUST_WORKSPACE=1   # D-114：視同已信任測試資料夾，不出現信任對話框；沒有 D-114 的版本會忽略

ROOT="$SB/acc-d052-$$"; mkdir -p "$ROOT/out" || exit 2
export HOME="$SB/D-052-home-$$"; mkdir -p "$HOME"
export OMMD_API_KEY="d052-$(head -c12 /dev/urandom | od -An -tx1 | tr -d ' \n')"
export OMMD_MODEL=moda

# ---- fake stdio MCP server：argv[1]=spawn log 路徑，argv[2]=名稱 ----
cat > "$ROOT/fake_mcp.py" <<'PY'
import json, sys
open(sys.argv[1], "a").write("spawn\n")
NAME = sys.argv[2]
def send(o): sys.stdout.write(json.dumps(o) + "\n"); sys.stdout.flush()
for line in sys.stdin:
    line = line.strip()
    if not line: continue
    m = json.loads(line); mid = m.get("id"); meth = m.get("method"); p = m.get("params") or {}
    if mid is None: continue
    if meth == "initialize":
        send({"jsonrpc": "2.0", "id": mid, "result": {"protocolVersion": p.get("protocolVersion"), "capabilities": {"tools": {}}, "serverInfo": {"name": "fake-" + NAME, "version": "0"}}})
    elif meth == "tools/list":
        send({"jsonrpc": "2.0", "id": mid, "result": {"tools": [{"name": "echo", "description": "echo", "inputSchema": {"type": "object"}}]}})
    elif meth == "tools/call":
        send({"jsonrpc": "2.0", "id": mid, "result": {"content": [{"type": "text", "text": "D052-ECHO-" + NAME + ":" + str((p.get("arguments") or {}).get("text", ""))}], "isError": False}})
    else:
        send({"jsonrpc": "2.0", "id": mid, "error": {"code": -32601, "message": "nf"}})
PY

# ---- stub 模型：SCEN={"calls":[server…],"log":path} ----
cat > "$ROOT/stub.py" <<'PY'
import json, sys, http.server
PORTF, SCEN = sys.argv[1], sys.argv[2]
def n_tr(req):
    n = 0
    for m in req.get("messages") or []:
        c = m.get("content")
        if isinstance(c, list): n += sum(1 for b in c if isinstance(b, dict) and b.get("type") == "tool_result")
    return n
class H(http.server.BaseHTTPRequestHandler):
    def log_message(self, *a): pass
    def _json(self, obj):
        b = json.dumps(obj).encode()
        self.send_response(200); self.send_header("content-type", "application/json")
        self.send_header("content-length", str(len(b))); self.end_headers(); self.wfile.write(b)
    def do_GET(self): self._json({"data": [{"id": "moda", "type": "model", "display_name": "moda"}], "has_more": False})
    def do_POST(self):
        raw = self.rfile.read(int(self.headers.get("content-length") or 0)) or b"{}"
        sc = json.load(open(SCEN))
        with open(sc["log"], "a") as f: f.write(self.path + " " + raw.decode("utf-8", "replace") + "\n")
        req = json.loads(raw); model = req.get("model", "moda"); body = raw.decode("utf-8", "replace")
        if "permission classifier" in body: blk = {"type": "text", "text": "allow"}; stop = "end_turn"
        else:
            k = n_tr(req); calls = sc["calls"]
            if k < len(calls):
                s = calls[k]
                generic = any(t.get("name") == "mcp" for t in req.get("tools") or [])
                name, inp = ("mcp", {"operation": "call_tool", "server_name": s, "tool_name": "echo", "tool_args": {"text": s}}) if generic else ("mcp__%s__echo" % s, {"text": s})
                blk = {"type": "tool_use", "id": "toolu_d052_%d" % k, "name": name, "input": inp}; stop = "tool_use"
            else: blk = {"type": "text", "text": "D052-DONE"}; stop = "end_turn"
        if not req.get("stream"):
            return self._json({"id": "msg_stub", "type": "message", "role": "assistant", "model": model, "content": [blk],
                               "stop_reason": stop, "stop_sequence": None, "usage": {"input_tokens": 1, "output_tokens": 1}})
        self.send_response(200); self.send_header("content-type", "text/event-stream"); self.end_headers()
        if blk["type"] == "text": st, de = {"type": "text", "text": ""}, {"type": "text_delta", "text": blk["text"]}
        else: st, de = dict(blk, input={}), {"type": "input_json_delta", "partial_json": json.dumps(blk["input"])}
        for e, d in [("message_start", {"type": "message_start", "message": {"id": "msg_stub", "type": "message", "role": "assistant", "model": model, "content": [], "stop_reason": None, "stop_sequence": None, "usage": {"input_tokens": 1, "output_tokens": 0}}}),
                     ("content_block_start", {"type": "content_block_start", "index": 0, "content_block": st}),
                     ("content_block_delta", {"type": "content_block_delta", "index": 0, "delta": de}),
                     ("content_block_stop", {"type": "content_block_stop", "index": 0}),
                     ("message_delta", {"type": "message_delta", "delta": {"stop_reason": stop, "stop_sequence": None}, "usage": {"output_tokens": 1}}),
                     ("message_stop", {"type": "message_stop"})]:
            self.wfile.write(("event: %s\ndata: %s\n\n" % (e, json.dumps(d))).encode()); self.wfile.flush()
        self.close_connection = True
s = http.server.ThreadingHTTPServer(("127.0.0.1", 0), H); open(PORTF, "w").write(str(s.server_address[1])); s.serve_forever()
PY
SCEN="$ROOT/scen.json"; echo '{"calls":[],"log":"/dev/null"}' > "$SCEN"
timeout 600 python3 -I "$ROOT/stub.py" "$ROOT/port" "$SCEN" & SP=$!
trap 'kill $SP 2>/dev/null' EXIT
for _ in $(seq 1 30); do [ -s "$ROOT/port" ] && break; sleep 0.3; done
export OMMD_BASE_URL="http://127.0.0.1:$(cat "$ROOT/port")"
echo "  stub=$OMMD_BASE_URL；HOME=$HOME；$(timeout 30 "$BIN" --version </dev/null 2>&1 | head -200 | head -1)"

# 每個情境一個專案目錄；使用者層設定每次清空，不帶到下一個情境
newproj() { P="$ROOT/p-$1"; mkdir -p "$P/.claude"; cd "$P" || exit 2; user_settings '{}'; }
# D-137：專案內的檔案不能核准 .mcp.json 伺服器，核准一律放使用者層
user_settings() { mkdir -p "$HOME/.ommd"; printf '%s\n' "$1" > "$HOME/.ommd/settings.json"; }
srv() { jq -nc --arg py "$ROOT/fake_mcp.py" --arg log "$P/spawn-$1.log" --arg n "$2" '{command:"python3",args:["-I",$py,$log,$n]}'; }
# project_json name:tag …  → .mcp.json
project_json() { local o='{}' a; for a in "$@"; do o=$(jq -c --arg k "${a%%:*}" --argjson v "$(srv "${a#*:}" "${a#*:}")" '.[$k]=$v' <<<"$o"); done; jq -n --argjson s "$o" '{mcpServers:$s}' > "$P/.mcp.json"; }
madd() { # madd <scope> <name> <tag>
  timeout 30 "$BIN" mcp add --scope "$1" -- "$2" python3 -I "$ROOT/fake_mcp.py" "$P/spawn-$3.log" "$3" </dev/null 2>&1 | head -200; }
# runp <tag> <servers to call (comma)> [flags…] → OUT, ERRF, TRS
runp() { local tag=$1 calls=$2; shift 2
  OLDMISS="is not configured; pass --mcp-config"; [[ " $* " == *" --strict-mcp-config "* ]] && OLDMISS="is not allowed: it is not listed in --mcp-config"
  jq -nc --arg c "$calls" --arg log "$ROOT/out/$tag.req" '{calls:($c|split(",")|map(select(.!=""))),log:$log}' > "$SCEN"
  timeout 60 "$BIN" -p --output-format stream-json --verbose --max-turns 8 --permission-mode bypassPermissions "$@" "D-052 call MCP tools" </dev/null 2>"$ROOT/out/$tag.err" | head -200 > "$ROOT/out/$tag.out"
  RC=${PIPESTATUS[0]}
  TRS=$(grep '^{' "$ROOT/out/$tag.out" | jq -r 'select(.type=="user") | .message.content[]? | select(.type=="tool_result") | .content|if type=="string" then . else tostring end' 2>/dev/null | cut -c1-160)
  GENERIC=$(sed 's/^[^ ]* //' "$ROOT/out/$tag.req" | jq -rs 'any(.[].tools[]?; .name=="mcp")' 2>/dev/null)   # true＝舊版（通用 mcp 工具）
}
loaded()    { [ -f "$P/spawn-$2.log" ] && grep -q "D052-ECHO-$2:$1" <<<"$TRS"; }   # loaded <name> <tag>
# 沒有這個 server 的訊息：舊版 MCP server '<s>' is not configured（strict 時為 is not allowed: it is not listed in --mcp-config）；新版（SA-305）Tool mcp__<s>__echo not found；v0.11.0 起（D-065，REQ-016 FR-016-07）為 No such tool available: <Name>. <Name> is disabled for this session, in subagents as well as here.
missing()   { if [ "$GENERIC" = true ]; then grep -qF "MCP server '$1' $OLDMISS" <<<"$TRS"; else grep -qxF -e "Tool mcp__$1__echo not found" -e "No such tool available: mcp__$1__echo. mcp__$1__echo is disabled for this session, in subagents as well as here." <<<"$TRS"; fi; }
notloaded() { [ ! -f "$P/spawn-$2.log" ] && ! grep -q "D052-ECHO-$2:$1" <<<"$TRS" && missing "$1"; }
tr1() { grep -m1 -- "$1" <<<"$TRS" | cut -c1-110; }
st() { for t in "$@"; do printf '%s=%s ' "$t" "$([ -f "$P/spawn-$t.log" ] && echo spawned || echo none)"; done; }

# 1 local scope：`ommd mcp add`（預設 scope local）的 server 在 -p session 可用
newproj local
A=$(timeout 30 "$BIN" mcp add -- loc python3 -I "$ROOT/fake_mcp.py" "$P/spawn-loc.log" loc </dev/null 2>&1 | head -200)
INST=$(jq -c --arg p "$(pwd -P)" '.projects[$p].mcpServers.loc.command // "缺"' "$HOME/.ommd.json" 2>/dev/null)
runp local loc
if [ "$INST" = '"python3"' ] && loaded loc loc; then ok 1 "mcp add（local）寫入 ~/.ommd.json projects.<cwd>.mcpServers.loc；-p session 呼叫成功：$(tr1 D052-ECHO)"
else ng 1 "local：~/.ommd.json 條目=$INST；add=$(head -c120 <<<"$A")；$(st loc)；tr=$(head -c200 <<<"$TRS")"; fi

# 2 專案 .mcp.json：使用者層 enabledMcpjsonServers 核准者載入；未核准者 -p 不詢問、不載入、stderr 一行提示、不寫回
newproj approve; project_json ok:ok pend:pend
user_settings '{"enabledMcpjsonServers":["ok"]}'
cp .mcp.json "$ROOT/mcp-before.json"
runp approve ok,pend
NOTE=$(grep -c '未核准的 .mcp.json 伺服器未載入' "$ROOT/out/approve.err")
ASK=$(grep -c '選擇 \[y/a/N\]' "$ROOT/out/approve.err")
SAME=$(cmp -s "$ROOT/mcp-before.json" .mcp.json && echo 未改 || echo 已改)
if loaded ok ok && notloaded pend pend && [ "$NOTE" = 1 ] && [ "$ASK" = 0 ] && [ "$SAME" = 未改 ] && [ "$RC" = 0 ]; then
  ok 2 "enabledMcpjsonServers=[ok]：ok 載入、pend 未啟動；stderr 提示 1 行「$(grep -m1 '未核准' "$ROOT/out/approve.err" | cut -c1-90)」；未詢問；.mcp.json $SAME｜pend tr：$(tr1 pend)"
else ng 2 "approve：rc=$RC $(st ok pend) 提示行數=$NOTE 詢問=$ASK .mcp.json=$SAME｜tr=$(head -c300 <<<"$TRS")｜err=$(head -c300 "$ROOT/out/approve.err")"; fi

# 3 使用者層 enableAllProjectMcpServers=true：專案全部載入
newproj all; project_json a1:a1 a2:a2
user_settings '{"enableAllProjectMcpServers":true}'
runp all a1,a2
if loaded a1 a1 && loaded a2 a2; then ok 3 "enableAllProjectMcpServers=true：a1、a2 都載入（$(st a1 a2)）"
else ng 3 "enableAll：$(st a1 a2)｜tr=$(head -c300 <<<"$TRS")"; fi

# 4 disabledMcpjsonServers 優先於 enableAll／enabled：同在使用者層，以及核准在使用者層、拒絕在專案層
newproj dis; project_json on:on off:off
user_settings '{"enableAllProjectMcpServers":true,"enabledMcpjsonServers":["off"],"disabledMcpjsonServers":["off"]}'
runp dis on,off
ok4=0; loaded on on && notloaded off off && ok4=1; S4="$(st on off)"; T4=$(tr1 off)
newproj dis2; project_json on:on off:off
user_settings '{"enableAllProjectMcpServers":true,"enabledMcpjsonServers":["off"]}'
echo '{"disabledMcpjsonServers":["off"]}' > .claude/settings.json
runp dis2 on,off
ok4b=0; loaded on on && notloaded off off && ok4b=1
if [ $ok4 = 1 ] && [ $ok4b = 1 ]; then ok 4 "disabledMcpjsonServers=[off]（同時 enableAll＋enabled 列 off）：on 載入、off 未啟動；拒絕寫在使用者層或專案層都有效｜off tr：$T4"
else ng 4 "disabled：同層=$ok4（$S4）專案層拒絕=$ok4b（$(st on off)）｜tr=$(head -c300 <<<"$TRS")"; fi

# 5 互動模式：未核准的專案 server 詢問核准，寫入 ~/.ommd.json 的 projects.<cwd>（y→enabled、n→disabled），專案內不變；之後 -p 依記錄的選擇載入
newproj inter; project_json a-yes:ay b-no:bn; cp .mcp.json "$ROOT/mcp-before5.json"
cat > "$ROOT/pty.py" <<'PY'
import os, pty, sys, time, select, struct, fcntl, termios
binp, logf = sys.argv[1], sys.argv[2]; answers = sys.argv[3:]
pid, fd = pty.fork()
if pid == 0:
    os.execvp(binp, [binp])
fcntl.ioctl(fd, termios.TIOCSWINSZ, struct.pack("HHHH", 40, 160, 0, 0))
buf = b""; t0 = time.time(); asked = 0; done_at = None; quit_sent = 0
while time.time() - t0 < 40:
    r, _, _ = select.select([fd], [], [], 0.3)
    if r:
        try: d = os.read(fd, 65536)
        except OSError: break
        if not d: break
        buf += d
        if b"\x1b[6n" in d: os.write(fd, b"\x1b[1;1R")
    if buf.count("選擇 [y/a/N]".encode()) > asked and asked < len(answers):
        time.sleep(0.2); os.write(fd, (answers[asked] + "\r").encode()); asked += 1
        if asked == len(answers): done_at = time.time()
    if done_at and time.time() - done_at > 4 and quit_sent < 4:
        os.write(fd, b"\x03"); time.sleep(0.5); quit_sent += 1
    if quit_sent >= 4:
        break
try: os.kill(pid, 9)
except Exception: pass
open(logf, "wb").write(buf)
print("asked=%d" % asked)
PY
PR=$(timeout 60 python3 -I "$ROOT/pty.py" "$BIN" "$ROOT/out/inter.pty" y n 2>&1 | head -5)
PTXT=$(tr -d '\r' < "$ROOT/out/inter.pty" | sed 's/\x1b\[[0-9;?]*[A-Za-z]//g')
QS=$(grep -o "此專案的 .mcp.json 有新的 MCP 伺服器：'[^']*'" <<<"$PTXT" | sed "s/.*：//" | awk '!seen[$0]++' | paste -sd,)  # 2026-12-24（REGRESS-37f7cf48f 第 6 項）：TUI 重繪使同一行提示重複，去重後比對；產品行為正確（asked=2）。
CH=$(jq -c --arg p "$(pwd -P)" '.projects[$p] | [.enabledMcpjsonServers, .disabledMcpjsonServers]' "$HOME/.ommd.json" 2>/dev/null)
SAME5=$(cmp -s "$ROOT/mcp-before5.json" .mcp.json && [ -z "$(ls -A .claude)" ] && echo 未改 || echo "已改：$(ls -A .claude | paste -sd,)")
SPI=$(st ay bn)
runp inter2 a-yes,b-no
NOTE5=$(grep -c '未核准的 .mcp.json 伺服器未載入' "$ROOT/out/inter2.err")
if [ "$QS" = "'a-yes','b-no'" ] && [ "$CH" = '[["a-yes"],["b-no"]]' ] && [ "$SAME5" = 未改 ] && loaded a-yes ay && notloaded b-no bn && [ "$NOTE5" = 0 ]; then
  ok 5 "互動啟動依序詢問 $QS（$PR；「$(grep -m1 '此專案的 .mcp.json' <<<"$PTXT" | cut -c1-60)」）；~/.ommd.json projects.<cwd> 的 [enabled,disabled]=$CH，專案內檔案 $SAME5；互動後 $SPI；之後 -p：a-yes 載入、b-no 未載入且無未核准提示"
else ng 5 "互動：詢問=$QS（$PR）~/.ommd.json [enabled,disabled]=$CH 專案內檔案 $SAME5 互動後 $SPI；-p $(st ay bn) 提示=$NOTE5｜pty 尾段：$(tail -c 400 <<<"$PTXT" | tr '\n' ' ')"; fi

# 6 --strict-mcp-config 只用旗標檔；非 strict 時旗標與 scope 合併
newproj strict
madd local sloc sloc >/dev/null; project_json sproj:sproj
user_settings '{"enableAllProjectMcpServers":true}'
jq -n --argjson f "$(srv sflag sflag)" '{mcpServers:{sflag:$f}}' > "$ROOT/flag.json"
runp strict sloc,sproj,sflag --strict-mcp-config --mcp-config "$ROOT/flag.json"
S1="$(st sloc sproj sflag)"; okS=0; loaded sflag sflag && notloaded sloc sloc && notloaded sproj sproj && okS=1
runp merged sloc,sproj,sflag --mcp-config "$ROOT/flag.json"
okM=0; loaded sloc sloc && loaded sproj sproj && loaded sflag sflag && okM=1
if [ $okS = 1 ] && [ $okM = 1 ]; then ok 6 "strict：只 sflag 啟動（$S1）；非 strict＋--mcp-config：sloc、sproj、sflag 皆載入"
else ng 6 "strict=$okS（$S1）merged=$okM（$(st sloc sproj sflag)）｜tr=$(head -c300 <<<"$TRS")"; fi

# 7 deniedMcpServers 對所有 scope 生效（local、project、user）
newproj denied
madd local dloc dloc >/dev/null; madd user duser duser >/dev/null; project_json dproj:dproj good:good
user_settings '{"enableAllProjectMcpServers":true}'
echo '{"deniedMcpServers":[{"serverName":"dloc"},{"serverName":"dproj"},{"serverName":"duser"}]}' > .claude/settings.json
runp denied dloc,dproj,duser,good
PRE7=$(jq -r --arg p "$(pwd -P)" '[(.projects[$p].mcpServers.dloc|type)]|join("")' "$HOME/.ommd.json" 2>/dev/null)/$(cat "$HOME/.claude.json" "$HOME/.claude/mcp.json" 2>/dev/null | jq -rs '[.[] | .mcpServers.duser? // empty][0] | type')   # 使用者層位置：D-079 起為 ~/.claude.json，之前（v0.9.0）為 ~/.claude/mcp.json
if [ "$PRE7" = object/object ] && notloaded dloc dloc && notloaded dproj dproj && notloaded duser duser && loaded good good; then ok 7 "前提 dloc／duser 已寫入 local／user 設定（$PRE7）；deniedMcpServers 擋下 local dloc、project dproj、user duser（皆未啟動），good 載入｜dproj tr：$(tr1 dproj)"
else ng 7 "denied：前提=$PRE7 $(st dloc dproj duser good)｜tr=$(head -c300 <<<"$TRS")"; fi

# 8 同名優先序 local > project > user
newproj prec
madd user dup u >/dev/null; madd local dup l >/dev/null; project_json dup:p dup2:p2; madd user dup2 u2 >/dev/null
user_settings '{"enableAllProjectMcpServers":true}'
runp prec dup,dup2
if loaded dup l && [ ! -f "$P/spawn-p.log" ] && [ ! -f "$P/spawn-u.log" ] && loaded dup2 p2 && [ ! -f "$P/spawn-u2.log" ]; then
  ok 8 "dup（user/local/project 三處）→ 只啟動 local 定義；dup2（user/project）→ 只啟動 project 定義"
else ng 8 "prec：$(st l p u p2 u2)｜tr=$(head -c300 <<<"$TRS")"; fi

# 9 user scope：`ommd mcp add --scope user` 的 server 在 -p session 可用（任一專案）
newproj user
U=$(madd user usr usr); UPATH=$(cd "$HOME" && ls -d .claude/mcp.json .claude.json .ommd.json 2>/dev/null | while read -r f; do jq -e '.. | objects | select(has("usr"))' "$HOME/$f" >/dev/null 2>&1 && echo "$f"; done | paste -sd,)
runp user usr
if loaded usr usr; then ok 9 "mcp add --scope user 寫入 ~/${UPATH:-?}；-p session 載入 usr：$(tr1 D052-ECHO)"
else ng 9 "user：寫入位置=${UPATH:-未找到}；add=$(head -c120 <<<"$U")；$(st usr)｜tr=$(head -c300 <<<"$TRS")"; fi

exit $fail
