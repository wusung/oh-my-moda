#!/usr/bin/env bash
# 驗收腳本 SA-111（REQ：/home/ubuntu/Workspace/oh-my-moda/oh-my-moda/docs/requirements/sa/REQ-092-session-recap.md）。用法：bash <本檔> <沙盒路徑> <執行檔名，例 ommd>
# 2026-12-22 改版（v0.8.0-rc.16 重驗）：AC-092-01～05 全部黑箱實測，不再 SKIP。
#   互動部分以 PTY 驅動，扮演支援焦點回報的終端機：程式開啟 DECSET 1004 後，才送失焦（ESC [ O）與聚焦（ESC [ I）事件。
#   閒置門檻固定 3 分鐘、不能調整，所以實際等待；六個情境各用自己的 HOME 同時跑，全程約 3.5 分鐘。
#   模型端是 127.0.0.1 stub（固定回覆），假金鑰，不需真實憑證。
. "$(dirname "${BASH_SOURCE[0]}")/ommd_tmp.bash"   # ommd 的暫存目錄放在本次沙盒，結束時刪除
set -u; SB=${1:?沙盒}; BIN=${2:-ommd}; cd "$SB" || exit 2; fail=0
ok() { echo "PASS $1 $2"; }
ng() { echo "FAIL $1 $2"; fail=1; }
for v in $(env | sed -n 's/^\(\(OMMD\|OMD\|MODA\|ANTHROPIC\|CLAUDE_CODE\)_[A-Za-z0-9_]*\)=.*/\1/p'); do unset "$v"; done
export OMMD_TRUST_WORKSPACE=1   # D-114：視同已信任測試資料夾，不出現信任對話框；沒有 D-114 的版本會忽略
ROOT=$(mktemp -d "$SB/acc-sa111-XXXXXX") || exit 2
export OMMD_AUTH_TOKEN="sa111-fake-key" OMMD_MODEL=stub-model

cat > "$ROOT/stub.py" <<'PY'
import http.server, json, sys
class H(http.server.BaseHTTPRequestHandler):
    def log_message(self, *a): pass
    def js(self, o):
        b = json.dumps(o).encode(); self.send_response(200); self.send_header("content-type", "application/json")
        self.send_header("content-length", str(len(b))); self.end_headers(); self.wfile.write(b)
    def do_GET(self): self.js({"data": [{"id": "stub-model", "type": "model", "display_name": "stub-model"}], "has_more": False})
    def do_POST(self):
        r = json.loads(self.rfile.read(int(self.headers.get("content-length") or 0)) or b"{}")
        base = {"id": "m", "type": "message", "role": "assistant", "model": "stub-model", "stop_sequence": None}
        if not r.get("stream"):
            return self.js(dict(base, content=[{"type": "text", "text": "STUB-REPLY"}], stop_reason="end_turn", usage={"input_tokens": 1, "output_tokens": 1}))
        self.send_response(200); self.send_header("content-type", "text/event-stream"); self.end_headers(); self.close_connection = True
        for d in ({"type": "message_start", "message": dict(base, content=[], stop_reason=None, usage={"input_tokens": 1, "output_tokens": 0})},
                  {"type": "content_block_start", "index": 0, "content_block": {"type": "text", "text": ""}},
                  {"type": "content_block_delta", "index": 0, "delta": {"type": "text_delta", "text": "STUB-REPLY"}},
                  {"type": "content_block_stop", "index": 0},
                  {"type": "message_delta", "delta": {"stop_reason": "end_turn", "stop_sequence": None}, "usage": {"output_tokens": 1}},
                  {"type": "message_stop"}):
            self.wfile.write(("event: %s\ndata: %s\n\n" % (d["type"], json.dumps(d))).encode()); self.wfile.flush()
s = http.server.ThreadingHTTPServer(("127.0.0.1", 0), H); open(sys.argv[1], "w").write(str(s.server_address[1])); s.serve_forever()
PY
timeout 400 python3 -I "$ROOT/stub.py" "$ROOT/port" & SP=$!
trap 'kill $SP 2>/dev/null' EXIT
for _ in $(seq 1 30); do [ -s "$ROOT/port" ] && break; sleep 0.2; done
OMMD_BASE_URL="http://127.0.0.1:$(cat "$ROOT/port")"; export OMMD_BASE_URL
echo "=== SA-111（$(timeout 30 "$BIN" --version </dev/null 2>&1 | head -1)；$ROOT）==="

# PTY 驅動。步驟：turn＝送一句並等回覆；cmd＝送斜線指令；idle＝等待秒數；focus＝失焦再聚焦並記錄之後 3 秒的輸出；mark＝記下名稱
cat > "$ROOT/pty.py" <<'PY'
import fcntl, json, os, pty, re, select, struct, subprocess, sys, termios, time
steps = json.loads(sys.argv[1]); argv = sys.argv[2:]
m, s = pty.openpty(); fcntl.ioctl(s, termios.TIOCSWINSZ, struct.pack("HHHH", 40, 160, 0, 0))
p = subprocess.Popen(["timeout", "300"] + argv, stdin=s, stdout=s, stderr=s, close_fds=True, start_new_session=True,
                     env=dict(os.environ, TERM="xterm-256color"))
os.close(s); fcntl.fcntl(m, fcntl.F_SETFL, os.O_NONBLOCK); raw = bytearray(); t0 = time.time(); res = []
def pump(sec, until=None):
    start = len(raw); end = time.time() + sec
    while time.time() < end and p.poll() is None:
        if select.select([m], [], [], 0.1)[0]:
            try: raw.extend(os.read(m, 65536))
            except OSError: break
        if until and until in clean(raw[start:]): return True
    return clean(raw[start:])
def clean(b): return re.sub(r"\x1b\[[0-9;?]*[A-Za-z]", "", bytes(b).decode("utf-8", "replace")).replace("\r", "")
def reporting():   # 程式目前是否開啟焦點回報（看最後一次開關）
    return raw.rfind(b"\x1b[?1004h") > raw.rfind(b"\x1b[?1004l")
def send(t): os.write(m, t.encode()); pump(0.3); os.write(m, b"\r")
pump(3)
for st in steps:
    k, v = st[0], st[1]
    if k == "turn": send(v); hit = pump(20, "STUB-REPLY"); pump(1); res.append({"k": "turn", "ok": hit is True})
    elif k == "cmd": send(v); res.append({"k": "cmd", "cmd": v, "out": pump(2)})
    elif k == "idle": pump(v)
    elif k == "focus":
        on = reporting()
        if on: os.write(m, b"\x1b[O"); pump(1); os.write(m, b"\x1b[I")
        out = pump(3); lines = [l for l in out.split("\n") if "recap:" in l]
        res.append({"k": "focus", "name": v, "t": round(time.time() - t0), "reporting": on, "recap": lines})
send("/exit"); pump(2)
if p.poll() is None: p.terminate()
print(json.dumps(res, ensure_ascii=False))
PY
# scene <名> <settings JSON 或空> <步驟 JSON>：獨立 HOME；結果存 $ROOT/<名>.json
scene() { local d="$ROOT/$1"; mkdir -p "$d/home/.ommd" "$d/proj"; [ -n "$2" ] && echo "$2" > "$d/home/.ommd/settings.json"
  ( cd "$d/proj" && HOME="$d/home" timeout 330 python3 -I "$ROOT/pty.py" "$3" "$BIN" > "$ROOT/$1.json" 2>"$ROOT/$1.err" ); }
T3='["turn","第一句"],["turn","第二句"],["turn","第三句"]'; IDLE='["idle",182]'
scene A "" "[$T3,[\"focus\",\"early\"],$IDLE,[\"focus\",\"first\"],[\"focus\",\"second\"],[\"idle\",5],[\"focus\",\"third\"]]" & P1=$!
scene B "" "[[\"turn\",\"第一句\"],[\"turn\",\"第二句\"],$IDLE,[\"focus\",\"two-turns\"]]" & P2=$!
scene C "" "[$T3,[\"cmd\",\"/config sessionRecap off\"],$IDLE,[\"focus\",\"off\"],[\"cmd\",\"/config sessionRecap on\"],[\"focus\",\"on-again\"]]" & P3=$!
scene D '{"sessionRecap": false}' "[$T3,$IDLE,[\"focus\",\"file-off\"]]" & P4=$!
# E：off 在第 2 回合後送（避開 #6 的遺失），單獨驗開關本身；F：滿 3 回合後連續輸入，每行都要送到模型；G：同 F 但 sessionRecap=false（對照）
scene E "" "[[\"turn\",\"第一句\"],[\"turn\",\"第二句\"],[\"cmd\",\"/config sessionRecap off\"],[\"turn\",\"第三句\"],$IDLE,[\"focus\",\"off\"],[\"cmd\",\"/config sessionRecap on\"],[\"focus\",\"on-again\"]]" & P5=$!
T6="[$T3,[\"turn\",\"第四句\"],[\"turn\",\"第五句\"],[\"turn\",\"第六句\"]]"
scene F "" "$T6" & P6=$!
scene G '{"sessionRecap": false}' "$T6" & P7=$!

# 3 AC-092-03：手動 recap（子命令與互動 /recap），不必等閒置；最後輸入超過 400 字元時截斷
H="$ROOT/m"; mkdir -p "$H/home" "$H/proj"; cd "$H/proj" || exit 2
SID=$(python3 -I -c 'import uuid; print(uuid.uuid4())'); LONG=$(python3 -I -c 'print("長句" * 400)')
HOME="$H/home" timeout 60 "$BIN" --session-id "$SID" -p "你好" </dev/null >/dev/null 2>&1
S3=$(HOME="$H/home" timeout 60 "$BIN" --session-id "$SID" recap </dev/null 2>/dev/null); R3=$?
HOME="$H/home" timeout 60 "$BIN" --resume "$SID" -p "$LONG" </dev/null >/dev/null 2>&1
L3=$(HOME="$H/home" timeout 60 "$BIN" --session-id "$SID" recap </dev/null 2>/dev/null)
chars() { python3 -I -c 'import sys; print(len(sys.argv[1]))' "$1"; }
I3=$(HOME="$H/home" timeout 60 python3 -I "$ROOT/pty.py" '[["turn","互動一句"],["cmd","/recap"]]' "$BIN" | jq -r '.[] | select(.k=="cmd") | .out')
echo "  recap 子命令（rc=$R3，$(chars "$S3") 字元）：$S3"; echo "  長輸入後：$(chars "$L3") 字元、$(wc -l <<<"$L3") 行"
echo "  互動 /recap：$(grep -vE '^\s*$|^─|esc to|^/recap|^[>❯] ' <<<"$I3" | head -3 | tr '\n' '|')"
if [ "$R3" = 0 ] && [ -n "$S3" ] && [ "$(chars "$S3")" -le 400 ] && [ "$(chars "$L3")" -le 400 ] && [ "$(wc -l <<<"$L3")" = 1 ]; then ok 3 "recap 子命令立即輸出單行摘要；800 字元輸入後摘要 $(chars "$L3") 字元 ≤400"
else ng 3 "recap 子命令 rc=$R3、$(chars "$S3") 字元；長輸入後 $(chars "$L3") 字元、$(wc -l <<<"$L3") 行"; fi
if grep -q '本會話共' <<<"$I3"; then ok 3i "互動 /recap 立即輸出摘要"; else ng 3i "互動 /recap 沒有輸出摘要"; fi

# 5 AC-092-05：-p 不出現 recap（同一會話已超過 3 回合）
HOME="$H/home" timeout 60 "$BIN" --resume "$SID" -p "第三句" </dev/null >/dev/null 2>&1
O5=$(HOME="$H/home" timeout 60 "$BIN" --resume "$SID" -p "第四句" </dev/null 2>&1); R5=$?
if [ "$R5" = 0 ] && grep -q STUB-REPLY <<<"$O5" && ! grep -qE 'recap:|本會話共' <<<"$O5"; then ok 5 "-p 只輸出回覆，沒有 recap"
else ng 5 "-p rc=$R5：$(tr '\n' ' ' <<<"$O5" | cut -c1-200)"; fi

wait $P1 $P2 $P3 $P4 $P5 $P6 $P7
for x in A B C D E; do echo "  $x：$(jq -c '[.[] | select(.k!="turn")]' "$ROOT/$x.json" | cut -c1-900) $(head -c 200 "$ROOT/$x.err")"; done
turns() { jq '[.[] | select(.k=="turn" and .ok)] | length' "$ROOT/$1.json"; }          # 完成的回合數
f() { jq -r --arg n "$2" ".[] | select(.k==\"focus\" and .name==\$n) | $3" "$ROOT/$1.json"; }   # 取焦點步驟欄位
nr() { f "$1" "$2" '.recap | length'; }                                                  # 該次聚焦顯示的 recap 行數
A1=$(f A first '.recap[0] // ""')
if [ "$(turns A)" = 3 ] && [ "$(nr A early)" = 0 ] && [ "$(nr A first)" = 1 ] && [ "$(chars "$A1")" -le 420 ] && [ "$(nr A second)" = 0 ] && [ "$(nr A third)" = 0 ]; then
  ok 1 "3 回合、閒置 3 分鐘後失焦再聚焦 → 顯示 1 行（$(chars "$A1") 字元，含前綴）；未滿 3 分鐘時不顯示；之後兩次聚焦都不重複"
else ng 1 "回合 $(turns A)；顯示行數：未滿 3 分鐘=$(nr A early)、第一次=$(nr A first)、第二次=$(nr A second)、第三次=$(nr A third)；焦點回報開啟=$(f A first .reporting)"; fi
if [ "$(turns B)" = 2 ] && [ "$(nr B two-turns)" = 0 ]; then ok 2 "2 回合時不顯示（對照 #1：3 回合會顯示）"; else ng 2 "回合 $(turns B)、顯示 $(nr B two-turns) 行"; fi
if [ "$(turns C)" = 3 ] && [ "$(nr C off)" = 0 ] && [ "$(nr C on-again)" = 1 ]; then ok 4 "滿 3 回合後 /config sessionRecap off 不顯示；on 之後恢復顯示"
else ng 4 "滿 3 回合後才切換：回合 $(turns C)；off 指令有回應=$(jq -r '[.[]|select(.k=="cmd")][0].out|contains("Session recap: off")' "$ROOT/C.json")；off 後 $(nr C off) 行、on 後 $(nr C on-again) 行"; fi
if [ "$(turns D)" = 3 ] && [ "$(nr D file-off)" = 0 ]; then ok 4f "設定檔 sessionRecap=false 時不顯示"; else ng 4f "回合 $(turns D)、顯示 $(nr D file-off) 行"; fi
if [ "$(turns E)" = 3 ] && [ "$(nr E off)" = 0 ] && [ "$(nr E on-again)" = 1 ]; then ok 4e "第 2 回合後 off：不顯示；on 之後恢復顯示（開關本身）"
else ng 4e "第 2 回合後切換：回合 $(turns E)；off 後 $(nr E off) 行、on 後 $(nr E on-again) 行"; fi
# 6 D-122、NFR-092-01（自動 recap 不得影響輸入）：滿 3 回合後輸入的每一行都要送出
hist() { jq -c '[.[] | select(.k=="turn") | .ok]' "$ROOT/$1.json"; }
echo "  F（預設）6 句是否都得到回覆：$(hist F)；G（sessionRecap=false）：$(hist G)"
if [ "$(turns F)" = 6 ]; then ok 6 "滿 3 回合後輸入沒有遺失"; else ng 6 "滿 3 回合後輸入遺失：預設設定 $(hist F)；對照 sessionRecap=false $(hist G)"; fi
exit $fail
