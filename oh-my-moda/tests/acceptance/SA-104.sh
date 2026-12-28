#!/usr/bin/env bash
# 驗收腳本 SA-104（REQ：/home/ubuntu/Workspace/oh-my-moda/oh-my-moda/docs/requirements/sa/REQ-104-background-session-commands.md）。用法：bash <本檔> <沙盒路徑> <執行檔名，例 ommd>
# 重驗版（Redo PR #481 背景會話改真實程序；v0.9.0-rc.2）：以 `--bg` 建立真實背景會話（不需真模型），模型請求只打 127.0.0.1 stub
# （隨機假金鑰；OMMD_MODEL=qa-sa104；最後一則 user 訊息含 SA104-SLOW 時延遲 90 秒，讓背景程序維持執行中），stub 記錄每個請求的 messages。
# attach 以 python PTY（160x40、回 CPR）實操。HOME＝沙盒隔離 HOME。約 60～90 秒。
. "$(dirname "${BASH_SOURCE[0]}")/ommd_tmp.bash"   # ommd 的暫存目錄放在本次沙盒，結束時刪除
set -u; SB=${1:?沙盒}; BIN=${2:-ommd}; cd "$SB" || exit 2; fail=0
ok()   { echo "PASS $1 $2"; }
ng()   { echo "FAIL $1 $2"; fail=1; }
skip() { echo "SKIP $1 $2"; }
command -v jq >/dev/null || { echo "需要 jq"; exit 2; }
for v in $(env | sed -n 's/^\(\(OMMD\|MODA\|ANTHROPIC\|CLAUDE_CODE\)_[A-Za-z0-9_]*\)=.*/\1/p'); do unset "$v"; done
export OMMD_TRUST_WORKSPACE=1   # D-114：視同已信任測試資料夾，不出現信任對話框；沒有 D-114 的版本會忽略
export HOME="$SB/SA-104-home"; mkdir -p "$HOME"
ROOT="$SB/acc-sa104-$$"; mkdir -p "$ROOT/proj" || exit 2
export OMMD_API_KEY="sa104-$(head -c12 /dev/urandom | od -An -tx1 | tr -d ' \n')"
export OMMD_MODEL=qa-sa104
BGDIR="$HOME/.moda/background-sessions"

cat > "$ROOT/stub.py" <<'PY'
import json, sys, time, http.server
PORTF, LOG = sys.argv[1], sys.argv[2]
n = [0]
def last_user(msgs):
    for m in reversed(msgs or []):
        if m.get("role") == "user":
            c = m.get("content")
            return c if isinstance(c, str) else json.dumps(c)
    return ""
class H(http.server.BaseHTTPRequestHandler):
    def log_message(self, *a): pass
    def _json(self, obj):
        b = json.dumps(obj).encode()
        self.send_response(200); self.send_header("content-type", "application/json")
        self.send_header("content-length", str(len(b))); self.end_headers(); self.wfile.write(b)
    def do_GET(self): self._json({"data": [{"id": "qa-sa104", "type": "model", "display_name": "qa-sa104"}], "has_more": False})
    def do_POST(self):
        req = json.loads(self.rfile.read(int(self.headers.get("content-length") or 0)) or b"{}")
        n[0] += 1; k = n[0]
        with open(LOG, "a") as f: f.write(json.dumps({"n": k, "path": self.path, "stream": bool(req.get("stream")), "messages": req.get("messages")}) + "\n")
        if "SA104-SLOW" in last_user(req.get("messages")): time.sleep(90)
        model = req.get("model", "qa-sa104"); txt = "SA104-REPLY-%d" % k
        if not req.get("stream"):
            return self._json({"id": "msg_stub", "type": "message", "role": "assistant", "model": model,
                               "content": [{"type": "text", "text": txt}], "stop_reason": "end_turn", "stop_sequence": None,
                               "usage": {"input_tokens": 1, "output_tokens": 1}})
        self.send_response(200); self.send_header("content-type", "text/event-stream"); self.end_headers()
        for e, d in [("message_start", {"type": "message_start", "message": {"id": "msg_stub", "type": "message", "role": "assistant", "model": model, "content": [], "stop_reason": None, "stop_sequence": None, "usage": {"input_tokens": 1, "output_tokens": 0}}}),
                     ("content_block_start", {"type": "content_block_start", "index": 0, "content_block": {"type": "text", "text": ""}}),
                     ("content_block_delta", {"type": "content_block_delta", "index": 0, "delta": {"type": "text_delta", "text": txt}}),
                     ("content_block_stop", {"type": "content_block_stop", "index": 0}),
                     ("message_delta", {"type": "message_delta", "delta": {"stop_reason": "end_turn", "stop_sequence": None}, "usage": {"output_tokens": 1}}),
                     ("message_stop", {"type": "message_stop"})]:
            self.wfile.write(("event: %s\ndata: %s\n\n" % (e, json.dumps(d))).encode()); self.wfile.flush()
        self.close_connection = True
s = http.server.ThreadingHTTPServer(("127.0.0.1", 0), H); open(PORTF, "w").write(str(s.server_address[1])); s.serve_forever()
PY

# PTY 驅動：用法 STEPS='[...]' python3 -I pty.py <總秒數> <bin> [args...]；步驟 {"wait":str,"t":秒}|{"send":str}|{"sleep":秒}|{"waitlog":str,"t":秒}
cat > "$ROOT/pty.py" <<'PY'
import fcntl, json, os, pty, re, select, struct, subprocess, sys, termios, time
LIM = float(sys.argv[1]); argv = sys.argv[2:]; LOG = os.environ.get("REQLOG", "")
m, s = pty.openpty(); fcntl.ioctl(s, termios.TIOCSWINSZ, struct.pack("HHHH", 40, 160, 0, 0))
p = subprocess.Popen(argv, stdin=s, stdout=s, stderr=s, start_new_session=True); os.close(s)
out = bytearray(); t0 = time.time()
def clean(b): return re.sub(r"\x1b\[[0-9;?]*[A-Za-z]|\x1b\][^\x07]*\x07|\x1b[()][A-Z0-9]|\x1b[=>78]", "", b.decode("utf-8", "replace"))
def pump(dt):
    end = time.time() + dt
    while time.time() < end and time.time() - t0 < LIM:
        r, _, _ = select.select([m], [], [], 0.05)
        if r:
            try: d = os.read(m, 65536)
            except OSError: return
            if not d: return
            out.extend(d)
            if b"\x1b[6n" in d: os.write(m, b"\x1b[1;1R")
for st in json.loads(os.environ["STEPS"]):
    if "wait" in st:
        end = time.time() + st.get("t", 10)
        while time.time() < end and st["wait"] not in clean(bytes(out)): pump(0.2)
    elif "waitlog" in st:
        end = time.time() + st.get("t", 10)
        while time.time() < end and not (LOG and st["waitlog"] in open(LOG).read()): pump(0.2)
    elif "send" in st:
        os.write(m, st["send"].encode()); out.extend(("\n<<SEND %r>>\n" % st["send"]).encode())
    elif "sleep" in st: pump(st["sleep"])
pump(1)
try: os.killpg(p.pid, 9)
except Exception: pass
sys.stdout.write(clean(bytes(out)))
PY

LOG="$ROOT/req.log"; : > "$LOG"
timeout 400 python3 -I "$ROOT/stub.py" "$ROOT/port" "$LOG" & SP=$!
cleanup() {
  # 收尾：停止本腳本建立的所有背景會話（只動假 HOME 下的紀錄），再關 stub
  for f in "$BGDIR"/*.json; do [ -f "$f" ] || continue; sid=$(jq -r .short_id "$f"); (cd "$ROOT/proj" && timeout 15 "$BIN" stop "$sid" </dev/null >/dev/null 2>&1); done
  kill $SP 2>/dev/null
}
trap cleanup EXIT
for _ in $(seq 1 20); do [ -s "$ROOT/port" ] && break; sleep 0.3; done
export OMMD_BASE_URL="http://127.0.0.1:$(cat "$ROOT/port")"
cd "$ROOT/proj" || exit 2
echo "  stub=$OMMD_BASE_URL；HOME=$HOME；$(timeout 20 "$BIN" --version </dev/null 2>&1 | head -1)"

# 啟動背景會話：bg <標籤> <名稱> <prompt>；印出 short id（--bg 於 stderr 印 short id）
bg() { (timeout 30 "$BIN" --bg --name "$2" "$3" </dev/null >"$ROOT/$1.out" 2>"$ROOT/$1.err"); sed -n 's/^backgrounded · \([0-9a-f]\{8\}\).*/\1/p' "$ROOT/$1.out" | head -1; }
rec() { ls "$BGDIR"/*.json 2>/dev/null | while read -r f; do [ "$(jq -r .short_id "$f")" = "$1" ] && echo "$f"; done | head -1; }
field() { local f; f=$(rec "$1"); [ -n "$f" ] && jq -r ".$2 // empty" "$f"; }
agents() { timeout 20 "$BIN" agents </dev/null 2>&1 | head -200; }
agline() { agents | grep -m1 "ID: $1"; }
wait_status() { for _ in $(seq 1 ${3:-60}); do agline "$1" | grep -q "Status: $2" && return 0; sleep 0.5; done; return 1; }

# 0 前置：無會話時 agents 輸出
a0=$(agents); echo "  agents（初始）：$(head -1 <<<"$a0")"

# 1 AC-104-01：agents 列出所有背景會話（ID、名稱、狀態）
F=$(bg fast qa104fast "SA104-FAST-PROMPT"); echo "  --bg fast：stdout=$(head -c 120 "$ROOT/fast.out" | tr '\n' '|')；stderr=$(tr '\n' '|' <"$ROOT/fast.err" | cut -c1-120)；short id=${F:-無}"
S=$(bg slow qa104slow "SA104-SLOW-PROMPT"); echo "  --bg slow：short id=${S:-無}"
wait_status "$F" exited 60; sleep 1
A1=$(agents); printf '%s\n' "$A1" | sed 's/^/    | /'
if [ -n "$F" ] && [ -n "$S" ] && grep -q "ID: $F  Name: Some(\"qa104fast\")  Status: exited" <<<"$A1" && grep -q "ID: $S  Name: Some(\"qa104slow\")  Status: running  PID: [0-9]" <<<"$A1"; then
  ok 1 "agents 列出 2 筆真實背景會話：$F qa104fast exited、$S qa104slow running（含 PID）"
else ng 1 "agents 未正確列出背景會話（fast=$F slow=$S）"; fi
SPID=$(field "$S" pid); echo "  slow 會話 supervisor pid=$SPID alive=$(kill -0 "$SPID" 2>/dev/null && echo yes || echo no)；worker 進程：$(pgrep -f -- 'SA104-SLOW-PROMPT' | tr '\n' ' ')"

# 3 AC-104-03：logs <id> 顯示該會話的日誌輸出（真實 worker 輸出）
L1=$(timeout 20 "$BIN" logs "$F" </dev/null 2>&1 | head -200); lrc=$?
echo "  logs $F：$(printf '%s' "$L1" | tr '\n' '|' | cut -c1-200)"
L1n=$(timeout 20 "$BIN" logs qa104fast </dev/null 2>&1 | head -200)
FREPLY=$(grep -o 'SA104-REPLY-[0-9]*' <<<"$L1" | head -1)
if [ -n "$FREPLY" ] && grep -q "$FREPLY" <<<"$L1n" && grep -q "Status: exited" <<<"$(agline "$F")"; then
  ok 3 "logs $F／logs qa104fast（名稱）輸出 worker 真實回覆「$FREPLY」（stub 第 $(jq -r 'select(.messages|tostring|contains("SA104-FAST-PROMPT"))|.n' "$LOG" | head -1) 個請求的回覆），且不改變狀態"
else ng 3 "logs 未輸出 worker 回覆"; fi
Lx=$(timeout 20 "$BIN" logs nosuch99 </dev/null 2>&1 | head -5); lxrc=$?
echo "  INFO logs 不存在 id：$Lx"

# 4 AC-104-04：stop <id> 停止會話並回傳確認訊息（真實程序終止）
O4=$(timeout 30 "$BIN" stop "$S" </dev/null 2>&1 | head -20)
sleep 0.5
alive4=$(kill -0 "$SPID" 2>/dev/null && echo yes || echo no); W4=$(pgrep -f -- 'SA104-SLOW-PROMPT' | tr '\n' ' ')
echo "  stop $S：$O4；supervisor alive=$alive4；殘留 worker=[${W4}]；agents：$(agline "$S")"
if grep -q "^Stopped session $S$" <<<"$O4" && [ "$alive4" = no ] && [ -z "$W4" ] && agline "$S" | grep -q "Status: stopped"; then
  ok 4 "stop 輸出「$O4」，supervisor pid $SPID 與 worker 已終止，agents 顯示 stopped"
else ng 4 "stop 未正確終止會話"; fi
# 4b kill 別名
K=$(bg slow2 qa104kill "SA104-SLOW-KILL"); wait_status "$K" running 20; KPID=$(field "$K" pid)
O4b=$(timeout 30 "$BIN" kill "$K" </dev/null 2>&1 | head -5); sleep 0.5
if grep -q "^Stopped session $K$" <<<"$O4b" && ! kill -0 "$KPID" 2>/dev/null; then ok 4b "kill $K：「$O4b」，pid $KPID 已終止"; else ng 4b "kill $K：$O4b（pid $KPID）"; fi

# 5 AC-104-05：rm <id> 移除會話並回傳確認訊息
R=$(bg slow3 qa104rm "SA104-SLOW-RM"); wait_status "$R" running 20
O5a=$(timeout 20 "$BIN" rm "$R" </dev/null 2>&1 | head -5); r5a=$?
echo "  rm 執行中 $R：$O5a"
timeout 30 "$BIN" stop "$R" </dev/null >/dev/null 2>&1
RLOG=$(field "$R" log_path)
O5=$(timeout 20 "$BIN" rm "$R" </dev/null 2>&1 | head -5)
A5=$(agents)
echo "  rm 已停止 $R：$O5；log 檔存在=$([ -e "$RLOG" ] && echo yes || echo no)"
if grep -q "^Removed session $R$" <<<"$O5" && ! grep -q "ID: $R" <<<"$A5" && [ -z "$(rec "$R")" ] && [ ! -e "$RLOG" ] && grep -q "stop it first" <<<"$O5a"; then
  ok 5 "rm 輸出「$O5」，agents 不再列出、紀錄與 log 檔已刪；執行中時拒絕（「$(cut -c1-90 <<<"$O5a")」）"
else ng 5 "rm 結果不符（$O5 / $O5a）"; fi
O5x=$(timeout 20 "$BIN" rm "$R" </dev/null 2>&1 | head -3); echo "  INFO rm 已移除 id：$O5x"

# 6 AC-104-06：respawn <id> 與 respawn（無 id）重新生成背景會話
CONV=$(field "$F" conversation_id); FPID0=$(field "$F" pid); n6=$(wc -l <"$LOG")
O6=$(timeout 40 "$BIN" respawn "$F" </dev/null 2>&1 | head -5)
wait_status "$F" exited 60; sleep 1
FPID1=$(field "$F" pid); NEWREQ=$(tail -n +$((n6+1)) "$LOG" | jq -c 'select(.stream)' | tail -1)
L6=$(timeout 20 "$BIN" logs "$F" </dev/null 2>&1 | head -200)
echo "  respawn $F：$O6；conversation=$CONV；pid $FPID0→$FPID1；新請求 messages=$(jq -c '[.messages[]?|.role+":"+(.content|tostring|.[0:40])]' <<<"$NEWREQ" 2>/dev/null | cut -c1-300)"
NEWREPLY=$(jq -r '.n' <<<"$NEWREQ" 2>/dev/null)
if grep -q "^Respawned session $F (pid [0-9]*) with ommd" <<<"$O6" && [ -n "$NEWREQ" ] && [ "$FPID1" != "$FPID0" ] \
   && jq -e '[.messages[]?|tostring|contains("SA104-FAST-PROMPT")]|any' <<<"$NEWREQ" >/dev/null && jq -e "[.messages[]?|tostring|contains(\"$FREPLY\")]|any" <<<"$NEWREQ" >/dev/null \
   && grep -q "SA104-REPLY-$NEWREPLY" <<<"$L6"; then
  ok 6a "respawn $F：「$O6」，以新 pid $FPID1 重跑原命令並續接原對話（新請求帶前輪 prompt＋回覆 $FREPLY），logs 出現新回覆 SA104-REPLY-$NEWREPLY"
else ng 6a "respawn $F 未重新生成（$O6）"; fi
NEWEST=$(agents | grep -m1 -o 'ID: [0-9a-f]\{8\}' | cut -d' ' -f2)
O6b=$(timeout 40 "$BIN" respawn </dev/null 2>&1 | head -5); sleep 1
echo "  respawn（無 id）：$O6b；agents 最新=$NEWEST，現狀：$(agline "$NEWEST" | tr -s ' ' | cut -c1-120)"
if grep -q "^Respawned session $NEWEST (pid [0-9]*)" <<<"$O6b" && wait_status "$NEWEST" running 10; then
  ok 6b "respawn 無 id 重新生成最新會話 $NEWEST（「$O6b」），agents 顯示 running"
else ng 6b "respawn 無 id 結果不符（$O6b，最新=$NEWEST）"; fi
timeout 30 "$BIN" stop "$NEWEST" </dev/null >/dev/null 2>&1

# 2 AC-104-02：attach <existing-session-id> 附加並恢復互動（PTY 實操）
n2=$(wc -l <"$LOG")
SCR=$(cd "$ROOT/proj" && REQLOG="$LOG" STEPS='[{"wait":"SA104-REPLY","t":10},{"sleep":4},{"send":"SA104-ATTACH-PROMPT"},{"sleep":0.5},{"send":"\r"},{"waitlog":"SA104-ATTACH-PROMPT","t":20},{"sleep":3},{"send":"\u0003"},{"sleep":0.5},{"send":"\u0003"},{"sleep":1}]' timeout 60 python3 -I "$ROOT/pty.py" 50 "$BIN" attach "$F" | head -c 200000)
printf '%s\n' "$SCR" > "$ROOT/attach-screen.txt"
AREQ=$(tail -n +$((n2+1)) "$LOG" | jq -c 'select(.stream and (.messages|tostring|contains("SA104-ATTACH-PROMPT")))' | tail -1)
AN=$(jq -r .n <<<"$AREQ" 2>/dev/null)
echo "  attach 畫面（節錄）：$(grep -o 'SA104-[A-Z]*-*[A-Z0-9-]*' <<<"$SCR" | sort -u | tr '\n' ' ')；attach 請求 messages=$(jq -c '[.messages[]?|.role+":"+(.content|tostring|.[0:30])]' <<<"$AREQ" 2>/dev/null | cut -c1-300)"
if grep -q "$FREPLY" <<<"$SCR" && [ -n "$AREQ" ] && jq -e '[.messages[]?|tostring|contains("SA104-FAST-PROMPT")]|any' <<<"$AREQ" >/dev/null && grep -q "SA104-REPLY-$AN" <<<"$SCR"; then
  ok 2 "attach $F（PTY）先顯示會話輸出 $FREPLY，再進入互動續接原對話：輸入 SA104-ATTACH-PROMPT 送出請求帶原對話歷史，畫面顯示回覆 SA104-REPLY-$AN"
else ng 2 "attach 未附加／未恢復互動（畫面見 $ROOT/attach-screen.txt）"; tail -c 1500 <<<"$SCR"; fi
Ax=$(timeout 20 "$BIN" attach nosuch99 </dev/null 2>&1 | head -3); echo "  INFO attach 不存在 id：$Ax"

exit $fail
