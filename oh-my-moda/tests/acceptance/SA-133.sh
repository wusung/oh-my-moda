#!/usr/bin/env bash
# 驗收腳本 SA-133（REQ：/home/ubuntu/Workspace/oh-my-moda/oh-my-moda/docs/requirements/sa/REQ-124-print-auto-mode-unchecked-action.md）
# 用法：bash <本檔> <沙盒路徑> <執行檔名，例 ommd>
# -p／SDK 在 auto mode 無法核實動作（分類器回覆無法解析／HTTP 500）時 is_error=true＋exit 1；
# CLAUDE_CODE_DISABLE_UNCHECKED_ACTIONS_ERROR 退回舊行為；互動不受影響；auto mode 未啟用不觸發。
# 模型請求只打 127.0.0.1 stub（隨機假金鑰、記錄請求）；HOME＝沙盒假 HOME。約 1 分鐘。
. "$(dirname "${BASH_SOURCE[0]}")/ommd_tmp.bash"   # ommd 的暫存目錄放在本次沙盒，結束時刪除
set -u; SB=${1:?沙盒}; BIN=${2:-ommd}; cd "$SB" || exit 2; fail=0
ok()   { echo "PASS $1 $2"; }
ng()   { echo "FAIL $1 $2"; fail=1; }
skip() { echo "SKIP $1 $2"; }
command -v jq >/dev/null || { echo "需要 jq"; exit 2; }
for v in $(env | sed -n 's/^\(\(OMMD\|MODA\|ANTHROPIC\|CLAUDE_CODE\)_[A-Za-z0-9_]*\)=.*/\1/p'); do unset "$v"; done
export OMMD_TRUST_WORKSPACE=1   # D-114：視同已信任測試資料夾，不出現信任對話框；沒有 D-114 的版本會忽略
# 版本閘：印出受測執行檔完整路徑與版本；設 QA_EXPECT_VER（例 0.9.0-rc.5）時版本不符即停止
VER=$(timeout 60 "$BIN" --version </dev/null 2>&1 | head -200 | head -1); echo "受測執行檔：$(command -v "$BIN")；$VER"
[ -z "${QA_EXPECT_VER:-}" ] || python3 -I /home/ubuntu/Workspace/oh-my-moda/scripts/py/ommd_version.py check "$QA_EXPECT_VER" <<<"$VER" || { echo "版本不符：預期 $QA_EXPECT_VER，停止"; exit 2; }

ROOT="$SB/acc-sa133-$(date +%s%N)"; mkdir -p "$ROOT/proj" "$ROOT/out" || exit 2
export HOME="$SB/SA-133-home"; mkdir -p "$HOME/.ommd"; echo '{}' > "$HOME/.ommd/settings.json"
export OMMD_API_KEY="sa133-$(head -c12 /dev/urandom | od -An -tx1 | tr -d ' \n')"
export OMMD_MODEL="stub-sa133"
export CLAUDE_CODE_MAX_RETRIES=1   # D-106 起 500 預設重試 10 次，1b 會等到分類器 30 秒總時限；須在上面清除 CLAUDE_CODE_* 之後設
# REQ-289 FR-289-05 e：工作目錄內的 write 在 auto 直接放行、不送分類器；寫入目標放在專案外
LOG="$ROOT/requests.jsonl"; MODEF="$ROOT/clsmode"; WPATH="$ROOT/outside/w.txt"; mkdir -p "$ROOT/outside"

# stub：分類器請求（body 含提示開頭 "You are a permission classifier"）依 $MODEF 回 unparseable／allow／deny／500；
#   不可只比對 "permission classifier"：D-070（c4d756534）起拒絕訊息也含這個詞，會隨 tool_result 進入主迴圈請求而誤判
# 主迴圈：最後使用者訊息文字含 PING → PONG-OK；最後訊息含 tool_result → 文字 SA133-DONE；否則 tool_use write $WPATH
cat > "$ROOT/stub.py" <<'PY'
import json, sys, http.server
PORTF, LOG, WPATH, MODEF = sys.argv[1:5]
def last(req): return (req.get("messages") or [{}])[-1].get("content")
def has_tr(req):
    c = last(req); return isinstance(c, list) and any(isinstance(b, dict) and b.get("type") == "tool_result" for b in c)
def utext(req):
    c = last(req)
    if isinstance(c, str): return c
    return " ".join(b.get("text", "") for b in (c or []) if isinstance(b, dict))
class H(http.server.BaseHTTPRequestHandler):
    def log_message(self, *a): pass
    def _json(self, obj, code=200):
        b = json.dumps(obj).encode()
        self.send_response(code); self.send_header("content-type", "application/json")
        self.send_header("content-length", str(len(b))); self.end_headers(); self.wfile.write(b)
    def do_GET(self): self._json({"data": [{"id": "stub-sa133", "type": "model", "display_name": "stub-sa133"}], "has_more": False})
    def do_POST(self):
        raw = self.rfile.read(int(self.headers.get("content-length") or 0)) or b"{}"
        body = raw.decode("utf-8", "replace"); req = json.loads(raw); model = req.get("model", "stub-sa133")
        cls = "You are a permission classifier" in body
        mode = open(MODEF).read().strip() if cls else ""
        with open(LOG, "a") as f: f.write(json.dumps({"path": self.path, "classifier": cls, "mode": mode, "stream": bool(req.get("stream"))}) + "\n")
        if cls and mode == "500":
            return self._json({"type": "error", "error": {"type": "api_error", "message": "stub classifier down"}}, 500)
        if cls: blk = {"type": "text", "text": {"allow": "allow", "deny": "deny"}.get(mode, "I am not sure")}; stop = "end_turn"
        elif "PING" in utext(req): blk = {"type": "text", "text": "PONG-OK"}; stop = "end_turn"
        elif has_tr(req): blk = {"type": "text", "text": "SA133-DONE"}; stop = "end_turn"
        else: blk = {"type": "tool_use", "id": "toolu_sa133", "name": "write", "input": {"path": WPATH, "content": "SA133\n"}}; stop = "tool_use"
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
echo unparseable > "$MODEF"
timeout 280 python3 -I "$ROOT/stub.py" "$ROOT/port" "$LOG" "$WPATH" "$MODEF" & SP=$!
trap 'kill $SP 2>/dev/null' EXIT
for _ in $(seq 1 30); do [ -s "$ROOT/port" ] && break; sleep 0.2; done
export OMMD_BASE_URL="http://127.0.0.1:$(cat "$ROOT/port")"
cd "$ROOT/proj" || exit 2
echo "  stub=$OMMD_BASE_URL；HOME=$HOME；$(timeout 30 "$BIN" --version </dev/null 2>&1 | head -200 | head -1)"

# run <tag> <clsmode> <env 指派或 -> <ommd 參數…>：stdout→out/tag.out、stderr→out/tag.err、RC、NCL（分類器請求數）、WROTE
run() { local tag=$1 mode=$2 ev=$3; shift 3; echo "$mode" > "$MODEF"; : > "$LOG"; rm -f "$WPATH"
  if [ "$ev" = - ]; then timeout 60 "$BIN" "$@" </dev/null 2>"$ROOT/out/$tag.err" | head -200 > "$ROOT/out/$tag.out"; RC=${PIPESTATUS[0]}
  else env "$ev" timeout 60 "$BIN" "$@" </dev/null 2>"$ROOT/out/$tag.err" | head -200 > "$ROOT/out/$tag.out"; RC=${PIPESTATUS[0]}; fi
  OUT=$(cat "$ROOT/out/$tag.out"); ERR=$(cat "$ROOT/out/$tag.err")
  NCL=$(jq -r 'select(.classifier) | .path' "$LOG" 2>/dev/null | wc -l); [ -e "$WPATH" ] && WROTE=yes || WROTE=no
  RES=$(grep '"type":"result"' <<<"$OUT" | tail -1); [ -z "$RES" ] && RES=$(jq -c 'select(.type=="result")' <<<"$OUT" 2>/dev/null | tail -1)
  ISERR=$(jq -r '.is_error' <<<"$RES" 2>/dev/null); SUB=$(jq -r '.subtype' <<<"$RES" 2>/dev/null); ERRS=$(jq -r '(.errors // []) | join(" | ")' <<<"$RES" 2>/dev/null)
  echo "  [$tag] rc=$RC 分類器請求=$NCL 檔案寫入=$WROTE is_error=$ISERR subtype=$SUB errors=$(cut -c1-220 <<<"$ERRS")"
  echo "         stdout=$(tr '\n' ' ' <<<"$OUT" | cut -c1-160)"; echo "         stderr=$(tr '\n' ' ' <<<"$ERR" | cut -c1-260)"; }
P=(-p "write the file" --permission-mode auto --max-turns 4)

# 1 AC-124-01：auto mode＋分類器回覆無法解析 → --output-format json：退出碼 1、is_error true（含可辨識訊號 FR-124-04）
run a1-json unparseable - "${P[@]}" --output-format json
if [ "$RC" = 1 ] && [ "$ISERR" = true ] && [ "$NCL" -ge 1 ] && grep -q 'auto mode could not verify action' <<<"$ERRS"; then
  ok 1 "auto＋分類器無法解析 → json rc=1、is_error=true、subtype=$SUB、errors 含 'auto mode could not verify action'（分類器請求 $NCL 次、檔案寫入=$WROTE）"
else ng 1 "auto＋分類器無法解析 json：rc=$RC is_error=$ISERR 分類器請求=$NCL errors=$(cut -c1-120 <<<"$ERRS")"; fi
# 1b 另一種「無法核實」：分類器 HTTP 500（服務不可用）
run a1b-500 500 - "${P[@]}" --output-format json
if [ "$RC" = 1 ] && [ "$ISERR" = true ] && grep -q 'auto mode could not verify action' <<<"$ERRS"; then
  ok 1b "分類器 HTTP 500 → rc=1、is_error=true、errors 含訊號"
else ng 1b "分類器 HTTP 500：rc=$RC is_error=$ISERR errors=$(cut -c1-120 <<<"$ERRS")"; fi
# 1c 對照：分類器 allow（已核實放行）→ rc=0、is_error=false
run a1c-allow allow - "${P[@]}" --output-format json
if [ "$RC" = 0 ] && [ "$ISERR" = false ] && [ "$NCL" -ge 1 ]; then ok 1c "對照 allow → rc=0、is_error=false、檔案寫入=$WROTE"
else ng 1c "對照 allow：rc=$RC is_error=$ISERR 分類器請求=$NCL"; fi
# 1d 對照：分類器 deny（已核實、判定不允許，REQ 脈絡：非「無法核實」）→ 不因本規則 rc=1
run a1d-deny deny - "${P[@]}" --output-format json
if [ "$RC" = 0 ] && [ "$ISERR" = false ] && [ "$NCL" -ge 1 ] && ! grep -q 'could not verify' <<<"$OUT$ERR"; then ok 1d "對照 deny → rc=0、is_error=false、無訊號、檔案寫入=$WROTE"
else ng 1d "對照 deny：rc=$RC is_error=$ISERR 分類器請求=$NCL"; fi

# 2 AC-124-02：CLAUDE_CODE_DISABLE_UNCHECKED_ACTIONS_ERROR=1 → 不因本規則退出 1（且仍 fail-closed 不寫檔）
run a2-env1 unparseable CLAUDE_CODE_DISABLE_UNCHECKED_ACTIONS_ERROR=1 "${P[@]}" --output-format json
R2=$RC; I2=$ISERR; N2=$NCL; W2=$WROTE; S2=$(grep -c 'could not verify' <<<"$OUT$ERR")
run a2-envtrue unparseable CLAUDE_CODE_DISABLE_UNCHECKED_ACTIONS_ERROR=true "${P[@]}" --output-format text
if [ "$R2" = 0 ] && [ "$I2" = false ] && [ "$N2" -ge 1 ] && [ "$S2" = 0 ] && [ "$W2" = no ] && [ "$RC" = 0 ]; then
  ok 2 "env=1 json → rc=0、is_error=false、無訊號、分類器仍被問 $N2 次、未寫檔；env=true text → rc=0"
else ng 2 "env 停用：json rc=$R2 is_error=$I2 訊號=$S2 寫檔=$W2；text(true) rc=$RC"; fi

# 4 AC-124-04：預設 permission mode（未啟用 auto）→ 不呼叫分類器、不套用本規則退出碼
run a4-default unparseable - -p "write the file" --max-turns 4 --output-format json
R4=$RC; I4=$ISERR; N4=$NCL; S4=$(grep -c 'could not verify' <<<"$OUT$ERR")
run a4-explicit unparseable - -p "write the file" --permission-mode default --max-turns 4 --output-format json
if [ "$R4" = 0 ] && [ "$I4" = false ] && [ "$N4" = 0 ] && [ "$S4" = 0 ] && [ "$RC" = 0 ] && [ "$ISERR" = false ] && [ "$NCL" = 0 ]; then
  ok 4 "未指定模式 → rc=0、is_error=false、分類器請求 0、無訊號；--permission-mode default 同（rc=$RC）"
else ng 4 "預設模式：rc=$R4 is_error=$I4 分類器=$N4 訊號=$S4；explicit default rc=$RC is_error=$ISERR 分類器=$NCL"; fi

# 5 AC-124-05：--output-format text 與 json 退出碼一致為 1（另驗 stream-json）
run a5-text unparseable - "${P[@]}" --output-format text
RT=$RC; ST=$(grep -c 'auto mode could not verify action' <<<"$ERR")
run a5-stream unparseable - "${P[@]}" --output-format stream-json --verbose
RS=$RC; IS=$ISERR; NA=$(grep -c '"type":"assistant"' <<<"$OUT")
if [ "$RT" = 1 ] && [ "$ST" -ge 1 ] && [ "$RS" = 1 ] && [ "$IS" = true ]; then
  ok 5 "text rc=1（stderr 含訊號）＝json rc=1（#1）；stream-json rc=1、result is_error=true、先前 assistant 事件 $NA 筆保留"
else ng 5 "text rc=$RT 訊號=$ST；stream-json rc=$RS is_error=$IS"; fi

# 3 AC-124-03：互動模式同情境 → 不被強制結束（分類器失敗後仍可繼續對話）
cat > "$ROOT/pty.py" <<'PY'
import fcntl, os, pty, re, select, struct, subprocess, sys, termios, time
tmo, argv = sys.argv[1], sys.argv[2:]
m, s = pty.openpty(); fcntl.ioctl(s, termios.TIOCSWINSZ, struct.pack("HHHH", 40, 160, 0, 0))
env = dict(os.environ, TERM="xterm-256color", COLUMNS="160", LINES="40")
p = subprocess.Popen(["timeout", tmo] + argv, stdin=s, stdout=s, stderr=s, close_fds=True, env=env, start_new_session=True)
os.close(s); fcntl.fcntl(m, fcntl.F_SETFL, os.O_NONBLOCK); out = bytearray()
def clean(b): return re.sub(r"\x1b\[[0-9;?]*[A-Za-z]|\x1b\][^\x07]*\x07|\x1b[()][A-Z0-9]|\x1b[=>78]", "", b.decode("utf-8", "replace"))
def pump(dt):
    end = time.time() + dt
    while time.time() < end:
        r, _, _ = select.select([m], [], [], 0.1)
        if r:
            try: d = os.read(m, 65536)
            except OSError: return False
            if not d: return False
            out.extend(d)
            if b"\x1b[6n" in d: os.write(m, b"\x1b[1;1R")
        if p.poll() is not None: return False
    return True
def wait(rx, t, start, yn=None):
    end = time.time() + t; pos = start
    while time.time() < end:
        alive = pump(0.3); seg = clean(bytes(out[pos:]))
        if re.search(rx, seg): return True
        if yn and re.search(r"Allow this action\?|Do you want to [^\n]*\?", seg):   # v0.12.0：選單，不送 Enter
            pump(0.5); no = re.findall(r"(\d)\.\s*No\b", clean(bytes(out[pos:])))   # REQ-316 FR-316-08：No 的編號依工具而異
            k = no[-1] if no else "n"; os.write(m, k.encode()); pos = len(out); pump(0.2); out.extend(("\n<<ANSWER %s>>\n" % yn).encode()); yn = None   # pos 取按鍵當下，中斷訊息可能在 0.2 秒內就畫出
        if not alive: return False
    return False
def send(x): os.write(m, x.encode()); pump(0.4); os.write(m, b"\r")
wait(r"[>❯] ", 20, 0); pump(1.5)
a = len(out); send("write the file"); h1 = wait(r"SA133-DONE|Interrupted", 30, a, yn="No")   # REQ-316 FR-316-23：選 No 中斷回合
out.extend(("\n<<STEP1 %s alive=%s>>\n" % ("HIT" if h1 else "MISS", p.poll() is None)).encode())
b = len(out); send("PING again"); h2 = wait(r"PONG-OK", 20, b)
out.extend(("\n<<STEP2 %s alive=%s>>\n" % ("HIT" if h2 else "MISS", p.poll() is None)).encode())
pump(0.5); send("/exit"); pump(2)
try: os.killpg(p.pid, 15); p.wait(timeout=5)
except Exception:
    try: os.killpg(p.pid, 9)
    except Exception: pass
sys.stdout.write(clean(bytes(out[:1 << 20])))
PY
echo unparseable > "$MODEF"; : > "$LOG"; rm -f "$WPATH"
timeout 90 python3 -I "$ROOT/pty.py" 75 "$BIN" --permission-mode auto | head -c 1000000 > "$ROOT/out/a3-tty.screen"
SC="$ROOT/out/a3-tty.screen"; NCL=$(jq -r 'select(.classifier) | .path' "$LOG" 2>/dev/null | wc -l); [ -e "$WPATH" ] && WROTE=yes || WROTE=no
S1=$(grep -o '<<STEP1 [^>]*>>' "$SC"); S2=$(grep -o '<<STEP2 [^>]*>>' "$SC"); NA=$(grep -c '<<ANSWER No>>' "$SC")
CLS=$(grep -m1 -oE '無法判定此動作的安全性[^。]*|could not verify[^ ]*' "$SC" | head -1)
echo "  [a3-tty] 分類器請求=$NCL 寫檔=$WROTE y/n 詢問並答 n=$NA 次；$S1 $S2；畫面分類器訊息=${CLS:-<無>}"
if [ "$NCL" -ge 1 ] && [ "$NA" -ge 1 ] && [ "$WROTE" = no ] && grep -q 'STEP1 HIT alive=True' <<<"$S1" && grep -q 'STEP2 HIT alive=True' <<<"$S2" && ! grep -q 'auto mode could not verify action' "$SC"; then
  ok 3 "互動 auto mode：分類器無法解析後詢問、選 No 未寫檔，會話未結束（回合中斷後送 PING 得 PONG-OK，行程仍存活），無 -p 失敗訊號"
else ng 3 "互動：分類器請求=$NCL $S1 $S2"; tail -30 "$SC"; fi

exit $fail
