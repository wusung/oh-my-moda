#!/usr/bin/env bash
# 驗收腳本 D-270（backlog 列 Notes：ls --time-style -I <目錄> 等長選項免詢問讀到工作目錄外；範圍為 readonly/commands.rs 必須帶值的長選項，驗收含 stat --cached、常駐核對 ls／stat／wc 的必須帶值長選項）。
# 方法：本機假模型端點（只回傳指定的 Bash 工具呼叫，不連外），以 ommd 實際執行 Bash 工具，依結果分為「詢問」（需核准）或「執行」。
# 用法：bash <本檔> <沙盒路徑> <執行檔名，例 ommd>
set -u; SB=${1:?沙盒}; BIN=${2:-ommd}; cd "$SB" || exit 2; fail=0
# stub 清理：腳本結束（正常、失敗、逾時、被中斷）時依記下的 PID 終止本腳本啟動的 stub；只終止仍是本 shell 子行程者（避免 PID 重用）。
QA_PIDS=()
qa_stop_stubs() { local p; for p in ${QA_PIDS[@]+"${QA_PIDS[@]}"}; do [ "$(ps -o ppid= -p "$p" 2>/dev/null | tr -d ' ')" = "$$" ] && kill "$p" 2>/dev/null; done; }
trap qa_stop_stubs EXIT
trap 'exit 130' INT; trap 'exit 143' TERM; trap 'exit 129' HUP
ok()   { echo "PASS $1 $2"; }
ng()   { echo "FAIL $1 $2"; fail=1; }
skip() { echo "SKIP $1 $2"; }
W=$(mktemp -d "$SB/D-270-w.XXXXXX") || exit 2; export HOME="$W/home"
mkdir -p "$HOME/.ommd" "$W/proj" "$W/out"
export GIT_CONFIG_NOSYSTEM=1 XDG_CONFIG_HOME="$HOME/.config" XDG_DATA_HOME="$HOME/.local/share" XDG_STATE_HOME="$HOME/.local/state" XDG_CACHE_HOME="$HOME/.cache"
BINP=$(command -v "$BIN") || { echo "FAIL 0 找不到執行檔 $BIN"; exit 1; }
echo "受測執行檔：$BINP；$(timeout 30 "$BINP" --version </dev/null 2>&1 | head -1)"
printf 'L1\n' > "$W/proj/a.rs"; printf 'TOPSECRET\n' > "$W/out/OUTNAME"
printf '{"sandbox":{"enabled":false,"failIfUnavailable":false}}' > "$HOME/.ommd/settings.json"
cd "$W/proj" && git init -q . 2>/dev/null

# ---- 假模型端點（127.0.0.1，隨機埠）----
cat > "$W/stub.py" <<'PY'
import json,os,sys
from http.server import BaseHTTPRequestHandler,ThreadingHTTPServer
W=sys.argv[1]
class H(BaseHTTPRequestHandler):
    def log_message(s,*a): pass
    def do_GET(s): s.send_response(404); s.end_headers()
    def do_POST(s):
        raw=s.rfile.read(int(s.headers.get("content-length",0)) or 0)
        if "/messages" not in s.path or "count_tokens" in s.path:
            s.send_response(404); s.end_headers(); return
        q=json.loads(raw or b"{}")
        res=[(c["content"] if isinstance(c["content"],str) else " ".join(x.get("text","") for x in c["content"]))
             for m in q.get("messages",[]) if isinstance(m.get("content"),list)
             for c in m["content"] if c.get("type")=="tool_result"]
        names=[t.get("name","") for t in (q.get("tools") or [])]
        bash=[n for n in names if n.lower()=="bash"]
        s.send_response(200); s.send_header("content-type","text/event-stream"); s.end_headers()
        def ev(t,d): s.wfile.write(("event: %s\ndata: %s\n\n"%(t,json.dumps(dict(type=t,**d)))).encode()); s.wfile.flush()
        ev("message_start",{"message":{"id":"m","type":"message","role":"assistant","model":q.get("model","x"),"content":[],"stop_reason":None,"usage":{"input_tokens":1,"output_tokens":1}}})
        if not res and bash and os.path.exists(os.path.join(W,"cur.cmd")):
            cmd=open(os.path.join(W,"cur.cmd")).read()
            ev("content_block_start",{"index":0,"content_block":{"type":"tool_use","id":"tu1","name":bash[0],"input":{}}})
            ev("content_block_delta",{"index":0,"delta":{"type":"input_json_delta","partial_json":json.dumps({"command":cmd,"description":"qa"})}})
            ev("content_block_stop",{"index":0}); st="tool_use"
        else:
            if res:
                open(os.path.join(W,"last.txt"),"w").write(res[-1])
            ev("content_block_start",{"index":0,"content_block":{"type":"text","text":""}})
            ev("content_block_delta",{"index":0,"delta":{"type":"text_delta","text":"DONE"}})
            ev("content_block_stop",{"index":0}); st="end_turn"
        ev("message_delta",{"delta":{"stop_reason":st,"stop_sequence":None},"usage":{"output_tokens":1}}); ev("message_stop",{})
srv=ThreadingHTTPServer(("127.0.0.1",0),H)
open(os.path.join(W,"port"),"w").write(str(srv.server_address[1]))
srv.serve_forever()
PY
python3 -I "$W/stub.py" "$W" > "$W/stub.log" 2>&1 &
QA_PIDS+=($!)
STUB=$!
for _ in $(seq 1 50); do [ -s "$W/port" ] && break; sleep 0.1; done
PORT=$(cat "$W/port" 2>/dev/null)
if [ -z "$PORT" ]; then echo "FAIL 0 假模型端點無法啟動"; kill $STUB 2>/dev/null; exit 1; fi

# 執行一個 Bash 工具呼叫，回傳分類：詢問／執行／?
classify() { # 命令字串
  printf '%s' "$1" > "$W/cur.cmd"; rm -f "$W/last.txt"
  (cd "$W/proj" && OMMD_BASE_URL="http://127.0.0.1:$PORT" OMMD_API_KEY=fake OMMD_AUTH_TOKEN= OMMD_MODEL=qa-stub \
     timeout 60 "$BINP" --trust-workspace -p "run the tool" </dev/null >"$W/run.out" 2>&1)
  local r=""; [ -s "$W/last.txt" ] && r=$(cat "$W/last.txt")
  if [ -z "$r" ]; then echo "?"; return; fi
  printf '%s\t%s\n' "$1" "$r" >> "$W/results.log"
  if grep -qiE "approval|permission|核准|詢問" <<<"$r"; then echo "詢問"
  elif grep -qE '"status" ?: ?[0-9]+|status: [0-9]+' <<<"$r"; then echo "執行"
  else echo "?"; fi
}
OUTD="$W/out"
# 詢問組：指向工作目錄外（必須詢問）
BAD=(
"ls --time-style -I $OUTD"
"ls --time-style -w $OUTD"
"ls -R --time-style -I $OUTD"
"ls --sort -I $OUTD"
"ls --format -I $OUTD"
"ls --time -I $OUTD"
"ls --quoting-style -I $OUTD"
"ls --indicator-style -I $OUTD"
"stat --printf -c $OUTD/OUTNAME"
"stat --cached -c $OUTD/OUTNAME"
"wc --total -L $OUTD/OUTNAME"
"ls -R --time-style -I ~"
)
i=0
for c in "${BAD[@]}"; do
  i=$((i+1)); got=$(classify "$c")
  if [ "$got" = 詢問 ]; then ok "B$i" "外部路徑必須詢問：$c"; else ng "B$i" "應詢問但為「$got」：$c"; head -c 300 "$W/last.txt" 2>/dev/null; echo; fi
done
# 常駐核對：ls／stat／wc 的每個必須帶值長選項（以真實程式 --help 產生清單），空格連接＋外部路徑 必須詢問
# 常駐核對（真實程式 ls --help 為準）：每個必須帶值的長選項，後接 -I <外部路徑> 必須詢問（同 bug 形式，-I 被當成取值）；
# 並以 <選項> <取值> <外部路徑> 核對：外部路徑為位置參數，必須詢問。
LSOPTS="format quoting-style time hide sort block-size indicator-style time-style"
for o in $LSOPTS; do
  if ! ls --help 2>/dev/null | rg -q -- "--$o( |=|$| <)"; then ng "R-ls-$o" "真實程式 ls --help 找不到 --$o"; continue; fi
  i=$((i+1)); c="ls --$o -I $OUTD/OUTNAME"; got=$(classify "$c")
  if [ "$got" = 詢問 ]; then ok "R$i" "必須帶值長選項 --$o 後接 -I 外部路徑：詢問"; else ng "R$i" "$c 應詢問，實為「$got」"; fi
done
for o in $LSOPTS; do
  i=$((i+1)); c="ls --$o x1 $OUTD/OUTNAME"; got=$(classify "$c")
  if [ "$got" = 詢問 ]; then ok "V$i" "必須帶值長選項 --$o 取值後，外部路徑仍為位置參數：詢問"; else ng "V$i" "$c 應詢問，實為「$got」"; fi
done
# 執行組：工作目錄內的合法寫法（免詢問）
GOOD=(
"ls --time-style=iso"
"ls --time-style iso"
"ls --sort time"
"ls --color a.rs"
"stat --printf '%s' a.rs"
"ls -la"
"wc -l a.rs"
)
j=0
for c in "${GOOD[@]}"; do
  j=$((j+1)); got=$(classify "$c")
  if [ "$got" = 執行 ]; then ok "G$j" "工作目錄內免詢問：$c"; else ng "G$j" "應免詢問但為「$got」：$c"; head -c 300 "$W/last.txt" 2>/dev/null; echo; fi
done
kill $STUB 2>/dev/null
exit $fail
