#!/usr/bin/env bash
# 驗收腳本 D-302（驗收來源：backlog D-302 列 Notes「驗收」段；部署 ommd @ ea5fd6e96）。
# 用法：bash <本檔> <沙盒路徑> <執行檔名，例 ommd>
# 驗證重點：todowrite create 的 content 必須列入 input_schema required（與 Claude Code TodoWrite 對齊）；
# create 缺 content 不得重複失敗卡住同一工具呼叫。
set -u; SB=${1:?沙盒}; BIN=${2:-ommd}; cd "$SB" || exit 2; fail=0
# stub 清理：腳本結束（正常、失敗、逾時、被中斷）時依記下的 PID 終止本腳本啟動的 stub；只終止仍是本 shell 子行程者（避免 PID 重用）。
QA_PIDS=()
qa_stop_stubs() { local p; for p in ${QA_PIDS[@]+"${QA_PIDS[@]}"}; do [ "$(ps -o ppid= -p "$p" 2>/dev/null | tr -d ' ')" = "$$" ] && kill "$p" 2>/dev/null; done; }
trap qa_stop_stubs EXIT
trap 'exit 130' INT; trap 'exit 143' TERM; trap 'exit 129' HUP
export HOME="$SB/D-302-home"; mkdir -p "$HOME"
ok()   { echo "PASS $1 $2"; }
ng()   { echo "FAIL $1 $2"; fail=1; }

# 1 靜態：input_schema.required 必須同時含 content 與 operation。
if rg -q '"required": \["content", "operation"\]' "$SB/oh-my-moda/crates/oh-my-moda-agent/src/tool/todo.rs" 2>/dev/null; then
  ok 1 "todowrite input_schema.required 含 content 與 operation"
else
  ng 1 "todowrite input_schema.required 未含 content 與 operation"; rg -n 'required' "$SB/oh-my-moda/crates/oh-my-moda-agent/src/tool/todo.rs" | head
fi

# 2 互動：create 缺 content 時回「todowrite: create 需要 content 參數」並不卡住（單一錯誤，不重複）。
# 本機模型 stub：第一則請求回 tool_use todowrite create（不帶 content）；第二則請求（模型在錯誤後重試）回文字。
STUB="$HOME/stub.py"
cat >"$STUB" <<'PY'
import json, sys, threading
from http.server import BaseHTTPRequestHandler, ThreadingHTTPServer
ready = sys.argv[1]
state = {"n": 0}
class Model(BaseHTTPRequestHandler):
    def log_message(self, *a): pass
    def do_POST(self):
        self.rfile.read(int(self.headers.get("content-length") or 0))
        with threading.Lock():
            state["n"] += 1
            n = state["n"]
        if n == 1:
            content = [{"type": "tool_use", "id": "tu1", "name": "todowrite", "input": {"operation": "create"}}]
            stop = "tool_use"
        else:
            content = [{"type": "text", "text": "done"}]
            stop = "end_turn"
        body = json.dumps({"id":"msg","type":"message","role":"assistant","model":"mock",
            "content":content,"stop_reason":stop,"usage":{"input_tokens":1,"output_tokens":1}}).encode()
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

out=$(printf '請建立一個待辦\n' | timeout 90 "$BIN" --print --output-format stream-json 2>&1 | head -200)
if echo "$out" | rg -q "todowrite: create 需要 content 參數"; then
  # 同一工具呼叫只應回一次錯誤，之後模型應改帶 content 或結束；不得連續 ≥3 次相同錯誤（卡住）。
  n=$(echo "$out" | rg -c "todowrite: create 需要 content 參數" 2>/dev/null || echo 0)
  if [ "$n" -le 2 ]; then
    ok 2 "create 缺 content 回單一錯誤訊息，未重複卡住（出現 $n 次）"
  else
    ng 2 "create 缺 content 錯誤重複 $n 次（疑似卡住同一工具呼叫）"; echo "$out" | head -40
  fi
else
  ng 2 "未收到預期的 create 缺 content 錯誤"; echo "$out" | head -40
fi

kill "$spid" 2>/dev/null; wait "$spid" 2>/dev/null
exit $fail
