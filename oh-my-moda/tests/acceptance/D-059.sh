#!/usr/bin/env bash
# 驗收腳本 D-059（defect，無 REQ；依據：/home/ubuntu/Workspace/oh-my-moda/oh-my-moda/docs/requirements/backlog.md D-059 列＋/home/ubuntu/Workspace/oh-my-moda/handoff/RC10-accept-qa.md 項目 1）。
# 用法：bash <本檔> <沙盒路徑> <執行檔名，例 ommd>
# 模型請求只打 127.0.0.1 stub＋隨機假金鑰（不需 moda_env.py、不讀金鑰檔）；stub 依對話中 assistant 訊息數依序回 EnterPlanMode → ExitPlanMode(plan) → 文字。
# 隔離 HOME（INCIDENT-claude-json-purge）：HOME=$SB/D-059-home；不碰真實 ~/.claude*、~/.moda、~/.ommd。約 20 秒。
set -u; SB=${1:?沙盒}; BIN=${2:-ommd}; cd "$SB" || exit 2; fail=0
ok()   { echo "PASS $1 $2"; }
ng()   { echo "FAIL $1 $2"; fail=1; }
skip() { echo "SKIP $1 $2"; }
command -v jq >/dev/null || { echo "需要 jq"; exit 2; }

unset $(env | grep -oE '^(OMMD|MODA|ANTHROPIC)_[A-Z0-9_]*') 2>/dev/null
export OMMD_MODEL=moda   # D-064 起未設模型不送請求；值＝stub /v1/models 回的 id
ROOT="$SB/acc-d059"; rm -rf "$ROOT" "$SB/D-059-home"; mkdir -p "$ROOT/proj" || exit 2
export HOME="$SB/D-059-home"; mkdir -p "$HOME"
TK="d059-test-$(head -c6 /dev/urandom | od -An -tx1 | tr -d ' \n')"
MARK="D059-PLAN-MARKER-$(head -c4 /dev/urandom | od -An -tx1 | tr -d ' \n')"
# 沙盒 settings：不設 plansDirectory（只放空物件，確保未設定）
mkdir -p "$HOME/.ommd"; echo '{}' > "$HOME/.ommd/settings.json"

cat > "$ROOT/stub.py" <<'PY'
import json, os, sys, http.server
K, MARK = os.environ["STUB_KEY"], os.environ["STUB_MARK"]; PORTF, LOG = sys.argv[1], sys.argv[2]
TURNS = [("tool", "EnterPlanMode", {}),
         ("tool", "ExitPlanMode", {"plan": "# Plan\n\n1. step one " + MARK + "\n2. step two\n"}),
         ("text", "D059-DONE", None)]
class H(http.server.BaseHTTPRequestHandler):
    def log_message(self, *a): pass
    def do_GET(self):
        b = json.dumps({"data": [{"id": "moda", "type": "model"}]}).encode()
        self.send_response(200); self.send_header("content-length", str(len(b))); self.end_headers(); self.wfile.write(b)
    def do_POST(self):
        req = json.loads(self.rfile.read(int(self.headers.get("content-length") or 0)) or b"{}")
        key_ok = self.headers.get("x-api-key") == K or self.headers.get("authorization") == "Bearer " + K
        n = sum(1 for m in req.get("messages", []) if m.get("role") == "assistant")
        last = req.get("messages", [{}])[-1].get("content")
        tr = [c for c in last if isinstance(c, dict) and c.get("type") == "tool_result"] if isinstance(last, list) else []
        kind, name, inp = TURNS[min(n, len(TURNS) - 1)]
        with open(LOG, "a") as f:
            f.write(json.dumps({"key": "ok" if key_ok else "bad", "stream": req.get("stream"), "n_assistant": n,
                                "reply": name, "last_tool_result": tr}, ensure_ascii=False) + "\n")
        if not key_ok:
            self.send_response(401); self.send_header("content-length", "0"); self.end_headers(); return
        blk = {"type": "tool_use", "id": "toolu_d059_%d" % n, "name": name, "input": {}} if kind == "tool" else {"type": "text", "text": ""}
        m = {"id": "msg_%d" % n, "type": "message", "role": "assistant", "model": req.get("model"), "content": [], "stop_reason": None, "stop_sequence": None, "usage": {"input_tokens": 1, "output_tokens": 0}}
        stop = "tool_use" if kind == "tool" else "end_turn"
        if req.get("stream"):
            delta = {"type": "input_json_delta", "partial_json": json.dumps(inp)} if kind == "tool" else {"type": "text_delta", "text": name}
            self.send_response(200); self.send_header("content-type", "text/event-stream"); self.end_headers()
            for e, d in [("message_start", {"type": "message_start", "message": m}),
                         ("content_block_start", {"type": "content_block_start", "index": 0, "content_block": blk}),
                         ("content_block_delta", {"type": "content_block_delta", "index": 0, "delta": delta}),
                         ("content_block_stop", {"type": "content_block_stop", "index": 0}),
                         ("message_delta", {"type": "message_delta", "delta": {"stop_reason": stop, "stop_sequence": None}, "usage": {"output_tokens": 1}}),
                         ("message_stop", {"type": "message_stop"})]:
                self.wfile.write(f"event: {e}\ndata: {json.dumps(d)}\n\n".encode()); self.wfile.flush()
            self.close_connection = True
        else:
            if kind == "tool": blk["input"] = inp
            else: blk["text"] = name
            m["content"] = [blk]; m["stop_reason"] = stop
            b = json.dumps(m).encode()
            self.send_response(200); self.send_header("content-type", "application/json"); self.send_header("content-length", str(len(b))); self.end_headers(); self.wfile.write(b)
s = http.server.ThreadingHTTPServer(("127.0.0.1", 0), H); open(PORTF, "w").write(str(s.server_address[1])); s.serve_forever()
PY
STUB_KEY="$TK" STUB_MARK="$MARK" timeout 120 python3 -I "$ROOT/stub.py" "$ROOT/port" "$ROOT/stub.log" & SP=$!
trap 'kill $SP 2>/dev/null' EXIT
for _ in $(seq 20); do [ -s "$ROOT/port" ] && break; sleep 0.3; done
export OMMD_BASE_URL="http://127.0.0.1:$(cat "$ROOT/port")" OMMD_API_KEY="$TK"
echo "  stub=$OMMD_BASE_URL；HOME=$HOME；$(timeout 20 "$BIN" --version </dev/null 2>&1 | head -1)"

# 執行：-p，允許工具（--permission-prompts auto；-p 預設拒絕工具呼叫）
cd "$ROOT/proj" || exit 2
timeout 60 "$BIN" -p --permission-mode bypassPermissions --max-turns 6 "Make a plan for D-059 and submit it." </dev/null 2>&1 | head -200 > "$ROOT/out.txt"; rc=${PIPESTATUS[0]}
cd "$SB" || exit 2
echo "  ommd rc=$rc；輸出：$(head -c 300 "$ROOT/out.txt" | tr '\n' ' ')"
echo "  stub 紀錄："; jq -c '{key,stream,n_assistant,reply,tr:[.last_tool_result[]?|{is_error,c:(.content|tostring|.[0:160])}]}' "$ROOT/stub.log" | sed 's/^/    /'

# 0 前提：stub 依序收到三回合（EnterPlanMode、ExitPlanMode 的 tool_result 都回到模型）
calls=$(jq -r '.reply' "$ROOT/stub.log" | paste -sd,)
if grep -q 'EnterPlanMode,ExitPlanMode,D059-DONE' <<<"$calls"; then ok 0 "stub 依序回 EnterPlanMode→ExitPlanMode→文字（$calls）"
else ng 0 "stub 回合序列不完整：$calls"; fi

# 1 未設 plansDirectory → 計畫檔落在 $HOME/.moda/plans/ 下，內容含 plan 標記
echo "  find \$HOME/.moda/plans："; find "$HOME/.moda/plans" -type f 2>/dev/null | sed 's/^/    /'
pf=$(grep -rl "$MARK" "$HOME/.moda/plans" 2>/dev/null | head -1)
if [ -n "$pf" ]; then ok 1 "計畫檔在 \$HOME/.moda/plans：${pf#$HOME/}（含 plan 標記）"
else ng 1 "\$HOME/.moda/plans 下找不到含標記的計畫檔"; echo "  全 HOME 搜尋含標記檔："; grep -rl "$MARK" "$HOME" "$ROOT/proj" 2>/dev/null | sed 's/^/    /'; fi

# 2 cwd 下不得產生 `~` 目錄（ls -la <cwd> 為證）
echo "  ls -la <cwd>："; ls -la "$ROOT/proj" | sed 's/^/    /'
if [ ! -e "$ROOT/proj/~" ] && [ -z "$(grep -rl "$MARK" "$ROOT/proj" 2>/dev/null)" ]; then ok 2 "cwd 下無 \`~\` 目錄、無計畫檔"
else ng 2 "cwd 下出現 \`~\` 或計畫檔：$(find "$ROOT/proj" -mindepth 1 | head -5 | paste -sd' ')"; fi

exit $fail
