#!/usr/bin/env bash
# 驗收腳本 D-201（REQ：無，defect；驗收來源：backlog D-201 列 Notes「驗收」段；交接單 handoff/D-201-swe-20262323.md 的 M1～M4）。
# 用法：bash <本檔> <沙盒路徑> <執行檔名，例 ommd>
# 範圍外（不在本腳本）：M5（D-203）、M6（既有測試，不屬黑箱）、args 警告（D-209 已移除，改由 D-209 驗收）。
# docs/usage.md 列出支援的事件：原始碼／文件條件，見驗收檔，本腳本 SKIP。
set -u; SB=$(cd "${1:?沙盒}" && pwd -P) || exit 2; BIN=${2:-ommd}; cd "$SB" || exit 2; fail=0
case "$SB" in */ommd-sandbox/*|/tmp/*) ;; *) echo "沙盒路徑不在允許範圍：$SB"; exit 2;; esac
# 2027-01-01：SA-346 批次 4b（PR #1122）起 SessionEnd 是支援事件，「不支援事件」改以 Notification 代表。
# stub 清理：腳本結束（正常、失敗、逾時、被中斷）時依記下的 PID 終止本腳本啟動的 stub；只終止仍是本 shell 子行程者（避免 PID 重用）。
QA_PIDS=()
qa_stop_stubs() { local p; for p in ${QA_PIDS[@]+"${QA_PIDS[@]}"}; do [ "$(ps -o ppid= -p "$p" 2>/dev/null | tr -d ' ')" = "$$" ] && kill "$p" 2>/dev/null; done; }
trap qa_stop_stubs EXIT
trap 'exit 130' INT; trap 'exit 143' TERM; trap 'exit 129' HUP
export HOME="$SB/D-201-home"; mkdir -p "$HOME/cases"
ok()   { echo "PASS $1 $2"; }
ng()   { echo "FAIL $1 $2"; fail=1; }
skip() { echo "SKIP $1 $2"; }

PY=python3
if command -v uv >/dev/null 2>&1; then
  [ -x "$HOME/venv/bin/python" ] || uv venv -q "$HOME/venv" >/dev/null 2>&1
fi
[ -x "$HOME/venv/bin/python" ] && PY=$HOME/venv/bin/python

# 本機模型 stub：mode=tool 時第 1 次回 Bash tool_use（touch 標記檔），其餘回 MOCKREPLY-n 文字；GET /v1/models 回 mock。
STUB="$HOME/stub.py"
cat >"$STUB" <<'PY'
import json, os, sys, threading
from http.server import BaseHTTPRequestHandler, ThreadingHTTPServer

ready, marker, mode = sys.argv[1], sys.argv[2], sys.argv[3]
state = {"n": 0}
lock = threading.Lock()

class H(BaseHTTPRequestHandler):
    def log_message(self, *a):
        pass
    def _send(self, obj):
        b = json.dumps(obj).encode()
        self.send_response(200)
        self.send_header("content-type", "application/json")
        self.send_header("content-length", str(len(b)))
        self.end_headers()
        self.wfile.write(b)
    def do_GET(self):
        self._send({"object": "list", "data": [{"id": "mock", "object": "model", "type": "model"}]})
    def do_POST(self):
        self.rfile.read(int(self.headers.get("content-length") or 0))
        with lock:
            state["n"] += 1
            n = state["n"]
        if mode == "tool" and n == 1:
            content = [{"type": "tool_use", "id": "toolu_1", "name": "bash",
                        "input": {"command": "touch " + marker, "description": "touch marker"}}]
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

# newcase <名稱>：建立隔離目錄（HOME、專案、暫存、空的 managed 檔）；輸出路徑。
newcase() {
  local c="$HOME/cases/$1"
  rm -rf "${SB:?}/D-201-home/cases/${1:?}"; mkdir -p "$c/home/.ommd" "$c/proj/.claude" "$c/tmp"
  echo '{}' >"$c/managed.json"
  echo "$c"
}

# hooks_json <事件> <命令…>：產生只含一個 group、每個命令一個 handler 的 hooks 設定。
hooks_json() {
  local ev=$1; shift
  printf '%s\n' "$@" | jq -Rn --arg ev "$ev" '{hooks: {($ev): [{hooks: [inputs | {type: "command", command: .}]}]}}'
}

# start_stub <case 目錄> <stub mode>：啟動 stub，埠號寫入 $c/ready；全域 SPID 為其行程。
start_stub() {
  local c=$1 mode=$2
  rm -f "$c/ready" "$c/tool-ran"
  "$PY" "$STUB" "$c/ready" "$c/tool-ran" "$mode" >"$c/stub.log" 2>&1 &
  QA_PIDS+=($!)
  SPID=$!
  for _ in $(seq 200); do [ -s "$c/ready" ] && break; sleep 0.05; done
}

# ommd_envlist <case 目錄>：隔離環境變數清單（KEY=VAL，空白分隔；沙盒路徑不含空白），供 env -i 使用。
ommd_envlist() {
  local c=$1
  printf '%s ' PATH="$PATH" LANG=C.UTF-8 HOME="$c/home" OMMD_TRUST_WORKSPACE=1 \
    OMMD_AUTH_TOKEN=test-fake-token OMMD_BASE_URL="http://127.0.0.1:$(cat "$c/ready")" OMMD_MODEL=mock \
    OMMD_MANAGED_SETTINGS_FILE="$c/managed.json" OMMD_TMPDIR="$c/tmp" \
    OMMD_SESSIONS_DIR="$c/home/sessions" OMMD_MEMORY_DIR="$c/home/memory" OMMD_INTERRUPT_DIR="$c/home/interrupts" \
    NO_COLOR=1 TERM=dumb
}

# exec_case <case 目錄> <stub mode> <ommd 參數…>：啟動 stub、以隔離環境執行 ommd，結果寫入 out／err／rc。
exec_case() {
  local c=$1 mode=$2; shift 2
  start_stub "$c" "$mode"
  (cd "$c/proj" && env -i $(ommd_envlist "$c") timeout 60 "$BIN" "$@" </dev/null >"$c/out" 2>"$c/err")
  echo $? >"$c/rc"
  kill "$SPID" 2>/dev/null; wait "$SPID" 2>/dev/null
}

# 1～6：各層各一例，不支援的事件（Notification）都要警告，並含正確的設定檔路徑。
c=$(newcase L-user)
hooks_json Notification "true" >"$c/home/.ommd/settings.json"
exec_case "$c" text -p hi --permission-mode bypassPermissions
grep -qF "$c/home/.ommd/settings.json: hooks.Notification: ommd does not support this event; its hooks will not run (1 hook(s))." "$c/err" \
  && ok M1-user "使用者層 ~/.ommd/settings.json 有警告（含完整路徑）" || { ng M1-user "使用者層沒有警告"; head -5 "$c/err"; }

c=$(newcase L-project)
hooks_json Notification "true" >"$c/proj/.claude/settings.json"
exec_case "$c" text -p hi --permission-mode bypassPermissions
grep -qF "$c/proj/.claude/settings.json: hooks.Notification: ommd does not support this event" "$c/err" \
  && ok M1-project "專案層 .claude/settings.json 有警告（含完整路徑）" || { ng M1-project "專案層沒有警告"; head -5 "$c/err"; }

c=$(newcase L-local)
hooks_json Notification "true" >"$c/proj/.claude/settings.local.json"
exec_case "$c" text -p hi --permission-mode bypassPermissions
grep -qF "$c/proj/.claude/settings.local.json: hooks.Notification: ommd does not support this event" "$c/err" \
  && ok M1-local "local 層 .claude/settings.local.json 有警告（含完整路徑）" || { ng M1-local "local 層沒有警告"; head -5 "$c/err"; }

c=$(newcase L-managed)
hooks_json Notification "true" >"$c/managed.json"
exec_case "$c" text -p hi --permission-mode bypassPermissions
grep -qF "$c/managed.json: hooks.Notification: ommd does not support this event" "$c/err" \
  && ok M1-managed "managed 層（OMMD_MANAGED_SETTINGS_FILE）有警告（含完整路徑）" || { ng M1-managed "managed 層沒有警告"; head -5 "$c/err"; }

c=$(newcase L-settings-flag)
hooks_json Notification "true" >"$c/custom.json"
exec_case "$c" text -p hi --permission-mode bypassPermissions --settings "$c/custom.json"
grep -qF "$c/custom.json: hooks.Notification: ommd does not support this event" "$c/err" \
  && ok M1-settings "--settings 檔有警告（含完整路徑）" || { ng M1-settings "--settings 沒有警告"; head -5 "$c/err"; }

c=$(newcase L-plugin)
mkdir -p "$c/plugin/.claude-plugin" "$c/plugin/skills/s1" "$c/plugin/hooks"
echo '{"name":"d201-plugin"}' >"$c/plugin/.claude-plugin/plugin.json"
printf -- '---\nname: s1\ndescription: qa\n---\nbody\n' >"$c/plugin/skills/s1/SKILL.md"
hooks_json Notification "touch $c/marker" >"$c/plugin/hooks/hooks.json"
exec_case "$c" text -p hi --permission-mode bypassPermissions --plugin-dir "$c/plugin"
if grep -qF 'plugin "d201-plugin"' "$c/err" \
   && grep -qF 'hooks/hooks.json' "$c/err" \
   && grep -qF 'hooks.Notification' "$c/err" \
   && grep -qF '它的 hook 沒有執行' "$c/err" \
   && [ ! -e "$c/marker" ]; then
  ok M1-plugin "外掛 Notification hook 有警告（名稱、檔案、事件、未執行），標記檔不存在"
else
  ng M1-plugin "外掛警告不符或 hook 被執行"; head -5 "$c/err"; [ -e "$c/marker" ] && echo "marker 已存在（hook 執行了）"
fi

# M1-plugin-control（對照組）：同一外掛改用支援的 Stop 事件，hook 應執行（標記檔存在），且無「它的 hook 沒有執行」警告。
c=$(newcase L-plugin-control)
mkdir -p "$c/plugin/.claude-plugin" "$c/plugin/skills/s1" "$c/plugin/hooks"
echo '{"name":"d201-plugin"}' >"$c/plugin/.claude-plugin/plugin.json"
printf -- '---\nname: s1\ndescription: qa\n---\nbody\n' >"$c/plugin/skills/s1/SKILL.md"
hooks_json Stop "touch $c/marker" >"$c/plugin/hooks/hooks.json"
exec_case "$c" text -p hi --permission-mode bypassPermissions --plugin-dir "$c/plugin"
if [ -e "$c/marker" ] && ! grep -qF '它的 hook 沒有執行' "$c/err"; then
  ok M1-plugin-control "外掛 Stop hook 已執行（標記檔存在），無「沒有執行」警告"
else
  ng M1-plugin-control "Stop hook 未執行或有「沒有執行」警告"; head -5 "$c/err"; [ -e "$c/marker" ] || echo "marker 不存在"
fi

# 7：同一檔同一事件只警告一次（兩個 group、共 3 個 handler，只出現一行）。
c=$(newcase once)
jq -n '{hooks:{Notification:[{hooks:[{type:"command",command:"true"},{type:"command",command:"true"}]},{hooks:[{type:"command",command:"true"}]}]}}' >"$c/home/.ommd/settings.json"
exec_case "$c" text -p hi --permission-mode bypassPermissions
n=$(grep -c 'hooks.Notification: ommd does not support' "$c/err")
[ "$n" = 1 ] && grep -qF '(3 hook(s))' "$c/err" \
  && ok M3-once "同一檔同一事件只警告一次（共 3 個 handler）" || { ng M3-once "警告行數=$n"; head -5 "$c/err"; }

# 8：-p 警告只在 stderr；stdout 與結束碼與無警告的設定相同（text、json、stream-json）。
for fmt in text json stream-json; do
  clean=$(newcase "clean-$fmt"); hooks_json PreToolUse "true" >"$clean/home/.ommd/settings.json"
  dirty=$(newcase "dirty-$fmt")
  jq -n '{hooks:{PreToolUse:[{hooks:[{type:"command",command:"true"}]}],Notification:[{hooks:[{type:"command",command:"true"}]}]}}' >"$dirty/home/.ommd/settings.json"
  exec_case "$clean" text -p hi --permission-mode bypassPermissions --output-format "$fmt"
  exec_case "$dirty" text -p hi --permission-mode bypassPermissions --output-format "$fmt"
  rc1=$(cat "$clean/rc"); rc2=$(cat "$dirty/rc")
  so=$(grep -c 'does not support this event' "$dirty/out")
  if [ "$rc1" = "$rc2" ] && [ "$so" = 0 ] && grep -q 'MOCKREPLY' "$dirty/out" && grep -qF 'does not support this event' "$dirty/err"; then
    ok "M2-$fmt" "-p $fmt：警告只在 stderr，rc=$rc2 與無警告相同（clean rc=$rc1）"
  else
    ng "M2-$fmt" "rc clean=$rc1 dirty=$rc2 stdout警告行=$so"; head -3 "$dirty/err"
  fi
done

# 9：--safe-mode 不執行的 hook 不警告（不支援事件與未知名稱都不出現）。
c=$(newcase safe)
jq -n '{hooks:{Notification:[{hooks:[{type:"command",command:"true"}]}],Typo:[{hooks:[{type:"command",command:"true"}]}]}}' >"$c/home/.ommd/settings.json"
exec_case "$c" text -p hi --permission-mode bypassPermissions --safe-mode
grep -qE 'hooks\.(Notification|Typo)' "$c/err" \
  && { ng M3-safe "--safe-mode 仍有 hook 警告"; head -3 "$c/err"; } || ok M3-safe "--safe-mode 沒有 hook 警告"

# 10：只設支援的事件時沒有警告。
c=$(newcase supported-only)
jq -n '{hooks:{PreToolUse:[{hooks:[{type:"command",command:"true"}]}],Stop:[{hooks:[{type:"command",command:"true"}]}]}}' >"$c/home/.ommd/settings.json"
exec_case "$c" text -p hi --permission-mode bypassPermissions
grep -qE 'hooks\.|does not run|unknown hook' "$c/err" \
  && { ng M3-supported "只設支援事件仍有警告"; head -3 "$c/err"; } || ok M3-supported "只設支援事件（PreToolUse、Stop）沒有警告"

# 10b：SessionEnd 已是支援事件（SA-346 批次 4b）：使用者層與外掛的 SessionEnd hook 會執行、沒有「不支援」警告。
c=$(newcase sessionend-user)
hooks_json SessionEnd "touch $c/marker" >"$c/home/.ommd/settings.json"
exec_case "$c" text -p hi --permission-mode bypassPermissions
[ -e "$c/marker" ] && ! grep -qF 'does not support this event' "$c/err" \
  && ok M3-sessionend-user "使用者層 SessionEnd hook 已執行、沒有不支援警告" || { ng M3-sessionend-user "SessionEnd 未執行或仍警告"; head -3 "$c/err"; }
c=$(newcase sessionend-plugin)
mkdir -p "$c/plugin/.claude-plugin" "$c/plugin/skills/s1" "$c/plugin/hooks"
echo '{"name":"d201-plugin"}' >"$c/plugin/.claude-plugin/plugin.json"
printf -- '---\nname: s1\ndescription: qa\n---\nbody\n' >"$c/plugin/skills/s1/SKILL.md"
hooks_json SessionEnd "touch $c/marker" >"$c/plugin/hooks/hooks.json"
exec_case "$c" text -p hi --permission-mode bypassPermissions --plugin-dir "$c/plugin"
[ -e "$c/marker" ] && ! grep -qF '它的 hook 沒有執行' "$c/err" \
  && ok M3-sessionend-plugin "外掛 SessionEnd hook 已執行、沒有「沒有執行」警告" || { ng M3-sessionend-plugin "外掛 SessionEnd 未執行或仍警告"; head -3 "$c/err"; }

# 11：未知名稱、只有大小寫不同、含控制字元的名稱各一例。
c=$(newcase names)
jq -n '{hooks:{Typo:[{hooks:[{type:"command",command:"true"}]}],pretooluse:[{hooks:[{type:"command",command:"true"}]}],"Pre\u0007Tool":[{hooks:[{type:"command",command:"true"}]}]}}' >"$c/home/.ommd/settings.json"
exec_case "$c" text -p hi --permission-mode bypassPermissions
a=0; b=0; d=0
grep -qF 'hooks.Typo: unknown hook event (possible typo)' "$c/err" && a=1
grep -qF 'hooks.pretooluse: unknown hook event (possible typo); its hooks will not run (1 hook(s)). Did you mean "PreToolUse"?' "$c/err" && b=1
LC_ALL=C grep -q $'\x07' "$c/err" || d=1
if [ $a = 1 ] && [ $b = 1 ] && [ $d = 1 ]; then ok M3-names "未知名稱、大小寫不同（附建議）、控制字元名稱（不含原始 BEL）各一例"
else ng M3-names "Typo=$a case=$b 無BEL=$d"; head -5 "$c/err"; fi

# 12（M4）：matcher 用 CC 工具名 Bash（與 CC 一致；小寫 bash 不命中，見驗收檔疑點）。同一檔 Notification（不支援）與 PreToolUse（支援，exit 2）；工具仍被擋下，不支援的 hook 不執行。
c=$(newcase m4)
jq -n --arg c "$c" '{hooks:{Notification:[{hooks:[{type:"command",command:("touch " + $c + "/ups-ran")}]}],PreToolUse:[{matcher:"Bash",hooks:[{type:"command",command:("touch " + $c + "/pre-ran; exit 2")}]}]}}' >"$c/home/.ommd/settings.json"
exec_case "$c" tool -p go --permission-mode bypassPermissions
pre=no; ups=no; tool=no
[ -e "$c/pre-ran" ] && pre=yes
[ -e "$c/ups-ran" ] && ups=yes
[ -e "$c/tool-ran" ] && tool=yes
if [ $pre = yes ] && [ $ups = no ] && [ $tool = no ] && grep -qF 'hooks.Notification: ommd does not support this event' "$c/err"; then
  ok M4 "PreToolUse 照常擋下工具（tool-ran 不存在）；Notification 未執行且有警告"
else
  ng M4 "PreToolUse 執行=$pre Notification 執行=$ups 工具執行=$tool"; head -3 "$c/err"
fi

# 13（M2 互動）：互動模式兩個回合後，警告仍只出現一次（stdout 以 pty 擷取；warning 走 stderr，同一 pty）。
PTYDRV="$HOME/ptydrv.py"
cat >"$PTYDRV" <<'PY'
import fcntl, os, pty, select, struct, sys, termios, time
argv, outp = sys.argv[1], sys.argv[2]
pid, fd = pty.fork()
if pid == 0:
    fcntl.ioctl(0, termios.TIOCSWINSZ, struct.pack("HHHH", 40, 160, 0, 0))
    os.execvp(argv, [argv, "--permission-mode", "bypassPermissions"])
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
def wait_for(s, limit):
    end = time.time() + limit
    while time.time() < end:
        if s.encode() in buf:
            return True
        pump(0.2)
    return False
pump(4)
os.write(fd, b"hi\r"); wait_for("MOCKREPLY-1", 40); pump(1)
os.write(fd, b"again\r"); wait_for("MOCKREPLY-2", 40); pump(1)
os.write(fd, b"/exit\r"); pump(4)
try:
    os.kill(pid, 9)
except OSError:
    pass
open(outp, "wb").write(buf)
print("R1=%d R2=%d" % (buf.count(b"MOCKREPLY-1"), buf.count(b"MOCKREPLY-2")))
PY
c=$(newcase interactive)
hooks_json Notification "true" >"$c/home/.ommd/settings.json"
start_stub "$c" text
ir=$(cd "$c/proj" && env -i $(ommd_envlist "$c") timeout 150 "$PY" "$PTYDRV" "$BIN" "$c/pty.out" 2>&1)
kill "$SPID" 2>/dev/null; wait "$SPID" 2>/dev/null
wn=$(grep -ac 'hooks.Notification: ommd does not support this event' "$c/pty.out")
if [ "$wn" = 1 ] && grep -q 'MOCKREPLY-2' "$c/pty.out"; then
  ok M2-interactive "互動模式兩個回合後警告仍只出現一次（$ir）"
else
  ng M2-interactive "警告次數=$wn（$ir）"; tail -c 400 "$c/pty.out" | tr -d '\033' | head -5
fi

# 6（docs/usage.md）：原始碼／文件條件，驗收檔以 rg 核對，本腳本不判定。
skip M1-docs "原始碼證據，未黑箱：rg -n 'UserPromptSubmit|PostToolUse|PreToolUse|Stop' oh-my-moda/docs/usage.md（驗收檔判定）"

exit $fail
