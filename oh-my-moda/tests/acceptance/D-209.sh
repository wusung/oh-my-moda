#!/usr/bin/env bash
# 驗收腳本 D-209（REQ：REQ-311 FR-311-08，驗收 AC-311-07 的設定檔部分；驗收條件來源：backlog D-209 列 Notes「驗收」段；交接單 handoff/D-209-swe-20262327.md 的 L1～L5）。
# 用法：bash <本檔> <沙盒路徑> <執行檔名，例 ommd>
# 範圍外：外掛的 args（ommd 不執行外掛 hook，見 D-201）；docs/usage.md 說明（原始碼／文件條件，驗收檔以 rg 核對，本腳本 SKIP）；
#         L4 後半「大量 stdin 不卡住」（本腳本未設計大型 payload 觸發，驗收檔註明未驗）。
set -u; SB=${1:?沙盒}; BIN=${2:-ommd}; cd "$SB" || exit 2; fail=0
# stub 清理：腳本結束（正常、失敗、逾時、被中斷）時依記下的 PID 終止本腳本啟動的 stub；只終止仍是本 shell 子行程者（避免 PID 重用）。
QA_PIDS=()
qa_stop_stubs() { local p; for p in ${QA_PIDS[@]+"${QA_PIDS[@]}"}; do [ "$(ps -o ppid= -p "$p" 2>/dev/null | tr -d ' ')" = "$$" ] && kill "$p" 2>/dev/null; done; }
trap qa_stop_stubs EXIT
trap 'exit 130' INT; trap 'exit 143' TERM; trap 'exit 129' HUP
export HOME="$SB/D-209-home"; mkdir -p "$HOME/cases"
ok()   { echo "PASS $1 $2"; }
ng()   { echo "FAIL $1 $2"; fail=1; }
skip() { echo "SKIP $1 $2"; }

PY=python3
if command -v uv >/dev/null 2>&1; then
  [ -x "$HOME/venv/bin/python" ] || uv venv -q "$HOME/venv" >/dev/null 2>&1
fi
[ -x "$HOME/venv/bin/python" ] && PY=$HOME/venv/bin/python

# 本機模型 stub：mode=tool 第 1 次回 bash tool_use（touch 標記檔），其餘回 MOCKREPLY-n；GET /v1/models 回 mock。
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

# 每個 hook 的記錄腳本：把參數寫入 $C/args.txt、環境寫入 env.txt；依第一個參數決定行為。
HOOK_TEMPLATE='#!/bin/sh
C=@C@
printf "%s\n" "$@" >"$C/args.txt"
env >"$C/env.txt"
case "$1" in
  --deny) touch "$C/deny-ran"; exit 2 ;;
  --fail) exit 1 ;;
  --continue)
    if [ ! -e "$C/stop-done" ]; then
      touch "$C/stop-done"
      printf "%s\n" "{\"decision\":\"block\",\"reason\":\"continue\"}"
    fi
    exit 0 ;;
  --sleep) sleep 30; touch "$C/late"; exit 0 ;;
esac
exit 0
'

# newcase <名稱>：隔離目錄與 hook 記錄腳本；輸出路徑。
newcase() {
  local c="$HOME/cases/$1"
  rm -rf "$c"; mkdir -p "$c/home/.ommd" "$c/proj/.claude" "$c/tmp"
  echo '{}' >"$c/managed.json"
  printf '%s' "$HOOK_TEMPLATE" | sed "s|@C@|$c|" >"$c/hook.sh"
  chmod +x "$c/hook.sh"
  echo "$c"
}

# settle <case>：從 stdin 讀設定 JSON，把 CASE 換成案例目錄後寫入 user 層。
settle() {
  sed "s|CASE|$1|g" >"$1/home/.ommd/settings.json"
}

# start_stub <case> <mode>：啟動 stub，埠號寫入 $c/ready；全域 SPID。
start_stub() {
  local c=$1 mode=$2
  rm -f "$c/ready" "$c/tool-ran"
  "$PY" "$STUB" "$c/ready" "$c/tool-ran" "$mode" >"$c/stub.log" 2>&1 &
  QA_PIDS+=($!)
  SPID=$!
  for _ in $(seq 200); do [ -s "$c/ready" ] && break; sleep 0.05; done
}

# ommd_envlist <case>：隔離環境（含假金鑰，用來驗證 hook 不繼承它）。
ommd_envlist() {
  local c=$1
  printf '%s ' PATH="$PATH" LANG=C.UTF-8 HOME="$c/home" OMMD_TRUST_WORKSPACE=1 \
    OMMD_AUTH_TOKEN=test-fake-token OMMD_BASE_URL="http://127.0.0.1:$(cat "$c/ready")" OMMD_MODEL=mock \
    OMMD_MANAGED_SETTINGS_FILE="$c/managed.json" OMMD_TMPDIR="$c/tmp" \
    OMMD_SESSIONS_DIR="$c/home/sessions" OMMD_MEMORY_DIR="$c/home/memory" OMMD_INTERRUPT_DIR="$c/home/interrupts" \
    NO_COLOR=1 TERM=dumb
}

# exec_case <case> <stub mode> <ommd 參數…>：結果寫入 out／err／rc。
exec_case() {
  local c=$1 mode=$2; shift 2
  start_stub "$c" "$mode"
  (cd "$c/proj" && env -i $(ommd_envlist "$c") timeout 60 "$BIN" "$@" </dev/null >"$c/out" 2>"$c/err")
  echo $? >"$c/rc"
  kill "$SPID" 2>/dev/null; wait "$SPID" 2>/dev/null
}

PERM='--permission-mode bypassPermissions'

# L1：args 原樣收到（x y、$HOME、含 ; 與 shell 注入字樣），不經 shell；環境不含金鑰。
c=$(newcase L1-literal)
settle "$c" <<'J'
{"hooks":{"PreToolUse":[{"matcher":"Bash","hooks":[{"type":"command","command":"CASE/hook.sh","args":["x y","$HOME","x; touch CASE/inj",";"]}]}]}}
J
exec_case "$c" tool -p go $PERM
want=$(printf '%s\n' 'x y' '$HOME' "x; touch $c/inj" ';')
got=$(cat "$c/args.txt" 2>/dev/null)
if [ "$got" = "$want" ] && [ ! -e "$c/inj" ] && [ -e "$c/tool-ran" ]; then
  ok L1-literal "args（x y、\$HOME、x; touch …、;）原樣收到 4 個參數；未經 shell（inj 不存在）"
else
  ng L1-literal "args.txt=[$(echo "$got" | tr '\n' '|')] inj=$([ -e "$c/inj" ] && echo yes || echo no) tool=$([ -e "$c/tool-ran" ] && echo yes || echo no)"
fi
if ! grep -q 'test-fake-token' "$c/env.txt" 2>/dev/null && [ -s "$c/env.txt" ]; then
  ok L4-key "直接執行的 hook 不繼承 OMMD_AUTH_TOKEN（env 內無假金鑰）"
else
  ng L4-key "hook 環境含假金鑰或未執行"
fi

# L1 空陣列：args: [] 時不經 shell（command 內的 && touch 不會執行）。
c=$(newcase L1-empty-noshell)
settle "$c" <<'J'
{"hooks":{"PreToolUse":[{"matcher":"Bash","hooks":[{"type":"command","command":"CASE/hook.sh && touch CASE/shellran","args":[]}]}]}}
J
exec_case "$c" tool -p go $PERM
if [ ! -e "$c/shellran" ] && [ ! -e "$c/args.txt" ]; then ok L1-empty-noshell "args: [] 時不經 shell（command 內 && touch 未執行，hook 也未執行）"
else ng L1-empty-noshell "shellran=$([ -e "$c/shellran" ] && echo yes || echo no) args=$([ -e "$c/args.txt" ] && echo yes || echo no)"; fi

c=$(newcase L1-empty-direct)
settle "$c" <<'J'
{"hooks":{"PreToolUse":[{"matcher":"Bash","hooks":[{"type":"command","command":"CASE/hook.sh","args":[]}]}]}}
J
exec_case "$c" tool -p go $PERM
if [ -e "$c/args.txt" ] && [ "$(wc -l <"$c/args.txt")" = 1 ] && [ "$(cat "$c/args.txt")" = "" ] && [ -e "$c/tool-ran" ]; then
  ok L1-empty-direct "args: [] 直接執行 command（無參數，hook 正常執行）"
else
  ng L1-empty-direct "args.txt 不存在或內容不符"
fi

# 沒有 args 時行為不變：command 字串仍經 shell 切分參數。
c=$(newcase legacy-shell)
settle "$c" <<'J'
{"hooks":{"PreToolUse":[{"matcher":"Bash","hooks":[{"type":"command","command":"CASE/hook.sh --deny"}]}]}}
J
exec_case "$c" tool -p go $PERM
if [ -e "$c/deny-ran" ] && [ ! -e "$c/tool-ran" ] && [ "$(cat "$c/args.txt")" = "--deny" ]; then
  ok legacy-shell "沒有 args 時 command 經 shell 切分（--deny 生效，工具被擋）"
else
  ng legacy-shell "deny-ran=$([ -e "$c/deny-ran" ] && echo yes || echo no) tool-ran=$([ -e "$c/tool-ran" ] && echo yes || echo no)"
fi

# L2：args 要求擋下的 PreToolUse hook 讓命令沒有執行。
c=$(newcase L2-pre-block)
settle "$c" <<'J'
{"hooks":{"PreToolUse":[{"matcher":"Bash","hooks":[{"type":"command","command":"CASE/hook.sh","args":["--deny","x y"]}]}]}}
J
exec_case "$c" tool -p go $PERM
if [ -e "$c/deny-ran" ] && [ ! -e "$c/tool-ran" ] && [ "$(cat "$c/args.txt")" = "$(printf '%s\n' --deny 'x y')" ]; then
  ok L2-pre-block "args 要求擋下的 PreToolUse：hook 收到 --deny、x y，工具命令未執行（tool-ran 不存在）"
else
  ng L2-pre-block "deny-ran=$([ -e "$c/deny-ran" ] && echo yes || echo no) tool-ran=$([ -e "$c/tool-ran" ] && echo yes || echo no)"
fi

# L2：Stop 以 args 要求繼續時有效（hook 回 block JSON，模型續行，第二則回覆出現）。
c=$(newcase L2-stop)
settle "$c" <<'J'
{"hooks":{"Stop":[{"hooks":[{"type":"command","command":"CASE/hook.sh","args":["--continue","x y"]}]}]}}
J
exec_case "$c" text -p go $PERM
if [ -e "$c/stop-done" ] && grep -q 'MOCKREPLY-2' "$c/out" && [ "$(cat "$c/args.txt")" = "$(printf '%s\n' --continue 'x y')" ]; then
  ok L2-stop "Stop 的 args 要求繼續有效：hook 收到 --continue、x y，模型續行出現 MOCKREPLY-2"
else
  ng L2-stop "stop-done=$([ -e "$c/stop-done" ] && echo yes || echo no) reply2=$(grep -c MOCKREPLY-2 "$c/out")"
fi

# L3／onFailure：args 指定的 hook 失敗（exit 1）：預設不阻擋；onFailure block 時阻擋。
c=$(newcase L3-fail-default)
settle "$c" <<'J'
{"hooks":{"PreToolUse":[{"matcher":"Bash","hooks":[{"type":"command","command":"CASE/hook.sh","args":["--fail"]}]}]}}
J
exec_case "$c" tool -p go $PERM
[ -e "$c/tool-ran" ] && ok L3-fail-default "args 的 hook 失敗（exit 1）、預設：不阻擋，工具執行" || ng L3-fail-default "預設失敗卻阻擋了工具"

c=$(newcase L3-fail-block)
settle "$c" <<'J'
{"hooks":{"PreToolUse":[{"matcher":"Bash","hooks":[{"type":"command","command":"CASE/hook.sh","args":["--fail"],"onFailure":"block"}]}]}}
J
exec_case "$c" tool -p go $PERM
[ ! -e "$c/tool-ran" ] && ok L3-fail-block "args 的 hook 失敗、onFailure:block：阻擋，工具未執行" || ng L3-fail-block "onFailure:block 未阻擋"

# L3：args 型別錯誤（字串）：hook 不執行、有警告；同檔其他 hook 照常執行。
c=$(newcase L3-type-string)
settle "$c" <<'J'
{"hooks":{"PreToolUse":[{"matcher":"Bash","hooks":[{"type":"command","command":"CASE/hook.sh","args":"x y"},{"type":"command","command":"touch CASE/other-ran"}]}]}}
J
exec_case "$c" tool -p go $PERM
if [ ! -e "$c/args.txt" ] && [ -e "$c/tool-ran" ] && [ -e "$c/other-ran" ] && grep -qF 'args 必須是字串陣列' "$c/err"; then
  ok L3-type-string "args 為字串：hook 不執行、有警告、不阻擋；同檔其他 hook 照常執行"
else
  ng L3-type-string "args.txt=$([ -e "$c/args.txt" ] && echo yes || echo no) tool=$([ -e "$c/tool-ran" ] && echo yes || echo no) other=$([ -e "$c/other-ran" ] && echo yes || echo no) warn=$(grep -c 'args 必須是字串陣列' "$c/err")"
fi

c=$(newcase L3-type-object-block)
settle "$c" <<'J'
{"hooks":{"PreToolUse":[{"matcher":"Bash","hooks":[{"type":"command","command":"CASE/hook.sh","args":{"a":1},"onFailure":"block"}]}]}}
J
exec_case "$c" tool -p go $PERM
[ ! -e "$c/tool-ran" ] && grep -qF 'args 必須是字串陣列' "$c/err" \
  && ok L3-type-object-block "args 為物件、onFailure:block：警告並阻擋" \
  || ng L3-type-object-block "物件型 args＋block 未阻擋或無警告"

c=$(newcase L3-type-numarr)
settle "$c" <<'J'
{"hooks":{"PreToolUse":[{"matcher":"Bash","hooks":[{"type":"command","command":"CASE/hook.sh","args":[1,"x"]}]}]}}
J
exec_case "$c" tool -p go $PERM
[ -e "$c/tool-ran" ] && [ ! -e "$c/args.txt" ] && grep -qF 'args 必須是字串陣列' "$c/err" \
  && ok L3-type-numarr "args 含數字元素：警告、hook 不執行、預設不阻擋" \
  || ng L3-type-numarr "數字元素 args 處理不符（tool=$([ -e "$c/tool-ran" ] && echo yes || echo no)）"

c=$(newcase L3-perm)
settle "$c" <<'J'
{"permissions":{"deny":["Bash(touch *)"]},"hooks":{"PreToolUse":[{"matcher":"Bash","hooks":[{"type":"command","command":"CASE/hook.sh","args":"x y"}]}]}}
J
exec_case "$c" tool -p go $PERM
[ ! -e "$c/tool-ran" ] && ok L3-perm "同檔 permissions.deny 在 args 型別錯誤時照常生效（工具未執行）" || ng L3-perm "permissions.deny 未生效"

# L4（時限）：args hook 逾時（timeout 2）會被結束，工具照常進行，ommd 不等待 30 秒的 sleep。
c=$(newcase L4-timeout)
settle "$c" <<'J'
{"hooks":{"PreToolUse":[{"matcher":"Bash","hooks":[{"type":"command","command":"CASE/hook.sh","args":["--sleep"],"timeout":2}]}]}}
J
t0=$(date +%s)
exec_case "$c" tool -p go $PERM
t1=$(date +%s); el=$((t1-t0))
if [ "$el" -lt 20 ] && [ -e "$c/tool-ran" ]; then ok L4-timeout "args hook 逾時（timeout:2）：ommd 於 ${el}s 內結束，工具照常執行"
else ng L4-timeout "elapsed=${el}s tool=$([ -e "$c/tool-ran" ] && echo yes || echo no)"; fi
sleep 31
[ ! -e "$c/late" ] && ok L4-kill "逾時的 args hook 子程序已被結束（31 秒後 late 不存在）" || ng L4-kill "逾時後 hook 仍完成（late 存在）"

skip L5-regress "既有測試（hook 測試）：本機不可 cargo build（環境限制），不列為黑箱判定"
skip DOC-usage "docs/usage.md 說明兩種寫法：原始碼／文件條件，驗收檔以 rg 核對（本腳本不判定）"

exit $fail
