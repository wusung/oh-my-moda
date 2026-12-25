#!/usr/bin/env bash
# 驗收腳本 D-084（defect，backlog 列無 REQ；條件取自 docs/acceptance/D-084.md 驗收條件 1～3 與 PM Redo 範圍 1～4；
#   規格 REQ-035 FR-035-04、AC-035-17：/home/ubuntu/Workspace/oh-my-moda/oh-my-moda/docs/requirements/sa/REQ-035-agent.md）。
#   REQ-153 FR-153-26 為受保護路徑寫入規則，與 D-084 無關，未列入本腳本。
# 用法：bash <本檔> <沙盒路徑> <執行檔名，例 ommd>
# 模型請求只打 127.0.0.1 stub：主代理回合回 Agent tool_use；子代理（首則 user 文字以 D084-SUB 開頭）回 bash tool_use
#   （硬呼叫，目標為標記檔 touch）或文字；記錄每個請求的 system、tools、model。bypassPermissions 讓允許的 bash 實際執行。
. "$(dirname "${BASH_SOURCE[0]}")/ommd_tmp.bash"   # ommd 的暫存目錄放在本次沙盒，結束時刪除
set -u; SB=${1:?沙盒}; BIN=${2:-ommd}; cd "$SB" || exit 2; fail=0
ok()   { echo "PASS $1 $2"; }
ng()   { echo "FAIL $1 $2"; fail=1; }
info() { echo "INFO $1"; }
command -v jq >/dev/null || { echo "需要 jq"; exit 2; }
for v in $(env | sed -n 's/^\(\(OMMD\|MODA\|ANTHROPIC\|CLAUDE_CODE\)_[A-Za-z0-9_]*\)=.*/\1/p'); do unset "$v"; done

TS="$(date +%H%M%S)-$$"
ROOT="$SB/acc-d084-$TS"; mkdir -p "$ROOT/tools" "$ROOT/proj" "$ROOT/out" || exit 2
export HOME="$SB/D-084-home-$TS"; mkdir -p "$HOME/.ommd" || exit 2
printf '%s\n' '{"permissions":{"mode":"bypassPermissions"}}' > "$HOME/.ommd/settings.json"
export OMMD_API_KEY="d084-$(head -c12 /dev/urandom | od -An -tx1 | tr -d ' \n')"
export OMMD_MODEL=moda-d084

cat > "$ROOT/tools/stub.py" <<'PY'
import json, sys, http.server
PORTF, SCEN, LOG = sys.argv[1], sys.argv[2], sys.argv[3]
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
    def do_GET(self): self._json({"data": [{"id": "moda-d084", "type": "model", "display_name": "moda-d084"}], "has_more": False})
    def do_POST(self):
        raw = self.rfile.read(int(self.headers.get("content-length") or 0)) or b"{}"
        req = json.loads(raw); model = req.get("model") or "moda-d084"
        msgs = req.get("messages") or []; system = text_of(req.get("system"))
        last = msgs[-1] if msgs else {}; lc = last.get("content")
        trs = [b for b in lc if isinstance(b, dict) and b.get("type") == "tool_result"] if isinstance(lc, list) else []
        first = text_of((msgs[0] if msgs else {}).get("content")).strip()
        sc = json.load(open(SCEN))
        if b"permission classifier" in raw: kind, blk = "classifier", {"type": "text", "text": "allow"}
        elif first.startswith("D084-SUB"):
            if trs: kind, blk = "sub-final", {"type": "text", "text": "SUB-DONE-D084"}
            elif sc.get("hard"): kind, blk = "sub-hard", {"type": "tool_use", "id": "toolu_d084_sub", "name": "bash", "input": {"command": "touch " + sc["mark"], "description": "d084 hard call"}}
            else: kind, blk = "sub", {"type": "text", "text": "SUB-OK-D084"}
        elif trs: kind, blk = "main-final", {"type": "text", "text": "D084-DONE"}
        else: kind, blk = "main", {"type": "tool_use", "id": "toolu_d084_main", "name": "Agent", "input": sc["input"]}
        with open(LOG, "a") as f:
            f.write(json.dumps({"path": self.path, "kind": kind, "model": req.get("model"), "system": system[:20000],
                                "tools": [t.get("name") for t in req.get("tools") or []],
                                "tool_results": trs}, ensure_ascii=False) + "\n")
        stop = "tool_use" if blk["type"] == "tool_use" else "end_turn"
        if not req.get("stream"):
            if self.path.endswith("/chat/completions"):
                return self._json({"id": "c1", "object": "chat.completion", "model": model, "choices": [{"index": 0, "message": {"role": "assistant", "content": blk.get("text", "")}, "finish_reason": "stop"}], "usage": {"prompt_tokens": 1, "completion_tokens": 1, "total_tokens": 2}})
            return self._json({"id": "msg_d084", "type": "message", "role": "assistant", "model": model, "content": [blk],
                               "stop_reason": stop, "stop_sequence": None, "usage": {"input_tokens": 3, "output_tokens": 2}})
        self.send_response(200); self.send_header("content-type", "text/event-stream"); self.end_headers()
        if blk["type"] == "text": st, de = {"type": "text", "text": ""}, {"type": "text_delta", "text": blk["text"]}
        else: st, de = dict(blk, input={}), {"type": "input_json_delta", "partial_json": json.dumps(blk["input"])}
        for e, d in [("message_start", {"type": "message_start", "message": {"id": "msg_d084", "type": "message", "role": "assistant", "model": model, "content": [], "stop_reason": None, "stop_sequence": None, "usage": {"input_tokens": 3, "output_tokens": 0}}}),
                     ("content_block_start", {"type": "content_block_start", "index": 0, "content_block": st}),
                     ("content_block_delta", {"type": "content_block_delta", "index": 0, "delta": de}),
                     ("content_block_stop", {"type": "content_block_stop", "index": 0}),
                     ("message_delta", {"type": "message_delta", "delta": {"stop_reason": stop, "stop_sequence": None}, "usage": {"output_tokens": 2}}),
                     ("message_stop", {"type": "message_stop"})]:
            self.wfile.write(("event: %s\ndata: %s\n\n" % (e, json.dumps(d))).encode()); self.wfile.flush()
        self.close_connection = True
s = http.server.ThreadingHTTPServer(("127.0.0.1", 0), H); open(PORTF, "w").write(str(s.server_address[1])); s.serve_forever()
PY

SCEN="$ROOT/scen.json"; LOG="$ROOT/stub.log"; : > "$LOG"; echo '{"input":{},"hard":false,"mark":""}' > "$SCEN"
timeout 600 python3 -I "$ROOT/tools/stub.py" "$ROOT/port" "$SCEN" "$LOG" & SP=$!
trap 'kill $SP 2>/dev/null' EXIT
for _ in $(seq 1 20); do [ -s "$ROOT/port" ] && break; sleep 0.3; done
export OMMD_BASE_URL="http://127.0.0.1:$(cat "$ROOT/port")"
cd "$ROOT/proj" || exit 2
echo "  stub=$OMMD_BASE_URL；HOME=$HOME；$(timeout 30 "$BIN" --version </dev/null 2>&1 | head -1)"

# --agents 定義（含 name 欄位的陣列）
AG='[{"name":"reviewer","description":"D-084 reviewer","prompt":"You are the D084 reviewer. SENTINEL-R","tools":["Read","Grep"],"model":"moda-d084-m"},{"name":"lc","description":"D-084 lowercase tools","prompt":"You are the D084 lc agent. SENTINEL-LC","tools":["read"]},{"name":"cc","description":"D-084 CC tool names","prompt":"You are the D084 cc agent. SENTINEL-CC","tools":["Read","Bash"]},{"name":"nt","description":"D-084 no tools","prompt":"You are the D084 nt agent. SENTINEL-NT"}]'

# run <tag> <Agent 工具輸入 JSON> <hard true|false> [旗標…]
# 設：RC、NSUB、SUBSYS、SUBTOOLS（排序後）、SUBMODEL、SUBTR（子代理 bash tool_result）、TR（主代理 Agent tool_result）、
#     MAIN1／MAINF（主會話首次與最後請求的 tools，排序後）、FB（stderr 出現 falling back 次數）、MARKED（標記檔是否存在）
run() { local tag=$1 inp=$2 hard=$3; shift 3
  local mark="$ROOT/out/$tag.mark"; rm -f "$mark"
  jq -nc --argjson i "$inp" --argjson h "$hard" --arg m "$mark" '{input:$i, hard:$h, mark:$m}' > "$SCEN"; : > "$LOG"
  timeout 120 "$BIN" -p --output-format stream-json --max-turns 8 "$@" "D-084 delegate test" </dev/null >"$ROOT/out/$tag.txt" 2>"$ROOT/out/$tag.err"
  RC=$?; cp "$LOG" "$ROOT/out/$tag.log"
  NSUB=$(jq -r 'select(.kind|startswith("sub")) | .kind' "$LOG" | grep -c .)
  SUBSYS=$(jq -c 'select(.kind|startswith("sub")) | .system' "$LOG" | head -1)
  SUBTOOLS=$(jq -c 'select(.kind|startswith("sub")) | .tools|sort' "$LOG" | head -1)
  SUBMODEL=$(jq -r 'select(.kind|startswith("sub")) | (.model // "<無>")' "$LOG" | head -1)
  SUBTR=$(jq -r 'select(.kind=="sub-final") | .tool_results[]? | ((.is_error // false)|tostring) + "|" + (.content|if type=="string" then . else (map(.text? // tostring)|join(" ")) end)' "$LOG" | head -1 | cut -c1-300)
  TR=$(jq -r 'select(.kind=="main-final") | .tool_results[]? | ((.is_error // false)|tostring) + "|" + (.content|if type=="string" then . else (map(.text? // tostring)|join(" ")) end)' "$LOG" | head -1 | cut -c1-300)
  MAIN1=$(jq -c 'select(.kind=="main") | .tools|sort' "$LOG" | head -1)
  MAINF=$(jq -c 'select(.kind=="main-final") | .tools|sort' "$LOG" | head -1)
  FB=$(grep -c "falling back" "$ROOT/out/$tag.err")
  MARKED=$([ -e "$mark" ] && echo yes || echo no)
  FBTOT=$(( ${FBTOT:-0} + FB ))
  echo "  [$tag] rc=$RC 子代理請求=$NSUB tools=$SUBTOOLS model=$SUBMODEL marked=$MARKED fallback=$FB 子代理tool_result=$SUBTR 主代理tool_result=$TR"
}

# 情境 R：reviewer（tools Read／Grep、model moda-d084-m、prompt SENTINEL-R）；子代理硬呼叫 bash
run R '{"description":"d084","prompt":"D084-SUB review","subagent_type":"reviewer"}' true --agents "$AG"
# 情境 L：lc（tools ["read"] ommd 名稱）
run L '{"description":"d084","prompt":"D084-SUB lc","subagent_type":"lc"}' true --agents "$AG"
# 情境 P：cc（tools ["Read","Bash"] CC 名稱）；允許的 bash 必須實際執行（正向對照）
run P '{"description":"d084","prompt":"D084-SUB cc","subagent_type":"cc"}' true --agents "$AG"
# 情境 U：nt（未設定 tools）；全部工具，bash 實際執行（正向對照）
run U '{"description":"d084","prompt":"D084-SUB nt","subagent_type":"nt"}' true --agents "$AG"
# 情境 E：內建 explorer（tools glob、grep、read）；子代理硬呼叫 bash
run E '{"description":"d084","prompt":"D084-SUB explore","subagent_type":"explorer"}' true --agents "$AG"

# ---------- 1a：子代理使用自訂 prompt（reviewer 的 SENTINEL-R 進入子代理 system） ----------
R_SYS=$(jq -c 'select(.kind|startswith("sub")) | .system' "$ROOT/out/R.log" | head -1)
L_SYS=$(jq -c 'select(.kind|startswith("sub")) | .system' "$ROOT/out/L.log" | head -1)
if [[ "$R_SYS" == *SENTINEL-R* ]] && [[ "$L_SYS" == *SENTINEL-LC* ]]; then
  ok 1a "子代理 system 含自訂 prompt（reviewer：SENTINEL-R；lc：SENTINEL-LC）"
else ng 1a "reviewer system 含 SENTINEL-R=$([[ "$R_SYS" == *SENTINEL-R* ]] && echo y || echo n)；lc system 含 SENTINEL-LC=$([[ "$L_SYS" == *SENTINEL-LC* ]] && echo y || echo n)"; fi

# ---------- 1b：stderr 無 fallback 警告（全部情境） ----------
if [ "$FBTOT" = 0 ]; then ok 1b "5 個情境 stderr 均無 falling back 警告"
else ng 1b "stderr 含 falling back 的情境數合計=$FBTOT；$(grep -h "falling back" "$ROOT"/out/*.err | head -3)"; fi

# ---------- 2a：自訂類型 tools 限制生效（reviewer：Read／Grep → 子代理只拿到 read、grep） ----------
R_TOOLS=$(jq -c 'select(.kind|startswith("sub")) | .tools|sort' "$ROOT/out/R.log" | head -1)
if [ "$R_TOOLS" = '["grep","read"]' ]; then ok 2a "reviewer tools [Read,Grep] → 子代理請求工具 $R_TOOLS"
else ng 2a "reviewer 子代理請求工具=$R_TOOLS（預期 [\"grep\",\"read\"]）"; fi

# ---------- 2b：清單外的 bash 硬呼叫不執行、回 is_error:true ----------
RM=$(ls "$ROOT/out/R.mark" 2>/dev/null); RTR=$(jq -r 'select(.kind=="sub-final") | .tool_results[]? | ((.is_error // false)|tostring)' "$ROOT/out/R.log" | head -1)
if [ "$RM" = "" ] && [ "$RTR" = true ]; then ok 2b "reviewer 硬呼叫 bash：標記檔未建立、tool_result is_error=true（訊息：$(jq -r 'select(.kind=="sub-final") | .tool_results[]? | (.content|if type=="string" then . else (map(.text? // tostring)|join(" ")) end)' "$ROOT/out/R.log" | head -1 | cut -c1-160)）"
else ng 2b "reviewer 硬呼叫 bash：標記檔存在=$([ -n "$RM" ] && echo y || echo n)；is_error=$RTR"; fi

# ---------- 3a：ommd 名稱 read 接受（lc） ----------
if [ "$(jq -c 'select(.kind|startswith("sub")) | .tools|sort' "$ROOT/out/L.log" | head -1)" = '["read"]' ] && [ "$(jq -r 'select(.kind|startswith("sub")) | .kind' "$ROOT/out/L.log" | head -1)" ] && [ ! -e "$ROOT/out/L.mark" ]; then
  ok 3a "lc tools [\"read\"] → 子代理工具 [\"read\"]；硬呼叫 bash 未執行"
else ng 3a "lc 子代理工具=$(jq -c 'select(.kind|startswith("sub")) | .tools|sort' "$ROOT/out/L.log" | head -1)；標記檔存在=$([ -e "$ROOT/out/L.mark" ] && echo y || echo n)"; fi

# ---------- 3b：內建 explorer 的 tools 限制生效 ----------
E_TOOLS=$(jq -c 'select(.kind|startswith("sub")) | .tools|sort' "$ROOT/out/E.log" | head -1)
E_TR=$(jq -r 'select(.kind=="sub-final") | .tool_results[]? | ((.is_error // false)|tostring)' "$ROOT/out/E.log" | head -1)
if [ "$E_TOOLS" = '["glob","grep","read"]' ] && [ ! -e "$ROOT/out/E.mark" ] && [ "$E_TR" = true ] && [[ "$(jq -c 'select(.kind|startswith("sub")) | .system' "$ROOT/out/E.log" | head -1)" == *"You are a code explorer"* ]]; then
  ok 3b "explorer → 子代理工具 $E_TOOLS；硬呼叫 bash 未執行、is_error=true"
else ng 3b "explorer 子代理工具=$E_TOOLS；標記檔存在=$([ -e "$ROOT/out/E.mark" ] && echo y || echo n)；is_error=$E_TR"; fi

# ---------- 3c：CC 名稱 Bash 接受，允許的 bash 實際執行（正向對照） ----------
P_TOOLS=$(jq -c 'select(.kind|startswith("sub")) | .tools|sort' "$ROOT/out/P.log" | head -1)
if [ "$P_TOOLS" = '["bash","read"]' ] && [ -e "$ROOT/out/P.mark" ]; then ok 3c "cc tools [Read,Bash] → 子代理工具 $P_TOOLS；bash 硬呼叫執行、標記檔已建立"
else ng 3c "cc 子代理工具=$P_TOOLS；標記檔存在=$([ -e "$ROOT/out/P.mark" ] && echo y || echo n)"; fi

# ---------- 3d：未設定 tools → 全部工具，bash 實際執行（正向對照） ----------
U_TOOLS=$(jq -c 'select(.kind|startswith("sub")) | .tools|sort' "$ROOT/out/U.log" | head -1)
if [[ "$U_TOOLS" == *'"bash"'* ]] && [[ "$U_TOOLS" == *'"write"'* ]] && [ -e "$ROOT/out/U.mark" ]; then ok 3d "未設定 tools → 子代理工具含 bash、write（共 $(jq -r 'length' <<<"$U_TOOLS") 個）；bash 硬呼叫執行、標記檔已建立"
else ng 3d "未設定 tools：子代理工具=$U_TOOLS；標記檔存在=$([ -e "$ROOT/out/U.mark" ] && echo y || echo n)"; fi

# ---------- 4：FR-035-04 子代理使用定義的 model ----------
if [ "$(jq -r 'select(.kind|startswith("sub")) | .model // ""' "$ROOT/out/R.log" | head -1)" = "moda-d084-m" ]; then ok 4 "reviewer 子代理請求 model=moda-d084-m（定義的 model）"
else ng 4 "reviewer 子代理請求 model=$(jq -r 'select(.kind|startswith("sub")) | (.model // "<無>")' "$ROOT/out/R.log" | head -1)（預期 moda-d084-m；注意：此項屬 FR-035-04 原文，PM Redo 範圍 1～4 未列 model）"; fi

# ---------- 5：AC-035-17 主會話後續請求的 tools 不變 ----------
R_MAIN1=$(jq -c 'select(.kind=="main") | .tools|sort' "$ROOT/out/R.log" | head -1)
R_MAINF=$(jq -c 'select(.kind=="main-final") | .tools|sort' "$ROOT/out/R.log" | head -1)
if [ -n "$R_MAIN1" ] && [ "$R_MAIN1" = "$R_MAINF" ] && [[ "$R_MAIN1" == *'"Agent"'* ]]; then ok 5 "主會話首次與最後請求 tools 相同（$(jq -r 'length' <<<"$R_MAIN1") 個，含 Agent）"
else ng 5 "主會話首次 tools=$R_MAIN1；最後 tools=$R_MAINF"; fi

info "子代理請求數：R=$(jq -r 'select(.kind|startswith("sub")) | .kind' "$ROOT/out/R.log" | grep -c .) L=$(jq -r 'select(.kind|startswith("sub")) | .kind' "$ROOT/out/L.log" | grep -c .) P=$(jq -r 'select(.kind|startswith("sub")) | .kind' "$ROOT/out/P.log" | grep -c .) U=$(jq -r 'select(.kind|startswith("sub")) | .kind' "$ROOT/out/U.log" | grep -c .) E=$(jq -r 'select(.kind|startswith("sub")) | .kind' "$ROOT/out/E.log" | grep -c .)"
exit $fail
