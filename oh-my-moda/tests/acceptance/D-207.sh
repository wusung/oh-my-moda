#!/usr/bin/env bash
# 驗收腳本 D-207（REQ：無，defect；驗收條件來源：backlog D-207 列 Notes「驗收」段；交接單 handoff/D-207-swe-20262324.md 的 N1～N5）。
# 用法：bash <本檔> <沙盒路徑> <執行檔名，例 ommd>
# 範圍外：N6（既有測試，需 cargo，本機不可建置，判為環境限制 SKIP；見驗收檔）。
# 判定依據：標記檔（命令是否執行）與 stub 的請求紀錄（是否連到 url）。
set -u; SB=${1:?沙盒}; BIN=${2:-ommd}; cd "$SB" || exit 2; fail=0
# stub 清理：腳本結束（正常、失敗、逾時、被中斷）時依記下的 PID 終止本腳本啟動的 stub；只終止仍是本 shell 子行程者（避免 PID 重用）。
QA_PIDS=()
qa_stop_stubs() { local p; for p in ${QA_PIDS[@]+"${QA_PIDS[@]}"}; do [ "$(ps -o ppid= -p "$p" 2>/dev/null | tr -d ' ')" = "$$" ] && kill "$p" 2>/dev/null; done; }
trap qa_stop_stubs EXIT
trap 'exit 130' INT; trap 'exit 143' TERM; trap 'exit 129' HUP
export HOME="$SB/D-207-home"; mkdir -p "$HOME/cases"
ok()   { echo "PASS $1 $2"; }
ng()   { echo "FAIL $1 $2"; fail=1; }
skip() { echo "SKIP $1 $2"; }

PY=python3
if command -v uv >/dev/null 2>&1; then
  [ -x "$HOME/venv/bin/python" ] || uv venv -q "$HOME/venv" >/dev/null 2>&1
fi
[ -x "$HOME/venv/bin/python" ] && PY=$HOME/venv/bin/python

# 本機 stub：/v1/messages 在 mode=mcp 時第 1 次回 mcp call_tool（server 名稱由參數指定），其餘回文字；
# 其他路徑（MCP url）只記錄到 urllog 並回 500，供判定「有沒有連到 url」。
STUB="$HOME/stub.py"
cat >"$STUB" <<'PY'
import json, os, sys, threading
from http.server import BaseHTTPRequestHandler, ThreadingHTTPServer

ready, mode, srv_name, urllog = sys.argv[1:5]
state = {"n": 0}
lock = threading.Lock()

class H(BaseHTTPRequestHandler):
    def log_message(self, *a):
        pass
    def _send(self, obj, code=200):
        b = json.dumps(obj).encode()
        self.send_response(code)
        self.send_header("content-type", "application/json")
        self.send_header("content-length", str(len(b)))
        self.end_headers()
        self.wfile.write(b)
    def _log(self, verb):
        with lock:
            with open(urllog, "a") as f:
                f.write(verb + " " + self.path + "\n")
        self.send_response(500)
        self.send_header("content-length", "0")
        self.end_headers()
    def do_GET(self):
        if self.path.startswith("/v1/models"):
            return self._send({"object": "list", "data": [{"id": "mock", "object": "model", "type": "model"}]})
        self._log("GET")
    def do_POST(self):
        self.rfile.read(int(self.headers.get("content-length") or 0))
        if not self.path.startswith("/v1/messages"):
            return self._log("POST")
        with lock:
            state["n"] += 1
            n = state["n"]
        if mode == "mcp" and n == 1:
            content = [{"type": "tool_use", "id": "toolu_1", "name": "mcp",
                        "input": {"operation": "call_tool", "server_name": srv_name, "tool_name": "qaping", "tool_args": {}}}]
            stop = "tool_use"
        else:
            content = [{"type": "text", "text": "MOCKREPLY-%d" % n}]
            stop = "end_turn"
        self._send({"id": "msg_%d" % n, "type": "message", "role": "assistant", "model": "mock",
                    "content": content, "stop_reason": stop, "stop_sequence": None,
                    "usage": {"input_tokens": 1, "output_tokens": 1}})

srv = ThreadingHTTPServer(("127.0.0.1", 0), H)
threading.Thread(target=srv.serve_forever, daemon=True).start()
tmp = ready + ".tmp"
with open(tmp, "w") as f:
    f.write(str(srv.server_address[1]))
os.replace(tmp, ready)
threading.Event().wait()
PY

# newcase <名稱>：隔離目錄（HOME、專案、暫存）；輸出路徑。
newcase() {
  local c="$HOME/cases/$1"
  rm -rf "$c"; mkdir -p "$c/home/.ommd" "$c/proj/.claude" "$c/tmp"
  echo '{}' >"$c/managed.json"
  echo "$c"
}

# mcp_cfg <case> <type 或 NONE> <serverCommand 規則 或 NONE> <serverUrl 規則 或 NONE>
#   寫出 --mcp-config 檔（server s1：command=sh -c "touch 標記; exit 0"，url=stub /mcp），與 user 層 deniedMcpServers。
#   typ：NONE 表示不寫 type 鍵。
mcp_cfg() {
  local c=$1 typ=$2 cmdrule=$3 urlrule=$4
  local cmd_arr; cmd_arr=$(jq -nc --arg m "$c/cmd-ran" '["sh","-c","touch \($m); exit 0"]')
  local port; port=$(cat "$c/ready")
  local url="http://127.0.0.1:$port/mcp"
  urlrule=${urlrule//PORT/$port}
  if [ "$typ" = NONE ]; then
    jq -nc --arg u "$url" --argjson a "$cmd_arr" '{mcpServers:{s1:{command:$a[0],args:$a[1:],url:$u}}}' >"$c/mcp.json"
  else
    jq -nc --arg u "$url" --arg t "$typ" --argjson a "$cmd_arr" '{mcpServers:{s1:{type:$t,command:$a[0],args:$a[1:],url:$u}}}' >"$c/mcp.json"
  fi
  local rules='[]'
  [ "$cmdrule" != NONE ] && rules=$(jq -nc --argjson r "$cmdrule" '[{serverCommand:$r}]')
  [ "$urlrule" != NONE ] && rules=$(jq -nc --argjson r "$rules" --arg u "$urlrule" '$r + [{serverUrl:$u}]')
  if [ "$rules" != '[]' ]; then
    jq -nc --argjson r "$rules" '{deniedMcpServers:$r}' >"$c/home/.ommd/settings.json"
  else
    echo '{}' >"$c/home/.ommd/settings.json"
  fi
}

# start_stub <case> <mode>：啟動 stub，埠號寫入 $c/ready；全域 SPID。
start_stub() {
  local c=$1 mode=$2
  rm -f "$c/ready" "$c/url.log" "$c/cmd-ran" "$c/tool-ran"
  touch "$c/url.log"
  "$PY" "$STUB" "$c/ready" "$mode" s1 "$c/url.log" >"$c/stub.log" 2>&1 &
  QA_PIDS+=($!)
  SPID=$!
  for _ in $(seq 200); do [ -s "$c/ready" ] && break; sleep 0.05; done
}

# ommd_envlist <case>：隔離環境（KEY=VAL 清單）。
ommd_envlist() {
  local c=$1
  printf '%s ' PATH="$PATH" LANG=C.UTF-8 HOME="$c/home" OMMD_TRUST_WORKSPACE=1 \
    OMMD_AUTH_TOKEN=test-fake-token OMMD_BASE_URL="http://127.0.0.1:$(cat "$c/ready")" OMMD_MODEL=mock \
    OMMD_MANAGED_SETTINGS_FILE="$c/managed.json" OMMD_TMPDIR="$c/tmp" \
    OMMD_SESSIONS_DIR="$c/home/sessions" OMMD_MEMORY_DIR="$c/home/memory" OMMD_INTERRUPT_DIR="$c/home/interrupts" \
    NO_COLOR=1 TERM=dumb
}

# run_p <case> <typ> <cmdrule> <urlrule>：-p 模式跑一次（stub 會呼叫 s1 的 qaping），結果寫入 out／err／rc。
run_p() {
  local c=$1; shift
  start_stub "$c" mcp
  mcp_cfg "$c" "$@"
  (cd "$c/proj" && env -i $(ommd_envlist "$c") timeout 60 "$BIN" -p go --permission-mode bypassPermissions --mcp-config "$c/mcp.json" </dev/null >"$c/out" 2>"$c/err")
  echo $? >"$c/rc"
  kill "$SPID" 2>/dev/null; wait "$SPID" 2>/dev/null
}

rule_for() { jq -nc --arg m "$1/cmd-ran" '["sh","-c","touch \($m); exit 0"]'; }

# N1：同時有 command 與 url，三種寫法（無 type、stdio、http）＋ serverCommand 規則：前兩種擋下（命令不執行）；http 不啟動 command。
c=$(newcase N1-notype); run_p "$c" NONE "$(rule_for "$c")" NONE
[ ! -e "$c/cmd-ran" ] && ok N1-notype "無 type + serverCommand 規則：命令未執行（cmd-ran 不存在）" \
  || ng N1-notype "命令仍執行了（cmd-ran 存在）"

c=$(newcase N1-stdio); run_p "$c" stdio "$(rule_for "$c")" NONE
[ ! -e "$c/cmd-ran" ] && ok N1-stdio "type:stdio + serverCommand 規則：命令未執行" \
  || ng N1-stdio "命令仍執行了"

c=$(newcase N1-http); run_p "$c" http "$(rule_for "$c")" NONE
[ ! -e "$c/cmd-ran" ] && ok N1-http "type:http + serverCommand 規則：命令不啟動（cmd-ran 不存在）" \
  || ng N1-http "type:http 仍啟動了 command"
c=$(newcase N1-http-norule); run_p "$c" http NONE NONE
[ ! -e "$c/cmd-ran" ] && ok N1-http-norule "type:http 無規則：仍不啟動 command（cmd-ran 不存在）" \
  || ng N1-http-norule "type:http 無規則時啟動了 command"

# N2：serverUrl 規則符合時，三種寫法都隱藏（命令不執行，且沒有連到 url）。
for t in NONE stdio http; do
  c=$(newcase "N2-$t")
  run_p "$c" "$t" NONE "http://127.0.0.1:PORT/mcp"
  if [ ! -e "$c/cmd-ran" ] && [ ! -s "$c/url.log" ]; then ok "N2-$t" "serverUrl 規則（type=$t）：隱藏，命令未執行、未連到 url"
  else ng "N2-$t" "cmd-ran=$([ -e "$c/cmd-ran" ] && echo yes || echo no) url請求=$(wc -l <"$c/url.log")"; fi
done

# N3：沒有規則時，stdio 照常啟動（命令執行），且沒有連到 url。
for t in NONE stdio; do
  c=$(newcase "N3-$t"); run_p "$c" "$t" NONE NONE
  if [ -e "$c/cmd-ran" ] && [ ! -s "$c/url.log" ]; then ok "N3-$t" "無規則（type=$t）：stdio 照常啟動（cmd-ran 存在），未連到 url"
  else ng "N3-$t" "cmd-ran=$([ -e "$c/cmd-ran" ] && echo yes || echo no) url請求=$(wc -l <"$c/url.log")"; fi
done

# N3 對照：規則命中另一個命令（不同 serverCommand）時，不影響啟動。
c=$(newcase N3-control); run_p "$c" NONE '["python3","/nonexistent.py"]' NONE
[ -e "$c/cmd-ran" ] && ok N3-control "不相符的 serverCommand 規則不影響啟動（對照）" || ng N3-control "不相符的規則卻阻止了啟動"

# N4（-p 部分）：.mcp.json 的核准畫面顯示實際會執行的命令，此處於互動 pty 檢查（見下）。

# N5：list、get、健康檢查顯示的類型與實際啟動的一致。
c=$(newcase N5-list); echo 9 >"$c/ready"
jq -nc --arg c "$c" '{mcpServers:{s1:{command:"sh",args:["-c","touch \($c)/cmd-ran; exit 0"],url:"http://127.0.0.1:9/mcp"},h1:{type:"http",url:"http://127.0.0.1:9/h"}}}' >"$c/proj/.mcp.json"
echo '{}' >"$c/home/.ommd/settings.json"
(cd "$c/proj" && env -i $(ommd_envlist "$c") timeout 60 "$BIN" mcp list </dev/null >"$c/list.out" 2>&1)
(cd "$c/proj" && env -i $(ommd_envlist "$c") timeout 60 "$BIN" mcp get s1 </dev/null >"$c/get.out" 2>&1)
n5=0
grep -qE '^s1 .*stdio' "$c/list.out" && grep -qE '^h1 .*http ' "$c/list.out" && n5=$((n5+1))
grep -qE '^ *傳輸：stdio$' "$c/get.out" && n5=$((n5+1))
[ $n5 = 2 ] && ok N5-list "mcp list／get：s1（無 type＋command 與 url）顯示 stdio，h1（type http）顯示 http" \
  || { ng N5-list "list／get 類型不符"; head -4 "$c/list.out"; }
# N5-health（SA-359 批次 1a 起已支援 HTTP，不再回 "HTTP MCP transport"）：
# type: http 伺服器以 stub 做 endpoint，確認收到請求且 command 未執行；
# stdio 對照組：command 執行，未連到 url。
hc=0
c=$(newcase N5-h-http); run_p "$c" http NONE NONE
if [ -s "$c/url.log" ] && [ ! -e "$c/cmd-ran" ]; then hc=$((hc+1)); fi
c=$(newcase N5-h-stdio); run_p "$c" NONE NONE NONE
if [ -e "$c/cmd-ran" ] && [ ! -s "$c/url.log" ]; then hc=$((hc+1)); fi
[ $hc = 2 ] && ok N5-health "健康檢查（-p）：http 伺服器收到請求且未啟動 command，stdio 對照組命令執行且未連到 url" \
  || ng N5-health "健康檢查類型與實際不符（hc=$hc；http url請求=$(wc -l <"$HOME/cases/N5-h-http/url.log" 2>/dev/null) cmd-ran=$([ -e "$HOME/cases/N5-h-http/cmd-ran" ] && echo yes || echo no)；stdio cmd-ran=$([ -e "$HOME/cases/N5-h-stdio/cmd-ran" ] && echo yes || echo no) url請求=$(wc -l <"$HOME/cases/N5-h-stdio/url.log" 2>/dev/null)）"

# N1／N3 互動：同一組設定以 pty 互動執行（送出一句話，等模型第二則回覆），serverCommand 規則仍擋下；無規則時仍啟動。
PTYM="$HOME/ptydrv207m.py"
cat >"$PTYM" <<'PYEOF'
import fcntl, os, pty, select, struct, sys, termios, time
argv, cfg, outp = sys.argv[1], sys.argv[2], sys.argv[3]
pid, fd = pty.fork()
if pid == 0:
    fcntl.ioctl(0, termios.TIOCSWINSZ, struct.pack("HHHH", 40, 160, 0, 0))
    os.execvp(argv, [argv, "--permission-mode", "bypassPermissions", "--mcp-config", cfg])
buf = b""
def pump(sec):
    global buf
    end = time.time() + sec
    while time.time() < end:
        r, _, _ = select.select([fd], [], [], 0.1)
        if r:
            try:
                data = os.read(fd, 65536)
            except OSError:
                return
            if not data:
                return
            buf += data
pump(4)
os.write(fd, b"go\r")
end = time.time() + 40
while time.time() < end and b"MOCKREPLY-2" not in buf:
    pump(0.5)
pump(1)
try:
    os.kill(pid, 9)
except OSError:
    pass
open(outp, "wb").write(buf)
PYEOF
pty_run() {
  local c=$1; shift
  start_stub "$c" mcp
  mcp_cfg "$c" "$@"
  (cd "$c/proj" && env -i $(ommd_envlist "$c") timeout 90 "$PY" "$PTYM" "$BIN" "$c/mcp.json" "$c/pty.out" </dev/null >/dev/null 2>&1)
  kill "$SPID" 2>/dev/null; wait "$SPID" 2>/dev/null
}
c=$(newcase N1-interactive); pty_run "$c" NONE "$(rule_for "$c")" NONE
if [ ! -e "$c/cmd-ran" ] && grep -q 'MOCKREPLY-2' "$c/pty.out"; then ok N1-interactive "互動模式：serverCommand 規則擋下（cmd-ran 不存在），模型已回覆"
else ng N1-interactive "互動模式 cmd-ran=$([ -e "$c/cmd-ran" ] && echo yes || echo no) reply2=$(grep -c MOCKREPLY-2 "$c/pty.out")"; fi
c=$(newcase N3-interactive); pty_run "$c" NONE NONE NONE
if [ -e "$c/cmd-ran" ] && [ ! -s "$c/url.log" ]; then ok N3-interactive "互動模式：無規則時 stdio 照常啟動（cmd-ran 存在），未連到 url"
else ng N3-interactive "互動模式 cmd-ran=$([ -e "$c/cmd-ran" ] && echo yes || echo no) url請求=$(wc -l <"$c/url.log")"; fi

# N4（互動）：.mcp.json（無 type，command＋url）的核准畫面以 pty 擷取；核准前命令不得執行。
PTYDRV="$HOME/ptydrv207.py"
cat >"$PTYDRV" <<'PYEOF'
import fcntl, os, pty, select, struct, sys, termios, time
argv, outp = sys.argv[1], sys.argv[2]
pid, fd = pty.fork()
if pid == 0:
    fcntl.ioctl(0, termios.TIOCSWINSZ, struct.pack("HHHH", 40, 160, 0, 0))
    os.execvp(argv, [argv, "--permission-mode", "bypassPermissions"])
buf = b""
end = time.time() + 12
while time.time() < end:
    r, _, _ = select.select([fd], [], [], 0.1)
    if r:
        try:
            data = os.read(fd, 65536)
        except OSError:
            break
        if not data:
            break
        buf += data
try:
    os.kill(pid, 9)
except OSError:
    pass
open(outp, "wb").write(buf)
PYEOF
c=$(newcase N4-approval); echo 9 >"$c/ready"
jq -nc --arg c "$c" '{mcpServers:{s1:{command:"sh",args:["-c","touch \($c)/cmd-ran; exit 0"],url:"http://127.0.0.1:9/mcp"}}}' >"$c/proj/.mcp.json"
(cd "$c/proj" && env -i $(ommd_envlist "$c") timeout 60 "$PY" "$PTYDRV" "$BIN" "$c/pty.out" </dev/null >/dev/null 2>&1)
pen=no; [ -e "$c/cmd-ran" ] && pen=yes
if [ "$pen" = no ] && grep -q "touch" "$c/pty.out" && grep -qF "$c/cmd-ran" "$c/pty.out"; then
  ok N4-approval "核准畫面顯示實際會執行的命令（含參數），未核准前命令未執行"
else
  ng N4-approval "核准畫面未顯示完整命令或命令已執行（cmd-ran=$pen）"
fi

skip N6-tests "既有 cargo 測試：本機不可 cargo build（環境限制），不列為黑箱判定"

exit $fail
