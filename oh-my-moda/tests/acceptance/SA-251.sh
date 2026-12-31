#!/usr/bin/env bash
# 驗收腳本 SA-251（REQ：/home/ubuntu/Workspace/oh-my-moda/oh-my-moda/docs/requirements/sa/REQ-241-task-management.md）。用法：bash <本檔> <沙盒路徑> <執行檔名，例 ommd>
# rc.2 重驗版：模型請求只打 127.0.0.1 stub（隨機假金鑰；依「最後一則使用者提示」所含關鍵字選劇本；記錄 system、tools、tool_result）。
# 黑箱觀察 ommd 端：todowrite 工具是否提供、工具執行結果、會話檔 $HOME/.moda/sessions/<id>.json 的 .todos 狀態、送給模型的 system prompt 與歷史。
# 互動會話（PTY 160x40，預設權限模式，核准選單一律選 1（Yes））連續三輪：AC-241-01 → 02 → 03。約 60 秒。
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
ROOT="$SB/acc-sa251-$(date +%H%M%S)-$$"; mkdir -p "$ROOT/tools" "$ROOT/proj" "$ROOT/out" || exit 2
export HOME="$SB/SA-251-home-$(date +%H%M%S)-$$"; mkdir -p "$HOME" || exit 2
SDIR="$HOME/.moda/sessions"
export OMMD_API_KEY="sa251-$(head -c12 /dev/urandom | od -An -tx1 | tr -d ' \n')"
export OMMD_MODEL=moda-sa251

cat > "$ROOT/tools/stub.py" <<'PY'
import json, sys, http.server
PORTF, SCEN, LOG = sys.argv[1], sys.argv[2], sys.argv[3]
def is_prompt(m):
    c = m.get("content")
    return m.get("role") == "user" and (isinstance(c, str) or any(isinstance(b, dict) and b.get("type") == "text" for b in c or []))
def text_of(m):
    c = m.get("content")
    return c if isinstance(c, str) else " ".join(b.get("text", "") for b in c if isinstance(b, dict) and b.get("type") == "text")
class H(http.server.BaseHTTPRequestHandler):
    def log_message(self, *a): pass
    def _json(self, obj):
        b = json.dumps(obj).encode()
        self.send_response(200); self.send_header("content-type", "application/json")
        self.send_header("content-length", str(len(b))); self.end_headers(); self.wfile.write(b)
    def do_GET(self): self._json({"data": [{"id": "moda-sa251", "type": "model", "display_name": "moda-sa251"}], "has_more": False})
    def do_POST(self):
        req = json.loads(self.rfile.read(int(self.headers.get("content-length") or 0)) or b"{}")
        model = req.get("model", "moda-sa251"); scen = json.load(open(SCEN))
        msgs = req.get("messages") or []
        sysp = req.get("system") or ""
        if isinstance(sysp, list): sysp = "\n".join(b.get("text", "") for b in sysp if isinstance(b, dict))
        if "permission classifier" in json.dumps(req)[:200000].lower():
            blk = {"type": "text", "text": "allow"}; stop = "end_turn"; key = "classifier"; k = 0
        else:
            k = 0; prompt = ""
            for m in reversed(msgs):
                if is_prompt(m): prompt = text_of(m); break
                if m.get("role") == "assistant": k += 1
            key = next((x for x in scen if x in prompt), None)
            turns = scen.get(key) or [{"text": "SA251-NOKEY"}]
            t = turns[min(k, len(turns) - 1)]
            if "tool" in t: blk = {"type": "tool_use", "id": "toolu_sa251_%d_%d" % (len(msgs), k), "name": t["tool"], "input": t.get("input", {})}; stop = "tool_use"
            else: blk = {"type": "text", "text": t["text"]}; stop = "end_turn"
        trs = []
        if msgs and isinstance(msgs[-1].get("content"), list):
            trs = [b for b in msgs[-1]["content"] if isinstance(b, dict) and b.get("type") == "tool_result"]
        with open(LOG, "a") as f:
            f.write(json.dumps({"path": self.path, "key": key, "k": k, "nmsgs": len(msgs), "system": sysp,
                                "tools": [x.get("name") for x in req.get("tools") or []], "tool_results": trs,
                                "history": json.dumps(msgs, ensure_ascii=False)[:20000]}, ensure_ascii=False) + "\n")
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
cat > "$ROOT/tools/pty.py" <<'PY'
# 用法：STEPS='[...]' python3 -I pty.py <timeout秒> <bin> [args...]
# step: {"snap":名}（SA-251 新增） {"send":s} {"wait":regex,"t":秒} {"sleep":秒} {"mark":名} {"yn":"y|n","until":regex,"t":秒}（期間每出現新的核准選單就以數字鍵回答：y→1、n→2）
import fcntl, json, os, pty, re, select, struct, subprocess, sys, termios, time
tmo, argv = sys.argv[1], sys.argv[2:]
m, s = pty.openpty(); ynpos = 0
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
def send(x): os.write(m, x.encode()); out.extend(("\n<<SEND %r>>\n" % x).encode())
for st in json.loads(os.environ["STEPS"]):
    if "send" in st: send(st["send"])
    elif "sleep" in st: pump(st["sleep"])
    elif "mark" in st: out.extend(("\n<<MARK %s>>\n" % st["mark"]).encode())
    elif "snap" in st:  # SA-251：把會話目錄快照到 $SNAPDST/<名>（觀察回合間狀態）
        import shutil; shutil.copytree(os.environ["SNAPSRC"], os.path.join(os.environ["SNAPDST"], st["snap"]), dirs_exist_ok=True)
    elif "wait" in st:
        start = len(out); end = time.time() + st.get("t", 10); hit = False
        while time.time() < end:
            if not pump(0.3): break
            if re.search(st["wait"], clean(bytes(out[start:]))): hit = True; break
        out.extend(("\n<<WAIT %r %s>>\n" % (st["wait"], "HIT" if hit else "MISS")).encode())
    elif "yn" in st:
        pos = ynpos; end = time.time() + st.get("t", 20); hit = False; asked = 0
        while time.time() < end:
            if not pump(0.3): break
            seg = clean(bytes(out[pos:]))
            if re.search(st["until"], seg): hit = True; break
            if re.search(r"Do you want to [^\n]*\?", seg):   # SA-355 M12：核准選單（Bash proceed／Write create、overwrite）；數字鍵直接作答（y→1、n→2），不送 Enter
                pump(0.5); send({"y": "1", "n": "2"}[st["yn"]]); pos = ynpos = len(out); asked += 1
        ynpos = max(ynpos, len(out)) if hit else ynpos
        out.extend(("\n<<YN answered=%d until %s>>\n" % (asked, "HIT" if hit else "MISS")).encode())
pump(1)
try: os.killpg(p.pid, 15); p.wait(timeout=5)
except Exception:
    try: os.killpg(p.pid, 9)
    except Exception: pass
sys.stdout.write(clean(bytes(out[:CAP]))); print("\n<<RC %s>>" % p.returncode)
PY

# 劇本：依使用者提示關鍵字（K1／K2／K3）選回覆序列
SCEN="$ROOT/scen.json"; LOG="$ROOT/stub.log"; : > "$LOG"
cat > "$SCEN" <<'J'
{"SA251-K1":[{"tool":"todowrite","input":{"operation":"create","content":"建立一個檔案"}},{"text":"SA251-T1-DONE 已記下待辦：建立一個檔案"}],
 "SA251-K2":[{"tool":"todowrite","input":{"operation":"mark_complete","id":"1"}},{"text":"SA251-T2-DONE 已將「建立一個檔案」標為完成"}],
 "SA251-K3":[{"tool":"todowrite","input":{"operation":"list"}},{"text":"SA251-T3-DONE"}]}
J
timeout 600 python3 -I "$ROOT/tools/stub.py" "$ROOT/port" "$SCEN" "$LOG" & SP=$!
trap 'kill $SP 2>/dev/null' EXIT
for _ in $(seq 1 20); do [ -s "$ROOT/port" ] && break; sleep 0.3; done
export OMMD_BASE_URL="http://127.0.0.1:$(cat "$ROOT/port")"
cd "$ROOT/proj" || exit 2
echo "  stub=$OMMD_BASE_URL；HOME=$HOME；$(timeout 30 "$BIN" --version </dev/null 2>&1 | head -200 | head -1)"

# 互動會話：三輪提示（同一會話）
STEPS='[{"wait":"[>❯] ","t":25},{"sleep":2},
 {"mark":"T1"},{"send":"SA251-K1 我需要先建立一個檔案，之後再寫入內容。"},{"sleep":0.5},{"send":"\r"},{"yn":"y","until":"SA251-T1-DONE","t":40},{"sleep":1.5},{"snap":"after1"},
 {"mark":"T2"},{"send":"SA251-K2 我已完成建立檔案。"},{"sleep":0.5},{"send":"\r"},{"yn":"y","until":"SA251-T2-DONE","t":40},{"sleep":1.5},{"snap":"after2"},
 {"mark":"T3"},{"send":"SA251-K3 我把 hello 寫入 notes.txt 了。"},{"sleep":0.5},{"send":"\r"},{"yn":"y","until":"SA251-T3-DONE","t":40},{"sleep":1.5},
 {"mark":"TODOS"},{"send":"/todos"},{"sleep":0.5},{"send":"\r"},{"sleep":3},
 {"mark":"END"},{"send":"/exit"},{"sleep":0.5},{"send":"\r"},{"sleep":3}]'
SNAPSRC="$SDIR" SNAPDST="$ROOT/out" STEPS="$STEPS" timeout 180 python3 -I "$ROOT/tools/pty.py" 150 "$BIN" </dev/null 2>&1 | head -c 1000000 > "$ROOT/out/i.txt"
echo "  互動：$(grep -o '<<\(WAIT\|YN\)[^>]*>>' "$ROOT/out/i.txt" | tr '\n' ' ')"
SID=$(ls "$SDIR" 2>/dev/null | sed -n 's/^\([0-9a-f-]\{36\}\)\.json$/\1/p' | head -1); SF="$SDIR/$SID.json"
NS=$(ls "$SDIR" 2>/dev/null | grep -c '\.json$')
echo "  會話檔 $NS 個：${SID:-<無>}；.todos=$(jq -c '.todos' "$SF" 2>/dev/null)"
# trk <key> <n>：該輪第 n 則 tool_result（is_error|內容）
trk() { jq -r --arg k "$1" 'select(.key==$k and .k>0) | .tool_results[]? | ((.is_error // false)|tostring) + "|" + (.content|if type=="string" then . else (map(.text? // tostring)|join(" ")) end)' "$LOG" | sed -n "${2}p" | tr '\n' ' ' | cut -c1-400; }
TOOLS=$(jq -r 'select(.key=="SA251-K1") | .tools | join(",")' "$LOG" | head -1)
info 0 "送模型 tools=$TOOLS"
SEG() { sed -n "/<<MARK $1>>/,/<<MARK $2>>/p" "$ROOT/out/i.txt"; }

# 1 AC-241-01：說「我需要先建立一個檔案」→ 待辦列表保留「建立一個檔案」（看第 1 輪結束時的會話快照）
TR1=$(trk SA251-K1 1); T1S=$(SEG T1 T2); S1="$ROOT/out/after1/$SID.json"; S2="$ROOT/out/after2/$SID.json"
echo "  第 1 輪後 .todos=$(jq -c '.todos' "$S1" 2>/dev/null)；第 2 輪後 .todos=$(jq -c '.todos' "$S2" 2>/dev/null)"
echo "  T1 tool_result：$TR1"
if [[ ",$TOOLS," == *,todowrite,* ]] && [[ "$TR1" == false\|* ]] && [[ "$TR1" == *建立一個檔案* ]] \
   && jq -e '.todos|any(.content=="建立一個檔案" and .status=="pending")' "$S1" >/dev/null 2>&1; then
  ok 1 "todowrite create 成功；第 1 輪後會話檔 .todos=$(jq -c '[.todos[]|{id,content,status}]' "$S1")"
else
  ng 1 "tools=$TOOLS；tool_result=$(cut -c1-200 <<<"$TR1")；第 1 輪後 todos=$(jq -c '.todos' "$S1" 2>/dev/null)"; grep -v '^\s*$' <<<"$T1S" | tail -15
fi

# 2 AC-241-02：說「我已完成建立檔案」→ 該項目標記為完成
TR2=$(trk SA251-K2 1)
echo "  T2 tool_result：$TR2"
if [[ "$TR2" == false\|* ]] && jq -e '.todos|any(.content=="建立一個檔案" and .status=="completed" and (.completed_at//0)>0)' "$S2" >/dev/null 2>&1; then
  ok 2 "todowrite mark_complete 成功；第 2 輪後 .todos=$(jq -c '[.todos[]|{id,content,status}]' "$S2")"
else
  ng 2 "tool_result=$(cut -c1-200 <<<"$TR2")；第 2 輪後 todos=$(jq -c '.todos' "$S2" 2>/dev/null)"; SEG T2 T3 | grep -v '^\s*$' | tail -15
fi

# 3 AC-241-03：D-336 已從系統提示刪除「完成待辦時主動建議標記完成」的指示；
#   此處反向核對 system prompt 不得殘留該句；todowrite list 行為本身不變。
SYS3=$(jq -r 'select(.key=="SA251-K3") | .system' "$LOG" | head -c 200000)
TR3=$(trk SA251-K3 1)
L3=$(grep -m1 -io 'proactively suggest marking[^.]*' <<<"$SYS3")
echo "  T3 system 殘留檢查：${L3:-<無>}；todowrite list：$(cut -c1-200 <<<"$TR3")"
if [ -z "$L3" ] && [[ "$TR3" == false\|* ]] && [[ "$TR3" == *completed* ]]; then
  ok 3 "system prompt 不再含「proactively suggest marking…」（D-336 已刪除）；list 讀回已完成狀態"
else
  ng 3 "system 指示殘留=${L3:-無}；list=$(cut -c1-200 <<<"$TR3")"
fi

# 補充（OQ-2，不計分）：互動 /todos、子命令 ommd todo list（帶會話 id）
info OQ2 "互動 /todos：$(SEG TODOS END | grep -v '<<' | grep -m2 -iE 'unknown|todo|建立' | tr '\n' ' ' | cut -c1-200)"
info OQ2 "ommd todo list --session-id 會話：$(timeout 30 "$BIN" todo list --session-id "$SID" </dev/null 2>&1 | head -200 | tr '\n' ' ' | cut -c1-200)"
# 疑點觀察：第 2 輪首個請求的最後一則 user 訊息區塊型別（前輪 assistant 文字是否被併入 user，D-077 類）
info D077 "第 2 輪首請求末則 user 區塊：$(jq -r 'select(.key=="SA251-K2" and .k==0) | .history' "$LOG" | jq -c '.[-1] | [.role, (.content|if type=="string" then "str" else map(.type + (if .type=="text" then ":" + (.text[:20]) else "" end)) end)]' 2>/dev/null)"
info 9 "互動畫面核准選單次數=$(grep -cE 'Do you want to [^?]*\?' "$ROOT/out/i.txt")"
exit $fail
