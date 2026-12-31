#!/usr/bin/env bash
# 驗收腳本 D-204（驗收來源：backlog D-204 列 Notes「驗收」段；部署 ommd @ ea5fd6e96）。
# 用法：bash <本檔> <沙盒路徑> <執行檔名，例 ommd>
# 驗證重點：使用者看得到的提示與 docs/usage.md 不再要求執行不存在的 /compact；
# 所提示的指令（/autocompact、/clear）在互動模式實際可用。
set -u; SB=${1:?沙盒}; BIN=${2:-ommd}; cd "$SB" || exit 2; fail=0
# stub 清理：腳本結束（正常、失敗、逾時、被中斷）時依記下的 PID 終止本腳本啟動的 stub；只終止仍是本 shell 子行程者（避免 PID 重用）。
QA_PIDS=()
qa_stop_stubs() { local p; for p in ${QA_PIDS[@]+"${QA_PIDS[@]}"}; do [ "$(ps -o ppid= -p "$p" 2>/dev/null | tr -d ' ')" = "$$" ] && kill "$p" 2>/dev/null; done; }
trap qa_stop_stubs EXIT
trap 'exit 130' INT; trap 'exit 143' TERM; trap 'exit 129' HUP
export HOME="$SB/D-204-home"; mkdir -p "$HOME"
ok()   { echo "PASS $1 $2"; }
ng()   { echo "FAIL $1 $2"; fail=1; }

# 本機模型 stub：每則請求都回 "ok"，供互動模式 /autocompact、/clear 用。
STUB="$HOME/stub.py"
cat >"$STUB" <<'PY'
import json, sys, threading
from http.server import BaseHTTPRequestHandler, ThreadingHTTPServer
ready = sys.argv[1]
class Model(BaseHTTPRequestHandler):
    def log_message(self, *a): pass
    def do_POST(self):
        self.rfile.read(int(self.headers.get("content-length") or 0))
        body = json.dumps({"id":"msg","type":"message","role":"assistant","model":"mock",
            "content":[{"type":"text","text":"ok"}],"stop_reason":"end_turn",
            "usage":{"input_tokens":1,"output_tokens":1}}).encode()
        self.send_response(200); self.send_header("content-type","application/json")
        self.send_header("content-length",str(len(body))); self.end_headers()
        self.wfile.write(body)
srv = ThreadingHTTPServer(("127.0.0.1",0), Model)
threading.Thread(target=srv.serve_forever, daemon=True).start()
open(ready,"w").write(str(srv.server_address[1]))
threading.Event().wait()
PY
python3 -I "$STUB" "$HOME/ready" >"$HOME/stub.log" 2>&1 &
QA_PIDS+=($!)
spid=$!
for _ in $(seq 200); do [ -s "$HOME/ready" ] && break; sleep 0.05; done
port=$(cat "$HOME/ready")
export OMMD_BASE_URL="http://127.0.0.1:$port" OMMD_MODEL=mock OMMD_AUTH_TOKEN=fake OMMD_TRUST_WORKSPACE=1 HOME="$HOME"

# 1 docs/usage.md 不再出現 /compact（backlog D-204 明確的文件位置）。
if rg -q "/compact" "$SB/oh-my-moda/docs/usage.md" 2>/dev/null; then
  ng 1 "docs/usage.md 仍殘留 /compact"; rg -n "/compact" "$SB/oh-my-moda/docs/usage.md" | head -20
else
  ok 1 "docs/usage.md 不再出現 /compact"
fi

# 2 使用者面向的提示不再建議執行 /compact（autocompact.rs OFF_FULL_NOTICE、context_command.rs warn/over）。
# 取內容欄位（第 3 欄起）後，再過濾 // 與 //! 註解行。
if rg -n "/compact" "$SB/oh-my-moda/crates/oh-my-moda-cli/src/commands/autocompact.rs" \
          "$SB/oh-my-moda/crates/oh-my-moda-agent/src/autocompact.rs" \
          "$SB/oh-my-moda/crates/oh-my-moda-agent/src/context_command.rs" 2>/dev/null \
   | cut -d: -f3- | rg -v '^\s*(//|//!)' >/dev/null 2>&1; then
  ng 2 "來源仍有非註解的 /compact 訊息"; rg -n "/compact" "$SB/oh-my-moda/crates/oh-my-moda-cli/src/commands/autocompact.rs" "$SB/oh-my-moda/crates/oh-my-moda-agent/src/autocompact.rs" "$SB/oh-my-moda/crates/oh-my-moda-agent/src/context_command.rs" | cut -d: -f3- | rg -v '^\s*(//|//!)' | head -20
else
  ok 2 "使用者提示皆改為 /autocompact 或 /clear（不再建議 /compact）"
fi

# 3 所提示的指令在互動模式實際可用（不得顯示 Unknown command）。
run_cmd() {
  local desc=$1; shift
  local out
  out=$(printf '%s\n' "$@" | timeout 60 "$BIN" --print --output-format stream-json 2>&1 | head -200)
  if echo "$out" | rg -q "Unknown command:"; then
    ng "$desc" "顯示 Unknown command"; echo "$out" | head -20
  elif echo "$out" | rg -q '"type":"assistant"'; then
    ok "$desc" "互動模式可用（收到 assistant 訊息）"
  else
    ng "$desc" "未收到 assistant 訊息"; echo "$out" | head -20
  fi
}
run_cmd 3-autocompact /autocompact
run_cmd 3-clear /clear

kill "$spid" 2>/dev/null; wait "$spid" 2>/dev/null
exit $fail
