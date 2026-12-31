#!/usr/bin/env bash
# 驗收腳本 D-203（驗收來源：backlog D-203 列 Notes「PM 裁決」「驗收」段；引用 FR-305-08、FR-305-09：/home/ubuntu/Workspace/oh-my-moda/oh-my-moda/docs/requirements/sa/REQ-305-http-hook.md）。
# 用法：bash <本檔> <沙盒路徑> <執行檔名，例 ommd>
# 驗證重點：較高層的 null 不得取消其他層的 allowedHttpHookUrls／httpHookAllowedEnvVars 清單。
set -u; SB=${1:?沙盒}; BIN=${2:-ommd}; cd "$SB" || exit 2; fail=0
# stub 清理：腳本結束（正常、失敗、逾時、被中斷）時依記下的 PID 終止本腳本啟動的 stub；只終止仍是本 shell 子行程者（避免 PID 重用）。
QA_PIDS=()
qa_stop_stubs() { local p; for p in ${QA_PIDS[@]+"${QA_PIDS[@]}"}; do [ "$(ps -o ppid= -p "$p" 2>/dev/null | tr -d ' ')" = "$$" ] && kill "$p" 2>/dev/null; done; }
trap qa_stop_stubs EXIT
trap 'exit 130' INT; trap 'exit 143' TERM; trap 'exit 129' HUP
export HOME="$SB/D-203-home"; mkdir -p "$HOME/cases"
ok()   { echo "PASS $1 $2"; }
ng()   { echo "FAIL $1 $2"; fail=1; }
skip() { echo "SKIP $1 $2"; }

# 本機模型 stub（第 1 次回 Bash tool_use 建立標記檔，之後回文字）與 hook stub（記錄 Authorization，回 200 空內容）。
STUB="$HOME/stub.py"
cat >"$STUB" <<'PY'
import json, os, sys, threading
from http.server import BaseHTTPRequestHandler, ThreadingHTTPServer

marker, hook_log, ready = sys.argv[1], sys.argv[2], sys.argv[3]
state = {"n": 0}
lock = threading.Lock()

class Model(BaseHTTPRequestHandler):
    def log_message(self, *a):
        pass
    def do_POST(self):
        self.rfile.read(int(self.headers.get("content-length") or 0))
        with lock:
            state["n"] += 1
            n = state["n"]
        if n == 1:
            content = [{"type": "tool_use", "id": "toolu_1", "name": "bash", "input": {"command": "touch " + marker}}]
            stop = "tool_use"
        else:
            content = [{"type": "text", "text": "reply-%d" % n}]
            stop = "end_turn"
        body = json.dumps({"id": "msg", "type": "message", "role": "assistant", "model": "mock", "content": content,
                           "stop_reason": stop, "usage": {"input_tokens": 1, "output_tokens": 1}}).encode()
        self.send_response(200)
        self.send_header("content-type", "application/json")
        self.send_header("content-length", str(len(body)))
        self.end_headers()
        self.wfile.write(body)

class Hook(BaseHTTPRequestHandler):
    def log_message(self, *a):
        pass
    def do_POST(self):
        self.rfile.read(int(self.headers.get("content-length") or 0))
        with lock:
            with open(hook_log, "a") as f:
                f.write(json.dumps({"auth": self.headers.get("Authorization") or ""}) + "\n")
        self.send_response(200)
        self.send_header("content-length", "0")
        self.end_headers()

m = ThreadingHTTPServer(("127.0.0.1", 0), Model)
h = ThreadingHTTPServer(("127.0.0.1", 0), Hook)
for srv in (m, h):
    threading.Thread(target=srv.serve_forever, daemon=True).start()
tmp = ready + ".tmp"
with open(tmp, "w") as f:
    f.write("%d %d\n" % (m.server_address[1], h.server_address[1]))
os.replace(tmp, ready)
threading.Event().wait()
PY
if command -v uv >/dev/null 2>&1; then
  [ -x "$HOME/venv/bin/python" ] || uv venv -q "$HOME/venv" >/dev/null 2>&1
fi
PY=$HOME/venv/bin/python; [ -x "$PY" ] || PY=python3

# put_layer <檔案> <鍵> <值>：值為 "-" 時不寫入；值為 JSON（可為 null、陣列）。
put_layer() {
  [ "$3" = "-" ] && return 0
  jq -c --arg k "$2" --argjson v "$3" '. + {($k): $v}' "$1" >"$1.tmp" && mv "$1.tmp" "$1"
}

# case_run <編號> <說明> <預期> <鍵> <使用者層值> <專案層值> <local 值> <自訂檔值> <managed 值>
# 預期：blocked＝hook 未送出請求、工具未執行、輸出含 allowedHttpHookUrls；
#       run＝hook 收到 1 次請求、工具執行；auth=<值>＝上述且 Authorization 完全等於該值。
case_run() {
  local id=$1 desc=$2 expect=$3 key=$4 user=$5 proj=$6 loc=$7 cus=$8 man=$9
  local c="$HOME/cases/$id"
  rm -rf "$c"; mkdir -p "$c/home/.claude" "$c/work/.claude"
  local envs=()

  "$PY" -I "$STUB" "$c/marker" "$c/hook.log" "$c/ready" >"$c/stub.log" 2>&1 &
  QA_PIDS+=($!)
  local spid=$!
  for _ in $(seq 200); do [ -s "$c/ready" ] && break; sleep 0.05; done
  local mport hport
  read -r mport hport <"$c/ready"

  local handler
  handler=$(jq -cn --arg u "http://127.0.0.1:$hport/hook" \
    '{type:"http", url:$u, timeout:10, headers:{Authorization:"Bearer $MY_TOKEN"}, allowedEnvVars:["MY_TOKEN"], onFailure:"block"}')
  jq -cn --argjson h "$handler" '{hooks:{PreToolUse:[{matcher:"Bash", hooks:[$h]}]}}' >"$c/home/.claude/settings.json"
  put_layer "$c/home/.claude/settings.json" "$key" "$user"

  if [ "$proj" != "-" ]; then echo '{}' >"$c/work/.claude/settings.json"; put_layer "$c/work/.claude/settings.json" "$key" "$proj"; fi
  if [ "$loc" != "-" ]; then echo '{}' >"$c/work/.claude/settings.local.json"; put_layer "$c/work/.claude/settings.local.json" "$key" "$loc"; fi
  if [ "$cus" != "-" ]; then echo '{}' >"$c/custom.json"; put_layer "$c/custom.json" "$key" "$cus"; envs+=("OMMD_SETTINGS_FILE=$c/custom.json"); fi
  if [ "$man" != "-" ]; then echo '{}' >"$c/managed.json"; put_layer "$c/managed.json" "$key" "$man"; envs+=("OMMD_MANAGED_SETTINGS_FILE=$c/managed.json"); fi

  (cd "$c/work" && env -u OMMD_API_KEY -u MODA_API_KEY -u OMMD_SETTINGS_FILE -u OMMD_MANAGED_SETTINGS_FILE -u OMMD_SETTING_SOURCES \
      -u HTTP_PROXY -u HTTPS_PROXY -u http_proxy -u https_proxy -u NO_PROXY -u no_proxy -u ALL_PROXY -u all_proxy \
      HOME="$c/home" OMMD_TRUST_WORKSPACE=1 MY_TOKEN=D203-token OMMD_BASE_URL="http://127.0.0.1:$mport" \
      OMMD_AUTH_TOKEN=test-fake-token OMMD_MODEL=mock OMMD_SESSIONS_DIR="$c/home/sessions" OMMD_MEMORY_DIR="$c/home/memory" \
      OMMD_INTERRUPT_DIR="$c/home/interrupts" LC_ALL=C.UTF-8 NO_COLOR=1 ${envs[@]+"${envs[@]}"} \
      timeout 45 "$BIN" -p go --permission-mode bypassPermissions --output-format stream-json --verbose \
      </dev/null >"$c/out" 2>"$c/err")
  local rc=$?
  kill "$spid" 2>/dev/null; wait "$spid" 2>/dev/null

  local hooks auth ran=no msg=no
  hooks=$(cat "$c/hook.log" 2>/dev/null | wc -l); hooks=${hooks// /}
  auth=$(jq -r '.auth // ""' "$c/hook.log" 2>/dev/null | head -n1 | sed 's/[[:space:]]*$//')
  [ -e "$c/marker" ] && ran=yes
  grep -q allowedHttpHookUrls "$c/out" "$c/err" 2>/dev/null && msg=yes
  local detail="hook=$hooks auth=[$auth] ran=$ran blocked_msg=$msg rc=$rc"

  local pass=no
  case $expect in
    blocked) [ "$hooks" = 0 ] && [ $ran = no ] && [ $msg = yes ] && pass=yes ;;
    run)     [ "$hooks" = 1 ] && [ $ran = yes ] && pass=yes ;;
    auth=*)  [ "$hooks" = 1 ] && [ $ran = yes ] && [ "$auth" = "${expect#auth=}" ] && pass=yes ;;
  esac
  if [ $pass = yes ]; then ok "$id" "$desc［$detail］"; else ng "$id" "$desc［$detail］"; head -c 600 "$c/err"; echo; fi
}

NONMATCH='["https://hooks.example.invalid/*"]'
EMPTY='[]'
OTHER='["OTHER"]'
NULL='null'

# 對照（無 null）：確認清單確實生效，之後的失敗才能歸因於 null。
case_run C0a "對照：使用者層網址清單相符，無 null → 送出請求" run allowedHttpHookUrls '["http://127.0.0.1:*"]' - - - -
case_run C0b "對照：使用者層網址清單不符，無 null → 擋下" blocked allowedHttpHookUrls "$NONMATCH" - - - -
case_run C0c "對照：使用者層變數清單含 MY_TOKEN，無 null → 展開" auth=Bearer\ D203-token httpHookAllowedEnvVars '["MY_TOKEN"]' - - - -

# 1～6：網址清單（使用者層）＋較高層 null → 仍受限制（各層 × 兩種清單）
case_run 1 "使用者層網址清單不符、專案層 null → 擋下，無請求" blocked allowedHttpHookUrls "$NONMATCH" "$NULL" - - -
case_run 2 "使用者層網址清單不符、local 層 null → 擋下，無請求" blocked allowedHttpHookUrls "$NONMATCH" - "$NULL" - -
case_run 3 "使用者層網址清單不符、自訂設定檔 null → 擋下，無請求" blocked allowedHttpHookUrls "$NONMATCH" - - "$NULL" -
case_run 4 "使用者層網址清單為 []、專案層 null → 全部擋下" blocked allowedHttpHookUrls "$EMPTY" "$NULL" - - -
case_run 5 "使用者層網址清單為 []、local 層 null → 全部擋下" blocked allowedHttpHookUrls "$EMPTY" - "$NULL" - -
case_run 6 "使用者層網址清單為 []、自訂設定檔 null → 全部擋下" blocked allowedHttpHookUrls "$EMPTY" - - "$NULL" -

# 7～12：變數清單（使用者層）＋較高層 null → 不展開清單外的變數（各層 × 兩種清單）
case_run 7 "使用者層變數清單 [OTHER]、專案層 null → MY_TOKEN 不展開" "auth=Bearer" httpHookAllowedEnvVars "$OTHER" "$NULL" - - -
case_run 8 "使用者層變數清單 [OTHER]、local 層 null → MY_TOKEN 不展開" "auth=Bearer" httpHookAllowedEnvVars "$OTHER" - "$NULL" - -
case_run 9 "使用者層變數清單 [OTHER]、自訂設定檔 null → MY_TOKEN 不展開" "auth=Bearer" httpHookAllowedEnvVars "$OTHER" - - "$NULL" -
case_run 10 "使用者層變數清單 []、專案層 null → 全部不展開" "auth=Bearer" httpHookAllowedEnvVars "$EMPTY" "$NULL" - - -
case_run 11 "使用者層變數清單 []、local 層 null → 全部不展開" "auth=Bearer" httpHookAllowedEnvVars "$EMPTY" - "$NULL" - -
case_run 12 "使用者層變數清單 []、自訂設定檔 null → 全部不展開" "auth=Bearer" httpHookAllowedEnvVars "$EMPTY" - - "$NULL" -

# 13～18：managed 清單不受其他層 null 影響；managed 的 null 不取消使用者層清單。
case_run 13 "managed 網址清單不符、使用者層 null → 擋下" blocked allowedHttpHookUrls "$NULL" - - - "$NONMATCH"
case_run 14 "managed 網址清單不符、專案層 null → 擋下" blocked allowedHttpHookUrls - "$NULL" - - "$NONMATCH"
case_run 15 "使用者層網址清單不符、managed null → 擋下" blocked allowedHttpHookUrls "$NONMATCH" - - - "$NULL"
case_run 16 "managed 變數清單 [OTHER]、使用者層 null → MY_TOKEN 不展開" "auth=Bearer" httpHookAllowedEnvVars "$NULL" - - - "$OTHER"
case_run 17 "managed 變數清單 [OTHER]、專案層 null → MY_TOKEN 不展開" "auth=Bearer" httpHookAllowedEnvVars - "$NULL" - - "$OTHER"
case_run 18 "使用者層變數清單 [OTHER]、managed null → MY_TOKEN 不展開" "auth=Bearer" httpHookAllowedEnvVars "$OTHER" - - - "$NULL"

# 19～22：沒有任何清單（或只有 null）時不限制。
case_run 19 "網址清單全部未設 → 送出請求" run allowedHttpHookUrls - - - - -
case_run 20 "網址清單只有 null（使用者、專案層）→ 送出請求" run allowedHttpHookUrls "$NULL" "$NULL" - - -
case_run 21 "變數清單全部未設 → MY_TOKEN 展開" "auth=Bearer D203-token" httpHookAllowedEnvVars - - - - -
case_run 22 "變數清單只有 null（使用者、專案層）→ MY_TOKEN 展開" "auth=Bearer D203-token" httpHookAllowedEnvVars "$NULL" "$NULL" - - -

exit $fail
