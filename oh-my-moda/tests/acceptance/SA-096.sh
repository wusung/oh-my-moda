#!/usr/bin/env bash
# 驗收腳本 SA-096（REQ：/home/ubuntu/Workspace/oh-my-moda/oh-my-moda/docs/requirements/sa/REQ-076-statusline.md）。用法：bash <本檔> <沙盒路徑> <執行檔名，例 ommd> [條件編號…，預設全部]
# v0.9.0-rc.2 重驗（b2581e467）：改為黑箱實測——127.0.0.1 stub（隨機假金鑰、記錄請求）＋python PTY（160x40、回 CPR）驅動互動 ommd；
#   每情境獨立假 HOME（$ROOT/<情境>/home），statusLine 寫在假 HOME 的 ~/.ommd/settings.json；PTY 原始位元組另存 raw 供 AC-05 檢查控制序列。
. "$(dirname "${BASH_SOURCE[0]}")/ommd_tmp.bash"   # ommd 的暫存目錄放在本次沙盒，結束時刪除
set -u; SB=${1:?沙盒}; BIN=${2:-ommd}; shift 2 2>/dev/null; WANT=" ${*:-1 2 3 4 5 6} "; cd "$SB" || exit 2; fail=0
ok()   { echo "PASS $1 $2"; }
ng()   { echo "FAIL $1 $2"; fail=1; }
skip() { echo "SKIP $1 $2"; }
info() { echo "INFO $1 $2"; }
want() { [[ "$WANT" == *" $1 "* ]]; }
command -v jq >/dev/null || { echo "需要 jq"; exit 2; }
for v in $(env | sed -n 's/^\(\(OMMD\|MODA\|ANTHROPIC\|CLAUDE_CODE\)_[A-Za-z0-9_]*\)=.*/\1/p'); do unset "$v"; done
export OMMD_TRUST_WORKSPACE=1   # D-114：視同已信任測試資料夾，不出現信任對話框；沒有 D-114 的版本會忽略
export HOME="$SB/SA-096-home"; mkdir -p "$HOME"
export OMMD_MODEL=moda   # D-064 後未設模型不送請求；stub /v1/models 回 moda

ROOT="$SB/acc-sa096-$(date +%H%M%S)"; mkdir -p "$ROOT/tools" || exit 2
# stub：Anthropic Messages（stream SSE／非 stream）回固定文字 STUB-REPLY-<n>；每請求記一行到 LOG
cat > "$ROOT/tools/stub.py" <<'PY'
import json, sys, http.server
PORTF, LOG = sys.argv[1], sys.argv[2]
class H(http.server.BaseHTTPRequestHandler):
    def log_message(self, *a): pass
    def _json(self, obj):
        b = json.dumps(obj).encode()
        self.send_response(200); self.send_header("content-type", "application/json")
        self.send_header("content-length", str(len(b))); self.end_headers(); self.wfile.write(b)
    def do_GET(self): self._json({"data": [{"id": "moda", "type": "model", "display_name": "moda"}], "has_more": False})
    def do_POST(self):
        req = json.loads(self.rfile.read(int(self.headers.get("content-length") or 0)) or b"{}")
        model = req.get("model", "moda"); msgs = req.get("messages") or []
        n = sum(1 for x in msgs if x.get("role") == "assistant")
        txt = "STUB-REPLY-%d" % n
        with open(LOG, "a") as f: f.write(json.dumps({"path": self.path, "n": n, "stream": bool(req.get("stream"))}) + "\n")
        if not req.get("stream"):
            return self._json({"id": "msg_%d" % n, "type": "message", "role": "assistant", "model": model, "content": [{"type": "text", "text": txt}],
                               "stop_reason": "end_turn", "stop_sequence": None, "usage": {"input_tokens": 1200, "output_tokens": 30}})
        self.send_response(200); self.send_header("content-type", "text/event-stream"); self.end_headers()
        for e, d in [("message_start", {"type": "message_start", "message": {"id": "msg_%d" % n, "type": "message", "role": "assistant", "model": model, "content": [], "stop_reason": None, "stop_sequence": None, "usage": {"input_tokens": 1200, "output_tokens": 0}}}),
                     ("content_block_start", {"type": "content_block_start", "index": 0, "content_block": {"type": "text", "text": ""}}),
                     ("content_block_delta", {"type": "content_block_delta", "index": 0, "delta": {"type": "text_delta", "text": txt}}),
                     ("content_block_stop", {"type": "content_block_stop", "index": 0}),
                     ("message_delta", {"type": "message_delta", "delta": {"stop_reason": "end_turn", "stop_sequence": None}, "usage": {"output_tokens": 30}}),
                     ("message_stop", {"type": "message_stop"})]:
            self.wfile.write(("event: %s\ndata: %s\n\n" % (e, json.dumps(d))).encode()); self.wfile.flush()
        self.close_connection = True
s = http.server.ThreadingHTTPServer(("127.0.0.1", 0), H); open(PORTF, "w").write(str(s.server_address[1])); s.serve_forever()
PY
# PTY 驅動：STEPS JSON；step: {"send":s} {"wait":regex,"t":秒} {"sleep":秒} {"mark":名} {"sh":指令}（指令輸出附在畫面）
#   輸出：<OUT>.raw（原始位元組）與 <OUT>.txt（去 ANSI）
cat > "$ROOT/tools/pty.py" <<'PY'
import fcntl, json, os, pty, re, select, struct, subprocess, sys, termios, time
outp, tmo, argv = sys.argv[1], sys.argv[2], sys.argv[3:]
m, s = pty.openpty()
fcntl.ioctl(s, termios.TIOCSWINSZ, struct.pack("HHHH", 40, 160, 0, 0))
env = dict(os.environ, TERM="xterm-256color", COLUMNS="160", LINES="40")
p = subprocess.Popen(["timeout", tmo] + argv, stdin=s, stdout=s, stderr=s, close_fds=True, env=env, start_new_session=True)
os.close(s); fcntl.fcntl(m, fcntl.F_SETFL, os.O_NONBLOCK)
out = bytearray(); CAP = 1 << 20; T0 = time.time()
def pump(dt):
    end = time.time() + dt
    while time.time() < end and len(out) < CAP:
        r, _, _ = select.select([m], [], [], 0.05)
        if r:
            try: d = os.read(m, 65536)
            except OSError: return False
            if not d: return False
            out.extend(d)
            if b"\x1b[6n" in d: os.write(m, b"\x1b[1;1R")
        if p.poll() is not None: return False
    return True
def clean(b): return re.sub(r"\x1b\[[0-9;?:<=>]*[ -/]*[@-~]|\x1b\][^\x07\x1b]*(\x07|\x1b\\)|\x1b[()][A-Z0-9]|\x1b[=>78]", "", b.decode("utf-8", "replace"))
def note(s): out.extend(("\n<<%s>>\n" % s).encode())
for st in json.loads(os.environ["STEPS"]):
    if "send" in st: os.write(m, st["send"].encode()); note("SEND %r t=%.2f" % (st["send"], time.time() - T0))
    elif "sleep" in st: pump(st["sleep"])
    elif "mark" in st: note("MARK %s t=%.2f" % (st["mark"], time.time() - T0))
    elif "sh" in st:
        r = subprocess.run(["sh", "-c", st["sh"]], capture_output=True, text=True, timeout=10)
        note("SH %s => %s" % (st["sh"][:60], (r.stdout + r.stderr).strip()))
    elif "wait" in st:
        start = len(out); end = time.time() + st.get("t", 10); hit = False
        while time.time() < end:
            if not pump(0.1): break
            if re.search(st["wait"], clean(bytes(out[start:]))): hit = True; break
        note("WAIT %r %s t=%.2f" % (st["wait"], "HIT" if hit else "MISS", time.time() - T0))
pump(1)
try: os.killpg(p.pid, 15); p.wait(timeout=5)
except Exception:
    try: os.killpg(p.pid, 9)
    except Exception: pass
note("RC %s" % p.returncode)
open(outp + ".raw", "wb").write(bytes(out[:CAP])); open(outp + ".txt", "w").write(clean(bytes(out[:CAP])))
PY
KEY="sa096-$(head -c12 /dev/urandom | od -An -tx1 | tr -d ' \n')"

# newcase <名> <statusLine JSON>：建 $C（含 home／proj）、寫假 HOME 的 ~/.ommd/settings.json、起 stub
SP=""; trap '[ -n "$SP" ] && kill $SP 2>/dev/null' EXIT
newcase() { [ -n "$SP" ] && kill $SP 2>/dev/null; C="$ROOT/$1"; mkdir -p "$C/home/.ommd" "$C/proj"; : > "$C/stub.log"
  jq -n --argjson sl "$2" '{statusLine:$sl}' > "$C/home/.ommd/settings.json"
  timeout 600 python3 -I "$ROOT/tools/stub.py" "$C/port" "$C/stub.log" & SP=$!
  for _ in $(seq 1 20); do [ -s "$C/port" ] && break; sleep 0.3; done
  export HOME="$C/home" OMMD_BASE_URL="http://127.0.0.1:$(cat "$C/port")" OMMD_API_KEY="$KEY"; }
# pty <steps JSON>：cwd=$C/proj 跑互動 ommd，畫面存 $C/screen.{raw,txt}
pty() { (cd "$C/proj" && STEPS="$1" timeout 100 python3 -I "$ROOT/tools/pty.py" "$C/screen" 80 "$BIN"); }
between() { sed -n "/<<MARK $1 /,/<<MARK $2 /p" "$C/screen.txt"; }
START='{"wait":"[>❯] ","t":25},{"sleep":2},'
EXIT='{"send":"/exit"},{"sleep":0.3},{"send":"\r"},{"sleep":2}'
echo "  ROOT=$ROOT；$(timeout 60 "$BIN" --version </dev/null 2>&1 | head -200 | head -1)"

want 1 && {
# AC-076-01：statusLine.command＝echo "[test]"，啟動會話後狀態列顯示 [test]
newcase c1 '{"type":"command","command":"echo \"[test]\""}'
pty "[${START}{\"mark\":\"A\"},{\"send\":\"hi\"},{\"sleep\":0.3},{\"send\":\"\\r\"},{\"wait\":\"STUB-REPLY\",\"t\":20},{\"sleep\":2},{\"mark\":\"B\"},${EXIT}]"
S0=$(sed -n '1,/<<MARK A /p' "$C/screen.txt"); S1=$(between A B)
echo "  啟動畫面含 [test] 的列：$(grep -m1 -F '[test]' <<<"$S0" | cut -c1-80)；送訊息後重印次數：$(grep -c -F '[test]' <<<"$S1")"
if grep -q -F '[test]' <<<"$S0"; then ok 1 "啟動會話後提示框上方顯示 [test]"; else ng 1 "啟動畫面未見 [test]"; sed -n '1,30p' "$C/screen.txt"; fi
grep -q -F '[test]' <<<"$S1" && info 1 "新 assistant 訊息後狀態列再次顯示 [test]" || info 1 "新 assistant 訊息後未見 [test] 重印"
}

want 2 && {
# AC-076-02：腳本 cat stdin 到檔案，JSON 含 model.display_name、context_window.used_percentage、workspace.current_dir、session_id、version
newcase c2 'null'
jq -n --arg c "cat > \"$C/in.json\"; cat \"$C/in.json\" >> \"$C/all.jsonl\"; echo >> \"$C/all.jsonl\"; echo SL-02" '{statusLine:{type:"command",command:$c}}' > "$C/home/.ommd/settings.json"
pty "[${START}{\"send\":\"hi\"},{\"sleep\":0.3},{\"send\":\"\\r\"},{\"wait\":\"STUB-REPLY\",\"t\":20},{\"sleep\":2},${EXIT}]"
N=$(grep -c . "$C/all.jsonl" 2>/dev/null || echo 0)
if [ -s "$C/in.json" ] && jq -e . "$C/in.json" >/dev/null 2>&1; then
  J=$(tail -1 "$C/all.jsonl")
  echo "  執行次數=$N；最後一次 stdin：$(jq -c '{model:.model, used_percentage:.context_window.used_percentage, current_dir:.workspace.current_dir, session_id, version}' <<<"$J")"
  if jq -e --arg d "$C/proj" '(.model.display_name|type=="string" and length>0) and (.context_window.used_percentage|type=="number") and (.workspace.current_dir==$d) and (.session_id|type=="string" and length>0) and (.version|type=="string" and length>0)' <<<"$J" >/dev/null
  then ok 2 "stdin JSON 五欄齊全（model.display_name、context_window.used_percentage、workspace.current_dir=proj、session_id、version）"
  else ng 2 "stdin JSON 欄位缺漏或型別不符：$(jq -c . <<<"$J" | cut -c1-400)"; fi
  info 2 "首次 used_percentage=$(head -1 "$C/all.jsonl" | jq -c '.context_window.used_percentage')、末次=$(jq -c '.context_window.used_percentage' <<<"$J")；stub 請求數=$(grep -c . "$C/stub.log")（statusLine 不送模型請求：NFR-076-01）"
else ng 2 "statusLine 腳本未收到 stdin JSON（$C/in.json 不存在或非 JSON）"; fi
}

want 3 && {
# AC-076-03a：refreshInterval: 1 的腳本每秒至少執行一次（計數檔）
newcase c3a 'null'
jq -n --arg c "date +%s.%N >> \"$C/ticks\"; echo TICK" '{statusLine:{type:"command",command:$c,refreshInterval:1}}' > "$C/home/.ommd/settings.json"
pty "[${START}{\"sh\":\"date +%s.%N > '$C/w0'\"},{\"sleep\":6},{\"sh\":\"date +%s.%N > '$C/w1'\"},${EXIT}]"
W0=$(cat "$C/w0" 2>/dev/null || echo 0); W1=$(cat "$C/w1" 2>/dev/null || echo 0)
R=$(awk -v a="$W0" -v b="$W1" 'BEGIN{p=a;n=0;g=0} $1>=a && $1<=b {n++; if($1-p>g)g=$1-p; p=$1} END{if(b-p>g)g=b-p; printf "%d %.2f %.2f", n, g, b-a}' "$C/ticks" 2>/dev/null)
read -r N3 GAP DUR <<<"${R:-0 99 0}"
echo "  閒置於提示框 ${DUR}s 內執行 $N3 次、最大間隔 ${GAP}s（總執行 $(grep -c . "$C/ticks" 2>/dev/null || echo 0) 次）"
if [ "$N3" -ge 5 ] && awk -v g="$GAP" 'BEGIN{exit !(g<=1.5)}'; then ok 3a "refreshInterval:1 每秒至少執行一次（${DUR}s 內 $N3 次，最大間隔 ${GAP}s）"
else ng 3a "refreshInterval:1 執行不足（${DUR}s 內 $N3 次，最大間隔 ${GAP}s）"; fi
# AC-076-03b：事件在 300ms 內多次觸發合併為一次執行（refreshInterval 未設；觸發＝在提示框按 Enter，每次重印提示框即一次事件）
newcase c3b 'null'
jq -n --arg c "date +%s.%N >> \"$C/runs\"; echo RUN" '{statusLine:{type:"command",command:$c}}' > "$C/home/.ommd/settings.json"
CNT="grep -c . '$C/runs'"
pty "[${START}{\"sh\":\"$CNT\"},{\"mark\":\"ONE\"},{\"send\":\"\\r\"},{\"sleep\":2},{\"sh\":\"$CNT\"},{\"mark\":\"BURST\"},{\"send\":\"\\r\"},{\"sleep\":0.04},{\"send\":\"\\r\"},{\"sleep\":0.04},{\"send\":\"\\r\"},{\"sleep\":0.04},{\"send\":\"\\r\"},{\"sleep\":0.04},{\"send\":\"\\r\"},{\"sleep\":2},{\"sh\":\"$CNT\"},{\"mark\":\"END\"},${EXIT}]"
mapfile -t CS < <(grep -o '<<SH grep -c[^>]*=> [0-9]*' "$C/screen.txt" | sed 's/.*=> //')
echo "  計數：啟動後=${CS[0]:-?}、單次 Enter 後=${CS[1]:-?}、5 次 Enter（間隔 40ms）後=${CS[2]:-?}"
D1=$(( ${CS[1]:-0} - ${CS[0]:-0} )); D5=$(( ${CS[2]:-0} - ${CS[1]:-0} ))
if [ "$D1" -ge 1 ] && [ "$D5" -eq 1 ]; then ok 3b "300ms 內 5 次觸發合併為 1 次執行（對照：單次 Enter 觸發 $D1 次）"
elif [ "$D1" -lt 1 ]; then ng 3b "對照組單次 Enter 未觸發執行（D1=$D1），探針無效"
else ng 3b "300ms 內 5 次觸發執行 $D5 次（預期 1）"; fi
}

want 4 && {
# AC-076-04：腳本 sleep 30 時，T+5s 後狀態列仍顯示上次輸出且 UI 不卡頓；腳本被終止
newcase c4 'null'
SCR="if [ -f '$C/once' ]; then date +%s.%N >> '$C/slow-start'; echo \$\$ > '$C/slowpid'; exec sleep 30; else touch '$C/once'; echo FIRST-OUT-SA096; fi"
jq -n --arg c "$SCR" '{statusLine:{type:"command",command:$c}}' > "$C/home/.ommd/settings.json"
ALIVE="p=\$(cat '$C/slowpid' 2>/dev/null); [ -n \\\"\$p\\\" ] && kill -0 \$p 2>/dev/null && echo ALIVE-\$p || echo DEAD-\$p"
pty "[${START}{\"mark\":\"T0\"},{\"send\":\"\\r\"},{\"sleep\":1.5},{\"sh\":\"$ALIVE\"},{\"mark\":\"TYPE\"},{\"send\":\"abcxyz\"},{\"wait\":\"abcxyz\",\"t\":3},{\"sleep\":2},{\"sh\":\"$ALIVE\"},{\"sh\":\"date +%s.%N\"},{\"sleep\":3},{\"sh\":\"$ALIVE\"},{\"sh\":\"date +%s.%N\"},{\"mark\":\"T7\"},{\"send\":\"\\u0015\"},{\"sleep\":0.2},{\"send\":\"\\r\"},{\"sleep\":1.5},{\"mark\":\"END\"},${EXIT}]"
mapfile -t AS < <(grep -o '<<SH p=[^>]*=> [A-Z]*-[0-9]*' "$C/screen.txt" | sed 's/.*=> //'); A1=${AS[0]:-?}; AM=${AS[1]:-?}; A2=${AS[2]:-?}
TW=$(grep -o "<<WAIT 'abcxyz' [A-Z]* t=[0-9.]*" "$C/screen.txt"); TS=$(grep -o "<<SEND 'abcxyz' t=[0-9.]*" "$C/screen.txt")
ST=$(head -1 "$C/slow-start" 2>/dev/null); mapfile -t NW < <(grep -o '<<SH date +%s.%N => [0-9.]*' "$C/screen.txt" | sed 's/.*=> //')
el() { awk -v a="$ST" -v b="$1" 'BEGIN{printf "%.1f", b-a}'; }; EM=$(el "${NW[0]:-0}"); E2=$(el "${NW[1]:-0}")
LATER=$(between T7 END)
echo "  慢腳本開始後 ~1.2s：$A1；輸入回顯：$TS → $TW；開始後 ${EM}s：$AM；開始後 ${E2}s：$A2；之後重印提示框含 FIRST-OUT：$(grep -c FIRST-OUT-SA096 <<<"$LATER")"
[[ "$A1" == ALIVE-* ]] && info 4 "慢腳本確實在執行（$A1）" || info 4 "未見慢腳本執行（$A1）"
if [[ "$A1" == ALIVE-* ]] && [[ "$AM" == ALIVE-* ]] && [[ "$A2" == DEAD-* ]] && awk -v a="$EM" -v b="$E2" 'BEGIN{exit !(a<5 && b>=5)}'; then ok 4a "sleep 30 腳本於 5s 逾時後被終止（${EM}s $AM → ${E2}s $A2）"; else ng 4a "慢腳本未於 5s 逾時終止（${EM}s $AM → ${E2}s $A2）"; fi
if grep -q HIT <<<"$TW"; then ok 4b "慢腳本執行中 UI 不卡頓：輸入即時回顯（$TS → $TW）"; else ng 4b "慢腳本執行中輸入未回顯（$TW）"; fi
if grep -q FIRST-OUT-SA096 <<<"$LATER" && ! grep -q SLOW <<<"$LATER"; then ok 4c "逾時後狀態列仍顯示上次輸出 FIRST-OUT-SA096"; else ng 4c "逾時後狀態列未保留上次輸出"; echo "$LATER" | head -15; fi
}

want 5 && {
# AC-076-05：輸出含惡意控制序列（OSC 52、OSC 0 標題、非 SGR CSI、C1 CSI、BEL）時被過濾；SGR 與 OSC 8 保留
newcase c5 'null'
printf '%s\n' '#!/bin/sh' \
  "printf '\\033[31mRED-SA096\\033[0m \\033]8;;https://example.invalid/sa096\\007LINK-SA096\\033]8;;\\007 \\033]52;c;U0EwOTYtQ0xJUA==\\007 \\033]0;PWNED-TITLE-SA096\\007 \\033[13;37H \\302\\2335;5H \\007 END-SA096\\n'" > "$C/evil.sh"
chmod +x "$C/evil.sh"; sh "$C/evil.sh" > "$C/evil.out"
jq -n --arg c "$C/evil.sh" '{statusLine:{type:"command",command:$c}}' > "$C/home/.ommd/settings.json"
pty "[${START}{\"send\":\"\\r\"},{\"sleep\":1.5},${EXIT}]"
has_raw() { python3 -I -c 'import sys; sys.exit(0 if bytes.fromhex(sys.argv[2]) in open(sys.argv[1],"rb").read() else 1)' "$1" "$2"; }
hx() { printf '%s' "$1" | od -An -tx1 | tr -d ' \n'; }
E=$'\e'
src_ok=1; for pat in "${E}]52;c;" "${E}[13;37H" $'\xc2\x9b5;5H'; do has_raw "$C/evil.out" "$(hx "$pat")" || src_ok=0; done
echo "  腳本原始輸出含 OSC52／CSI 13;37H／C1 CSI：$([ $src_ok = 1 ] && echo 是 || echo 否)"
bad=""
has_raw "$C/screen.raw" "$(hx "${E}]52;")" && bad+=" OSC52"
has_raw "$C/screen.raw" "$(hx "PWNED-TITLE-SA096")" && bad+=" OSC0標題"
has_raw "$C/screen.raw" "$(hx "${E}[13;37H")" && bad+=" CSI-13;37H"
has_raw "$C/screen.raw" "$(hx $'\xc2\x9b')" && bad+=" C1-CSI"
has_raw "$C/screen.raw" "$(hx " "$'\a'" END-SA096")" && bad+=" BEL"
keep=""
has_raw "$C/screen.raw" "$(hx "${E}[31mRED-SA096")" && keep+=" SGR"
has_raw "$C/screen.raw" "$(hx "${E}]8;;https://example.invalid/sa096")" && keep+=" OSC8"
grep -q END-SA096 "$C/screen.txt" && keep+=" 文字"
echo "  PTY 原始輸出殘留惡意序列：[${bad# }]；保留：[${keep# }]"
if [ $src_ok = 1 ] && [ -z "$bad" ] && grep -q END-SA096 "$C/screen.txt"; then ok 5 "惡意控制序列（OSC52、OSC0、非 SGR CSI、C1、BEL）未送到終端；狀態列文字有顯示"
else ng 5 "控制序列過濾不完整：殘留[${bad# }]、src_ok=$src_ok"; fi
info 5 "SGR／OSC 8 保留：[${keep# }]（FR-076-03）"
}

want 6 && {
# AC-076-06：/statusline delete 後 settings 中 statusLine 欄位消失，狀態列恢復預設
newcase c6 '{"type":"command","command":"echo MARK06-SA096"}'
pty "[${START}{\"mark\":\"DEL\"},{\"send\":\"/statusline delete\"},{\"sleep\":0.3},{\"send\":\"\\r\"},{\"wait\":\"statusLine\",\"t\":10},{\"sleep\":1},{\"mark\":\"AFTER\"},{\"send\":\"\\r\"},{\"sleep\":1.5},{\"mark\":\"END\"},${EXIT}]"
S0=$(sed -n '1,/<<MARK DEL /p' "$C/screen.txt"); RSP=$(between DEL AFTER | grep -m1 'statusLine'); S2=$(between AFTER END)
HAS=$(jq 'has("statusLine")' "$C/home/.ommd/settings.json")
echo "  刪除前狀態列：$(grep -c MARK06-SA096 <<<"$S0") 次；/statusline delete 回應：「$(sed 's/^ *//' <<<"$RSP")」；settings has statusLine=$HAS；刪除後重印提示框含 MARK06：$(grep -c MARK06-SA096 <<<"$S2") 次"
if grep -q MARK06-SA096 <<<"$S0" && [ "$HAS" = false ] && ! grep -q MARK06-SA096 <<<"$S2"; then ok 6a "互動 /statusline delete：settings 已無 statusLine，之後提示框不再顯示狀態列"
else ng 6a "互動 /statusline delete 不符（刪除前顯示=$(grep -c MARK06-SA096 <<<"$S0")、has=$HAS、刪除後顯示=$(grep -c MARK06-SA096 <<<"$S2")）"; fi
# 6b：CLI 子命令 ommd statusline delete（同一檔）
newcase c6b '{"type":"command","command":"echo MARK06-SA096"}'
O=$(cd "$C/proj" && timeout 30 "$BIN" statusline delete </dev/null 2>&1 | head -200)
HAS=$(jq 'has("statusLine")' "$C/home/.ommd/settings.json")
echo "  ommd statusline delete：「$O」；settings has statusLine=$HAS"
if [ "$HAS" = false ] && grep -q '已從設定中移除' <<<"$O"; then ok 6b "ommd statusline delete 移除 statusLine 欄位"; else ng 6b "ommd statusline delete 未移除（has=$HAS）"; fi
}
exit $fail
