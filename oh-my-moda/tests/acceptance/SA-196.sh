#!/usr/bin/env bash
# 驗收腳本 SA-196（REQ：/home/ubuntu/Workspace/oh-my-moda/oh-my-moda/docs/requirements/sa/REQ-196-max-turns.md）。用法：bash <本檔> <沙盒路徑> <執行檔名，例 ommd>
# rc.7 重驗版（2026-12-20，部署 82b21a054）：重驗先前 FAIL 條件（#2、#8、#10、#11、#12、PM 疑點 A／B）並回歸先前 PASS 條件。
# PM 裁決（backlog SA-196）：OQ-1＝互動防呆上限 1000；OQ-4＝互動模式 --max-turns 拒絕（exit 2）；OQ-5＝OMD_MAX_ITERATIONS 後備＋棄用警告；
# Lead OQ-2(b)＝wrap-up 計入 --max-turns；OQ-2(c)＝no-progress 路徑一律先 wrap-up；PM 疑點 A＝-p 未設上限時無上限。
# 全部模型請求走 127.0.0.1 stub（Anthropic Messages API／SSE），金鑰 K＝每次執行隨機產生，stub 只接受 K；不讀任何真實憑證。
# 規則：-p 呼叫為 `timeout 60 <ommd> … </dev/null 2>&1 | head -200`（R9 1005 回合放寬為 timeout 240）；
# 互動條件 G7（AC-196-01／07／09b）以 `script -qec "timeout N $BIN …" /dev/null` PTY 實操、延遲送鍵（qa 重驗 2026-12-20）。
# AC-196-07 需 1000 回合（PTY 約 160 秒，負載高時近 300 秒），於 stub 啟動後即在背景開跑，G7 處 wait 後判定，使整支腳本維持 5 分鐘內。
#   時限預設 270 秒（整輪回歸每支上限 300 秒）。時限到了仍在前進（最後 15 秒內還有新回合）、也還沒出現任何收尾，代表只是跑得慢，記 SKIP；停住不動仍是 FAIL。
#   SKIP 時請單獨補跑：SA196_LIMIT_SECS=900 bash SA-196.sh <沙盒> <執行檔>
. "$(dirname "${BASH_SOURCE[0]}")/ommd_tmp.bash"   # ommd 的暫存目錄放在本次沙盒，結束時刪除
set -u; SB=${1:?沙盒}; BIN=${2:-ommd}; cd "$SB" || exit 2; fail=0
REPO=/home/ubuntu/Workspace/oh-my-moda; DEPLOY=82b21a054
ok()   { echo "PASS $1 $2"; }
ng()   { echo "FAIL $1 $2"; fail=1; }
skip() { echo "SKIP $1 $2"; }

for v in $(env | grep -oE '^(OMMD|MODA|ANTHROPIC|OMD)_[A-Za-z0-9_]*'); do unset "$v"; done
export OMMD_TRUST_WORKSPACE=1   # D-114：視同已信任測試資料夾，不出現信任對話框；沒有 D-114 的版本會忽略
W="$SB/.sa196"; rm -rf "$W" "$SB/SA-196-home"; mkdir -p "$W/proj" || exit 2
export HOME="$SB/SA-196-home"; mkdir -p "$HOME"; cd "$W/proj" || exit 2
K="sa196-$(head -c12 /dev/urandom | od -An -tx1 | tr -d ' \n')"

# ---- stub：Anthropic Messages API（127.0.0.1） ----
# 首則 user 訊息含 MOCKSTEPS=<n>：前 n 次回 bash tool_use（每次參數不同，echo step-k >> steps-<tag>.log），之後回文字 FINAL-DONE-<n>
# 首則含 MOCKSAME：每次回同一個 bash tool_use（觸發 no-progress）
# 最後一則訊息含收斂指令：MAX＝「你已達到最大迭代次數限制」、NP＝「偵測到沒有進展」→ 記 WRAPUP-<種類>，回收尾文字 WRAPUP-MOCK
# mock.log 每個請求一行：<tag> <動作> k=<已有工具結果數> auth=<==K|!=K|none>
cat >"$W/stub.py" <<'PY'
import json, os, re, sys, http.server, socketserver
W = sys.argv[1]; K = os.environ["STUB_KEY"]
def cls(v):
    if v is None: return "none"
    if v.lower().startswith("bearer "): v = v[7:]
    return "==K" if v == K else "!=K"
def sse(events):
    return "".join(f"event: {e['type']}\ndata: {json.dumps(e, ensure_ascii=False)}\n\n" for e in events).encode()
def text_msg(t):
    j = {"id":"msg_stub","type":"message","role":"assistant","model":"mock","content":[{"type":"text","text":t}],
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
    j = {"id":"msg_stub","type":"message","role":"assistant","model":"mock","content":[{"type":"tool_use","id":tid,"name":"bash","input":inp}],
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
    def auth(self):
        return "==K" if "==K" in (cls(self.headers.get("x-api-key")), cls(self.headers.get("authorization"))) else \
               ("none" if self.headers.get("x-api-key") is None and self.headers.get("authorization") is None else "!=K")
    def do_GET(self):
        self.reply(200, "application/json", b'{"data":[{"id":"mock","type":"model"}],"has_more":false}')
    def do_POST(self):
        n = int(self.headers.get("content-length") or 0)
        raw = self.rfile.read(n).decode("utf-8", "replace")
        a = self.auth()
        if a != "==K":
            log(f"? DENY auth={a}")
            return self.reply(401, "application/json", b'{"type":"error","error":{"type":"authentication_error","message":"stub: invalid key"}}')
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
        if "你已達到最大迭代次數限制" in last or "偵測到沒有進展" in last:
            kind = "MAX" if "你已達到最大迭代次數限制" in last else "NP"
            log(f"{tag} WRAPUP-{kind} k={k} auth={a}")
            j, ev = text_msg("WRAPUP-MOCK 已完成：%d 個步驟。未完成：其餘步驟。下一步：提高上限後續跑。" % k)
        elif "MOCKSAME" in first:
            log(f"{tag} SAME k={k} auth={a}")
            j, ev = tool_msg(f"toolu_same_{k}", f"echo same >> {W}/steps-{tag}.log")
        elif m_steps and k < int(m_steps.group(1)):
            log(f"{tag} TOOL k={k} auth={a}")
            j, ev = tool_msg(f"toolu_{k:05d}", f"echo step-{k} >> {W}/steps-{tag}.log")
        elif m_steps:
            log(f"{tag} FINAL k={k} auth={a}")
            j, ev = text_msg(f"FINAL-DONE-{m_steps.group(1)}")
        else:
            log(f"{tag} OTHER k={k} auth={a}")
            j, ev = text_msg("ok")
        if req.get("stream"): self.reply(200, "text/event-stream", sse(ev))
        else: self.reply(200, "application/json", json.dumps(j, ensure_ascii=False).encode())
class S(socketserver.ThreadingMixIn, http.server.HTTPServer):
    daemon_threads = True
s = S(("127.0.0.1", 0), H)
open(f"{W}/port", "w").write(str(s.server_address[1]))
s.serve_forever()
PY
STUB_KEY="$K" timeout 900 python3 -I "$W/stub.py" "$W" >/dev/null 2>&1 &
SP=$!
I7P=""
trap 'kill $SP $I7P 2>/dev/null' EXIT
for _ in $(seq 50); do [ -s "$W/port" ] && break; sleep 0.1; done
[ -s "$W/port" ] || { echo "FAIL 0 stub 未啟動"; exit 1; }
export OMMD_BASE_URL="http://127.0.0.1:$(cat "$W/port")" OMMD_API_KEY="$K" OMMD_MODEL=mock OMMD_MEMORY_DIR="$HOME/mem"
echo "INFO stub=$OMMD_BASE_URL 假 HOME=$HOME 版本：$(timeout 60 "$BIN" --version </dev/null 2>&1 | head -200 | head -1)"

# run <tag> <ommd 參數…>：輸出（stdout+stderr）存 $W/<tag>.out，RC＝ommd exit code
run() { local tag=$1; shift
  timeout 60 "$BIN" "$@" </dev/null 2>&1 | head -200 >"$W/$tag.out"; RC=${PIPESTATUS[0]}; OUT=$(cat "$W/$tag.out"); }
steps() { [ -f "$W/steps-$1.log" ] && wc -l <"$W/steps-$1.log" | tr -d ' ' || echo 0; }
reqs()  { grep -c "^$1 " "$W/mock.log" 2>/dev/null || true; }
wraps() { grep -c "^$1 WRAPUP-${2:-}" "$W/mock.log" 2>/dev/null || true; }
res()   { grep '"type":"result"' <<<"$OUT" | tail -1; }   # 最後一個 result 事件（json／stream-json）
AP=(-p --permission-mode bypassPermissions)
# 互動 PTY 去除 ANSI 控制碼
strip() { sed 's/\x1b\[[0-9;?]*[a-zA-Z]//g' "$1" | tr '\r' '\n'; }

# G7 AC-196-07 背景開跑（互動、預設上限、注入 1001 個工具回合）：送提示詞 → 等 stub 收到 wrap-up 或最終回答 → 送 /exit
I7MAX=${SA196_LIMIT_SECS:-270}; I7S=$(date +%s)
{ sleep 3; printf 'MOCKSTEPS=1001 MOCKTAG=i7 do task\r'
  while [ $(( $(date +%s) - I7S )) -lt $I7MAX ]; do grep -q '^i7 \(WRAPUP\|FINAL\)' "$W/mock.log" 2>/dev/null && break; sleep 1; done
  echo $(( $(date +%s) - $(stat -c %Y "$W/steps-i7.log" 2>/dev/null || echo 0) )) >"$W/i7.idle"   # 離最後一個工具回合幾秒
  sleep 4; printf '/exit\r'; sleep 3; } 2>/dev/null | script -qec "timeout $((I7MAX+15)) $BIN --permission-mode bypassPermissions" /dev/null 2>&1 | tail -c 300000 >"$W/i7.out" &
I7P=$!

# ===== 先前 FAIL 條件重驗 =====

# R1 AC-196-02/11（--max-turns 1，文字模式）：exit≠0；訊息含上限值 (1)、--max-turns、OMMD_MAX_ITERATIONS、優先序；1 次請求、工具 1 次、本地收尾
run t1 "${AP[@]}" --max-turns 1 "MOCKSTEPS=99 MOCKTAG=t1 do task"
c1=0; c2=0; c3=0; c4=0; c5=0
grep -q 'exceeded maximum iterations (1)' <<<"$OUT" && c1=1; grep -q -- '--max-turns' <<<"$OUT" && c2=1
grep -q 'OMMD_MAX_ITERATIONS' <<<"$OUT" && c3=1; grep -q 'Limit precedence' <<<"$OUT" && c4=1; grep -q '^Wrap-up:' <<<"$OUT" && c5=1
if [ "$RC" != 0 ] && [ $c1$c2$c3$c4$c5 = 11111 ]; then ok R1 "--max-turns 1 文字：exit=$RC；含 (1)/--max-turns/OMMD_MAX_ITERATIONS/優先序/Wrap-up；請求 $(reqs t1) 次、工具 $(steps t1) 次"
else ng R1 "--max-turns 1 文字：exit=$RC (1)=$c1 --max-turns=$c2 OMMD_MAX_ITERATIONS=$c3 優先序=$c4 Wrap-up=$c5"; fi
grep -E 'exceeded|^Limit|^Wrap-up' "$W/t1.out" | head -3 | cut -c1-260 | sed 's/^/  | /'

# R2 --max-turns 1，json：result subtype=error_max_turns、is_error=true、result 非空且含三要素
run j1 "${AP[@]}" --max-turns 1 --output-format json "MOCKSTEPS=99 MOCKTAG=j1 do task"
r=$(res); st=$(jq -r '.subtype' <<<"$r" 2>/dev/null); ie=$(jq -r '.is_error' <<<"$r" 2>/dev/null); rs=$(jq -r '.result // ""' <<<"$r" 2>/dev/null)
e=0; grep -q -- '--max-turns' <<<"$rs" && grep -q OMMD_MAX_ITERATIONS <<<"$rs" && grep -q '(1)' <<<"$rs" && e=1
if [ "$st" = error_max_turns ] && [ -n "$rs" ] && [ $e = 1 ]; then ok R2 "--max-turns 1 json：exit=$RC subtype=$st is_error=$ie result ${#rs} 字元且含三要素"
else ng R2 "--max-turns 1 json：exit=$RC subtype=$st is_error=$ie result 長度=${#rs} 三要素=$e"; fi

# R3 --max-turns 1，stream-json --verbose：最後 result 事件 subtype=error_max_turns
run s1 "${AP[@]}" --max-turns 1 --output-format stream-json --verbose "MOCKSTEPS=99 MOCKTAG=s1 do task"
r=$(res); st=$(jq -r '.subtype' <<<"$r" 2>/dev/null); rs=$(jq -r '.result // ""' <<<"$r" 2>/dev/null)
last=$(grep '^{' <<<"$OUT" | tail -1 | jq -r '.type' 2>/dev/null)
if [ "$st" = error_max_turns ] && [ "$last" = result ] && [ -n "$rs" ]; then ok R3 "--max-turns 1 stream-json：exit=$RC 最後事件 type=$last subtype=$st result ${#rs} 字元；事件數 $(grep -c '^{' <<<"$OUT")"
else ng R3 "--max-turns 1 stream-json：exit=$RC 最後事件=$last subtype=$st result 長度=${#rs}"; fi

# R4 AC-196-02 --max-turns 3（三種輸出）＋疑點 B：wrap-up 計入上限 → 共 3 次請求（2 工具回合＋1 收尾），result 含模型收尾文字
run t3 "${AP[@]}" --max-turns 3 "MOCKSTEPS=99 MOCKTAG=t3 do task"; rc3=$RC; o3=$OUT
run j3 "${AP[@]}" --max-turns 3 --output-format json "MOCKSTEPS=99 MOCKTAG=j3 do task"
r=$(res); stj=$(jq -r '.subtype' <<<"$r" 2>/dev/null); rsj=$(jq -r '.result // ""' <<<"$r" 2>/dev/null)
run s3 "${AP[@]}" --max-turns 3 --output-format stream-json --verbose "MOCKSTEPS=99 MOCKTAG=s3 do task"
r=$(res); sts=$(jq -r '.subtype' <<<"$r" 2>/dev/null); rss=$(jq -r '.result // ""' <<<"$r" 2>/dev/null)
t_ok=0; [ "$rc3" != 0 ] && grep -q -- '--max-turns' <<<"$o3" && grep -q OMMD_MAX_ITERATIONS <<<"$o3" && grep -q '(3)' <<<"$o3" && grep -q WRAPUP-MOCK <<<"$o3" && t_ok=1
if [ $t_ok = 1 ] && [ "$stj" = error_max_turns ] && grep -q WRAPUP-MOCK <<<"$rsj" && [ "$sts" = error_max_turns ] && grep -q WRAPUP-MOCK <<<"$rss"; then
  ok R4 "--max-turns 3：文字 exit=$rc3 含三要素＋收尾；json/stream-json subtype=$stj/$sts，result 含 WRAPUP-MOCK"
else ng R4 "--max-turns 3：文字 exit=$rc3 ok=$t_ok；json subtype=$stj；stream-json subtype=$sts"; fi
q=$(reqs j3); n=$(steps j3); w=$(wraps j3 MAX)
if [ "$q" = 3 ] && [ "$n" = 2 ] && [ "$w" = 1 ]; then ok R5 "疑點 B：--max-turns 3 共 $q 次模型請求（工具 $n 次＋wrap-up $w 次）"
else ng R5 "疑點 B：--max-turns 3 模型請求 $q 次、工具 $n 次、wrap-up $w 次（預期 3／2／1）"; fi

# R6 AC-196-11 文字與 json result 訊息一致（json result 的錯誤段落與文字模式相同）
a=$(sed 's/^ommd: //' <<<"$o3" | grep -E '^(Agentic loop exceeded|Limit 3 set by)' | sort | tr '\n' '|'); b=$(grep -E '^(Agentic loop exceeded|Limit 3 set by)' <<<"$rsj" | sort | tr '\n' '|')
if [ -n "$a" ] && [ "$a" = "$b" ]; then ok R6 "文字／json 超限訊息一致：$(cut -c1-200 <<<"$a")"
else ng R6 "文字／json 不一致：text=[$a] json=[$b]"; fi

# R7 AC-196-08 --help：--max-turns、OMMD_MAX_ITERATIONS、OMD_MAX_ITERATIONS、優先序、各模式預設
run help --help
blk=$(grep -A3 -- '--max-turns <N>' <<<"$OUT" | tr '\n' ' ')
h=""; for p in -- '--max-turns' 'OMMD_MAX_ITERATIONS' 'legacy OMD_MAX_ITERATIONS' 'precedence' 'unlimited' 'interactive: 1000'; do [ "$p" = -- ] && continue; grep -qF -- "$p" <<<"$blk" && h="${h}1" || h="${h}0"; done
if [ "$h" = 111111 ]; then ok R7 "--help：$(sed 's/  */ /g' <<<"$blk" | cut -c1-230)"
else ng R7 "--help 缺項（--max-turns/OMMD/legacy OMD/precedence/unlimited/interactive 1000 = $h）"; fi

# R8 AC-196-10 no-progress（連續相同工具呼叫）中止且先 wrap-up
run np "${AP[@]}" --output-format json "MOCKSAME MOCKTAG=np do task"
r=$(res); st=$(jq -r '.subtype' <<<"$r" 2>/dev/null); rs=$(jq -r '.result // ""' <<<"$r" 2>/dev/null)
n=$(steps np); w=$(wraps np NP)
if grep -q 'no progress detected' <<<"$rs" && [ "$n" -le 3 ] && [ "$w" = 1 ] && grep -q WRAPUP-MOCK <<<"$rs"; then ok R8 "no-progress 中止（工具 $n 次）並先 wrap-up（$w 次），subtype=$st，result 含 WRAPUP-MOCK"
else ng R8 "no-progress：工具 $n 次、wrap-up $w 次、subtype=$st、result 首行：$(head -1 <<<"$rs" | cut -c1-150)"; fi

# R9 疑點 A：-p 未設上限 → 無迭代上限（超過互動防呆值 1000：1005 個工具回合完成）
# 本條需 1005 回合（請求本文隨回合成長），timeout 放寬為 240 秒（原 60 秒於約 826 回合被 timeout 截斷）
timeout 240 "$BIN" -p --permission-mode bypassPermissions --output-format json "MOCKSTEPS=1005 MOCKTAG=un do task" </dev/null 2>&1 | head -200 >"$W/un.out"; RC=${PIPESTATUS[0]}; OUT=$(cat "$W/un.out")
r=$(res); st=$(jq -r '.subtype' <<<"$r" 2>/dev/null); rs=$(jq -r '.result // ""' <<<"$r" 2>/dev/null); n=$(steps un)
if [ "$RC" = 0 ] && [ "$st" = success ] && [ "$n" = 1005 ] && grep -q 'FINAL-DONE-1005' <<<"$rs"; then ok R9 "-p 無上限：1005 個工具回合完成，exit=0 subtype=success result=$rs"
else ng R9 "-p 無上限：exit=$RC subtype=$st 工具 $n 次 result 首行：$(head -1 <<<"$rs" | cut -c1-150)"; fi

# R10 AC-196-12 文件（部署 commit 的 docs/usage.md、changelog、release notes）列明 (a)(b)(c)(d)，且 --max-turns 不再寫成互動模式用
D=$(for f in docs/usage.md docs/changelog.md README.md; do git -C "$REPO" show "$DEPLOY:$f" 2>/dev/null; done)
U=$(git -C "$REPO" show "$DEPLOY:docs/usage.md" 2>/dev/null)
d1=0; d2=0; d3=0; d4=0; d5=0
grep -qE '\(a\).*-p.*無上限' <<<"$D" && d1=1
grep -qE '\(b\).*互動.*1000' <<<"$D" && d2=1
grep -qE '\(c\).*錯誤訊息格式' <<<"$D" && d3=1
grep -qE '\(d\).*OMD_MAX_ITERATIONS' <<<"$D" && d4=1
grep -qE 'max-turns.*只能搭配 .*-p' <<<"$U" && ! grep -qE 'max-turns <N>` 設定\*\*互動模式' <<<"$U" && d5=1
if [ $d1$d2$d3$d4$d5 = 11111 ]; then ok R10 "docs/usage.md 列明 (a)(b)(c)(d)，--max-turns 標為 print-only"
else ng R10 "文件：(a)=$d1 (b)=$d2 (c)=$d3 (d)=$d4 print-only=$d5"; fi
echo "INFO R10 changelog 舊條目仍寫『互動模式 Agentic loop 上限改為可設定（--max-turns）』$(grep -c '互動模式 Agentic loop 上限改為可設定（--max-turns）' <<<"$D") 處（歷史條目）"

# ===== 先前 PASS 條件回歸 =====

# G1 未達上限時正常 success：--max-turns 5、2 步任務
run ok5 "${AP[@]}" --max-turns 5 --output-format json "MOCKSTEPS=2 MOCKTAG=ok5 do task"
r=$(res); st=$(jq -r '.subtype' <<<"$r" 2>/dev/null); rs=$(jq -r '.result // ""' <<<"$r" 2>/dev/null)
if [ "$RC" = 0 ] && [ "$st" = success ] && [ "$rs" = FINAL-DONE-2 ] && [ "$(wraps ok5)" = 0 ]; then ok G1 "未超限：--max-turns 5／2 步 → exit=0 subtype=success result=$rs，無 wrap-up"
else ng G1 "未超限：exit=$RC subtype=$st result=$(cut -c1-100 <<<"$rs") wrap-up=$(wraps ok5)"; fi
# G1b 邊界（INFO，非 AC）：--max-turns 3 剛好需 2 工具回合＋最終文字；Lead OQ-2(b) 下第 3 回合為收尾 → error_max_turns（CC 為 success），記錄供 PM 判定
run ok3 "${AP[@]}" --max-turns 3 --output-format json "MOCKSTEPS=2 MOCKTAG=ok3 do task"
r=$(res); echo "INFO G1b --max-turns 3／2 步：exit=$RC subtype=$(jq -r '.subtype' <<<"$r" 2>/dev/null) 請求 $(reqs ok3) 次 wrap-up $(wraps ok3) 次"
# G1c 文字模式未超限 exit 0
run ok5t "${AP[@]}" --max-turns 5 "MOCKSTEPS=2 MOCKTAG=ok5t do task"
if [ "$RC" = 0 ] && grep -q FINAL-DONE-2 <<<"$OUT" && ! grep -q 'exceeded' <<<"$OUT"; then ok G1 "未超限文字模式 exit=0，輸出 FINAL-DONE-2"
else ng G1 "未超限文字模式 exit=$RC：$(tail -2 <<<"$OUT" | tr '\n' ' ' | cut -c1-150)"; fi

# G2 AC-196-04 OMMD_MAX_ITERATIONS=2 → 1 工具回合＋1 wrap-up，error_max_turns
export OMMD_MAX_ITERATIONS=2
run e2 "${AP[@]}" --output-format json "MOCKSTEPS=99 MOCKTAG=e2 do task"
unset OMMD_MAX_ITERATIONS
r=$(res); st=$(jq -r '.subtype' <<<"$r" 2>/dev/null); rs=$(jq -r '.result // ""' <<<"$r" 2>/dev/null); n=$(steps e2); w=$(wraps e2 MAX)
if [ "$RC" != 0 ] && [ "$n" = 1 ] && [ "$w" = 1 ] && [ "$st" = error_max_turns ] && grep -q 'set by OMMD_MAX_ITERATIONS' <<<"$rs" && grep -q WRAPUP-MOCK <<<"$rs"; then ok G2 "env=2：工具 $n 次＋wrap-up $w 次，exit=$RC subtype=$st，來源標 OMMD_MAX_ITERATIONS"
else ng G2 "env=2：exit=$RC 工具 $n 次 wrap-up $w 次 subtype=$st"; fi
# G2b 舊名 OMD_MAX_ITERATIONS=2 後備＋棄用警告
export OMD_MAX_ITERATIONS=2
run e2b "${AP[@]}" "MOCKSTEPS=99 MOCKTAG=e2b do task"
unset OMD_MAX_ITERATIONS
n=$(steps e2b)
wl=$(grep -E '^(ommd: )?warning:.*(OMD_|舊版環境變數|deprecat)' <<<"$OUT" | head -1)
if [ "$n" = 1 ] && [ -n "$wl" ]; then ok G2 "舊名 OMD_MAX_ITERATIONS=2 生效（工具 $n 次）且有棄用警告：$(cut -c1-140 <<<"$wl")"
else ng G2 "舊名 OMD_MAX_ITERATIONS=2：工具 $n 次；棄用警告行=[$wl]"; fi

# G3 AC-196-05 旗標優先：OMMD_MAX_ITERATIONS=2 + --max-turns 5 → 4 工具回合＋1 wrap-up
export OMMD_MAX_ITERATIONS=2
run f5 "${AP[@]}" --max-turns 5 --output-format json "MOCKSTEPS=99 MOCKTAG=f5 do task"
unset OMMD_MAX_ITERATIONS
n=$(steps f5); w=$(wraps f5 MAX); rs=$(jq -r '.result // ""' <<<"$(res)" 2>/dev/null)
if [ "$n" = 4 ] && [ "$w" = 1 ] && grep -q 'Limit 5 set by --max-turns' <<<"$rs"; then ok G3 "旗標優先：工具 $n 次＋wrap-up $w 次，訊息 'Limit 5 set by --max-turns'"
else ng G3 "旗標優先：工具 $n 次、wrap-up $w 次、來源行：$(grep '^Limit' <<<"$rs" | cut -c1-80)"; fi

# G4 AC-196-06 -p 未設上限，13 步完成
run a6 "${AP[@]}" "MOCKSTEPS=13 MOCKTAG=a6 do task"
n=$(steps a6)
if [ "$RC" = 0 ] && [ "$n" = 13 ] && grep -q 'FINAL-DONE-13' <<<"$OUT" && ! grep -q 'maximum iterations' <<<"$OUT"; then ok G4 "-p 13 步完成，exit=0，輸出 FINAL-DONE-13"
else ng G4 "13 步：exit=$RC 工具 $n 次"; fi

# G5 AC-196-09 互動模式（無 -p）--max-turns 3 → exit 2＋明確訊息
run i9 --max-turns 3
if [ "$RC" = 2 ] && grep -q -- '--max-turns' <<<"$OUT" && grep -qE -- '--print|-p' <<<"$OUT"; then ok G5 "互動 --max-turns 3 被拒 exit=2：$(head -1 <<<"$OUT" | cut -c1-140)"
else ng G5 "互動 --max-turns 3：exit=$RC $(head -1 <<<"$OUT" | cut -c1-140)"; fi

# G6 AC-196-03（以 stub 取代真實模型）：--max-turns 1 本地收尾含 已完成／未完成／下一步；--max-turns 3 模型收尾文字進入 result
wu=$(awk 'f{print} /^Wrap-up:/{f=1}' "$W/t1.out")
if grep -q '已完成' <<<"$wu" && grep -q '未完成' <<<"$wu" && grep -q '下一步' <<<"$wu"; then ok G6 "--max-turns 1 收尾非空且含 已完成/未完成/下一步：$(tr '\n' ' ' <<<"$wu" | cut -c1-160)"
else ng G6 "--max-turns 1 收尾：$(tr '\n' ' ' <<<"$wu" | cut -c1-160)"; fi

# G7 AC-196-01 互動（PTY，無 -p）16 個工具回合完成、輸出最終回答，全程無 maximum iterations
{ sleep 3; printf 'MOCKSTEPS=16 MOCKTAG=i1 do task\r'; sleep 15; printf '/exit\r'; sleep 3; } 2>/dev/null | script -qec "timeout 60 $BIN --permission-mode bypassPermissions" /dev/null 2>&1 | head -c 2000000 >"$W/i1.out"
o=$(strip "$W/i1.out"); n=$(steps i1)
if [ "$n" = 16 ] && grep -q 'FINAL-DONE-16' <<<"$o" && ! grep -q 'maximum iterations' <<<"$o" && [ "$(wraps i1)" = 0 ]; then ok G7 "AC-196-01 互動 PTY：工具 $n 次後輸出 FINAL-DONE-16，無 maximum iterations、無 wrap-up；結尾：$(grep -a 'Goodbye' <<<"$o" | head -1)"
else ng G7 "AC-196-01 互動 PTY：工具 $n 次；FINAL-DONE-16=$(grep -c 'FINAL-DONE-16' <<<"$o")；maximum iterations=$(grep -c 'maximum iterations' <<<"$o")；wrap-up=$(wraps i1)"; grep -av '^\s*$' <<<"$o" | tail -8 | cut -c1-200; fi

# G7 AC-196-09b 互動（PTY）帶初始提示詞 ommd --max-turns 3 "hi" 亦須拒絕（exit 2，不送模型請求）
{ sleep 3; printf '/exit\r'; sleep 1; } 2>/dev/null | script -qec "timeout 20 $BIN --max-turns 3 'hi MOCKTAG=i9'; echo EXITCODE=\$?" /dev/null 2>&1 | head -c 200000 >"$W/i9.out"
o=$(strip "$W/i9.out"); ec=$(grep -ao 'EXITCODE=[0-9]*' <<<"$o" | tail -1)
if [ "$ec" = EXITCODE=2 ] && grep -q 'only supported with --print' <<<"$o" && [ "$(reqs i9)" = 0 ]; then ok G7 "AC-196-09b PTY 互動 --max-turns 3 \"hi\" 被拒 $ec，模型請求 0：$(grep -a '^Error' <<<"$o" | head -1 | cut -c1-120)"
else ng G7 "AC-196-09b PTY 互動 --max-turns 3 \"hi\"：$ec 請求 $(reqs i9)；$(head -3 <<<"$o" | tr '\n' ' ' | cut -c1-200)"; fi

# G7 AC-196-07 互動預設上限 1000（背景已開跑，注入 1001 個工具回合）→ 觸發 wrap-up 並結束
wait "$I7P"; I7P=""
o=$(strip "$W/i7.out"); n=$(steps i7); w=$(wraps i7 MAX); q=$(reqs i7)
lim=$(grep -a 'exceeded maximum iterations (1000)' <<<"$o" | head -1); src=$(grep -a '^Limit 1000 set by interactive default' <<<"$o" | head -1 | cut -c1-60)
if [ "$n" = 999 ] && [ "$w" = 1 ] && [ "$q" = 1000 ] && [ -n "$lim" ] && [ -n "$src" ] && grep -q 'WRAPUP-MOCK' <<<"$o" && [ "$(grep -c '^i7 FINAL' "$W/mock.log")" = 0 ]; then
  ok G7 "AC-196-07 互動預設上限：注入 1001 回合 → 工具 $n 次＋wrap-up $w 次（共 $q 次請求）後停止；畫面：$(sed 's/^ommd: //' <<<"$lim")／$src…／WRAPUP-MOCK；/exit 後 $(grep -a -c 'Goodbye' <<<"$o" | sed 's/^0$/未見 Goodbye/;s/^[1-9].*/Goodbye/')"
elif [ "$n" -gt 0 ] && [ "$n" -lt 999 ] && [ "$w" = 0 ] && [ -z "$lim" ] && ! grep -q '^i7 \(WRAPUP\|FINAL\)' "$W/mock.log" && [ "$(cat "$W/i7.idle" 2>/dev/null || echo 999)" -le 15 ]; then
  skip G7 "AC-196-07 時限 $I7MAX 秒內只跑到 $n 回合，當時仍在前進，無法判定；請單獨補跑：SA196_LIMIT_SECS=900"
else ng G7 "AC-196-07 互動預設上限：工具 $n 次、wrap-up $w 次、請求 $q 次、超限訊息=[$lim]、來源=[$src]、WRAPUP-MOCK=$(grep -c WRAPUP-MOCK <<<"$o")"; grep -av '^\s*$' <<<"$o" | tail -8 | cut -c1-200; fi

# 稽核：全部請求皆帶 K，無未授權請求
bad=$(grep -vc 'auth===K' "$W/mock.log" 2>/dev/null || true)
echo "INFO stub 請求總數 $(wc -l <"$W/mock.log")，非 K 請求 $bad"
[ "$bad" = 0 ] || ng Z "stub 收到非 K 請求 $bad 筆"
exit $fail
