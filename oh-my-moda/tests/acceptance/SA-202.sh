#!/usr/bin/env bash
# 驗收腳本 SA-202（REQ：/home/ubuntu/Workspace/oh-my-moda/oh-my-moda/docs/requirements/sa/REQ-202-agent-loop-parity.md）。
# 用法：bash <本檔> <沙盒路徑> <執行檔名，例 ommd>
# 重驗 v0.9.0-rc.1（2026-12-20）：所有模型請求改送 127.0.0.1 腳本化 stub（隨機假金鑰、記錄每個 request），
#   不再用真模型 ommd-moda——#2/#5/#6 的結果不再隨模型輸出翻轉（舊版 2c grep 模型回覆會翻轉）。
#   stub 情境（scen.json mode）：text＝回純文字；edit＝依序回 read→edit→文字；maxturns＝每回合 write 新檔；
#   noprog＝每回合同參數 read。分類器請求（body 含 "permission classifier"）一律回 allow（D-070 干擾，只記錄）。
#   #2 在 stub 下由 stub 決定呼叫哪個工具，故 2b/2c 驗的是 ommd 端：送出的工具組含專用工具、base prompt 含
#   「專用工具優先」指引、Read/Edit 由 ommd 實際執行改檔、全程無 bash 呼叫；模型選擇面見驗收檔疑點。
#   #1c 互動路徑用 python pty（160x40、回 CPR）。#7 cargo 不在本機跑，以 CI run 為證（寫在驗收檔）。
. "$(dirname "${BASH_SOURCE[0]}")/ommd_tmp.bash"   # ommd 的暫存目錄放在本次沙盒，結束時刪除
set -u; SB=${1:?沙盒}; BIN=${2:-ommd}; cd "$SB" || exit 2; SB=$(pwd -P); fail=0
ok()   { echo "PASS $1 $2"; }
ng()   { echo "FAIL $1 $2"; fail=1; }
skip() { echo "SKIP $1 $2"; }
info() { echo "INFO $1 $2"; }
command -v jq >/dev/null || { echo "需要 jq"; exit 2; }
for v in $(env | sed -n 's/^\(\(OMMD\|OMD\|MODA\|ANTHROPIC\|CLAUDE_CODE\)_[A-Za-z0-9_]*\)=.*/\1/p'); do unset "$v"; done
export OMMD_TRUST_WORKSPACE=1   # D-114：視同已信任測試資料夾，不出現信任對話框；沒有 D-114 的版本會忽略

ROOT=$(mktemp -d "$SB/acc-sa202.XXXXXX") || exit 2
export HOME="$SB/SA-202-home"; mkdir -p "$HOME/.ommd" "$ROOT/tools"
export OMMD_API_KEY="sa202-$(head -c12 /dev/urandom | od -An -tx1 | tr -d ' \n')"
export OMMD_MODEL="sa202-model" NO_COLOR=1

cat > "$ROOT/tools/stub.py" <<'PY'
import json, sys, http.server
PORTF, SCEN, LOG = sys.argv[1:4]
def sys_text(r):
    s = r.get("system")
    if isinstance(s, str): return s
    if isinstance(s, list): return "\n".join(b.get("text", "") for b in s if isinstance(b, dict))
    return ""
def n_tr(r):
    n = 0
    for m in r.get("messages") or []:
        c = m.get("content")
        if isinstance(c, list): n += sum(1 for b in c if isinstance(b, dict) and b.get("type") == "tool_result")
    return n
class H(http.server.BaseHTTPRequestHandler):
    def log_message(self, *a): pass
    def _json(self, o):
        b = json.dumps(o).encode(); self.send_response(200); self.send_header("content-type", "application/json")
        self.send_header("content-length", str(len(b))); self.end_headers(); self.wfile.write(b)
    def do_GET(self): self._json({"data": [{"id": "sa202-model", "type": "model", "display_name": "sa202-model"}], "has_more": False})
    def do_POST(self):
        raw = self.rfile.read(int(self.headers.get("content-length") or 0)) or b"{}"
        r = json.loads(raw); sc = json.load(open(SCEN)); model = r.get("model", "sa202-model")
        tools = [t.get("name") for t in r.get("tools") or []]; k = n_tr(r)
        cls = b"permission classifier" in raw
        rec = {"path": self.path, "model": model, "classifier": cls, "system": sys_text(r), "tools": tools, "n_tool_results": k}
        open(LOG, "a").write(json.dumps(rec, ensure_ascii=False) + "\n")
        mode = sc.get("mode", "text"); p = sc.get("path", "")
        tu = lambda name, inp: {"type": "tool_use", "id": "toolu_sa202_%d" % k, "name": name, "input": inp}
        if cls: blk = {"type": "text", "text": "allow"}
        elif not tools: blk = {"type": "text", "text": "SA202-WRAPUP"}
        elif mode == "edit" and k == 0: blk = tu("read", {"path": p})
        elif mode == "edit" and k == 1: blk = tu("edit", {"path": p, "old_string": "alpha", "new_string": "beta"})
        elif mode == "maxturns": blk = tu("write", {"path": "%s/file%d.txt" % (sc["dir"], k + 1), "content": "%d\n" % (k + 1)})
        elif mode == "noprog": blk = tu("read", {"path": p})
        else: blk = {"type": "text", "text": "SA202-OK"}
        stop = "tool_use" if blk["type"] == "tool_use" else "end_turn"
        if not r.get("stream"):
            return self._json({"id": "msg_sa202", "type": "message", "role": "assistant", "model": model, "content": [blk],
                               "stop_reason": stop, "stop_sequence": None, "usage": {"input_tokens": 1, "output_tokens": 1}})
        self.send_response(200); self.send_header("content-type", "text/event-stream"); self.end_headers()
        if blk["type"] == "text": st, de = {"type": "text", "text": ""}, {"type": "text_delta", "text": blk["text"]}
        else: st, de = dict(blk, input={}), {"type": "input_json_delta", "partial_json": json.dumps(blk["input"])}
        for e, d in [("message_start", {"type": "message_start", "message": {"id": "msg_sa202", "type": "message", "role": "assistant", "model": model, "content": [], "stop_reason": None, "stop_sequence": None, "usage": {"input_tokens": 1, "output_tokens": 0}}}),
                     ("content_block_start", {"type": "content_block_start", "index": 0, "content_block": st}),
                     ("content_block_delta", {"type": "content_block_delta", "index": 0, "delta": de}),
                     ("content_block_stop", {"type": "content_block_stop", "index": 0}),
                     ("message_delta", {"type": "message_delta", "delta": {"stop_reason": stop, "stop_sequence": None}, "usage": {"output_tokens": 1}}),
                     ("message_stop", {"type": "message_stop"})]:
            self.wfile.write(("event: %s\ndata: %s\n\n" % (e, json.dumps(d))).encode()); self.wfile.flush()
        self.close_connection = True
s = http.server.ThreadingHTTPServer(("127.0.0.1", 0), H); open(PORTF, "w").write(str(s.server_address[1])); s.serve_forever()
PY

cat > "$ROOT/tools/pty.py" <<'PY'
# 用法：STEPS='[...]' python3 -I pty.py <timeout秒> <bin> [args...]；step: {"send":s} {"wait":regex,"t":秒} {"sleep":秒}
import fcntl, json, os, pty, re, select, struct, subprocess, sys, termios, time
tmo, argv = sys.argv[1], sys.argv[2:]
m, s = pty.openpty(); fcntl.ioctl(s, termios.TIOCSWINSZ, struct.pack("HHHH", 40, 160, 0, 0))
env = dict(os.environ, TERM="xterm-256color", COLUMNS="160", LINES="40")
p = subprocess.Popen(["timeout", tmo] + argv, stdin=s, stdout=s, stderr=s, close_fds=True, env=env, start_new_session=True)
os.close(s); fcntl.fcntl(m, fcntl.F_SETFL, os.O_NONBLOCK); out = bytearray()
def pump(dt):
    end = time.time() + dt
    while time.time() < end and len(out) < (1 << 20):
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
    if "send" in st: os.write(m, st["send"].encode())
    elif "sleep" in st: pump(st["sleep"])
    elif "wait" in st:
        end = time.time() + st.get("t", 10)
        while time.time() < end:
            if not pump(0.3) or re.search(st["wait"], clean(bytes(out))): break
pump(1)
try: os.killpg(p.pid, 15); p.wait(timeout=5)
except Exception:
    try: os.killpg(p.pid, 9)
    except Exception: pass
sys.stdout.write(clean(bytes(out)).replace("\r", "")); print("\n<<RC %s>>" % p.returncode)
PY

SCEN="$ROOT/scen.json"; LOG="$ROOT/stub.log"; : > "$LOG"; echo '{"mode":"text"}' > "$SCEN"
timeout 290 python3 -I "$ROOT/tools/stub.py" "$ROOT/port" "$SCEN" "$LOG" & SP=$!
trap 'kill $SP 2>/dev/null' EXIT
for _ in $(seq 1 30); do [ -s "$ROOT/port" ] && break; sleep 0.2; done
export OMMD_BASE_URL="http://127.0.0.1:$(cat "$ROOT/port")"
echo "  stub=$OMMD_BASE_URL；HOME=$HOME；$(timeout 30 "$BIN" --version </dev/null 2>&1 | head -200 | head -1)"
scen() { printf '%s\n' "$1" > "$SCEN"; : > "$LOG"; }
main_reqs() { jq -c 'select(.classifier|not)' "$LOG"; }
first_sent_tools() { jq -rs '[.[]|select(.classifier|not)][0] // {} | (.tools // [])|sort|join(", ")' "$LOG"; }
first_sys() { jq -rs '[.[]|select(.classifier|not)][0].system // ""' "$LOG"; }

# 1 AC-202-01：OMMD_DEBUG=1 -p "hi" stderr 的 tools 清單＝實際送出；互動路徑清單一致。
scen '{"mode":"text"}'
ERR1=$(OMMD_DEBUG=1 timeout 60 "$BIN" -p "hi" </dev/null 2>&1 >/dev/null | head -200)
L1=$(grep -c '^ommd: tools: \[' <<<"$ERR1")
P1=$(grep '^ommd: tools: \[' <<<"$ERR1" | head -1 | sed -e 's/^ommd: tools: \[//' -e 's/\]$//')
S1=$(first_sent_tools)
if [ "$L1" -eq 1 ] && [ -n "$P1" ] && [ "$P1" = "$S1" ]; then ok 1a "print 路徑 stderr 清單（1 行）＝送出清單：[$P1]"
else ng 1a "print 路徑：tools 行數=$L1；stderr=[$P1]；送出=[$S1]"; fi
scen '{"mode":"text"}'; mkdir -p "$ROOT/i1"
SCR=$(cd "$ROOT/i1" && OMMD_DEBUG=1 STEPS='[{"wait":"[>❯] ","t":20},{"sleep":1.5},{"send":"hi"},{"sleep":0.5},{"send":"\r"},{"wait":"SA202-OK","t":30},{"sleep":1},{"send":"/exit"},{"sleep":0.5},{"send":"\r"},{"sleep":2}]' timeout 90 python3 -I "$ROOT/tools/pty.py" 60 "$BIN" | head -c 400000)
I1=$(grep -o 'ommd: tools: \[[^]]*\]' <<<"$SCR" | head -1 | sed -e 's/^ommd: tools: \[//' -e 's/\]$//')
SI=$(first_sent_tools)
# D-065（v0.10.0 起）：-p 不提供 EnterPlanMode、ExitPlanMode，其餘必須完全相同；v0.8.0、v0.9.0 沒有 D-065，兩邊必須完全相同。
case "$(timeout 30 "$BIN" --version </dev/null 2>&1 | head -1)" in *" 0.8."*|*" 0.9."*) WANT1c="";; *) WANT1c="EnterPlanMode ExitPlanMode";; esac
lst() { tr -d ' ' <<<"$1" | tr ',' '\n' | sort; }
ONLY_I=$(comm -23 <(lst "$SI") <(lst "$S1") | paste -sd' '); ONLY_P=$(comm -13 <(lst "$SI") <(lst "$S1") | paste -sd' ')
if [ -n "$I1" ] && [ "$I1" = "$SI" ] && [ -n "$S1" ] && [ "$ONLY_I" = "$WANT1c" ] && [ -z "$ONLY_P" ]; then ok 1c "互動 stderr 清單＝互動送出清單；與 print 相比只多 [${ONLY_I}]（應為 [${WANT1c}]）、print 沒有多的"
else ng 1c "只有互動有=[$ONLY_I]（應為 [$WANT1c]）；只有 print 有=[$ONLY_P]（應為空）；互動 stderr=[$I1]；互動送出=[$SI]；print=[$P1]"; echo "$SCR" | tail -15; fi
miss=""; for t in bash read write edit glob grep; do grep -qw "$t" <<<", $S1," || miss="$miss $t"; done
if [ -z "$miss" ]; then ok 1d "print 路徑預設送出含 bash/read/write/edit/glob/grep（FR-202-01）"; else ng 1d "print 路徑預設缺：$miss"; fi

# 3 AC-202-03：system 含 base prompt（"You are ommd"）；append 後同時含 APPEND_MARKER_XYZ。
mkdir -p "$ROOT/p3"
scen '{"mode":"text"}'; (cd "$ROOT/p3" && timeout 60 "$BIN" -p "hi" </dev/null 2>&1 | head -200 >/dev/null); S3a=$(first_sys)
if [[ "$S3a" == *"You are ommd"* ]]; then ok 3a "未給 append：system 非空（${#S3a} 字元）且含 base prompt"; else ng 3a "system 缺 base prompt（長度 ${#S3a}）"; fi
scen '{"mode":"text"}'; (cd "$ROOT/p3" && timeout 60 "$BIN" -p "hi" --append-system-prompt "APPEND_MARKER_XYZ" </dev/null 2>&1 | head -200 >/dev/null); S3b=$(first_sys)
if [[ "$S3b" == *"You are ommd"* && "$S3b" == *"APPEND_MARKER_XYZ"* ]]; then ok 3b "append 後 system 同時含 base prompt 與 APPEND_MARKER_XYZ"
else ng 3b "append 後 system：base=$([[ "$S3b" == *"You are ommd"* ]] && echo 有 || echo 無)、append=$([[ "$S3b" == *APPEND_MARKER_XYZ* ]] && echo 有 || echo 無)"; fi

# 4 AC-202-04：專案指令檔（ommd REQ-008 檔名 AGENTS.md）內容在 base 之後、append 之前。
P4="$ROOT/p4"; mkdir -p "$P4/.git"; echo "CLAUDEMD_MARKER_SA202" > "$P4/AGENTS.md"
scen '{"mode":"text"}'; (cd "$P4" && timeout 60 "$BIN" -p "hi" --append-system-prompt "APPEND_MARKER_XYZ" </dev/null 2>&1 | head -200 >/dev/null); S4=$(first_sys)
pos() { local t=${S4%%"$1"*}; [[ "$t" == "$S4" ]] && echo -1 || echo ${#t}; }
b=$(pos "You are ommd"); c=$(pos "CLAUDEMD_MARKER_SA202"); a=$(pos "APPEND_MARKER_XYZ")
if [ "$b" -ge 0 ] && [ "$c" -gt "$b" ] && [ "$a" -gt "$c" ]; then ok 4 "順序 base($b) < AGENTS.md($c) < append($a)"
else ng 4 "順序或內容不符：base=$b AGENTS.md=$c append=$a"; fi
P4b="$ROOT/p4b"; mkdir -p "$P4b/.git"; echo "CLAUDEMD_ONLY_SA202" > "$P4b/CLAUDE.md"
scen '{"mode":"text"}'; (cd "$P4b" && timeout 60 "$BIN" -p "hi" </dev/null 2>&1 | head -200 >/dev/null)
info 4x "觀察：專案只有 CLAUDE.md（無 AGENTS.md）時 system 含其內容＝$(first_sys | grep -q CLAUDEMD_ONLY_SA202 && echo 是 || echo 否)"

# 2 AC-202-02：-p 改檔 → 檔案已改；read 與 edit 由 ommd 執行；無 bash sed -i／cat／grep。
P2="$ROOT/p2"; mkdir -p "$P2"; TF="$P2/t.txt"; echo "alpha" > "$TF"
scen "$(jq -nc --arg p "$TF" '{mode:"edit",path:$p}')"
OUT2=$(cd "$P2" && timeout 90 "$BIN" -p "把 $TF 內的 alpha 改成 beta，只改一處" --permission-mode acceptEdits --output-format stream-json --verbose </dev/null 2>/dev/null | head -2000)
USES=$(grep '^{' <<<"$OUT2" | jq -rc 'select(.type=="assistant")|.message.content[]?|select(.type=="tool_use")|[.name,(.input.command // "")]' 2>/dev/null)
TRS=$(grep '^{' <<<"$OUT2" | jq -rc 'select(.type=="user")|.message.content[]?|select(.type=="tool_result")|(.is_error // false|tostring)+" "+(.content|tostring|.[0:100])' 2>/dev/null)
if [ "$(cat "$TF")" = "beta" ]; then ok 2a "檔案已改為 beta"; else ng 2a "檔案內容=$(head -c 80 "$TF")；tool_result：$(head -c 300 <<<"$TRS")"; fi
if grep -q '^\["read"' <<<"$USES" && grep -Eq '^\["(edit|write)"' <<<"$USES" && ! grep -q '^true' <<<"$TRS"; then ok 2b "read 與 edit 皆執行成功（tool_use：$(tr '\n' ' ' <<<"$USES")）"
else ng 2b "tool_use=[$(tr '\n' ' ' <<<"$USES")]；tool_result=[$(tr '\n' '|' <<<"$TRS" | head -c 300)]"; fi
if grep -qi '^\["bash"' <<<"$USES"; then ng 2c "出現 bash 呼叫：$(grep -i '^\["bash"' <<<"$USES" | head -3)"; else ok 2c "全程無 bash（無 sed -i／cat／grep）"; fi
S2=$(first_sys)
if grep -qiE 'dedicated tool|instead of (using )?bash|prefer.*(read|edit|grep|glob)' <<<"$S2"; then ok 2d "送出 system 含專用工具優先指引：$(grep -oiE '[^.]*(dedicated tool|instead of (using )?bash)[^.]*' <<<"$S2" | head -1 | cut -c1-160)"
else ng 2d "送出 system 未見專用工具優先指引"; fi

# 5 AC-202-05：OMMD_MAX_ITERATIONS=2 → error_max_turns ＋ 進度摘要；不得空輸出。
P5="$ROOT/p5"; mkdir -p "$P5"
scen "$(jq -nc --arg d "$P5" '{mode:"maxturns",dir:$d}')"
OUT5=$(cd "$P5" && OMMD_MAX_ITERATIONS=2 timeout 90 "$BIN" -p "在目前目錄建立 file1.txt 到 file5.txt" --permission-mode acceptEdits --output-format json </dev/null 2>&1 | head -400)
J5=$(grep '^{' <<<"$OUT5" | tail -1)
ST5=$(jq -r '.subtype // empty' <<<"$J5" 2>/dev/null)
if [ "$ST5" = "error_max_turns" ] && grep -q 'Progress so far' <<<"$OUT5" && grep -q 'exceeded maximum iterations (2)' <<<"$OUT5"; then
  ok 5 "subtype=error_max_turns；訊息含 exceeded maximum iterations (2) 與 Progress so far（建立 $(ls "$P5" | grep -c '^file') 檔）"
elif [ -z "$OUT5" ]; then ng 5 "空輸出"
else ng 5 "subtype=${ST5:-無}：$(tail -c 500 <<<"$OUT5")"; fi

# 6 AC-202-06：OMMD_NO_PROGRESS_LIMIT=2 ＋ 連續相同 read → 中止、含 no progress 與進度清單。
P6="$ROOT/p6"; mkdir -p "$P6"; echo np > "$P6/np.txt"
scen "$(jq -nc --arg p "$P6/np.txt" '{mode:"noprog",path:$p}')"
OUT6=$(cd "$P6" && OMMD_NO_PROGRESS_LIMIT=2 timeout 90 "$BIN" -p "讀 np.txt" </dev/null 2>&1 | head -400)
NREQ6=$(main_reqs | wc -l)
if grep -q 'no progress detected' <<<"$OUT6" && grep -q 'Progress so far' <<<"$OUT6"; then
  ok 6 "中止（主請求 $NREQ6 次）：$(grep -o 'no progress detected[^;]*' <<<"$OUT6" | head -1 | cut -c1-150)"
else ng 6 "未見 no progress 中止（主請求 $NREQ6 次）：$(tail -c 500 <<<"$OUT6")"; fi
info 56 "#5 與 #6 可區分：#5 含 no progress=$(grep -c 'no progress detected' <<<"$OUT5")；#6 含 exceeded maximum iterations=$(grep -c 'exceeded maximum iterations' <<<"$OUT6")"

# 7 AC-202-07：cargo test 不在本機跑（沙盒禁止）；以 CI run 為證，見驗收檔。
skip 7 "本機不跑 cargo（沙盒限制）；以 CI run 50612565003 為證，見驗收檔"
# 8 AC-202-08：參考性，不自動化。
skip 8 "參考性驗收（lead 以 swe-ommd 重跑觀察），不作為 gate"
info cls "分類器請求次數（全程最後一段）：$(jq -c 'select(.classifier)' "$LOG" | wc -l)"
exit $fail
