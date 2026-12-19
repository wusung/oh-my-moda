#!/usr/bin/env bash
# 驗收腳本 SA-196（REQ：/home/ubuntu/Workspace/oh-my-moda/oh-my-moda/docs/requirements/sa/REQ-196-max-turns.md）。用法：bash <本檔> <沙盒路徑> <執行檔名，例 ommd>
# PM 裁決（backlog SA-196）：OQ-1＝互動防呆上限 1000；OQ-4＝互動模式 --max-turns 拒絕（exit 2）；Lead OQ-2(c)＝no-progress 路徑一律先 wrap-up。
# 多數條件以沙盒內自建的 mock Anthropic Messages API（127.0.0.1，決定性腳本化回應）驅動；僅 AC-03 呼叫真實模型一次（--max-turns 1）。
# mock 執行時使用隔離 HOME 與假 token，不讀、不印、不轉送任何金鑰。
set -u; SB=${1:?沙盒}; BIN=${2:-ommd}; cd "$SB" || exit 2; fail=0
ok()   { echo "PASS $1 $2"; }
ng()   { echo "FAIL $1 $2"; fail=1; }
skip() { echo "SKIP $1 $2"; }

W="$SB/.sa196"; rm -rf "$W"; mkdir -p "$W/home"
WRAP_KEY='最大迭代次數'   # loop_.rs 收斂指令關鍵字（mock 以此辨識 wrap-up 請求）

# ---- mock Anthropic Messages API ----
# 提示詞含 MOCKSTEPS=<n>：前 n 次回 bash tool_use（每次參數不同，echo step-k >> <log>），之後回文字 FINAL-DONE-<n>
# 提示詞含 MOCKSAME：每次回同一個 bash tool_use（觸發 no-progress）
# 最後一則 user 訊息含收斂指令：記 WRAPUP，回含「已完成／未完成／下一步」的收尾文字
cat >"$W/mock.py" <<'PY'
import json, re, sys, http.server, socketserver
W = sys.argv[1]
WRAP_KEY = "最大迭代次數"
def sse(events):
    return "".join(f"event: {e['type']}\ndata: {json.dumps(e, ensure_ascii=False)}\n\n" for e in events).encode()
def text_msg(t):
    j = {"id":"msg_mock","type":"message","role":"assistant","model":"mock","content":[{"type":"text","text":t}],
         "stop_reason":"end_turn","stop_sequence":None,"usage":{"input_tokens":1,"output_tokens":1}}
    ev = [{"type":"message_start","message":{**j,"content":[],"stop_reason":None}},
          {"type":"content_block_start","index":0,"content_block":{"type":"text","text":""}},
          {"type":"content_block_delta","index":0,"delta":{"type":"text_delta","text":t}},
          {"type":"content_block_stop","index":0},
          {"type":"message_delta","delta":{"stop_reason":"end_turn","stop_sequence":None},"usage":{"output_tokens":1}},
          {"type":"message_stop"}]
    return j, ev
def tool_msg(tid, cmd):
    inp = {"command": cmd}
    j = {"id":"msg_mock","type":"message","role":"assistant","model":"mock","content":[{"type":"tool_use","id":tid,"name":"bash","input":inp}],
         "stop_reason":"tool_use","stop_sequence":None,"usage":{"input_tokens":1,"output_tokens":1}}
    ev = [{"type":"message_start","message":{**j,"content":[],"stop_reason":None}},
          {"type":"content_block_start","index":0,"content_block":{"type":"tool_use","id":tid,"name":"bash","input":{}}},
          {"type":"content_block_delta","index":0,"delta":{"type":"input_json_delta","partial_json":json.dumps(inp)}},
          {"type":"content_block_stop","index":0},
          {"type":"message_delta","delta":{"stop_reason":"tool_use","stop_sequence":None},"usage":{"output_tokens":1}},
          {"type":"message_stop"}]
    return j, ev
def log(line):
    with open(f"{W}/mock.log", "a") as f: f.write(line + "\n")
class H(http.server.BaseHTTPRequestHandler):
    protocol_version = "HTTP/1.1"
    def log_message(self, *a): pass
    def reply(self, code, ctype, body):
        self.send_response(code); self.send_header("content-type", ctype)
        self.send_header("content-length", str(len(body))); self.send_header("connection", "close")
        self.end_headers(); self.wfile.write(body)
    def do_GET(self):
        self.reply(200, "application/json", b'{"data":[{"id":"mock","type":"model"}]}')
    def do_POST(self):
        n = int(self.headers.get("content-length") or 0)
        raw = self.rfile.read(n).decode("utf-8", "replace")
        try: req = json.loads(raw)
        except Exception: req = {}
        msgs = req.get("messages") or []
        first = json.dumps(msgs[0], ensure_ascii=False) if msgs else ""
        last = json.dumps(msgs[-1], ensure_ascii=False) if msgs else ""
        tr = sum(1 for m in msgs if isinstance(m.get("content"), list) for b in m["content"] if isinstance(b, dict) and b.get("type") == "tool_result")
        tu = sum(1 for m in msgs if isinstance(m.get("content"), list) for b in m["content"] if isinstance(b, dict) and b.get("type") == "tool_use")
        k = max(tr, tu)
        m_steps = re.search(r"MOCKSTEPS=(\d+)", first); m_tag = re.search(r"MOCKTAG=(\w+)", first)
        tag = m_tag.group(1) if m_tag else "none"
        if WRAP_KEY in last:
            log(f"{tag} WRAPUP k={k}")
            j, ev = text_msg("WRAPUP-MOCK 已完成：%d 個步驟。未完成：其餘步驟。下一步：提高上限後續跑。" % k)
        elif "MOCKSAME" in first:
            log(f"{tag} SAME k={k}")
            j, ev = tool_msg(f"toolu_same_{k}", f"echo same >> {W}/steps-{tag}.log")
        elif m_steps and k < int(m_steps.group(1)):
            log(f"{tag} TOOL k={k}")
            j, ev = tool_msg(f"toolu_{k:05d}", f"echo step-{k} >> {W}/steps-{tag}.log")
        elif m_steps:
            log(f"{tag} FINAL k={k}")
            j, ev = text_msg(f"FINAL-DONE-{m_steps.group(1)}")
        else:
            log(f"{tag} OTHER k={k}")
            j, ev = text_msg("ok")
        if req.get("stream"): self.reply(200, "text/event-stream", sse(ev))
        else: self.reply(200, "application/json", json.dumps(j, ensure_ascii=False).encode())
class S(socketserver.ThreadingMixIn, http.server.HTTPServer):
    daemon_threads = True
s = S(("127.0.0.1", 0), H)
open(f"{W}/port", "w").write(str(s.server_address[1]))
s.serve_forever()
PY
python3 -I "$W/mock.py" "$W" >/dev/null 2>&1 &
MOCK_PID=$!
trap 'kill $MOCK_PID 2>/dev/null' EXIT
for _ in $(seq 50); do [ -s "$W/port" ] && break; sleep 0.1; done
PORT=$(cat "$W/port" 2>/dev/null)
[ -n "$PORT" ] || { echo "FAIL 0 mock server 未啟動"; exit 1; }
URL="http://127.0.0.1:$PORT"

# 在 mock 上執行 ommd：隔離 HOME、假 token、清掉真實金鑰與上限相關環境變數
mock() {
  env -u OMMD_API_KEY -u MODA_API_KEY -u ANTHROPIC_API_KEY -u ANTHROPIC_AUTH_TOKEN -u ANTHROPIC_BASE_URL \
      -u OMMD_MAX_ITERATIONS -u OMD_MAX_ITERATIONS -u OMMD_NO_PROGRESS_LIMIT -u OMD_NO_PROGRESS_LIMIT \
      -u OMMD_SETTINGS_FILE -u OMD_SETTINGS_FILE \
      HOME="$W/home" OMMD_MEMORY_DIR="$W/home/mem" OMMD_BASE_URL="$URL" OMMD_AUTH_TOKEN=mock-fake-token \
      OMMD_MODEL=mock "$@"
}
steps() { [ -f "$W/steps-$1.log" ] && wc -l <"$W/steps-$1.log" | tr -d ' ' || echo 0; }
wraps() { grep -c "^$1 WRAPUP" "$W/mock.log" 2>/dev/null || true; }
# PTY 互動：送入首個提示詞（位置參數），等待後送 /exit
pty() { # $1 秒數上限 $2 延遲送 /exit 秒數，其餘為 ommd 參數
  local t=$1 d=$2; shift 2
  local cmd; cmd=$(printf '%q ' "$@")
  { sleep "$d"; printf '/exit\r'; sleep 3; } 2>/dev/null | mock env ${PTYENV:-SA196_PTY=1} script -qec "timeout $t $BIN $cmd" /dev/null 2>&1 | head -c 4000000
}

# 8 AC-196-08 --help 列出 --max-turns，說明含 OMMD_MAX_ITERATIONS 與優先序（旗標 > env > 預設）；FR-196-06：列出兩個環境變數名
out=$(timeout 30 "$BIN" --help </dev/null 2>&1 | head -1000)
blk=$(printf '%s\n' "$out" | grep -A3 -- '--max-turns')
h1=0; h2=0; h3=0; h4=0
grep -q -- '--max-turns' <<<"$out" && h1=1
grep -q 'OMMD_MAX_ITERATIONS' <<<"$out" && h2=1
grep -q '\bOMD_MAX_ITERATIONS' <<<"$out" && h3=1
grep -qiE 'precedence|優先|override.*>|>.*OMMD_MAX_ITERATIONS|takes priority|overrides OMMD_MAX_ITERATIONS' <<<"$blk" && h4=1
if [ $h1$h2$h3$h4 = 1111 ]; then ok 8 "--help 含 --max-turns、OMMD_MAX_ITERATIONS、OMD_MAX_ITERATIONS、優先序"
else ng 8 "--help 缺項（--max-turns=$h1 OMMD_MAX_ITERATIONS=$h2 OMD_MAX_ITERATIONS=$h3 優先序=$h4）"; printf '%s\n' "$blk" | head -5; fi

# 9 AC-196-09 互動模式 ommd --max-turns 3 → OQ-4 拒絕：exit 2＋明確訊息
out=$(timeout 30 "$BIN" --max-turns 3 </dev/null 2>&1); rc=$?
if [ $rc -eq 2 ] && grep -q -- '--max-turns' <<<"$out" && grep -qE -- '--print|-p' <<<"$out"; then ok 9 "互動 --max-turns 被拒 exit 2：$(head -1 <<<"$out" | cut -c1-120)"
else ng 9 "rc=$rc"; head -5 <<<"$out"; fi
# 9b 帶初始提示詞的互動形式（PTY）亦須拒絕
out=$(pty 20 15 --max-turns 3 "hi MOCKTAG=i9");
if grep -q 'only supported with --print' <<<"$out"; then ok 9 "PTY 互動 ommd --max-turns 3 \"hi\" 亦被拒"
else ng 9 "PTY 互動帶提示詞時未拒絕 --max-turns"; tail -c 600 <<<"$out"; fi

# 2 AC-196-02 -p --max-turns 3 超限契約：exit≠0；文字模式 stderr 含 --max-turns 與 OMMD_MAX_ITERATIONS；json/stream-json subtype=error_max_turns 且 result 非空
mock timeout 60 "$BIN" -p --permission-prompts auto --max-turns 3 "MOCKSTEPS=99 MOCKTAG=a2t do task" </dev/null >"$W/a2t.out" 2>"$W/a2t.err"; rc=$?
err=$(head -c 200000 "$W/a2t.err")
e1=0; e2=0; grep -q -- '--max-turns' <<<"$err" && e1=1; grep -q 'OMMD_MAX_ITERATIONS' <<<"$err" && e2=1
if [ "$rc" != 0 ] && [ $e1$e2 = 11 ]; then ok 2 "文字模式 exit=$rc，stderr 含 --max-turns 與 OMMD_MAX_ITERATIONS"
else ng 2 "文字模式 exit=$rc，stderr 含 --max-turns=$e1 OMMD_MAX_ITERATIONS=$e2；stderr 首行：$(head -1 <<<"$err" | cut -c1-120)"; fi
js=$(mock timeout 60 "$BIN" -p --permission-prompts auto --max-turns 3 --output-format json "MOCKSTEPS=99 MOCKTAG=a2j do task" </dev/null 2>/dev/null | head -c 200000)
st=$(jq -s -r 'map(select(.type=="result"))|last|.subtype' <<<"$js" 2>/dev/null); rs=$(jq -s -r 'map(select(.type=="result"))|last|.result // ""' <<<"$js" 2>/dev/null)
if [ "$st" = error_max_turns ] && [ -n "$rs" ] && [ "$rs" != null ]; then ok 2 "json：subtype=error_max_turns，result 非空（${#rs} 字元）"
else ng 2 "json：subtype=$st result 長度=${#rs}"; fi
sj=$(mock timeout 60 "$BIN" -p --permission-prompts auto --max-turns 3 --output-format stream-json --verbose "MOCKSTEPS=99 MOCKTAG=a2s do task" </dev/null 2>/dev/null | head -c 400000)
st=$(grep '"type":"result"' <<<"$sj" | tail -1 | jq -r '.subtype' 2>/dev/null); rs=$(grep '"type":"result"' <<<"$sj" | tail -1 | jq -r '.result // ""' 2>/dev/null)
if [ "$st" = error_max_turns ] && [ -n "$rs" ]; then ok 2 "stream-json：subtype=error_max_turns，result 非空（${#rs} 字元）"
else ng 2 "stream-json：subtype=$st result 長度=${#rs}"; fi
echo "INFO 2 --max-turns 3：bash 實際執行 $(steps a2j) 次，wrap-up 請求 $(wraps a2j) 次"

# 11 AC-196-11 超限訊息同時含 上限數值、--max-turns、OMMD_MAX_ITERATIONS（文字模式 stderr）
x1=0; x2=0; x3=0
grep -q '(3)' <<<"$err" && x1=1; grep -q -- '--max-turns' <<<"$err" && x2=1; grep -q 'OMMD_MAX_ITERATIONS' <<<"$err" && x3=1
if [ $x1$x2$x3 = 111 ]; then ok 11 "超限訊息三要素齊備"
else ng 11 "超限訊息三要素：數值=$x1 --max-turns=$x2 OMMD_MAX_ITERATIONS=$x3"; head -3 <<<"$err"; fi

# 4 AC-196-04 OMMD_MAX_ITERATIONS=2 → 第 2 回合後停止，且 wrap-up 契約（exit≠0、error_max_turns、result 非空）
# PM 2026-12-20 疑點 B／Lead OQ-2(b)：wrap-up 計入上限（最後一回合）→ 上限 N＝N-1 個工具回合＋1 次 wrap-up。
js=$(mock env OMMD_MAX_ITERATIONS=2 timeout 60 "$BIN" -p --permission-prompts auto --output-format json "MOCKSTEPS=99 MOCKTAG=a4 do task" </dev/null 2>/dev/null | head -c 200000)
st=$(jq -s -r 'map(select(.type=="result"))|last|.subtype' <<<"$js" 2>/dev/null); rs=$(jq -s -r 'map(select(.type=="result"))|last|.result // ""' <<<"$js" 2>/dev/null)
n=$(steps a4); w=$(wraps a4)
if [ "$n" = 1 ] && [ "$w" = 1 ] && [ "$st" = error_max_turns ] && grep -q 'WRAPUP-MOCK' <<<"$rs"; then ok 4 "env=2：執行 $n 次工具後停止，wrap-up $w 次，subtype=$st，result 含收尾文字"
else ng 4 "env=2：工具 $n 次、wrap-up $w 次、subtype=$st"; fi
# 4b 舊名 OMD_MAX_ITERATIONS 後備（FR-196-07d／OQ-5）
err4=$(mock env OMD_MAX_ITERATIONS=2 timeout 60 "$BIN" -p --permission-prompts auto "MOCKSTEPS=99 MOCKTAG=a4b do task" </dev/null 2>&1 >/dev/null | head -c 200000)
n=$(steps a4b)
if [ "$n" = 1 ] && grep -qi 'deprecat\|棄用\|OMMD_MAX_ITERATIONS' <<<"$err4"; then ok 4 "舊名 OMD_MAX_ITERATIONS=2 生效（工具 $n 次）且有棄用警告"
else ng 4 "舊名 OMD_MAX_ITERATIONS=2：工具 $n 次；警告：$(grep -i 'OMD_MAX' <<<"$err4" | head -1 | cut -c1-120)"; fi

# 5 AC-196-05 OMMD_MAX_ITERATIONS=2 + --max-turns 5 → 以 5 為上限
mock env OMMD_MAX_ITERATIONS=2 timeout 60 "$BIN" -p --permission-prompts auto --max-turns 5 "MOCKSTEPS=99 MOCKTAG=a5 do task" </dev/null >/dev/null 2>&1
n=$(steps a5)
if [ "$n" = 4 ]; then ok 5 "旗標優先：工具執行 $n 次＋wrap-up（未於第 2 回合中止）"; else ng 5 "工具執行 $n 次（預期 4＋1 次 wrap-up）"; fi

# 6 AC-196-06 -p 未設上限，13 步任務完整完成
out=$(mock timeout 90 "$BIN" -p --permission-prompts auto "MOCKSTEPS=13 MOCKTAG=a6 do task" </dev/null 2>&1 | head -c 200000);
n=$(steps a6)
if [ "$n" = 13 ] && grep -q 'FINAL-DONE-13' <<<"$out" && ! grep -q 'maximum iterations' <<<"$out"; then ok 6 "-p 無上限：13 步完成並輸出 FINAL-DONE-13"
else ng 6 "13 步任務：工具 $n 次"; tail -5 <<<"$out"; fi

# 10 AC-196-10 連續 3 次相同工具呼叫 → no-progress 中止；Lead OQ-2(c)：先 wrap-up
out=$(mock timeout 60 "$BIN" -p --permission-prompts auto --output-format json "MOCKSAME MOCKTAG=a10 do task" </dev/null 2>&1 | head -c 200000)
n=$(steps a10); w=$(wraps a10)
np=0; grep -qiE 'no.?progress|same tool|identical|重複|無進度' <<<"$out" && np=1
if [ "$np" = 1 ] && [ "$n" -le 3 ] && [ "$w" -ge 1 ]; then ok 10 "no-progress 中止（工具 $n 次）且先 wrap-up（$w 次）"
elif [ "$np" = 1 ] && [ "$n" -le 3 ]; then ng 10 "no-progress 中止仍生效（工具 $n 次），但未先 wrap-up（wrap-up 請求 $w 次；Lead OQ-2(c) 要求一律先 wrap-up）"; jq -r '.result // empty' <<<"$out" 2>/dev/null | head -2 | cut -c1-200
else ng 10 "未觸發 no-progress 中止（工具 $n 次）"; tail -3 <<<"$out"; fi

# 1 AC-196-01 互動（PTY）16 個工具回合後完成任務、輸出最終回答，全程無 maximum iterations
out=$(pty 90 40 --permission-prompts auto "MOCKSTEPS=16 MOCKTAG=a1 do task")
n=$(steps a1)
if [ "$n" = 16 ] && grep -q 'FINAL-DONE-16' <<<"$out" && ! grep -q 'maximum iterations' <<<"$out"; then ok 1 "互動 16 個工具回合後輸出 FINAL-DONE-16，無 maximum iterations"
else ng 1 "互動：工具 $n 次；FINAL-DONE-16=$(grep -c 'FINAL-DONE-16' <<<"$out")；maximum iterations=$(grep -c 'maximum iterations' <<<"$out")"; tail -c 800 <<<"$out" | tr -d '\033' | tail -8; fi

# 7 AC-196-07 互動防呆上限（OQ-1＝1000）：達上限 → 觸發 wrap-up 並結束。
# 預設 1000 回合在互動 PTY 下約需 3～4 分鐘（實測約 4.5 回合/秒），超出腳本 5 分鐘預算；
# 改以 OMMD_MAX_ITERATIONS=5 驗證互動超限路徑行為（wrap-up），數值 1000 另以原始碼佐證（見驗收檔）。
out=$(PTYENV=OMMD_MAX_ITERATIONS=5 pty 40 30 --permission-prompts auto "MOCKSTEPS=99 MOCKTAG=a7 do task")
n=$(steps a7); w=$(wraps a7)
if [ "$n" = 4 ] && [ "$w" = 1 ] && grep -q 'WRAPUP-MOCK' <<<"$out"; then ok 7 "互動上限=5：工具 $n 次後 wrap-up（$w 次），畫面顯示收尾文字"
else ng 7 "互動上限=5：工具 $n 次、wrap-up 請求 $w 次、畫面收尾文字=$(grep -c 'WRAPUP-MOCK' <<<"$out")、maximum iterations=$(grep -c 'maximum iterations' <<<"$out")"; tail -c 3000 <<<"$out" | tr -d '\033' | tr '\r' '\n' | grep -a -v '^\s*$' | grep -av Thinking | tail -8 | cut -c1-200; fi
skip 7 "預設值 1000 未黑箱（逾 5 分鐘預算），原始碼證據：rg -n 'DEFAULT_MAX_ITERATIONS: u32' crates/oh-my-moda-agent/src/loop_.rs"

# 3 AC-196-03 真實模型：-p --max-turns 1 多步驟任務 → json result 含非空收尾訊息，涵蓋 已完成／未完成／下一步
js=$(timeout 150 "$BIN" -p --permission-prompts auto --max-turns 1 --output-format json \
  "請用 bash 工具分三次各別執行：echo one、echo two、echo three。每次只呼叫一個工具，全部完成後回報結果。" </dev/null 2>/dev/null | head -c 200000)
st=$(jq -s -r 'map(select(.type=="result"))|last|.subtype' <<<"$js" 2>/dev/null); rs=$(jq -s -r 'map(select(.type=="result"))|last|.result // ""' <<<"$js" 2>/dev/null)
wu=$(awk 'f{print} /^Wrap-up:/{f=1}' <<<"$rs")
k1=0; k2=0; k3=0
grep -qiE '已完成|完成了|completed|done' <<<"$wu" && k1=1
grep -qiE '未完成|尚未|remaining|incomplete|not (yet )?completed|pending' <<<"$wu" && k2=1
grep -qiE '下一步|next step|建議|接下來' <<<"$wu" && k3=1
if [ "$st" = error_max_turns ] && [ -n "$(tr -d '[:space:]' <<<"$wu")" ] && ! grep -q 'wrap-up unavailable' <<<"$wu" && [ $k1$k2$k3 = 111 ]; then
  ok 3 "真實模型 --max-turns 1：subtype=$st，wrap-up 非空且含 已完成/未完成/下一步：$(tr '\n' ' ' <<<"$wu" | cut -c1-160)"
else ng 3 "subtype=$st；wrap-up 關鍵詞 完成=$k1 未完成=$k2 下一步=$k3；wrap-up：$(tr '\n' ' ' <<<"$wu" | cut -c1-200)"; fi

# 12 AC-196-12 release notes／文件列明 (a) -p 10→無上限 (b) 互動 10→防呆上限 (c) 錯誤訊息格式變更 (d) OMD_MAX_ITERATIONS 過渡期
D=$(cat "$SB"/docs/releases/*.md "$SB"/docs/changelog.md "$SB"/docs/usage.md "$SB"/README.md 2>/dev/null)
d1=0; d2=0; d3=0; d4=0
grep -qE '(-p|print).*(無上限|unlimited|no limit)' <<<"$D" && d1=1
grep -qE '(10.?→.?1000|防呆上限|預設 1000)' <<<"$D" && d2=1
grep -qiE '(max-turns|迭代|iteration|上限).*(錯誤訊息|error message).*(格式|format|變更|change)|(錯誤訊息|error message).*(max-turns|OMMD_MAX_ITERATIONS)' <<<"$D" && d3=1
grep -qE '\bOMD_MAX_ITERATIONS' <<<"$D" && d4=1
if [ $d1$d2$d3$d4 = 1111 ]; then ok 12 "文件四項皆列明"
else ng 12 "文件列明：(a)-p 無上限=$d1 (b)互動防呆=$d2 (c)錯誤訊息變更=$d3 (d)OMD_MAX_ITERATIONS 過渡=$d4"; fi

exit $fail
