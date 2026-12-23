#!/usr/bin/env bash
# 驗收腳本 D-051（Bash 逾時終止整個程序群組，孫程序不成孤兒）。用法：bash <本檔> <沙盒路徑> <執行檔名，例 ommd>
# 依據：docs/requirements/backlog.md D-051 列；handoff/D-051-swe-20261919.md；handoff/RC8-accept-qa.md 第 4 項。
# 127.0.0.1 stub 回指定的 bash tool_use；收到 tool_result 後回 STUB-DONE。逾時用 OMMD_BASH_TIMEOUT_SECS（bash 工具無 timeout 參數）。
# 孫程序以獨特參數 sleep 705N 辨識，pgrep -f 驗存活；腳本結束前清掉殘留。
. "$(dirname "${BASH_SOURCE[0]}")/ommd_tmp.bash"   # ommd 的暫存目錄放在本次沙盒，結束時刪除
set -u; SB=${1:?沙盒}; BIN=${2:-ommd}; cd "$SB" || exit 2; fail=0
for v in $(env | sed -n 's/^\(\(OMMD\|MODA\|ANTHROPIC\)_[A-Za-z0-9_]*\)=.*/\1/p'); do unset "$v"; done
export OMMD_MODEL=moda   # D-064 起未設模型不送請求；值＝stub /v1/models 回的 id
ok()   { echo "PASS $1 $2"; }
ng()   { echo "FAIL $1 $2"; fail=1; }

ROOT="$SB/acc-d051"; rm -rf "$ROOT"; mkdir -p "$ROOT/home/.claude" "$ROOT/proj" "$ROOT/out" "$ROOT/req" || exit 2
export HOME="$ROOT/home"; cd "$ROOT/proj" || exit 2
export OMMD_API_KEY="d051-$(head -c12 /dev/urandom | od -An -tx1 | tr -d ' \n')"
echo '{}' > "$HOME/.claude/settings.json"; SCEN="$ROOT/scenario.json"; OUT="$ROOT/out"
PAT='sleep 70(5[1-9]|6[0-9])'
cleanup() { pkill -f "$PAT" 2>/dev/null; kill $SP 2>/dev/null; }

cat > "$ROOT/stub.py" <<'PY'
import json, os, sys, http.server, itertools
PORTF, SCEN, REQD = sys.argv[1], sys.argv[2], sys.argv[3]
cnt = itertools.count(1)
def has_tool_result(req):
    msgs = req.get("messages") or []
    if not msgs: return False
    c = msgs[-1].get("content")
    return isinstance(c, list) and any(isinstance(b, dict) and b.get("type") == "tool_result" for b in c)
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
        n = next(cnt)
        with open(os.path.join(REQD, "%03d.json" % n), "wb") as f: f.write(body)
        try: req = json.loads(body or b"{}")
        except Exception: req = {}
        model = req.get("model", "moda"); sc = json.load(open(SCEN))
        if has_tool_result(req) or not sc.get("tool"):
            blocks = [{"type": "text", "text": "STUB-DONE"}]; stop = "end_turn"
        else:
            blocks = [{"type": "tool_use", "id": "toolu_d051_%d" % n, "name": sc["tool"], "input": sc["input"]}]; stop = "tool_use"
        if not req.get("stream"):
            return self._json(200, {"id": "msg_stub", "type": "message", "role": "assistant", "model": model, "content": blocks,
                                    "stop_reason": stop, "stop_sequence": None, "usage": {"input_tokens": 1, "output_tokens": 1}})
        self.send_response(200); self.send_header("content-type", "text/event-stream"); self.end_headers()
        ev = [("message_start", {"type": "message_start", "message": {"id": "msg_stub", "type": "message", "role": "assistant", "model": model, "content": [], "stop_reason": None, "stop_sequence": None, "usage": {"input_tokens": 1, "output_tokens": 0}}})]
        b = blocks[0]
        if b["type"] == "text":
            ev += [("content_block_start", {"type": "content_block_start", "index": 0, "content_block": {"type": "text", "text": ""}}),
                   ("content_block_delta", {"type": "content_block_delta", "index": 0, "delta": {"type": "text_delta", "text": b["text"]}})]
        else:
            ev += [("content_block_start", {"type": "content_block_start", "index": 0, "content_block": {"type": "tool_use", "id": b["id"], "name": b["name"], "input": {}}}),
                   ("content_block_delta", {"type": "content_block_delta", "index": 0, "delta": {"type": "input_json_delta", "partial_json": json.dumps(b["input"])}})]
        ev += [("content_block_stop", {"type": "content_block_stop", "index": 0}),
               ("message_delta", {"type": "message_delta", "delta": {"stop_reason": stop, "stop_sequence": None}, "usage": {"output_tokens": 1}}),
               ("message_stop", {"type": "message_stop"})]
        for e, d in ev:
            self.wfile.write(("event: %s\ndata: %s\n\n" % (e, json.dumps(d))).encode()); self.wfile.flush()
        self.close_connection = True
s = http.server.ThreadingHTTPServer(("127.0.0.1", 0), H)
open(PORTF, "w").write(str(s.server_address[1])); s.serve_forever()
PY
echo '{}' > "$SCEN"
timeout 600 python3 -I "$ROOT/stub.py" "$ROOT/port" "$SCEN" "$ROOT/req" & SP=$!
trap cleanup EXIT
for _ in $(seq 1 20); do [ -s "$ROOT/port" ] && break; sleep 0.3; done
export OMMD_BASE_URL="http://127.0.0.1:$(cat "$ROOT/port")"
pkill -f "$PAT" 2>/dev/null
echo "  stub=$OMMD_BASE_URL；假 HOME=$HOME；$(timeout 60 "$BIN" --version </dev/null 2>&1 | head -200 | head -1)"

# run <tag> <command> [fmt]：OMMD_BASH_TIMEOUT_SECS=$TO；結果 RC、DUR（秒）、ISERR、CONTENT
run() { local tag=$1 cmd=$2 fmt=${3:-stream-json}
  jq -nc --arg c "$cmd" '{tool:"bash",input:{command:$c}}' > "$SCEN"; rm -f "$ROOT/req"/*.json
  local t0; t0=$(date +%s.%N)
  if [ "$fmt" = text ]; then OMMD_BASH_TIMEOUT_SECS=$TO timeout 60 "$BIN" -p --permission-mode bypassPermissions --max-turns 4 "D-051 test" </dev/null 2>&1 | head -200 > "$OUT/$tag.out"; RC=${PIPESTATUS[0]}
  else OMMD_BASH_TIMEOUT_SECS=$TO timeout 60 "$BIN" -p --output-format stream-json --verbose --permission-mode bypassPermissions --max-turns 4 "D-051 test" </dev/null 2>&1 | head -200 > "$OUT/$tag.out"; RC=${PIPESTATUS[0]}; fi
  DUR=$(echo "$(date +%s.%N) - $t0" | bc | cut -c1-5)
  TR=$(grep '^{' "$OUT/$tag.out" | jq -c 'select(.type=="user") | .message.content[]? | select(.type=="tool_result")' 2>/dev/null | head -1)
  ISERR=$(jq -r '.is_error' <<<"${TR:-null}" 2>/dev/null)
  CONTENT=$(jq -r 'if (.content|type)=="string" then .content else ([.content[]?|.text?]|join("")) end' <<<"${TR:-null}" 2>/dev/null | head -c 240 | tr '\n' ' ')
  echo "    [$tag] rc=$RC 耗時=${DUR}s is_error=$ISERR content=「$CONTENT」"
}
alive() { pgrep -af "$PAT" | grep -v pgrep; }

# 1 交接單情境：sh -c 'sleep 300 & sleep 300' 型（背景孫程序＋前景孫程序），短逾時 2 秒
TO=2; P1="$ROOT/proj/pid1"
run 1-bg-fg "sh -c 'sleep 7051 & echo \$! > $P1; sleep 7052'"
sleep 2; A=$(alive); GP=$(cat "$P1" 2>/dev/null)
if [ -n "$GP" ] && [ -z "$A" ] && ! kill -0 "$GP" 2>/dev/null; then ok 1 "逾時 ${TO}s 後（ommd 耗時 ${DUR}s）背景孫程序 pid=$GP 與前景 sleep 7052 均不存在（pgrep -f 無結果）"
else ng 1 "孫程序 pid=${GP:-未記錄} 殘留：${A:-無}"; fi
pkill -f "$PAT" 2>/dev/null

# 2 lead 回歸條件：sleep 300 & wait（孫程序在 sh 的群組內，sh 在 wait）
P2="$ROOT/proj/pid2"
run 2-bg-wait "sleep 7053 & echo \$! > $P2; wait"
sleep 2; A=$(alive); GP=$(cat "$P2" 2>/dev/null)
if [ -n "$GP" ] && [ -z "$A" ] && ! kill -0 "$GP" 2>/dev/null; then ok 2 "sleep & wait：逾時後孫程序 pid=$GP 不存在（ommd 耗時 ${DUR}s）"
else ng 2 "孫程序 pid=${GP:-未記錄} 殘留：${A:-無}"; fi
pkill -f "$PAT" 2>/dev/null

# 3 子 shell 雙重 fork（(sleep &) 使孫程序被 init 收養但仍在同一群組）
P3="$ROOT/proj/pid3"
run 3-double-fork "(sleep 7054 & echo \$! > $P3); sleep 7055"
sleep 2; A=$(alive); GP=$(cat "$P3" 2>/dev/null)
if [ -n "$GP" ] && [ -z "$A" ] && ! kill -0 "$GP" 2>/dev/null; then ok 3 "雙重 fork（PPID 變 1）：逾時後 pid=$GP 不存在（ommd 耗時 ${DUR}s）"
else ng 3 "雙重 fork 殘留 pid=${GP:-未記錄}：${A:-無}"; fi
pkill -f "$PAT" 2>/dev/null

# 4 忽略 SIGTERM 的孫程序（trap '' TERM）→ 寬限後 SIGKILL
P4="$ROOT/proj/pid4"
run 4-ignore-term "sh -c 'trap \"\" TERM; sleep 7056 & echo \$! > $P4; wait'"
sleep 3; A=$(alive); GP=$(cat "$P4" 2>/dev/null)
if [ -n "$GP" ] && [ -z "$A" ] && ! kill -0 "$GP" 2>/dev/null; then ok 4 "忽略 SIGTERM：寬限後孫程序 pid=$GP 不存在（ommd 耗時 ${DUR}s）"
else ng 4 "忽略 SIGTERM 殘留 pid=${GP:-未記錄}：${A:-無}"; fi
pkill -f "$PAT" 2>/dev/null

# 5 逾時的 tool_result 為錯誤（is_error=true）且回合不等 300 秒（ommd < 20 秒結束）
run 5-timeout-result "sleep 7057"
D5=${DUR%%.*}
[ "$ISERR" = true ] && [ "${D5:-99}" -lt 20 ] && ok 5 "逾時 tool_result is_error=true、ommd ${DUR}s 結束；content=「$CONTENT」" || ng 5 "is_error=$ISERR 耗時=${DUR}s content=「$CONTENT」"
pkill -f "$PAT" 2>/dev/null

# 6 文字模式（-p 預設輸出）同樣不留孫程序
P6="$ROOT/proj/pid6"
run 6-text "sleep 7058 & echo \$! > $P6; sleep 7059" text
sleep 2; A=$(alive); GP=$(cat "$P6" 2>/dev/null)
if [ -n "$GP" ] && [ -z "$A" ]; then ok 6 "文字模式 rc=$RC：逾時後孫程序 pid=$GP 不存在（ommd 耗時 ${DUR}s）"
else ng 6 "文字模式殘留 pid=${GP:-未記錄}：${A:-無}"; fi
pkill -f "$PAT" 2>/dev/null

# 7 回歸：正常完成的指令輸出與結束碼不變（逾時 10 秒內完成）
TO=10
run 7a-ok "echo out-d051; echo err-d051 >&2; exit 0"
grep -q '"status":0' <<<"$CONTENT" && grep -q 'out-d051' <<<"$CONTENT" && grep -q 'err-d051' <<<"$CONTENT" && [ "$ISERR" = false ] && ok 7a "正常完成：status 0、stdout／stderr 完整、is_error=false" || ng 7a "正常完成不符：is_error=$ISERR content=「$CONTENT」"
run 7b-exit4 "echo x-d051; exit 4"
grep -q '"status":4' <<<"$CONTENT" && [ "$ISERR" = true ] && ok 7b "exit 4：status 4、is_error=true" || ng 7b "exit 4 不符：is_error=$ISERR content=「$CONTENT」"
run 7c-sleep1 "sleep 1; echo slept-d051"
grep -q 'slept-d051' <<<"$CONTENT" && grep -q '"status":0' <<<"$CONTENT" && ok 7c "未逾時的 sleep 1 正常完成（耗時 ${DUR}s）" || ng 7c "sleep 1 不符：content=「$CONTENT」"

exit $fail
