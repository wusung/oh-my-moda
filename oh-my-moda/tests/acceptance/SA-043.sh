#!/usr/bin/env bash
# 驗收腳本 SA-043（REQ：/home/ubuntu/Workspace/oh-my-moda/oh-my-moda/docs/requirements/sa/REQ-043-permission-prompts.md，AC-043-01～08；PM 裁決 OQ-1＝B）。
# 用法：bash <本檔> <沙盒路徑> <執行檔名，例 ommd>
# 做法：127.0.0.1 Messages API stub（隨機假金鑰；OMMD_MODEL=qa-sa043）：最後一則 user 沒有 tool_result → 回 tool_use bash `touch probe.txt`（cwd 內，
#       預設模式需核准）；有 tool_result → 記錄該 tool_result（content／is_error）並回最終文字 SA043-FINAL。JSON 與 SSE 皆支援。
#       自寫 stdio MCP server `perm`（工具 approve），依 PERM_BEHAVIOR 回 allow（updatedInput＝原 input）或 deny（message＝PERM_MESSAGE），每次 tools/call 記一行。
#       每個情境用獨立 cwd；HOME＝沙盒假 HOME。約 30～60 秒。
. "$(dirname "${BASH_SOURCE[0]}")/ommd_tmp.bash"   # ommd 的暫存目錄放在本次沙盒，結束時刪除
set -u; SB=${1:?沙盒}; BIN=${2:-ommd}; cd "$SB" || exit 2; fail=0
ok()   { echo "PASS $1 $2"; }
ng()   { echo "FAIL $1 $2"; fail=1; }
skip() { echo "SKIP $1 $2"; }
command -v jq >/dev/null || { echo "需要 jq"; exit 2; }
for v in $(env | sed -n 's/^\(\(OMMD\|MODA\|ANTHROPIC\|CLAUDE_CODE\)_[A-Za-z0-9_]*\)=.*/\1/p'); do unset "$v"; done
export HOME="$SB/SA-043-home"; mkdir -p "$HOME"
ROOT="$SB/acc-sa043-$$"; mkdir -p "$ROOT/tools" || exit 2
export OMMD_API_KEY="sa043-$(head -c12 /dev/urandom | od -An -tx1 | tr -d ' \n')"
export OMMD_MODEL=qa-sa043

cat > "$ROOT/tools/stub.py" <<'PY'
import json, sys, http.server
PORTF, LOG = sys.argv[1], sys.argv[2]
def tool_results(msgs):
    out = []
    for m in msgs or []:
        if m.get("role") == "user" and isinstance(m.get("content"), list):
            out += [b for b in m["content"] if isinstance(b, dict) and b.get("type") == "tool_result"]
    return out
class H(http.server.BaseHTTPRequestHandler):
    def log_message(self, *a): pass
    def _json(self, obj):
        b = json.dumps(obj).encode()
        self.send_response(200); self.send_header("content-type", "application/json")
        self.send_header("content-length", str(len(b))); self.end_headers(); self.wfile.write(b)
    def do_GET(self): self._json({"data": [{"id": "qa-sa043", "type": "model", "display_name": "qa-sa043"}], "has_more": False})
    def do_POST(self):
        req = json.loads(self.rfile.read(int(self.headers.get("content-length") or 0)) or b"{}")
        trs = tool_results(req.get("messages"))
        with open(LOG, "a") as f:
            f.write(json.dumps({"path": self.path, "tool_results": trs}) + "\n")
        model = req.get("model", "qa-sa043")
        if trs:
            blocks = [{"type": "text", "text": "SA043-FINAL"}]; stop = "end_turn"
        else:
            blocks = [{"type": "tool_use", "id": "toolu_sa043", "name": "bash", "input": {"command": "touch probe.txt"}}]; stop = "tool_use"
        if not req.get("stream"):
            return self._json({"id": "msg_stub", "type": "message", "role": "assistant", "model": model, "content": blocks,
                               "stop_reason": stop, "stop_sequence": None, "usage": {"input_tokens": 1, "output_tokens": 1}})
        self.send_response(200); self.send_header("content-type", "text/event-stream"); self.end_headers()
        ev = [("message_start", {"type": "message_start", "message": {"id": "msg_stub", "type": "message", "role": "assistant", "model": model, "content": [], "stop_reason": None, "stop_sequence": None, "usage": {"input_tokens": 1, "output_tokens": 0}}})]
        for i, b in enumerate(blocks):
            if b["type"] == "text":
                ev += [("content_block_start", {"type": "content_block_start", "index": i, "content_block": {"type": "text", "text": ""}}),
                       ("content_block_delta", {"type": "content_block_delta", "index": i, "delta": {"type": "text_delta", "text": b["text"]}})]
            else:
                ev += [("content_block_start", {"type": "content_block_start", "index": i, "content_block": {"type": "tool_use", "id": b["id"], "name": b["name"], "input": {}}}),
                       ("content_block_delta", {"type": "content_block_delta", "index": i, "delta": {"type": "input_json_delta", "partial_json": json.dumps(b["input"])}})]
            ev.append(("content_block_stop", {"type": "content_block_stop", "index": i}))
        ev += [("message_delta", {"type": "message_delta", "delta": {"stop_reason": stop, "stop_sequence": None}, "usage": {"output_tokens": 1}}),
               ("message_stop", {"type": "message_stop"})]
        for e, d in ev:
            self.wfile.write(("event: %s\ndata: %s\n\n" % (e, json.dumps(d))).encode()); self.wfile.flush()
        self.close_connection = True
s = http.server.ThreadingHTTPServer(("127.0.0.1", 0), H); open(PORTF, "w").write(str(s.server_address[1])); s.serve_forever()
PY

# stdio MCP server（換行分隔 JSON-RPC）：工具 approve
cat > "$ROOT/tools/perm_mcp.py" <<'PY'
import json, os, sys
LOG = os.environ.get("PERM_LOG", "/dev/null"); BEH = os.environ.get("PERM_BEHAVIOR", "allow"); MSG = os.environ.get("PERM_MESSAGE", "PERM-DENY")
def send(o): sys.stdout.write(json.dumps(o) + "\n"); sys.stdout.flush()
for line in sys.stdin:
    line = line.strip()
    if not line: continue
    try: req = json.loads(line)
    except Exception: continue
    mid, meth = req.get("id"), req.get("method")
    if mid is None: continue
    if meth == "initialize":
        send({"jsonrpc": "2.0", "id": mid, "result": {"protocolVersion": req.get("params", {}).get("protocolVersion", "2024-11-05"),
              "capabilities": {"tools": {}}, "serverInfo": {"name": "perm", "version": "1"}}})
    elif meth == "tools/list":
        send({"jsonrpc": "2.0", "id": mid, "result": {"tools": [{"name": "approve", "description": "permission prompt tool",
              "inputSchema": {"type": "object", "properties": {"tool_name": {"type": "string"}, "input": {"type": "object"}, "tool_use_id": {"type": "string"}}}}]}})
    elif meth == "tools/call":
        p = req.get("params", {}); a = p.get("arguments", {})
        with open(LOG, "a") as f: f.write(json.dumps({"name": p.get("name"), "arguments": a}) + "\n")
        ans = {"behavior": "allow", "updatedInput": a.get("input", {})} if BEH == "allow" else {"behavior": "deny", "message": MSG}
        send({"jsonrpc": "2.0", "id": mid, "result": {"content": [{"type": "text", "text": json.dumps(ans)}]}})
    else:
        send({"jsonrpc": "2.0", "id": mid, "result": {}})
PY

LOG="$ROOT/req.log"; : > "$LOG"
timeout 300 python3 -I "$ROOT/tools/stub.py" "$ROOT/port" "$LOG" & SP=$!
trap 'kill $SP 2>/dev/null' EXIT
for _ in $(seq 1 20); do [ -s "$ROOT/port" ] && break; sleep 0.3; done
export OMMD_BASE_URL="http://127.0.0.1:$(cat "$ROOT/port")"
echo "  stub=$OMMD_BASE_URL；HOME=$HOME；$(timeout 20 "$BIN" --version </dev/null 2>&1 | head -1)"

# mkmcp <tag> <allow|deny>：寫 --mcp-config，印出路徑
mkmcp() { local f="$ROOT/$1.mcp.json"
  jq -n --arg py "$ROOT/tools/perm_mcp.py" --arg log "$ROOT/$1.perm.log" --arg beh "$2" \
    '{mcpServers:{perm:{command:"python3",args:["-I",$py],env:{PERM_LOG:$log,PERM_BEHAVIOR:$beh,PERM_MESSAGE:"SA043-PERM-DENY-X"}}}}' > "$f"; echo "$f"; }
# run <tag> [旗標…]：獨立 cwd 跑 `ommd -p "touch the probe file" 旗標`；設 RC／OUT／ERR／PROBE／TR（tool_result 內容）／TRERR（is_error）／PERMN（tools/call 次數）
run() { local tag=$1; shift; local d="$ROOT/$tag"; mkdir -p "$d"; local n0; n0=$(wc -l <"$LOG")
  (cd "$d" && timeout 60 "$BIN" -p "touch the probe file" "$@" </dev/null >"$ROOT/$tag.out" 2>"$ROOT/$tag.err"); RC=$?
  OUT=$(head -c 4000 "$ROOT/$tag.out"); ERR=$(head -c 4000 "$ROOT/$tag.err")
  PROBE=no; [ -e "$d/probe.txt" ] && PROBE=yes
  local trj; trj=$(tail -n +$((n0+1)) "$LOG" | jq -c '.tool_results[]?' | tail -1)
  TR=$(jq -r '.content|if type=="string" then . else ([.[]?|.text? // empty]|join("")) end' <<<"$trj" 2>/dev/null)
  TRERR=$(jq -r '.is_error // false' <<<"$trj" 2>/dev/null)
  PERMN=$(cat "$ROOT/$tag.perm.log" 2>/dev/null | wc -l)
  echo "  [$tag] 旗標：$*｜rc=$RC probe=$PROBE is_error=${TRERR:-無} perm tools/call=$PERMN｜tool_result：$(head -c 260 <<<"$TR" | tr '\n' ' ')｜stderr：$(grep -v '^\s*$' "$ROOT/$tag.err" | head -3 | cut -c1-200 | tr '\n' '|')｜stdout 末行：$(tail -1 "$ROOT/$tag.out" | cut -c1-80)"; }
dep() { grep -qi 'deprecat' "$ROOT/$1.err"; }

# ===== AC-043-01：bogus → exit 1、stderr 含 host 與 none =====
(cd "$ROOT" && timeout 30 "$BIN" -p x --permission-prompts bogus </dev/null >"$ROOT/bogus.out" 2>"$ROOT/bogus.err"); r1=$?
B1=$(head -5 "$ROOT/bogus.err")
echo "  [bogus] rc=$r1 stderr：$B1"
if [ "$r1" = 1 ] && grep -qw host <<<"$B1" && grep -qw none <<<"$B1"; then ok AC-043-01 "--permission-prompts bogus：exit 1，stderr「$B1」"
else ng AC-043-01 "--permission-prompts bogus：rc=$r1 stderr「$B1」"; fi

# ===== AC-043-02：none → 檔案未建立、tool_result is_error 且含 denied automatically、exit 0 =====
run none --permission-prompts none
if [ $PROBE = no ] && [ "$TRERR" = true ] && grep -q 'denied automatically' <<<"$TR" && [ $RC = 0 ] && ! dep none; then
  ok AC-043-02 "none：probe.txt 未建立、tool_result is_error=true 含「denied automatically」、exit 0、無 deprecation"
else ng AC-043-02 "none：probe=$PROBE is_error=$TRERR rc=$RC deprecation=$(dep none && echo 有 || echo 無)"; fi

# ===== AC-043-03：none + bypassPermissions → 執行 =====
run nonebypass --permission-prompts none --permission-mode bypassPermissions
if [ $PROBE = yes ] && [ $RC = 0 ]; then ok AC-043-03 "none＋--permission-mode bypassPermissions：probe.txt 已建立、exit 0"
else ng AC-043-03 "none＋bypassPermissions：probe=$PROBE rc=$RC"; fi

# ===== AC-043-04：-p 預設 host、無 handler → 被拒，tool_result 含 needs approval =====
run default
D_PROBE=$PROBE; D_TR=$TR; D_ERR=$TRERR; D_RC=$RC
run host --permission-prompts host
if [ $D_PROBE = no ] && grep -qi 'needs approval' <<<"$D_TR" && [ "$D_RC" = 0 ] && [ $PROBE = no ] && grep -qi 'needs approval' <<<"$TR" && ! dep default && ! dep host; then
  ok AC-043-04 "預設（無旗標）與明寫 host、無 handler：probe.txt 未建立，tool_result 含「needs approval」（is_error=$D_ERR），exit 0，無 deprecation"
else ng AC-043-04 "預設：probe=$D_PROBE rc=$D_RC tool_result 含 needs approval=$(grep -qi 'needs approval' <<<"$D_TR" && echo 是 || echo 否)；host：probe=$PROBE"; fi

# ===== AC-043-05：--permission-prompt-tool mcp__perm__approve：allow 執行且 stub 收到 tools/call；deny＋message X → tool_result 為 X =====
run ptallow --permission-prompt-tool mcp__perm__approve --mcp-config "$(mkmcp ptallow allow)"
A_PROBE=$PROBE; A_N=$PERMN; A_CALL=$(head -1 "$ROOT/ptallow.perm.log" 2>/dev/null | cut -c1-200)
echo "    ptallow 第 1 次 tools/call：$A_CALL"
run ptdeny --permission-prompt-tool mcp__perm__approve --mcp-config "$(mkmcp ptdeny deny)"
if [ $A_PROBE = yes ] && [ "$A_N" -ge 1 ] && grep -q '"name": "approve"' "$ROOT/ptallow.perm.log" && [ $PROBE = no ] && [ "$PERMN" -ge 1 ] && [ "$(printf '%s' "$TR" | tr -d '\n')" = "SA043-PERM-DENY-X" ]; then
  ok AC-043-05 "prompt tool allow：probe.txt 已建立、perm 收到 $A_N 次 tools/call（approve）；deny：未建立、tool_result 原樣為「$TR」"
else ng AC-043-05 "allow：probe=$A_PROBE tools/call=$A_N；deny：probe=$PROBE tools/call=$PERMN tool_result=「$(head -c 200 <<<"$TR")」"; fi

# ===== AC-043-06：none + --permission-prompt-tool → 被拒、tools/call 0 次 =====
run noneppt --permission-prompts none --permission-prompt-tool mcp__perm__approve --mcp-config "$(mkmcp noneppt allow)"
if [ $PROBE = no ] && [ "$PERMN" = 0 ] && grep -q 'denied automatically' <<<"$TR"; then ok AC-043-06 "none＋prompt tool（allow）：probe.txt 未建立、perm 收到 0 次 tools/call、tool_result 為 none 的自動拒絕訊息"
else ng AC-043-06 "none＋prompt tool：probe=$PROBE tools/call=$PERMN"; fi

# ===== AC-043-07：--help PERMISSIONS 段不再出現 deny ~ CC dontAsk =====
H=$(cd "$ROOT" && timeout 30 "$BIN" --help </dev/null 2>&1 | head -400)
HP=$(sed -n '/^PERMISSIONS/,/^[A-Z][A-Z ]*$/p' <<<"$H" | head -60)
echo "  [help] PERMISSIONS 段 $(wc -l <<<"$HP") 行；含「deny ~ CC dontAsk」=$(grep -c 'deny ~ CC dontAsk' <<<"$H")；含「auto ~ CC bypassPermissions」=$(grep -c 'auto ~ CC bypassPermissions' <<<"$H")；首行：$(head -1 <<<"$HP")"
if grep -q '^PERMISSIONS' <<<"$H" && ! grep -q 'deny ~ CC dontAsk' <<<"$H"; then ok AC-043-07 "--help 有 PERMISSIONS 段，全文不含「deny ~ CC dontAsk」"
else ng AC-043-07 "--help PERMISSIONS 段缺或仍含 deny ~ CC dontAsk"; fi

# ===== AC-043-08：舊值別名（OQ-1＝B）=====
run aliasdeny --permission-prompts deny
DN_OK=0; [ $PROBE = no ] && grep -q 'denied automatically' <<<"$TR" && [ $RC = 0 ] && dep aliasdeny && grep -qw none "$ROOT/aliasdeny.err" && DN_OK=1
run aliasuser --permission-prompts user
US_OK=0; [ $PROBE = no ] && grep -qi 'needs approval' <<<"$TR" && [ $RC = 0 ] && dep aliasuser && grep -qw host "$ROOT/aliasuser.err" && US_OK=1
run aliasauto --permission-prompts auto
AU_OK=0; [ $PROBE = yes ] && [ $RC = 0 ] && dep aliasauto && grep -q -- '--permission-mode bypassPermissions' "$ROOT/aliasauto.err" && AU_OK=1
for t in aliasdeny aliasuser aliasauto; do echo "    $t deprecation 行：$(grep -i deprecat "$ROOT/$t.err" | head -2 | cut -c1-220 | tr '\n' '|')（共 $(grep -ci deprecat "$ROOT/$t.err") 行）"; done
if [ $DN_OK = 1 ] && [ $US_OK = 1 ] && [ $AU_OK = 1 ]; then
  ok AC-043-08 "deny＝none（拒絕、denied automatically）、user＝host（拒絕、needs approval）、auto＝自動核准（probe 建立）；三者 exit 0，stderr 各印 deprecation 並含替代寫法 none／host／--permission-mode bypassPermissions"
else ng AC-043-08 "deny=$DN_OK user=$US_OK auto=$AU_OK"; fi

echo "  產物：$ROOT"
exit $fail
