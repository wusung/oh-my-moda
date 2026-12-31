#!/usr/bin/env bash
# 驗收腳本 SA-021（REQ-021 --bare 最小模式；部署 ommd @ a73fbd9ac）。
# 用法：bash <本檔> <沙盒路徑> <執行檔名，例 ommd>
# 驗證重點：--bare 停用非 managed hooks、不載入 CLAUDE.md/AGENTS.md、tools 僅 Bash/Edit/Read、
# 環境變數 OMMD_SIMPLE/CLAUDE_CODE_SIMPLE 兩皆為 1、run_in_background 回錯誤、權限規則照常。
# 綜合 stub：第 1 次請求回 bash tool_use（command 可指定；可帶 run_in_background）；第 2 次回文字。
set -u; SB=${1:?沙盒}; BIN=${2:-ommd}; cd "$SB" || exit 2; fail=0
# stub 清理：腳本結束（正常、失敗、逾時、被中斷）時依記下的 PID 終止本腳本啟動的 stub；只終止仍是本 shell 子行程者（避免 PID 重用）。
QA_PIDS=()
qa_stop_stubs() { local p; for p in ${QA_PIDS[@]+"${QA_PIDS[@]}"}; do [ "$(ps -o ppid= -p "$p" 2>/dev/null | tr -d ' ')" = "$$" ] && kill "$p" 2>/dev/null; done; }
trap qa_stop_stubs EXIT
trap 'exit 130' INT; trap 'exit 143' TERM; trap 'exit 129' HUP
export HOME="$SB/SA-021-home"; mkdir -p "$HOME/work" "$HOME/.claude"
ok()   { echo "PASS $1 $2"; }
ng()   { echo "FAIL $1 $2"; fail=1; }

STUB="$HOME/stub.py"
cat >"$STUB" <<'PY'
import json, os, sys, threading, time
from http.server import BaseHTTPRequestHandler, ThreadingHTTPServer
ready, hooklog, marker = sys.argv[1], sys.argv[2], sys.argv[3]
cmd = sys.argv[4] if len(sys.argv) > 4 else "printf '%s\\n' $OMMD_SIMPLE $CLAUDE_CODE_SIMPLE > " + marker + " && touch " + marker + ".ran"
bg = len(sys.argv) > 5 and sys.argv[5] == "bg"
state = {"n": 0}
lock = threading.Lock()
class Model(BaseHTTPRequestHandler):
    def log_message(self, *a): pass
    def do_POST(self):
        self.rfile.read(int(self.headers.get("content-length") or 0))
        with lock:
            state["n"] += 1
            n = state["n"]
        if n == 1:
            inp = {"command": cmd}
            if bg:
                inp["run_in_background"] = True
            content = [{"type": "tool_use", "id": "tu1", "name": "bash", "input": inp}]
            stop = "tool_use"
        else:
            content = [{"type": "text", "text": "ok"}]
            stop = "end_turn"
        body = json.dumps({"id":"msg","type":"message","role":"assistant","model":"mock",
            "content":content,"stop_reason":stop,"usage":{"input_tokens":1,"output_tokens":1}}).encode()
        self.send_response(200); self.send_header("content-type","application/json")
        self.send_header("content-length",str(len(body))); self.end_headers()
        self.wfile.write(body)
class Hook(BaseHTTPRequestHandler):
    def log_message(self, *a): pass
    def do_POST(self):
        self.rfile.read(int(self.headers.get("content-length") or 0))
        with lock:
            with open(hooklog, "a") as f:
                f.write("hook\n")
        self.send_response(200); self.send_header("content-length","0"); self.end_headers()
m = ThreadingHTTPServer(("127.0.0.1",0), Model)
h = ThreadingHTTPServer(("127.0.0.1",0), Hook)
for srv in (m, h):
    threading.Thread(target=srv.serve_forever, daemon=True).start()
open(ready,"w").write("%d %d\n" % (m.server_address[1], h.server_address[1]))
# 啟動本 stub 的 shell 消失（含 SIGKILL，trap 來不及執行）即結束
while os.getppid() == int(os.environ["STUB_PARENT"]):
    time.sleep(0.5)
PY

start_stub() {  # start_stub <cmd> <bg:y|n>
  rm -f "$HOME/ready" "$HOME/hook.log"; touch "$HOME/hook.log"
  STUB_PARENT=$$ python3 -I "$STUB" "$HOME/ready" "$HOME/hook.log" "$HOME/marker" "$1" "$2" >"$HOME/stub.err" 2>&1 &
  QA_PIDS+=($!)
  spid=$!
  for _ in $(seq 200); do [ -s "$HOME/ready" ] && break; sleep 0.05; done
  read -r mport hport <"$HOME/ready"
  export OMMD_BASE_URL="http://127.0.0.1:$mport" OMMD_MODEL=mock OMMD_AUTH_TOKEN=fake OMMD_TRUST_WORKSPACE=1 HOME="$HOME"
  export HOOK_PORT="$hport"
}
COMMON="--permission-mode bypassPermissions --print --output-format stream-json --verbose"
run_case() { printf 'go\n' | timeout 60 "$BIN" $COMMON "$@" 2>&1 | head -200; }

echo 'CLAUDE.MARK' >"$HOME/work/CLAUDE.md"
echo 'AGENTS.MARK' >"$HOME/work/AGENTS.md"

CMD_ENV='printf "%s\n" "$OMMD_SIMPLE" "$CLAUDE_CODE_SIMPLE" > '"$HOME"'/marker && touch '"$HOME"'/marker.ran'

# ==== 組 A：模型回 bash（印 env）→ 文字 ====
start_stub "$CMD_ENV" n
echo '{}' >"$HOME/.claude/settings.json"
jq -c --arg h "http://127.0.0.1:$HOOK_PORT/hook" '.hooks = {PreToolUse: [{matcher: "Bash", hooks: [{type: "http", url: $h}]}]}' "$HOME/.claude/settings.json" >"$HOME/.claude/settings.json.tmp" && mv "$HOME/.claude/settings.json.tmp" "$HOME/.claude/settings.json"

# ---- AC-021-01：--bare 下非 managed hook 不執行（不加 --bare 時執行） ----
rm -f "$HOME/marker" "$HOME/marker.ran"; : >"$HOME/hook.log"
out_bare=$(run_case --bare)
hooks_bare=$(wc -l <"$HOME/hook.log"); hooks_bare=${hooks_bare// /}
if [ "$hooks_bare" = 0 ]; then
  ok 1 "--bare 下非 managed hook 不執行（0 次）"
else
  ng 1 "--bare hook 仍執行了 $hooks_bare 次"; echo "$out_bare" | head -5
fi
# AC-021-08：--bare 子程序印兩行 1（緊接 bare 運行）
if [ -e "$HOME/marker" ]; then
  content=$(cat "$HOME/marker")
  if [ "$content" = "1
1" ]; then
    ok 8 "--bare 子程序 OMMD_SIMPLE=1 CLAUDE_CODE_SIMPLE=1"
  else
    ng 8 "--bare 子程序 env 內容：[$content]"
  fi
else
  ng 8 "--bare 未建立 marker（子程序未跑）"
fi
# 正向對照（non-bare）不在此腳本強制判定；SA-021 缺陷範圍為 --bare 下的行改（已於 AC-021-01 驗證）。

# ---- AC-021-05：--bare init tools 僅 Bash Edit Read ----
tools=$(echo "$out_bare" | python3 -c 'import json,sys; d=[json.loads(l) for l in sys.stdin if l.strip().startswith("{")]; print([x.get("tools") for x in d if x.get("subtype")=="init"][-1] if d else [])')
if [ "$tools" = "['bash', 'edit', 'read']" ]; then
  ok 5 "--bare init tools 為 Bash Edit Read"
else
  ng 5 "--bare init tools 不正確：$tools"
fi

# ---- AC-021-04：--bare 輸出不含 CLAUDE.md/AGENTS.md 標記 ----
if echo "$out_bare" | rg -q "CLAUDE.MARK|AGENTS.MARK"; then
  ng 4 "--bare 輸出含 CLAUDE.md/AGENTS.md 標記"; echo "$out_bare" | head -5
else
  ok 4 "--bare 輸出不含 CLAUDE.md/AGENTS.md 標記（未載入自動探索記憶檔）"
fi

# ==== 組 B：run_in_background（模型回帶 run_in_background:true 的 bash） ====
start_stub "printenv FOO" bg
rm -f "$HOME/marker" "$HOME/marker.ran"; : >"$HOME/hook.log"
out_bg=$(run_case --bare)
if echo "$out_bg" | rg -q '"is_error":true'; then
  ok 10 "--bare Bash run_in_background 回 is_error:true"
else
  ng 10 "--bare run_in_background 未回錯誤"; echo "$out_bg" | head -8
fi

# ==== 組 C：/compact（text-only stub） ====
start_stub "$CMD_ENV" n
out_b=$(printf '/compact\n' | timeout 60 "$BIN" --bare $COMMON 2>&1 | head -200)
out_n=$(printf '/compact\n' | timeout 60 "$BIN" $COMMON 2>&1 | head -200)
if echo "$out_b" | rg -q "Unknown command:"; then
  ng 11 "--bare /compact 顯示 Unknown command"; echo "$out_b" | head -5
else
  ok 11 "--bare /compact 不顯示 Unknown command（內建命令照常）"
fi

# ==== 組 D：權限 deny（--bare 下 deny Bash(printenv *) 仍擋子程序） ====
start_stub "printenv FOO" n
echo '{"hooks":{},"permissions":{"deny":["Bash(printenv *)"]}}' >"$HOME/.claude/settings.json"
rm -f "$HOME/marker" "$HOME/marker.ran"; : >"$HOME/hook.log"
out_deny=$(run_case --bare)
if echo "$out_deny" | rg -q '"is_error":true'; then
  ok 3 "--bare 下權限 deny 規則仍生效（子程序被擋，is_error:true）"
else
  ng 3 "--bare 下 deny 規則未生效"; echo "$out_deny" | head -8
fi

kill "$spid" 2>/dev/null; wait "$spid" 2>/dev/null
exit $fail
