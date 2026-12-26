#!/usr/bin/env bash
# 驗收腳本 SA-137（REQ：/home/ubuntu/Workspace/oh-my-moda/oh-my-moda/docs/requirements/sa/REQ-128-deny-instead-of-prompting.md）。用法：bash <本檔> <沙盒路徑> <執行檔名，例 ommd>
# 以沙盒內自建 fake Anthropic Messages 端點（127.0.0.1 隨機埠）腳本化工具呼叫，不碰真實模型端點；HOME 指到沙盒內工作目錄（transcript 落在 $W/home/.moda/sessions）。
# 設定以 --settings <fixture> 載入（優先於專案／使用者層），不改 ~/.claude、~/.ommd。
. "$(dirname "${BASH_SOURCE[0]}")/ommd_tmp.bash"   # ommd 的暫存目錄放在本次沙盒，結束時刪除
set -u; SB=${1:?沙盒}; BIN=${2:-ommd}; cd "$SB" || exit 2; fail=0
export OMMD_TRUST_WORKSPACE=1   # D-114：視同已信任測試資料夾，不出現信任對話框；沒有 D-114 的版本會忽略
ok()   { echo "PASS $1 $2"; }
ng()   { echo "FAIL $1 $2"; fail=1; }
skip() { echo "SKIP $1 $2"; }

W="$SB/.sa137-accept"; rm -rf "$W"; mkdir -p "$W/home"; cd "$W" || exit 2

# ---------- fake model endpoint（依第一則 user 訊息的標記決定回傳的 tool_use；收到 tool_result 後回續行文字）----------
cat > fake.py <<'PY'
import json, os, threading, uuid
from http.server import BaseHTTPRequestHandler, ThreadingHTTPServer
PORT = int(os.environ["PORT"]); LOG = os.environ["LOG_FILE"]; lock = threading.Lock()
def text_of(m):
    c = m.get("content"); return c if isinstance(c, str) else json.dumps(c, ensure_ascii=False)
def plan(body):
    msgs = body.get("messages", [])
    first = next((text_of(m) for m in msgs if m.get("role") == "user"), "")
    last = msgs[-1] if msgs else {}
    done = ("tool_result" in text_of(last)) or last.get("role") == "tool"
    tu = lambda i, n, a: [{"type": "tool_use", "id": i, "name": n, "input": a}]
    tx = lambda t: [{"type": "text", "text": t}]
    if "SUBTASK_WRITE" in first: return tx("SUBAGENT_TURN_CONTINUED") if done else tu("toolu_sub1", "write", {"path": "sub_out.txt", "content": "s"})
    if "MAIN_AGENT" in first:    return tx("MAIN_AFTER_AGENT_CONTINUED") if done else tu("toolu_ag1", "Agent", {"description": "sub write", "prompt": "SUBTASK_WRITE please write sub_out.txt"})
    if "MAIN_DENYRULE" in first: return tx("MAIN_DENYRULE_CONTINUED") if done else tu("toolu_dr1", "write", {"path": "rule_out.txt", "content": "r"})
    if "MAIN_WRITE" in first:    return tx("MAIN_TURN_CONTINUED") if done else tu("toolu_w1", "write", {"path": "main_out.txt", "content": "m"})
    return tx("ok")
class H(BaseHTTPRequestHandler):
    def log_message(self, *a): pass
    def send_json(self, st, obj):
        b = json.dumps(obj).encode(); self.send_response(st)
        self.send_header("content-type", "application/json"); self.send_header("content-length", str(len(b))); self.end_headers(); self.wfile.write(b)
    def do_GET(self): self.send_json(200, {"data": [{"id": "fake-model", "type": "model"}]})
    do_PATCH = do_GET
    def do_POST(self):
        n = int(self.headers.get("content-length") or 0); raw = self.rfile.read(n) if n else b""
        try: body = json.loads(raw)
        except Exception: body = {}
        content = plan(body)
        with lock, open(LOG, "a", encoding="utf-8") as f:
            f.write(json.dumps({"messages": body.get("messages", []), "reply": content}, ensure_ascii=False) + "\n")
        stop = "tool_use" if content[0]["type"] == "tool_use" else "end_turn"
        msg = {"id": "msg_" + uuid.uuid4().hex[:12], "type": "message", "role": "assistant", "model": body.get("model", "fake-model"),
               "content": content, "stop_reason": stop, "stop_sequence": None, "usage": {"input_tokens": 10, "output_tokens": 5}}
        if not body.get("stream"): return self.send_json(200, msg)
        self.send_response(200); self.send_header("content-type", "text/event-stream"); self.end_headers()
        ev = lambda t, d: self.wfile.write(f"event: {t}\ndata: {json.dumps(d)}\n\n".encode())
        ev("message_start", {"type": "message_start", "message": {**msg, "content": [], "stop_reason": None}})
        for i, c in enumerate(content):
            if c["type"] == "text":
                ev("content_block_start", {"type": "content_block_start", "index": i, "content_block": {"type": "text", "text": ""}})
                ev("content_block_delta", {"type": "content_block_delta", "index": i, "delta": {"type": "text_delta", "text": c["text"]}})
            else:
                ev("content_block_start", {"type": "content_block_start", "index": i, "content_block": {"type": "tool_use", "id": c["id"], "name": c["name"], "input": {}}})
                ev("content_block_delta", {"type": "content_block_delta", "index": i, "delta": {"type": "input_json_delta", "partial_json": json.dumps(c["input"])}})
            ev("content_block_stop", {"type": "content_block_stop", "index": i})
        ev("message_delta", {"type": "message_delta", "delta": {"stop_reason": stop, "stop_sequence": None}, "usage": {"output_tokens": 5}})
        ev("message_stop", {"type": "message_stop"})
ThreadingHTTPServer(("127.0.0.1", PORT), H).serve_forever()
PY

# ---------- pty 驅動：跑互動 session，畫面出現 UNTIL 字串（或逾時）即結束；輸出去 ANSI 的畫面流 ----------
cat > ptydrv.py <<'PY'
import fcntl, os, pty, re, select, struct, subprocess, sys, termios, time
dur = float(sys.argv[1]); until = sys.argv[2]; cmd = sys.argv[sys.argv.index("--") + 1:]
m, s = pty.openpty(); fcntl.ioctl(s, termios.TIOCSWINSZ, struct.pack("HHHH", 50, 160, 0, 0))
p = subprocess.Popen(cmd, stdin=s, stdout=s, stderr=s, close_fds=True, env=dict(os.environ, TERM="xterm-256color"), start_new_session=True)
os.close(s); buf = b""; t0 = time.time(); hit = None
clean = lambda b: re.sub(r"\x1b.", "", re.sub(r"\x1b[\]P][^\x07\x1b]*(\x07|\x1b\\)", "", re.sub(r"\x1b\[[0-9;?]*[ -/]*[@-~]", " ", b.decode("utf-8", "replace"))))
while time.time() - t0 < dur and len(buf) < 4_000_000:
    if hit and time.time() - hit > 1.5: break
    r, _, _ = select.select([m], [], [], 0.1)
    if r:
        try: d = os.read(m, 65536)
        except OSError: break
        if not d: break
        buf += d
        if until and not hit and until in clean(buf): hit = time.time()
    if p.poll() is not None: break
try: os.killpg(p.pid, 9)
except Exception: pass
sys.stdout.write(clean(buf).replace("\r", "\n"))
PY

PORT=$(python3 -I -c 'import socket;s=socket.socket();s.bind(("127.0.0.1",0));print(s.getsockname()[1])')
LOG="$W/fake.jsonl"
PORT=$PORT LOG_FILE="$LOG" timeout 300 python3 -I fake.py >/dev/null 2>&1 </dev/null &
FAKE=$!; trap 'kill $FAKE 2>/dev/null' EXIT
for i in $(seq 1 40); do curl -sf "http://127.0.0.1:$PORT/v1/models" >/dev/null && break; sleep 0.25; done

export HOME="$W/home" OMMD_BASE_URL="http://127.0.0.1:$PORT" OMMD_AUTH_TOKEN=dummy OMMD_MODEL=fake-model
unset OMMD_SETTINGS_FILE OMD_SETTINGS_FILE OMMD_MANAGED_SETTINGS_FILE
echo '{"permissions":{"denyInsteadOfPrompting":true}}'                                   > on.json
echo '{"permissions":{"denyInsteadOfPrompting":false}}'                                  > off.json
echo '{}'                                                                                > unset.json
echo '{"permissions":{"allow":["Agent"],"denyInsteadOfPrompting":true}}'                 > on_agent.json
echo '{"permissions":{"denyInsteadOfPrompting":"yes"}}'                                  > bad.json
echo '{"permissions":{"deny":["Write(rule_out.txt)"],"denyInsteadOfPrompting":true}}'    > rule_on.json
echo '{"permissions":{"deny":["Write(rule_out.txt)"],"denyInsteadOfPrompting":false}}'   > rule_off.json
PROMPT_RE='Do you want to [^?]*\?|Allow this action\?'   # SA-355 M12：核准選單問題行（取代 Permission required for）；窄終端退回文字詢問仍為 Allow this action?
reset() { rm -f main_out.txt sub_out.txt rule_out.txt; : > "$LOG"; }
run_i() { timeout 60 python3 -I ptydrv.py 25 "$3" -- "$BIN" --settings "$1" --session-id "$4" "$2" | tr -s ' \n'; }   # run_i <cfg> <prompt> <until> <sid>
run_p() { timeout 60 "$BIN" -p --settings "$1" --permission-mode bypassPermissions --session-id "$3" "$2" </dev/null 2>&1; }   # run_p <cfg> <prompt> <sid>
tr_of() { cat "$HOME/.moda/sessions/$1.messages.jsonl" 2>/dev/null; }
# 模型端收到的 tool_result（toolu id → content）
res_of() { jq -r --arg id "$1" '.messages[-1].content | if type=="array" then .[] | select(.type=="tool_result" and .tool_use_id==$id) | (.content|tostring) else empty end' "$LOG" 2>/dev/null; }

S1=13700000-0000-4000-8000-000000000001; S2=13700000-0000-4000-8000-000000000002; S3a=13700000-0000-4000-8000-00000000003a
S3b=13700000-0000-4000-8000-00000000003b; S5=13700000-0000-4000-8000-000000000005; S6a=13700000-0000-4000-8000-00000000006a
S6b=13700000-0000-4000-8000-00000000006b; S6c=13700000-0000-4000-8000-00000000006c; S6d=13700000-0000-4000-8000-00000000006d

# 1 AC-128-01：true 時 manual 模式寫檔不出現互動提示、未執行、回合繼續且模型收到拒絕結果
reset; out=$(run_i on.json "MAIN_WRITE go" MAIN_TURN_CONTINUED $S1); r=$(res_of toolu_w1)
echo "  [1] 模型收到 tool_result：$r"
if ! grep -Eq "$PROMPT_RE" <<<"$out" && [ ! -e main_out.txt ] && grep -q MAIN_TURN_CONTINUED <<<"$out" && grep -q denyInsteadOfPrompting <<<"$r"; then
  ok 1 "無提示、main_out.txt 未建立、回合續行（MAIN_TURN_CONTINUED）、模型收到 denyInsteadOfPrompting 拒絕"
else ng 1 "互動 true 路徑不符"; echo "$out" | tail -12; fi

# 2 AC-128-02：同 fixture 下由 subagent 發出的寫檔：同樣被拒絕、回合繼續（Agent 以 allow 放行，讓 subagent 實際啟動）
reset; out=$(run_i on_agent.json "MAIN_AGENT go" MAIN_AFTER_AGENT_CONTINUED $S2); r=$(res_of toolu_sub1)
nsub=$(jq -s '[.[] | select(((.messages|tostring)|contains("SUBTASK_WRITE")) and (((.messages|tostring)|contains("MAIN_AGENT"))|not))] | length' "$LOG")
echo "  [2] subagent 端模型請求數=$nsub；subagent 收到 tool_result：${r:-（無）}；Agent 結果：$(res_of toolu_ag1 | head -c 200)"
if [ ! -e sub_out.txt ] && grep -q denyInsteadOfPrompting <<<"$r" && grep -q SUBAGENT_TURN_CONTINUED "$LOG"; then
  ok 2 "subagent 寫檔被 denyInsteadOfPrompting 拒絕且 subagent 回合續行"
else ng 2 "subagent 寫檔未收到拒絕結果／subagent 回合未續行（sub_out.txt 存在=$([ -e sub_out.txt ] && echo 是 || echo 否)）"; echo "$out" | tail -8; fi

# 3 AC-128-03：未設定或 false 時同一腳本進入既有提示路徑
reset; o1=$(run_i off.json "MAIN_WRITE go" "Do you want to" $S3a); f1=$([ -e main_out.txt ] && echo 1 || echo 0)
reset; o2=$(run_i unset.json "MAIN_WRITE go" "Do you want to" $S3b); f2=$([ -e main_out.txt ] && echo 1 || echo 0)
echo "  [3] false：$(grep -Eo 'Do you want to [^?]*\?' <<<"$o1" | head -2 | tr '\n' ' ')／未設定：$(grep -Eo 'Do you want to [^?]*\?' <<<"$o2" | head -1)"
if grep -Eq 'Do you want to [^?]*\?' <<<"$o1" && grep -Eq 'Do you want to [^?]*\?' <<<"$o2" && ! grep -q denyInsteadOfPrompting <<<"$o1$o2" && [ "$f1$f2" = 00 ]; then
  ok 3 "false 與未設定皆出現核准選單（Do you want to …?），未自動拒絕"
else ng 3 "false／未設定未進入提示路徑"; echo "$o1" | tail -6; echo "$o2" | tail -6; fi

# 4 AC-128-04：transcript 中有該次拒絕記錄（工具名＋原因）——取 #1 的 session transcript
t=$(tr_of $S1 | grep '"tool_result"' | grep denyInsteadOfPrompting)
echo "  [4] transcript：$HOME/.moda/sessions/$S1.messages.jsonl → ${t:-（無）}"
# AC-128-04 只要求工具名＋原因，不綁參數格式（SA-254／REQ-248 刻意不回顯完整參數）
if grep -Eq '"?Write[(（]' <<<"$t" && grep -q denyInsteadOfPrompting <<<"$t"; then
  ok 4 "transcript 含工具名 Write 與原因 denyInsteadOfPrompting"
else ng 4 "transcript 無拒絕記錄"; tr_of $S1 | head -5; fi

# 5 AC-128-05：非法型別 "yes" → 設定載入階段報錯，不靜默接受
reset; out=$(run_p bad.json "MAIN_WRITE go" $S5)
echo "  [5] $(grep -E 'bad.json|boolean' <<<"$out" | head -2 | tr '\n' ' ')"
if grep -q 'bad.json' <<<"$out" && grep -qi 'expected a boolean' <<<"$out" && [ ! -e main_out.txt ]; then
  ok 5 "載入時報錯（invalid type: string, expected a boolean），fail-closed，未靜默接受"
else ng 5 "非法型別未明確報錯"; echo "$out" | head -10; fi

# 6 AC-128-06：明確 deny 規則下，無論本設定為何皆走 deny 規則路徑
reset; run_p unset.json "MAIN_DENYRULE go" $S6a >/dev/null; ctl=$([ -e rule_out.txt ] && echo 已建立 || echo 未建立)   # 對照：無 deny 規則＋prompts auto → 會執行
reset; run_p rule_on.json  "MAIN_DENYRULE go" $S6b >/dev/null; ron=$(res_of toolu_dr1); fon=$([ -e rule_out.txt ] && echo 1 || echo 0)
reset; run_p rule_off.json "MAIN_DENYRULE go" $S6c >/dev/null; roff=$(res_of toolu_dr1); foff=$([ -e rule_out.txt ] && echo 1 || echo 0)
reset; oi=$(run_i rule_on.json "MAIN_DENYRULE go" MAIN_DENYRULE_CONTINUED $S6d)
echo "  [6] 對照(無規則)：rule_out.txt $ctl；true：$ron；false：$roff；互動 true 出現提示=$(grep -Eq "$PROMPT_RE" <<<"$oi" && echo 是 || echo 否)"
if [ "$ctl" = 已建立 ] && grep -q '命中 deny 規則' <<<"$ron" && grep -q '命中 deny 規則' <<<"$roff" \
   && ! grep -q denyInsteadOfPrompting <<<"$ron$roff" && [ "$fon$foff" = 00 ] && ! grep -Eq "$PROMPT_RE" <<<"$oi" && grep -q MAIN_DENYRULE_CONTINUED <<<"$oi"; then
  ok 6 "true／false 皆以 deny 規則拒絕（訊息為『命中 deny 規則』，非 denyInsteadOfPrompting），未放行未改寫"
else ng 6 "deny 規則路徑不符"; fi

cd "$SB"; rm -rf "$W"
exit $fail
