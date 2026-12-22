#!/usr/bin/env bash
# 驗收腳本 SA-110（REQ：/home/ubuntu/Workspace/oh-my-moda/oh-my-moda/docs/requirements/sa/REQ-091-goal.md）。用法：bash <本檔> <沙盒路徑> <執行檔名，例 ommd>
# 2026-12-20 改版（rc.6 重驗）：互動 /goal 以 `script` 起 pty（timeout --foreground）＋延遲送鍵驅動；
# 模型端為 127.0.0.1 stub（回應模式由檔案切換：ok／401／429／500，並記錄每個請求），假金鑰＝自管憑證情境，不需真實憑證。
# 需真實模型判斷的 AC-091-01／02／04 與 AC-091-05 以 herdr pane＋真實模型實操，證據在 docs/acceptance/SA-110.md，本腳本 SKIP。
# 所有寫入設定的動作在沙盒假 HOME 下。
set -u; SB=${1:?沙盒}; BIN=${2:-ommd}; cd "$SB" || exit 2; fail=0
ok()   { echo "PASS $1 $2"; }
ng()   { echo "FAIL $1 $2"; fail=1; }
skip() { echo "SKIP $1 $2"; }

ROOT="$SB/acc-sa110-script"; rm -rf "$ROOT"; mkdir -p "$ROOT/home" "$ROOT/proj" || exit 2
export HOME="$ROOT/home"; cd "$ROOT/proj" || exit 2
unset OMMD_API_KEY MODA_API_KEY OMMD_MODEL CLAUDE_CODE_GOAL_CHECKIN_MINUTES ANTHROPIC_API_KEY ANTHROPIC_AUTH_TOKEN ANTHROPIC_BASE_URL
# D-106 起模型請求預設最多重試 10 次（FR-168-16）。本腳本測的是 /goal 層的重試，不是請求層的重試：
# stub 的錯誤回應帶 x-should-retry: false（FR-168-19：請求層不重試），第 8 項的「POST 數＝1」才只反映 /goal 層。
# 只設 CLAUDE_CODE_MAX_RETRIES=1 不夠（仍會送 2 個請求），設它是為了標頭失效時不致久等。
export CLAUDE_CODE_MAX_RETRIES=1
UDIR="$HOME/.$(printf 'o%smd' m)"   # 使用者層設定目錄
MODE="$ROOT/mode"; LOG="$ROOT/stub.log"; echo ok > "$MODE"

cat > "$ROOT/stub.py" <<'PY'
import json, sys, http.server
PORTF, LOG, MODEF = sys.argv[1], sys.argv[2], sys.argv[3]
ERR = {"401": (401, "authentication_error", "invalid x-api-key"), "429": (429, "rate_limit_error", "rate limit exceeded"),
       "500": (500, "api_error", "stub internal server error")}
class H(http.server.BaseHTTPRequestHandler):
    def log_message(self, *a): pass
    def _send(self, code, obj):
        b = json.dumps(obj).encode(); self.send_response(code); self.send_header("content-type", "application/json")
        if code >= 400: self.send_header("x-should-retry", "false")
        self.send_header("content-length", str(len(b))); self.end_headers(); self.wfile.write(b)
    def do_GET(self):
        with open(LOG, "a") as f: f.write(f"GET {self.path}\n")
        self._send(200, {"data": [{"id": "stub-model", "type": "model", "display_name": "stub-model"}], "has_more": False})
    def do_POST(self):
        body = self.rfile.read(int(self.headers.get("content-length") or 0)); mode = open(MODEF).read().strip()
        with open(LOG, "a") as f: f.write(f"POST {self.path} mode={mode}\n")
        if mode in ERR:
            c, t, m = ERR[mode]; return self._send(c, {"type": "error", "error": {"type": t, "message": m}})
        req = json.loads(body or b"{}")
        if req.get("stream"):
            self.send_response(200); self.send_header("content-type", "text/event-stream"); self.end_headers()
            for e, d in [("message_start", {"type": "message_start", "message": {"id": "m", "type": "message", "role": "assistant", "model": "stub-model", "content": [], "stop_reason": None, "stop_sequence": None, "usage": {"input_tokens": 1, "output_tokens": 0}}}),
                         ("content_block_start", {"type": "content_block_start", "index": 0, "content_block": {"type": "text", "text": ""}}),
                         ("content_block_delta", {"type": "content_block_delta", "index": 0, "delta": {"type": "text_delta", "text": "STUB-OK"}}),
                         ("content_block_stop", {"type": "content_block_stop", "index": 0}),
                         ("message_delta", {"type": "message_delta", "delta": {"stop_reason": "end_turn", "stop_sequence": None}, "usage": {"output_tokens": 1}}),
                         ("message_stop", {"type": "message_stop"})]:
                self.wfile.write(f"event: {e}\ndata: {json.dumps(d)}\n\n".encode()); self.wfile.flush()
            self.close_connection = True
        else:
            self._send(200, {"id": "m", "type": "message", "role": "assistant", "model": "stub-model", "content": [{"type": "text", "text": "STUB-OK"}], "stop_reason": "end_turn", "stop_sequence": None, "usage": {"input_tokens": 1, "output_tokens": 1}})
s = http.server.ThreadingHTTPServer(("127.0.0.1", 0), H); open(PORTF, "w").write(str(s.server_address[1])); s.serve_forever()
PY
timeout 280 python3 -I "$ROOT/stub.py" "$ROOT/port" "$LOG" "$MODE" & SP=$!
trap 'kill $SP 2>/dev/null' EXIT
for _ in 1 2 3 4 5 6 7 8 9 10; do [ -s "$ROOT/port" ] && break; sleep 0.3; done
export OMMD_BASE_URL="http://127.0.0.1:$(cat "$ROOT/port")" OMMD_AUTH_TOKEN="qa-sa110-fake-key"

# 互動 session：$1＝輸出檔，其餘＝依序送出的輸入行（每行間隔 4 秒，最後送 /exit）；額外 ommd 參數放在 EXTRA
session() {
  local out=$1; shift
  { sleep 5; for l in "$@"; do printf '%s\r' "$l"; sleep 4; done; printf '/exit\r'; sleep 3; } \
    | timeout 90 script -qec "timeout --foreground 80 $BIN --model stub-model ${EXTRA:-}" /dev/null 2>&1 \
    | head -400 | sed 's/\x1b\[[0-9;?]*[a-zA-Z]//g' | tr -d '\r' > "$out"
}
posts() { grep -c '^POST' "$LOG"; }
show() { grep -vE '^\s*$|^\s+[0-9]\. |Suggestions|│|╭|╰|Type /help|^0\.8' "$1" | sed 's/^/      /' | head -40; }

# 3 AC-091-03：/goal（無參數）顯示條件、時長、回合數、token、最近理由；/goal clear 後再執行顯示 No goal set
echo "# AC-091-03（stub 429：回合失敗→goal 保留 active，供顯示與清除）"
echo 429 > "$MODE"; : > "$LOG"; O="$ROOT/ac03.txt"
session "$O" "/goal qa-sa110 condition A" "/goal" "/goal clear" "/goal"; show "$O"
if grep -q 'Goal: qa-sa110 condition A' "$O" && grep -q '^Elapsed: ' "$O" && grep -q '^Rounds: ' "$O" && grep -q '^Tokens: ' "$O" \
   && grep -q 'Goal cleared: qa-sa110 condition A' "$O" && grep -q 'No goal set' "$O"; then
  ok 3 "/goal 顯示條件/時長/回合/token；clear 後 No goal set（最近理由需評估器回合，見驗收檔 herdr 擷取）"
else ng 3 "/goal 顯示或清除不符"; fi

# 6 AC-091-06：--resume 恢復含 active goal 的 session → goal 仍 active
echo "# AC-091-06"
SID=$(python3 -I -c 'import uuid;print(uuid.uuid4())')
echo 429 > "$MODE"; O="$ROOT/ac06a.txt"; EXTRA="--session-id $SID" session "$O" "/goal qa-sa110 resume condition" "/goal"
A1=no; grep -q 'Status: Active' "$O" && A1=yes
O2="$ROOT/ac06b.txt"; EXTRA="--resume $SID" session "$O2" "/goal"; show "$O2"
R1=no; grep -q 'Goal: qa-sa110 resume condition' "$O2" && R1=yes
echo "    離開前 goal active=$A1；--resume $SID 後 /goal 顯示原 goal=$R1；載入訊息：$(grep -o "Session: $SID ([a-z]*)" "$O2" | head -1)"
if [ $A1 = yes ] && [ $R1 = yes ]; then ok 6 "resume 後 goal 仍 active"; else ng 6 "resume 後 goal 未還原"; fi

# 7 AC-091-07：disableAllHooks: true → /goal 回報不可用且不送任何評估請求
echo "# AC-091-07"
mkdir -p "$UDIR"; echo '{"disableAllHooks": true}' > "$UDIR/settings.json"
echo ok > "$MODE"; : > "$LOG"; O="$ROOT/ac07.txt"; session "$O" "/goal qa-sa110 condition B" "/goal"; show "$O"
N7=$(posts); echo "    stub POST 數=$N7（log：$(tr '\n' ';' < "$LOG")）"
rm -f "$UDIR/settings.json"
if grep -q '/goal is unavailable: disableAllHooks is set' "$O" && [ "$N7" -eq 0 ]; then ok 7 "不可用且 0 個請求"; else ng 7 "訊息或請求數不符"; fi

# 8 AC-091-08：CLAUDE_CODE_GOAL_CHECKIN_MINUTES=0 → 無自動重試（rate limit 直接暫停）；對照組：未設時 500 自動重試
echo "# AC-091-08"
echo 500 > "$MODE"; : > "$LOG"; O="$ROOT/ac08-base.txt"; session "$O" "/goal qa-sa110 condition C"; NB=$(posts)
RB=$(grep -c 'Retrying (' "$O"); echo "    對照（未設）500：POST=$NB、Retrying 行=$RB、$(grep -o 'Goal paused' "$O" | head -1)"
: > "$LOG"; O="$ROOT/ac08-zero500.txt"; CLAUDE_CODE_GOAL_CHECKIN_MINUTES=0 session "$O" "/goal qa-sa110 condition D" "/goal"; N0=$(posts); R0=$(grep -c 'Retrying (' "$O")
P0=no; grep -q 'Goal paused' "$O" && grep -q 'Status: Active' "$O" && P0=yes
echo "    =0 時 500：POST=$N0、Retrying 行=$R0、暫停且 goal 保留=$P0"
echo 429 > "$MODE"; : > "$LOG"; O="$ROOT/ac08-zero429.txt"; CLAUDE_CODE_GOAL_CHECKIN_MINUTES=0 session "$O" "/goal qa-sa110 condition E"; N9=$(posts)
P9=no; grep -q 'Goal paused: .*429' "$O" && P9=yes; echo "    =0 時 429：POST=$N9、直接暫停=$P9"
if [ "$RB" -ge 1 ] && [ "$N0" -eq 1 ] && [ "$R0" -eq 0 ] && [ $P0 = yes ] && [ "$N9" -eq 1 ] && [ $P9 = yes ]; then
  ok 8 "=0 停用自動重試、rate limit 直接暫停（check-in 部分見 AC-091-05）"; else ng 8 "重試／暫停行為不符"; fi

# 9 AC-091-09：auth 失敗（自管憑證）→ goal 自動清除，訊息含 Goal cleared after an unrecoverable error
echo "# AC-091-09"
echo 401 > "$MODE"; : > "$LOG"; O="$ROOT/ac09.txt"; session "$O" "/goal qa-sa110 condition F" "/goal"; show "$O"
if grep -q 'Goal cleared after an unrecoverable error' "$O" && grep -q 'No goal set' "$O"; then ok 9 "401 → goal 清除"; else ng 9 "401 未清除 goal"; fi

skip 1 "需真實模型完成任務與評估：herdr pane 實操，見驗收檔"
skip 2 "需真實模型評估 Impossible：herdr pane 實操，見驗收檔"
skip 4 "需真實模型連續 Not yet met 且無 tool use：herdr pane 實操，見驗收檔"
skip 5 "需背景 subagent 長時間執行：herdr pane 實操（CLAUDE_CODE_GOAL_CHECKIN_MINUTES=1），見驗收檔"
exit $fail
