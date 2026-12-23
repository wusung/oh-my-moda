#!/usr/bin/env bash
# 驗收腳本 SA-016（REQ：/home/ubuntu/Workspace/oh-my-moda/oh-my-moda/docs/requirements/sa/REQ-016-debug.md）。用法：bash <本檔> <沙盒> <執行檔名，例 ommd>
# v0.9.0-rc.2 重驗（部署 b2581e467；handoff RC1-v0.9.0-accept-qa.md／RC2-v0.9.0-accept-qa.md）：舊版只看「是否 unexpected argument」＋grep "test" 的判法作廢，改行為驗證——
#   假 HOME＝$SB/SA-016-home（settings 內設 hooks），--mcp-config 給一個 MCP server；模型請求送 127.0.0.1 stub（Anthropic SSE，隨機假金鑰，記錄 POST 數）；
#   以 `[DEBUG] [<類別>]` 行的類別集合判定過濾器是否生效；--debug-file 寫沙盒內檔案（不用 /tmp）。
# 輸出：每條 AC 印 PASS／FAIL／INFO；exit＝有 FAIL 則 1。
. "$(dirname "${BASH_SOURCE[0]}")/ommd_tmp.bash"   # ommd 的暫存目錄放在本次沙盒，結束時刪除
set -u; SB=${1:?沙盒}; BIN=${2:-ommd}; cd "$SB" || exit 2; fail=0
ok()   { echo "PASS $1 $2"; }
ng()   { echo "FAIL $1 $2"; fail=1; }
info() { echo "INFO $1 $2"; }
for v in $(env | sed -n 's/^\(\(OMMD\|MODA\|ANTHROPIC\|CLAUDE_CODE\)_[A-Za-z0-9_]*\)=.*/\1/p'); do unset "$v"; done
export OMMD_TRUST_WORKSPACE=1   # D-114：視同已信任測試資料夾，不出現信任對話框；沒有 D-114 的版本會忽略
export OMMD_MODEL=moda   # D-064 後未設模型不送請求；stub /v1/models 回 moda

export HOME="$SB/SA-016-home"; ROOT="$SB/acc-sa016-$(date +%Y%m%d-%H%M%S)-$$"
mkdir -p "$HOME/.ommd" "$ROOT/proj" "$ROOT/out" "$ROOT/req" "$ROOT/tools" || exit 2
cd "$ROOT/proj" || exit 2
cat > "$HOME/.ommd/settings.json" <<'JSON'
{"hooks":{"UserPromptSubmit":[{"hooks":[{"type":"command","command":"true"}]}],"PreToolUse":[{"matcher":"Bash","hooks":[{"type":"command","command":"true"}]}]}}
JSON
printf '%s\n' '{"mcpServers":{"qa016srv":{"command":"/bin/false","args":[]}}}' > "$ROOT/mcp.json"
export OMMD_API_KEY="sa016-$(head -c12 /dev/urandom | od -An -tx1 | tr -d ' \n')"
OUT="$ROOT/out"; REQD="$ROOT/req"

cat > "$ROOT/tools/stub.py" <<'PY'
import json, os, sys, http.server, itertools
PORTF, REQD = sys.argv[1], sys.argv[2]
cnt = itertools.count(1)
REPLY = "STUB-REPLY-SA016"
class H(http.server.BaseHTTPRequestHandler):
    def log_message(self, *a): pass
    def _json(self, code, obj):
        b = json.dumps(obj).encode()
        self.send_response(code); self.send_header("content-type", "application/json")
        self.send_header("content-length", str(len(b))); self.end_headers(); self.wfile.write(b)
    def do_GET(self):
        self._json(200, {"data": [{"id": "moda", "type": "model", "display_name": "moda"}], "has_more": False})
    def do_POST(self):
        body = self.rfile.read(int(self.headers.get("content-length") or 0))
        with open(os.path.join(REQD, "%03d.json" % next(cnt)), "wb") as f: f.write(body)
        try: req = json.loads(body or b"{}")
        except Exception: req = {}
        model = req.get("model", "moda"); usage = {"input_tokens": 3, "output_tokens": 4}
        if not req.get("stream"):
            return self._json(200, {"id": "msg_stub", "type": "message", "role": "assistant", "model": model,
                                    "content": [{"type": "text", "text": REPLY}], "stop_reason": "end_turn", "stop_sequence": None, "usage": usage})
        self.send_response(200); self.send_header("content-type", "text/event-stream"); self.end_headers()
        ev = [("message_start", {"type": "message_start", "message": {"id": "msg_stub", "type": "message", "role": "assistant", "model": model, "content": [], "stop_reason": None, "stop_sequence": None, "usage": {"input_tokens": 3, "output_tokens": 0}}}),
              ("content_block_start", {"type": "content_block_start", "index": 0, "content_block": {"type": "text", "text": ""}}),
              ("content_block_delta", {"type": "content_block_delta", "index": 0, "delta": {"type": "text_delta", "text": REPLY}}),
              ("content_block_stop", {"type": "content_block_stop", "index": 0}),
              ("message_delta", {"type": "message_delta", "delta": {"stop_reason": "end_turn", "stop_sequence": None}, "usage": {"output_tokens": 4}}),
              ("message_stop", {"type": "message_stop"})]
        for e, d in ev:
            self.wfile.write(("event: %s\ndata: %s\n\n" % (e, json.dumps(d))).encode()); self.wfile.flush()
        self.close_connection = True
s = http.server.ThreadingHTTPServer(("127.0.0.1", 0), H)
open(PORTF, "w").write(str(s.server_address[1])); s.serve_forever()
PY
# PTY 驅動（取自 SA-203.sh）：STEPS JSON（send／wait／sleep），160x40，回應 CPR；輸出去 ANSI
cat > "$ROOT/tools/pty.py" <<'PY'
import fcntl, json, os, pty, re, select, struct, subprocess, sys, termios, time
tmo, argv = sys.argv[1], sys.argv[2:]
m, s = pty.openpty()
fcntl.ioctl(s, termios.TIOCSWINSZ, struct.pack("HHHH", 40, 160, 0, 0))
env = dict(os.environ, TERM="xterm-256color", COLUMNS="160", LINES="40")
p = subprocess.Popen(["timeout", tmo] + argv, stdin=s, stdout=s, stderr=s, close_fds=True, env=env, start_new_session=True)
os.close(s); fcntl.fcntl(m, fcntl.F_SETFL, os.O_NONBLOCK)
out = bytearray(); CAP = 1 << 20
def pump(dt):
    end = time.time() + dt
    while time.time() < end and len(out) < CAP:
        r, _, _ = select.select([m], [], [], 0.1)
        if r:
            try: d = os.read(m, 65536)
            except OSError: return False
            if not d: return False
            out.extend(d)
            if b"\x1b[6n" in d: os.write(m, b"\x1b[1;1R")
        if p.poll() is not None: return False
    return True
def clean(b): return re.sub(r"\x1b\[[0-9;?]*[A-Za-z]|\x1b\][^\x07]*\x07|\x1b[()][A-Z0-9]|\x1b[=>78]", "", b.decode("utf-8", "replace"))
for st in json.loads(os.environ["STEPS"]):
    if "send" in st: os.write(m, st["send"].encode()); out.extend(("\n<<SEND %r>>\n" % st["send"]).encode())
    elif "sleep" in st: pump(st["sleep"])
    elif "wait" in st:
        start = len(out); end = time.time() + st.get("t", 10); hit = False
        while time.time() < end:
            if not pump(0.3): break
            if re.search(st["wait"], clean(bytes(out[start:]))): hit = True; break
        out.extend(("\n<<WAIT %r %s>>\n" % (st["wait"], "HIT" if hit else "MISS")).encode())
pump(1)
try: os.killpg(p.pid, 15); p.wait(timeout=5)
except Exception:
    try: os.killpg(p.pid, 9)
    except Exception: pass
sys.stdout.write(clean(bytes(out[:CAP]))); print("\n<<RC %s>>" % p.returncode)
PY
timeout 400 python3 -I "$ROOT/tools/stub.py" "$ROOT/port" "$REQD" & SP=$!
trap 'kill $SP 2>/dev/null' EXIT
for _ in $(seq 1 30); do [ -s "$ROOT/port" ] && break; sleep 0.2; done
[ -s "$ROOT/port" ] || { echo "stub 啟動失敗"; exit 2; }
export OMMD_BASE_URL="http://127.0.0.1:$(cat "$ROOT/port")"
echo "  stub=$OMMD_BASE_URL；假 HOME=$HOME；cwd=$PWD；$(timeout 30 "$BIN" --version </dev/null 2>&1 | head -200 | head -1)"

# run <tag> <ommd 參數…>：stdout→$OUT/<tag>.out、stderr→$OUT/<tag>.err；RC、NREQ（POST 數）、CATS（[DEBUG] 行類別集合，stdout+stderr）
run() { local tag=$1; shift
  rm -f "$REQD"/*.json
  timeout 60 "$BIN" "$@" </dev/null 2> >(head -2000 > "$OUT/$tag.err") | head -200 > "$OUT/$tag.out"
  RC=${PIPESTATUS[0]}; sleep 0.3
  NREQ=$(ls "$REQD"/*.json 2>/dev/null | wc -l)
  CATS=$(cats "$OUT/$tag.out" "$OUT/$tag.err")
  echo "    [$tag] $BIN $* ；rc=$RC POST=$NREQ；DEBUG 類別={$CATS}；DEBUG 行 stderr=$(grep -c '\[DEBUG\]' "$OUT/$tag.err") stdout=$(grep -c '\[DEBUG\]' "$OUT/$tag.out")；stdout「$(head -c 120 "$OUT/$tag.out" | tr '\n' ' ')」"
  grep '\[DEBUG\]' "$OUT/$tag.err" | head -4 | cut -c1-200 | sed 's/^/        /'
}
cats() { cat "$@" 2>/dev/null | sed -n 's/.*\[DEBUG\] \[\([^]]*\)\].*/\1/p' | sort -u | paste -sd, -; }
has() { tr ',' '\n' <<<"$1" | grep -qx "$2"; }
MCP=(--mcp-config "$ROOT/mcp.json")

# 0 對照：無 --debug 時不應有 [DEBUG] 行
run 0-base "${MCP[@]}" --print "test"
B_DBG=$(cat "$OUT/0-base.out" "$OUT/0-base.err" | grep -c '\[DEBUG\]')
info 0 "對照 無 --debug：rc=$RC、DEBUG 行=$B_DBG"

# 1 AC-016-01：--debug --print "test" 啟用偵錯並顯示額外資訊；另驗 -d 短旗標
run 1 --debug "${MCP[@]}" --print "test"; R1=$RC; C1=$CATS
run 1d -d "${MCP[@]}" --print "test"; R1D=$RC; C1D=$CATS
if [ "$R1" -eq 0 ] && grep -q STUB-REPLY-SA016 "$OUT/1.out" && [ -n "$C1" ] && [ "$B_DBG" -eq 0 ] && [ "$R1D" -eq 0 ] && [ -n "$C1D" ]; then
  ok 1 "--debug：exit 0、回覆正常、stderr 出現 [DEBUG] 行，類別={$C1}（無 --debug 時 0 行）；-d：exit 0、類別={$C1D}"
else ng 1 "--debug rc=$R1 類別={$C1}；-d rc=$R1D 類別={$C1D}；對照 DEBUG 行=$B_DBG"; fi

# 2 AC-016-02：--debug=hooks,mcp 只顯示 hooks、mcp
run 2 --debug=hooks,mcp "${MCP[@]}" --print "test"; C2=$CATS
OTHER2=$(tr ',' '\n' <<<"$C2" | grep -vx -e hooks -e mcp -e '' | paste -sd, -)
if [ "$RC" -eq 0 ] && [ -n "$C2" ] && [ -z "$OTHER2" ] && { has "$C2" hooks || has "$C2" mcp; }; then
  ok 2 "--debug=hooks,mcp：exit 0、DEBUG 類別={$C2}（--debug 全開時={$C1}），無其他類別"
else ng 2 "--debug=hooks,mcp：rc=$RC 類別={$C2}，非 hooks/mcp 類別={$OTHER2}"; fi

# 3 AC-016-03：--debug='!hooks,!mcp' 排除 hooks、mcp
run 3 '--debug=!hooks,!mcp' "${MCP[@]}" --print "test"; C3=$CATS
if [ "$RC" -eq 0 ] && [ -n "$C3" ] && ! has "$C3" hooks && ! has "$C3" mcp && has "$C1" hooks; then
  ok 3 "--debug='!hooks,!mcp'：exit 0、DEBUG 類別={$C3}，不含 hooks/mcp（全開時含 hooks，故排除確實生效）"
else ng 3 "--debug='!hooks,!mcp'：rc=$RC 類別={$C3}（全開={$C1}）"; fi
# 3b NFR-016-03 對照：混用包含與排除→警告（記錄）
run 3b '--debug=hooks,!mcp' "${MCP[@]}" --print "test"
info 3b "混用 hooks,!mcp：rc=$RC，警告「$(grep -i 'warning' "$OUT/3b.err" | head -1 | cut -c1-160)」，類別={$CATS}"

# 4 AC-016-04：--debug-file <path> 寫入偵錯日誌
DL="$ROOT/dbg/debug.log"
run 4 --debug-file "$DL" "${MCP[@]}" --print "test"; R4=$RC
FC=$(cats "$DL"); FL=$( [ -f "$DL" ] && grep -c '\[DEBUG\]' "$DL" || echo 0)
if [ "$R4" -eq 0 ] && [ -s "$DL" ] && [ "$FL" -ge 1 ] && grep -q STUB-REPLY-SA016 "$OUT/4.out"; then
  ok 4 "--debug-file：exit 0、$DL 建立，含 $FL 行 [DEBUG]（類別={$FC}）；stdout 回覆正常；終端 DEBUG 行=$(cat "$OUT/4.out" "$OUT/4.err" | grep -c '\[DEBUG\]')"
  head -3 "$DL" | cut -c1-200 | sed 's/^/        /'
else ng 4 "--debug-file：rc=$R4、檔案存在=$([ -f "$DL" ] && echo y || echo n)、DEBUG 行=$FL"; fi

# 5 AC-016-05：只給 --debug-file（無 --debug）即隱式啟用偵錯模式（全部類別、/debug 顯示 enabled）
run 5 --debug-file "$ROOT/dbg/implicit.log" --print "/debug"
FC5=$(cats "$ROOT/dbg/implicit.log")
if [ "$RC" -eq 0 ] && grep -q 'Debug mode: enabled' "$OUT/5.out" && grep -qF "$ROOT/dbg/implicit.log" "$OUT/5.out" && [ -n "$FC" ] && has "$FC" startup && has "$FC" hooks; then
  ok 5 "未給 --debug：AC-04 日誌含 startup＋hooks 類別（={$FC}，即全類別啟用）；--debug-file + -p /debug 顯示「$(tr '\n' ' ' < "$OUT/5.out" | cut -c1-160)」"
else ng 5 "隱式啟用：rc=$RC、AC-04 類別={$FC}、/debug 輸出「$(tr '\n' ' ' < "$OUT/5.out" | cut -c1-160)」"; fi

# 6 AC-016-06：提供指令顯示偵錯狀態與過濾器（-p "/debug" 不送模型；互動 /debug）
run 6a --print "/debug"; R6A=$RC; N6A=$NREQ; O6A=$(tr '\n' ' ' < "$OUT/6a.out" | cut -c1-160)
run 6b --debug=hooks,mcp --print "/debug"; R6B=$RC; N6B=$NREQ; O6B=$(tr '\n' ' ' < "$OUT/6b.out" | cut -c1-160)
run 6c '--debug=!hooks' --print "/debug"; O6C=$(tr '\n' ' ' < "$OUT/6c.out" | cut -c1-160)
STEPS='[{"wait":"[>❯] ","t":25},{"sleep":2},{"send":"/debug"},{"sleep":0.5},{"send":"\r"},{"wait":"Debug mode","t":15},{"sleep":1},{"send":"/exit"},{"sleep":0.5},{"send":"\r"},{"sleep":2}]'
(STEPS="$STEPS" timeout 90 python3 -I "$ROOT/tools/pty.py" 60 "$BIN" '--debug=hooks,mcp' --debug-file "$ROOT/dbg/pty.log" | head -c 1000000 > "$OUT/6pty.txt")
PTYL=$(grep -A3 'Debug mode' "$OUT/6pty.txt" | grep -v '<<' | tr -s ' \n' ' ' | cut -c1-200)
echo "    [6pty] 互動 /debug 畫面：「$PTYL」"
if [ "$R6A" -eq 0 ] && grep -q 'Debug mode: disabled' "$OUT/6a.out" && [ "$N6A" -eq 0 ] \
   && [ "$R6B" -eq 0 ] && grep -q 'Debug mode: enabled' "$OUT/6b.out" && grep -q 'Filter: only hooks, mcp' "$OUT/6b.out" && [ "$N6B" -eq 0 ] \
   && grep -q 'all except hooks' "$OUT/6c.out" && grep -q 'Filter: only hooks, mcp' "$OUT/6pty.txt"; then
  ok 6 "-p /debug（POST=0）：無旗標「$O6A」；--debug=hooks,mcp「$O6B」；--debug=!hooks「$O6C」；互動 PTY /debug 同樣顯示 Filter: only hooks, mcp"
else ng 6 "-p /debug：「$O6A」(POST=$N6A)；hooks,mcp「$O6B」(POST=$N6B)；!hooks「$O6C」；PTY「$PTYL」"; fi

exit $fail
