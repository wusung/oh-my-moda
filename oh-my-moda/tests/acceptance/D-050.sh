#!/usr/bin/env bash
# 驗收腳本 D-050（defect，無 REQ；依據：/home/ubuntu/Workspace/oh-my-moda/oh-my-moda/docs/requirements/backlog.md D-050 列＋
#   /home/ubuntu/Workspace/oh-my-moda/handoff/D-050-swe-20261964.md Lead 技術裁決 1～4）。
# 用法：bash <本檔> <沙盒路徑> <執行檔名，例 ommd>
# 模型請求只打 127.0.0.1 stub（隨機假金鑰，記錄每個請求）：主代理回合回 Agent tool_use（輸入由情境檔決定），
#   子代理請求（system 含內建／自訂類型的 prompt）回 SUB-OK 文字；分類器請求回 allow。
# HOME＝$SB/D-050-home-*；settings 權限 bypassPermissions（讓 Agent 工具實際執行）。約 60 秒。
. "$(dirname "${BASH_SOURCE[0]}")/ommd_tmp.bash"   # ommd 的暫存目錄放在本次沙盒，結束時刪除
set -u; SB=${1:?沙盒}; BIN=${2:-ommd}; cd "$SB" || exit 2; fail=0
ok()   { echo "PASS $1 $2"; }
ng()   { echo "FAIL $1 $2"; fail=1; }
skip() { echo "SKIP $1 $2"; }
info() { echo "INFO $1 $2"; }
command -v jq >/dev/null || { echo "需要 jq"; exit 2; }
for v in $(env | sed -n 's/^\(\(OMMD\|MODA\|ANTHROPIC\|CLAUDE_CODE\)_[A-Za-z0-9_]*\)=.*/\1/p'); do unset "$v"; done

TS="$(date +%H%M%S)-$$"
ROOT="$SB/acc-d050-$TS"; mkdir -p "$ROOT/tools" "$ROOT/proj" "$ROOT/out" || exit 2
export HOME="$SB/D-050-home-$TS"; mkdir -p "$HOME/.ommd" || exit 2
printf '%s\n' '{"permissions":{"mode":"bypassPermissions"}}' > "$HOME/.ommd/settings.json"
export OMMD_API_KEY="d050-$(head -c12 /dev/urandom | od -An -tx1 | tr -d ' \n')"
export OMMD_MODEL=moda-d050

cat > "$ROOT/tools/stub.py" <<'PY'
import json, sys, http.server
PORTF, SCEN, LOG = sys.argv[1], sys.argv[2], sys.argv[3]
MARKERS = {"general-purpose": "You are a general-purpose agent", "plan": "You are a software architect", "explorer": "You are a code explorer",
           "code-review": "You are a code reviewer", "default": "You are a helpful AI assistant capable of handling various tasks",
           "claude-code-guide": "You are an expert on Claude Code", "d050-custom": "You are the D050 custom marker agent", "subagent-suffix": "You are a subagent"}
def text_of(x):
    if isinstance(x, str): return x
    if isinstance(x, list): return " ".join(text_of(b.get("text", "") if isinstance(b, dict) else b) for b in x)
    return ""
class H(http.server.BaseHTTPRequestHandler):
    def log_message(self, *a): pass
    def _json(self, obj):
        b = json.dumps(obj).encode()
        self.send_response(200); self.send_header("content-type", "application/json")
        self.send_header("content-length", str(len(b))); self.end_headers(); self.wfile.write(b)
    def do_GET(self): self._json({"data": [{"id": "moda-d050", "type": "model", "display_name": "moda-d050"}], "has_more": False})
    def do_POST(self):
        raw = self.rfile.read(int(self.headers.get("content-length") or 0)) or b"{}"
        req = json.loads(raw); model = req.get("model") or "moda-d050"
        msgs = req.get("messages") or []; system = text_of(req.get("system"))
        last = msgs[-1] if msgs else {}; lc = last.get("content")
        trs = [b for b in lc if isinstance(b, dict) and b.get("type") == "tool_result"] if isinstance(lc, list) else []
        agent_tool = [t for t in (req.get("tools") or []) if t.get("name") == "Agent"]
        enum = None
        if agent_tool:
            enum = ((agent_tool[0].get("input_schema") or {}).get("properties") or {}).get("subagent_type", {}).get("enum")
        sc = json.load(open(SCEN))
        if b"permission classifier" in raw: kind, blk = "classifier", {"type": "text", "text": "allow"}
        elif text_of((msgs[0] if msgs else {}).get("content")).strip().startswith("D050-SUBTASK"):
            kind, blk = "sub", {"type": "text", "text": "SUB-OK-D050"}
        elif trs: kind, blk = "main-final", {"type": "text", "text": "D050-DONE"}
        else: kind, blk = "main", {"type": "tool_use", "id": "toolu_d050_%d" % len(msgs), "name": "Agent", "input": sc["input"]}
        with open(LOG, "a") as f:
            f.write(json.dumps({"path": self.path, "kind": kind, "model": req.get("model"), "system": system[:600], "sys_has": [k for k, v in MARKERS.items() if v in system], "agent_enum": enum,
                                "tools": [t.get("name") for t in req.get("tools") or []],
                                "tool_results": trs}, ensure_ascii=False) + "\n")
        stop = "tool_use" if blk["type"] == "tool_use" else "end_turn"
        if not req.get("stream"):
            if self.path.endswith("/chat/completions"):
                return self._json({"id": "c1", "object": "chat.completion", "model": model, "choices": [{"index": 0, "message": {"role": "assistant", "content": blk.get("text", "")}, "finish_reason": "stop"}], "usage": {"prompt_tokens": 1, "completion_tokens": 1, "total_tokens": 2}})
            return self._json({"id": "msg_d050", "type": "message", "role": "assistant", "model": model, "content": [blk],
                               "stop_reason": stop, "stop_sequence": None, "usage": {"input_tokens": 3, "output_tokens": 2}})
        self.send_response(200); self.send_header("content-type", "text/event-stream"); self.end_headers()
        if blk["type"] == "text": st, de = {"type": "text", "text": ""}, {"type": "text_delta", "text": blk["text"]}
        else: st, de = dict(blk, input={}), {"type": "input_json_delta", "partial_json": json.dumps(blk["input"])}
        for e, d in [("message_start", {"type": "message_start", "message": {"id": "msg_d050", "type": "message", "role": "assistant", "model": model, "content": [], "stop_reason": None, "stop_sequence": None, "usage": {"input_tokens": 3, "output_tokens": 0}}}),
                     ("content_block_start", {"type": "content_block_start", "index": 0, "content_block": st}),
                     ("content_block_delta", {"type": "content_block_delta", "index": 0, "delta": de}),
                     ("content_block_stop", {"type": "content_block_stop", "index": 0}),
                     ("message_delta", {"type": "message_delta", "delta": {"stop_reason": stop, "stop_sequence": None}, "usage": {"output_tokens": 2}}),
                     ("message_stop", {"type": "message_stop"})]:
            self.wfile.write(("event: %s\ndata: %s\n\n" % (e, json.dumps(d))).encode()); self.wfile.flush()
        self.close_connection = True
s = http.server.ThreadingHTTPServer(("127.0.0.1", 0), H); open(PORTF, "w").write(str(s.server_address[1])); s.serve_forever()
PY

SCEN="$ROOT/scen.json"; LOG="$ROOT/stub.log"; : > "$LOG"; echo '{"input":{}}' > "$SCEN"
timeout 600 python3 -I "$ROOT/tools/stub.py" "$ROOT/port" "$SCEN" "$LOG" & SP=$!
trap 'kill $SP 2>/dev/null' EXIT
for _ in $(seq 1 20); do [ -s "$ROOT/port" ] && break; sleep 0.3; done
export OMMD_BASE_URL="http://127.0.0.1:$(cat "$ROOT/port")"
cd "$ROOT/proj" || exit 2
echo "  stub=$OMMD_BASE_URL；HOME=$HOME；$(timeout 30 "$BIN" --version </dev/null 2>&1 | head -200 | head -1)"

# 自訂 agent（ommd --agents 格式：含 name 欄位的物件或陣列）
CUSTOM_JSON='[{"name":"d050-custom","description":"D-050 custom agent","prompt":"You are the D050 custom marker agent."}]'

# run <tag> <Agent 工具輸入 JSON> [額外旗標…] → 設 RC、TR（主代理收到的 Agent tool_result：is_error|內容）、NSUB、SUBSYS、ENUM
run() { local tag=$1 inp=$2; shift 2
  jq -nc --argjson i "$inp" '{input:$i}' > "$SCEN"; : > "$LOG"
  timeout 90 "$BIN" -p --output-format stream-json --verbose --max-turns 4 "$@" "D-050 delegate test" </dev/null 2>&1 | head -200 > "$ROOT/out/$tag.txt"
  RC=${PIPESTATUS[0]}; cp "$LOG" "$ROOT/out/$tag.log"
  TR=$(jq -r 'select(.kind=="main-final") | .tool_results[]? | ((.is_error // false)|tostring) + "|" + (.content|if type=="string" then . else (map(.text? // tostring)|join(" ")) end)' "$LOG" | head -1 | tr '\n' ' ' | cut -c1-400)
  NSUB=$(jq -r 'select(.kind=="sub") | .kind' "$LOG" | grep -c .)
  SUBSYS=$(jq -r 'select(.kind=="sub") | (.sys_has|join(","))' "$LOG" | head -1)
  MAINSYS=$(jq -r 'select(.kind=="main") | (.sys_has|join(","))' "$LOG" | head -1)
  ENUM=$(jq -c 'select(.kind=="main") | .agent_enum' "$LOG" | head -1)
}

# ---------- 1：Agent 工具 schema enum 只列實際登記類型（含 general-purpose；不含舊清單中無實作者） ----------
run enum '{"description":"d050","prompt":"D050-SUBTASK say hi","subagent_type":"general-purpose"}'
echo "  主代理請求 Agent.subagent_type enum：$ENUM"
missing=""; for t in general-purpose plan; do jq -e --arg t "$t" 'index($t)' <<<"$ENUM" >/dev/null 2>&1 || missing="$missing $t"; done
bad=""; for t in fork claude explore statusline-setup; do jq -e --arg t "$t" 'index($t)' <<<"$ENUM" >/dev/null 2>&1 && bad="$bad $t"; done
if [ "$ENUM" != "null" ] && [ -n "$ENUM" ] && [ -z "$missing" ] && [ -z "$bad" ]; then
  ok 1 "schema enum=$ENUM：含 general-purpose／plan，不含 fork／claude／explore／statusline-setup"
else ng 1 "schema enum=$ENUM；缺:${missing:-無}；不應出現:${bad:-無}"; fi

# ---------- 2：以 general-purpose 委派成功 ----------
if [ "$RC" = 0 ] && [[ "$TR" == false\|* ]] && [[ "$TR" == *SUB-OK-D050* ]] && [ "$NSUB" -ge 1 ] && [[ ",$SUBSYS," == *",general-purpose,"* ]]; then
  ok 2 "subagent_type=general-purpose → rc=0；子代理請求 $NSUB 次（system：$(cut -c1-80 <<<"$SUBSYS")）；tool_result：$(cut -c1-160 <<<"$TR")"
else ng 2 "general-purpose 委派：rc=$RC；子代理請求=$NSUB；system=$SUBSYS；tool_result=$TR"; grep -v '^{' "$ROOT/out/enum.txt" | head -10; fi

# ---------- 3：未指定 subagent_type → 預設 general-purpose 並成功 ----------
run default '{"description":"d050","prompt":"D050-SUBTASK say hi"}'
if [ "$RC" = 0 ] && [[ "$TR" == false\|* ]] && [[ "$TR" == *SUB-OK-D050* ]] && [[ ",$SUBSYS," == *",general-purpose,"* ]]; then
  ok 3 "未指定 subagent_type → 子代理 system 為 general-purpose（$(cut -c1-80 <<<"$SUBSYS")）；tool_result：$(cut -c1-160 <<<"$TR")"
else ng 3 "未指定類型：rc=$RC；子代理請求=$NSUB；system=$SUBSYS；tool_result=$TR"; grep -v '^{' "$ROOT/out/default.txt" | head -10; fi

# ---------- 4：schema enum 列出的每個類型都能建立 subagent（不回 Unknown agent type） ----------
fails=""; okl=""
for t in $(jq -r '.[]?' <<<"$ENUM"); do
  run "type-$t" "$(jq -nc --arg t "$t" '{description:"d050",prompt:"D050-SUBTASK say hi",subagent_type:$t}')"
  if [ "$RC" = 0 ] && [[ "$TR" == false\|* ]] && [[ "$TR" == *SUB-OK-D050* ]] && [ "$NSUB" -ge 1 ]; then okl="$okl ${t}[sys:${SUBSYS}]"
  else fails="$fails $t(rc=$RC,sub=$NSUB,tr=$(cut -c1-120 <<<"$TR"))"; fi
done
if [ -n "$okl" ] && [ -z "$fails" ]; then ok 4 "enum 每個類型委派成功：$okl"
else ng 4 "成功:${okl:-無}；失敗:$fails"; fi

# ---------- 5：不在清單內的類型 → 明確錯誤且列出可用類型；不建立子代理 ----------
for t in fork no-such-d050; do
  run "bad-$t" "$(jq -nc --arg t "$t" '{description:"d050",prompt:"D050-SUBTASK say hi",subagent_type:$t}')"
  if [[ "$TR" == true\|* ]] && [[ "$TR" == *"$t"* ]] && [[ "$TR" == *general-purpose* ]] && [[ "$TR" == *plan* ]] && [ "$NSUB" = 0 ]; then
    ok 5 "subagent_type=$t → is_error=true、未建立子代理；錯誤：$(cut -c1-200 <<<"$TR")"
  else ng 5 "subagent_type=$t：子代理請求=$NSUB；tool_result=$TR"; fi
done

# ---------- 6：--agents 自訂類型出現在 enum 且可建立 ----------
run custom '{"description":"d050","prompt":"D050-SUBTASK say hi","subagent_type":"d050-custom"}' --agents "$CUSTOM_JSON"
echo "  --agents 後 enum：$ENUM"
if jq -e 'index("d050-custom")' <<<"$ENUM" >/dev/null 2>&1 && [ "$RC" = 0 ] && [[ "$TR" == false\|* ]] && [[ "$TR" == *SUB-OK-D050* ]] && true; then
  ok 6 "--agents d050-custom 出現在 enum 並委派成功（tool_result：$(cut -c1-140 <<<"$TR")）"
else ng 6 "自訂類型：enum=$ENUM；rc=$RC；子代理請求=$NSUB；system=$SUBSYS；tool_result=$TR"; grep -v '^{' "$ROOT/out/custom.txt" | head -10; fi

# 觀察（不計 fail；超出 D-050 AC）：自訂類型子代理的 system 是否用其 prompt；主代理 system 是否含子代理後綴
info obs6 "d050-custom 子代理 system 標記：[$SUBSYS]（期望含 d050-custom；主代理 system 標記：[$MAINSYS]）"
# 觀察（不計 fail）：子代理請求的 model 欄位（D-074 子流程空模型名）
info obs "子代理請求 model 欄位：$(jq -r 'select(.kind=="sub") | .model // "<無>"' "$ROOT"/out/*.log | sort | uniq -c | tr '\n' ' ')"
exit $fail
