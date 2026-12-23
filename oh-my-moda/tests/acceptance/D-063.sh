#!/usr/bin/env bash
# 驗收腳本 D-063（defect，無 REQ；依據：/home/ubuntu/Workspace/oh-my-moda/oh-my-moda/docs/requirements/backlog.md D-063 列「驗收」＋
#   /home/ubuntu/Workspace/oh-my-moda/handoff/D-063-swe-20261979.md 修正範圍）。
# 用法：bash <本檔> <沙盒路徑> <執行檔名，例 ommd>
# 模型請求只打 127.0.0.1 stub（隨機假金鑰，記錄請求與 tool_result）；HOME＝$SB/D-063-home；settings 權限 bypassPermissions（讓 bash／todowrite 實際執行）。
# 約 60 秒。
. "$(dirname "${BASH_SOURCE[0]}")/ommd_tmp.bash"   # ommd 的暫存目錄放在本次沙盒，結束時刪除
set -u; SB=${1:?沙盒}; BIN=${2:-ommd}; cd "$SB" || exit 2; fail=0
ok()   { echo "PASS $1 $2"; }
ng()   { echo "FAIL $1 $2"; fail=1; }
skip() { echo "SKIP $1 $2"; }
info() { echo "INFO $1 $2"; }
command -v jq >/dev/null || { echo "需要 jq"; exit 2; }
for v in $(env | sed -n 's/^\(\(OMMD\|MODA\|ANTHROPIC\|CLAUDE_CODE\)_[A-Za-z0-9_]*\)=.*/\1/p'); do unset "$v"; done
export OMMD_TRUST_WORKSPACE=1   # D-114：視同已信任測試資料夾，不出現信任對話框；沒有 D-114 的版本會忽略
BINP=$(command -v "$BIN") || { echo "找不到 $BIN"; exit 2; }

ROOT="$SB/acc-d063-$(date +%H%M%S)-$$"; mkdir -p "$ROOT/tools" "$ROOT/proj" "$ROOT/out" || exit 2
export HOME="$SB/D-063-home-$(date +%H%M%S)-$$"; mkdir -p "$HOME/.ommd" || exit 2
printf '%s\n' '{"permissions":{"mode":"bypassPermissions"}}' > "$HOME/.ommd/settings.json"
SDIR="$HOME/.moda/sessions"
export OMMD_API_KEY="d063-$(head -c12 /dev/urandom | od -An -tx1 | tr -d ' \n')"
export OMMD_MODEL=moda-d063
RND=$(head -c4 /dev/urandom | od -An -tx1 | tr -d ' \n')

# stub：k＝最後一則「非 tool_result」user 訊息之後的 assistant 數，回 scen.turns[k]；每請求記 k、回覆、tool_result 內容
cat > "$ROOT/tools/stub.py" <<'PY'
import json, sys, http.server
PORTF, SCEN, LOG = sys.argv[1], sys.argv[2], sys.argv[3]
def is_tr(m):
    c = m.get("content")
    return isinstance(c, list) and any(isinstance(b, dict) and b.get("type") == "tool_result" for b in c)
def is_prompt(m):  # 使用者提示＝字串內容或含 text 區塊（續接時前輪 tool_result 可能與新提示併在同一則 user 訊息）
    c = m.get("content")
    return m.get("role") == "user" and (isinstance(c, str) or any(isinstance(b, dict) and b.get("type") == "text" for b in c or []))
class H(http.server.BaseHTTPRequestHandler):
    def log_message(self, *a): pass
    def _json(self, obj):
        b = json.dumps(obj).encode()
        self.send_response(200); self.send_header("content-type", "application/json")
        self.send_header("content-length", str(len(b))); self.end_headers(); self.wfile.write(b)
    def do_GET(self): self._json({"data": [{"id": "moda-d063", "type": "model", "display_name": "moda-d063"}], "has_more": False})
    def do_POST(self):
        req = json.loads(self.rfile.read(int(self.headers.get("content-length") or 0)) or b"{}")
        model = req.get("model", "moda-d063"); turns = json.load(open(SCEN))["turns"]
        msgs = req.get("messages") or []
        k = 0
        for m in reversed(msgs):
            if is_prompt(m): break
            if m.get("role") == "assistant": k += 1
        last = msgs[-1] if msgs else {}
        trs = [b for b in last.get("content") if isinstance(b, dict) and b.get("type") == "tool_result"] if (k > 0 and is_tr(last)) else []
        t = turns[min(k, len(turns) - 1)]
        with open(LOG, "a") as f:
            f.write(json.dumps({"path": self.path, "k": k, "nmsgs": len(msgs), "reply": t.get("tool") or t.get("text"), "roles": [(m.get("role"), [b.get("type") for b in m["content"]] if isinstance(m.get("content"), list) else "str") for m in msgs],
                                "tools": [x.get("name") for x in req.get("tools") or []], "tool_results": trs}, ensure_ascii=False) + "\n")
        if "tool" in t: blk = {"type": "tool_use", "id": "toolu_d063_%d_%d" % (len(msgs), k), "name": t["tool"], "input": t.get("input", {})}; stop = "tool_use"
        else: blk = {"type": "text", "text": t["text"]}; stop = "end_turn"
        if not req.get("stream"):
            return self._json({"id": "msg_%d" % k, "type": "message", "role": "assistant", "model": model, "content": [blk],
                               "stop_reason": stop, "stop_sequence": None, "usage": {"input_tokens": 3, "output_tokens": 2}})
        self.send_response(200); self.send_header("content-type", "text/event-stream"); self.end_headers()
        if blk["type"] == "text": st, de = {"type": "text", "text": ""}, {"type": "text_delta", "text": blk["text"]}
        else: st, de = dict(blk, input={}), {"type": "input_json_delta", "partial_json": json.dumps(blk["input"])}
        for e, d in [("message_start", {"type": "message_start", "message": {"id": "msg_%d" % k, "type": "message", "role": "assistant", "model": model, "content": [], "stop_reason": None, "stop_sequence": None, "usage": {"input_tokens": 3, "output_tokens": 0}}}),
                     ("content_block_start", {"type": "content_block_start", "index": 0, "content_block": st}),
                     ("content_block_delta", {"type": "content_block_delta", "index": 0, "delta": de}),
                     ("content_block_stop", {"type": "content_block_stop", "index": 0}),
                     ("message_delta", {"type": "message_delta", "delta": {"stop_reason": stop, "stop_sequence": None}, "usage": {"output_tokens": 2}}),
                     ("message_stop", {"type": "message_stop"})]:
            self.wfile.write(("event: %s\ndata: %s\n\n" % (e, json.dumps(d))).encode()); self.wfile.flush()
        self.close_connection = True
s = http.server.ThreadingHTTPServer(("127.0.0.1", 0), H); open(PORTF, "w").write(str(s.server_address[1])); s.serve_forever()
PY
# PTY 驅動（同 SA-203.sh）：STEPS JSON（send／wait regex／sleep／mark），160x40，回應 CPR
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
    elif "mark" in st: out.extend(("\n<<MARK %s>>\n" % st["mark"]).encode())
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

SCEN="$ROOT/scen.json"; LOG="$ROOT/stub.log"; : > "$LOG"; echo '{"turns":[{"text":"x"}]}' > "$SCEN"
timeout 600 python3 -I "$ROOT/tools/stub.py" "$ROOT/port" "$SCEN" "$LOG" & SP=$!
trap 'kill $SP 2>/dev/null' EXIT
for _ in $(seq 1 20); do [ -s "$ROOT/port" ] && break; sleep 0.3; done
export OMMD_BASE_URL="http://127.0.0.1:$(cat "$ROOT/port")"
cd "$ROOT/proj" || exit 2
echo "  stub=$OMMD_BASE_URL；HOME=$HOME；BIN=$BINP；$(timeout 30 "$BIN" --version </dev/null 2>&1 | head -200 | head -1)"

# 情境工具輸入
MARK_P="D063-P-$RND"; MARK_I="D063-I-$RND"
BASH_ENV_CMD='printf "SID=[%s]\n" "${OMMD_SESSION_ID:-<unset>}"'
BASH_USAGE_CMD="printf 'SID=[%s]\n' \"\${OMMD_SESSION_ID:-<unset>}\"; timeout 30 $BINP usage </dev/null 2>&1 | head -40"
scen() { jq -nc --argjson t "$1" '{turns:$t}' > "$SCEN"; : > "$LOG"; }
todo_create() { jq -nc --arg c "$1" '{tool:"todowrite",input:{operation:"create",content:$c}}'; }
bash_turn()   { jq -nc --arg c "$1" '{tool:"bash",input:{command:$c}}'; }
# tr_n <n>：stub log 中本次執行第 n 則 tool_result（is_error|內容，壓成單行）
tr_n() { jq -r '.tool_results[]? | ((.is_error // false)|tostring) + "|" + (.content|if type=="string" then . else (map(.text? // tostring)|join(" ")) end)' "$LOG" | sed -n "${1}p" | tr '\n' ' ' | cut -c1-400; }
newsess() { comm -13 <(printf '%s\n' "$1" | sort) <(ls "$SDIR" 2>/dev/null | sed -n 's/^\([0-9a-f-]\{36\}\)\.json$/\1/p' | sort); }
sessids() { ls "$SDIR" 2>/dev/null | sed -n 's/^\([0-9a-f-]\{36\}\)\.json$/\1/p'; }
todos_of() { jq -c '[.todos[]?.content]' "$SDIR/$1.json" 2>/dev/null; }

# ---------- 1／2：-p 新會話：模型呼叫 todowrite create → bash 印 OMMD_SESSION_ID ----------
scen "[$(todo_create "$MARK_P"),$(bash_turn "$BASH_ENV_CMD"),{\"text\":\"D063-DONE\"}]"
before=$(sessids)
timeout 90 "$BIN" -p --output-format stream-json --verbose --max-turns 5 "D-063 print test" </dev/null 2>&1 | head -200 > "$ROOT/out/p1.txt"
RC=${PIPESTATUS[0]}
NEW=$(newsess "$before"); NNEW=$(printf '%s' "$NEW" | grep -c .)
INITSID=$(grep '^{' "$ROOT/out/p1.txt" | jq -r 'select(.type=="system" and .subtype=="init") | .session_id // empty' 2>/dev/null | head -1)
SID_P=$(printf '%s\n' "$NEW" | head -1)
TR1=$(tr_n 1); TR2=$(tr_n 2)
echo "  -p rc=$RC；新 session 檔 $NNEW 個：$SID_P；init.session_id=${INITSID:-<無>}"
echo "  tool_result#1（todowrite）：$TR1"
echo "  tool_result#2（bash）：$TR2"
TODOS=$( [ -n "$SID_P" ] && todos_of "$SID_P")
if [ "$NNEW" = 1 ] && [[ "$TR1" == false\|* ]] && [[ "$TR1" == *"$MARK_P"* ]] && [[ "$TODOS" == *"$MARK_P"* ]]; then
  ok 1 "-p todowrite create 成功（is_error=false）；$SID_P.json .todos=$TODOS"
else
  ng 1 "-p todowrite：新 session=$NNEW、tool_result=$(cut -c1-200 <<<"$TR1")、todos=${TODOS:-<無>}"; tail -20 "$ROOT/out/p1.txt"
fi
if [ "$NNEW" = 1 ] && [[ "$TR2" == *"SID=[$SID_P]"* ]] && { [ -z "$INITSID" ] || [ "$INITSID" = "$SID_P" ]; }; then
  ok 2 "-p bash 子程序 OMMD_SESSION_ID=$SID_P（＝新 session 檔名${INITSID:+＝init.session_id}）"
else
  ng 2 "-p bash：tool_result=$(cut -c1-200 <<<"$TR2")；期望 SID=[$SID_P]（init=${INITSID:-無}）"
fi

# ---------- 3：互動模式（PTY）：todowrite create → bash 印 OMMD_SESSION_ID ----------
scen "[$(todo_create "$MARK_I"),$(bash_turn "$BASH_ENV_CMD"),{\"text\":\"D063-IDONE\"}]"
before=$(sessids)
STEPS='[{"wait":"[>❯] ","t":25},{"sleep":2},{"send":"D-063 interactive test"},{"sleep":0.5},{"send":"\r"},{"wait":"D063-IDONE","t":40},{"sleep":2},{"mark":"END"},{"send":"/exit"},{"sleep":0.5},{"send":"\r"},{"sleep":3}]'
STEPS="$STEPS" timeout 120 python3 -I "$ROOT/tools/pty.py" 100 "$BIN" </dev/null 2>&1 | head -c 1000000 > "$ROOT/out/i1.txt"
NEW=$(newsess "$before"); NNEW=$(printf '%s' "$NEW" | grep -c .); SID_I=$(printf '%s\n' "$NEW" | head -1)
TR1=$(tr_n 1); TR2=$(tr_n 2); TODOS=$( [ -n "$SID_I" ] && todos_of "$SID_I")
echo "  互動：新 session 檔 $NNEW 個：$SID_I；畫面 DONE=$(grep -c 'D063-IDONE' "$ROOT/out/i1.txt")；$(grep -o '<<WAIT[^>]*>>' "$ROOT/out/i1.txt" | tr '\n' ' ')"
echo "  tool_result#1（todowrite）：$TR1"
echo "  tool_result#2（bash）：$TR2"
if [ "$NNEW" = 1 ] && [[ "$TR1" == false\|* ]] && [[ "$TODOS" == *"$MARK_I"* ]] && [[ "$TR2" == *"SID=[$SID_I]"* ]]; then
  ok 3 "互動 todowrite 成功（$SID_I.json .todos=$TODOS）；bash 子程序 OMMD_SESSION_ID=$SID_I（＝該會話）"
else
  ng 3 "互動：新 session=$NNEW、todowrite=$(cut -c1-160 <<<"$TR1")、todos=${TODOS:-<無>}、bash=$(cut -c1-160 <<<"$TR2")"
  grep -v '^\s*$' "$ROOT/out/i1.txt" | tail -25
fi

# ---------- 4／5：-p --resume <1 的會話>：bash 印 id＋跑 ommd usage；todowrite list 讀回前一輪待辦 ----------
if [ -n "$SID_P" ]; then
  scen "[$(bash_turn "$BASH_USAGE_CMD"),{\"tool\":\"todowrite\",\"input\":{\"operation\":\"list\"}},{\"text\":\"D063-RDONE\"}]"
  before=$(sessids)
  timeout 90 "$BIN" -p --resume "$SID_P" --output-format stream-json --verbose --max-turns 5 "D-063 resume test" </dev/null 2>&1 | head -200 > "$ROOT/out/r1.txt"
  RC=${PIPESTATUS[0]}
  NEW=$(newsess "$before"); NNEW=$(printf '%s' "$NEW" | grep -c .)
  TR1=$(tr_n 1); TR2=$(tr_n 2)
  echo "  resume rc=$RC；新 session 檔 $NNEW 個 ${NEW:-}"
  echo "  tool_result#1（bash：env＋ommd usage）：$(cut -c1-400 <<<"$TR1")"
  echo "  tool_result#2（todowrite list）：$TR2"
  CUR=$SID_P; [ "$NNEW" = 1 ] && CUR=$(printf '%s\n' "$NEW" | head -1) && info 4 "--resume 產生新 session 檔 $CUR（以新檔為目前會話比對）"
  if [[ "$TR1" == *"SID=[$CUR]"* ]] && [[ "$TR2" == false\|* ]] && [[ "$TR2" == *"$MARK_P"* ]]; then
    ok 4 "-p --resume：bash 子程序 OMMD_SESSION_ID=$CUR（＝續接會話）；todowrite list 讀回前一輪 $MARK_P"
  else
    ng 4 "-p --resume：bash=$(cut -c1-160 <<<"$TR1")；todowrite list=$(cut -c1-160 <<<"$TR2")；期望 SID=[$CUR] 且含 $MARK_P"
    tail -20 "$ROOT/out/r1.txt"
  fi
  if [[ "$TR1" == *"總輸入 tokens"* ]] && [[ "$TR1" != *"資料不足"* ]]; then
    ok 5 "會話內 Bash 跑 ommd usage 取得目前會話：$(grep -o '總輸入 tokens：[0-9]*' <<<"$TR1" | head -1)、$(grep -o '總輸出 tokens：[0-9]*' <<<"$TR1" | head -1)"
  else
    ng 5 "會話內 ommd usage 未取得目前會話：$(cut -c1-200 <<<"$TR1")"
  fi
else
  ng 4 "-p 未產生 session，無法測 --resume"; ng 5 "同上"
fi
# 對照：會話外（無 OMMD_SESSION_ID）跑 ommd usage → 應為「資料不足」（證明 5 的判定確實依賴匯出的環境變數）
CTL=$(timeout 30 "$BIN" usage </dev/null 2>&1 | head -200 | grep -m1 'Session 區塊')
info 5 "對照：會話外 ommd usage → $CTL"

exit $fail
