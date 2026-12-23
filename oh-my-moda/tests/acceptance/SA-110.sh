#!/usr/bin/env bash
# 驗收腳本 SA-110（REQ：/home/ubuntu/Workspace/oh-my-moda/oh-my-moda/docs/requirements/sa/REQ-091-goal.md）。用法：bash <本檔> <沙盒路徑> <執行檔名，例 ommd>
# 2026-12-20 改版（rc.6 重驗）：互動 /goal 以 `script` 起 pty（timeout --foreground）＋延遲送鍵驅動；
# 模型端為 127.0.0.1 stub（回應模式由檔案切換：ok／401／429／500，並記錄每個請求），假金鑰＝自管憑證情境，不需真實憑證。
# 2026-12-22 改版（v0.8.0-rc.16 重驗）：#1／#2／#4 與 transcript 檔、resume 後達成、輸入不遺失，改以 stub 評估器（判語逐行取自檔案）
#   驗證迴圈行為，各情境用自己的 HOME 與 stub 平行跑。真實模型的判斷品質不在本腳本範圍，前次證據在 docs/acceptance/SA-110.md。
#   #5 依賴 SA-191（背景工作），本腳本 SKIP。
# 所有寫入設定的動作在沙盒假 HOME 下。
. "$(dirname "${BASH_SOURCE[0]}")/ommd_tmp.bash"   # ommd 的暫存目錄放在本次沙盒，結束時刪除
set -u; SB=${1:?沙盒}; BIN=${2:-ommd}; cd "$SB" || exit 2; fail=0
export OMMD_TRUST_WORKSPACE=1   # D-114：視同已信任測試資料夾，不出現信任對話框；沒有 D-114 的版本會忽略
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

cat > "$ROOT/stub.py" <<'PY'
import json, sys, time, http.server
PORTF, LOG, MODEF, VERDF, DELAY = sys.argv[1], sys.argv[2], sys.argv[3], sys.argv[4], float(sys.argv[5])
def last_text(req):
    c = (req.get("messages") or [{}])[-1].get("content")
    return c if isinstance(c, str) else " ".join(b.get("text", "") for b in (c or []) if isinstance(b, dict))
def next_verdict():   # 逐行取用，最後一行重複使用
    v = [l for l in open(VERDF, encoding="utf-8").read().split("\n") if l] or ["Not yet met：stub"]
    if len(v) > 1: open(VERDF, "w", encoding="utf-8").write("\n".join(v[1:]))
    return v[0]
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
        req = json.loads(body or b"{}"); prompt = last_text(req); ev = "你是 Goal 完成條件評估器" in prompt
        with open(LOG, "a") as f: f.write(f"POST {self.path} mode={mode} " + ("eval" if ev else "main " + prompt[-120:].replace("\n", " ")) + "\n")
        if mode in ERR:
            c, t, m = ERR[mode]; return self._send(c, {"type": "error", "error": {"type": t, "message": m}})
        text = next_verdict() if ev else "STUB-OK"
        if not ev: time.sleep(DELAY)
        if req.get("stream"):
            self.send_response(200); self.send_header("content-type", "text/event-stream"); self.end_headers()
            for e, d in [("message_start", {"type": "message_start", "message": {"id": "m", "type": "message", "role": "assistant", "model": "stub-model", "content": [], "stop_reason": None, "stop_sequence": None, "usage": {"input_tokens": 1, "output_tokens": 0}}}),
                         ("content_block_start", {"type": "content_block_start", "index": 0, "content_block": {"type": "text", "text": ""}}),
                         ("content_block_delta", {"type": "content_block_delta", "index": 0, "delta": {"type": "text_delta", "text": text}}),
                         ("content_block_stop", {"type": "content_block_stop", "index": 0}),
                         ("message_delta", {"type": "message_delta", "delta": {"stop_reason": "end_turn", "stop_sequence": None}, "usage": {"output_tokens": 1}}),
                         ("message_stop", {"type": "message_stop"})]:
                self.wfile.write(f"event: {e}\ndata: {json.dumps(d)}\n\n".encode()); self.wfile.flush()
            self.close_connection = True
        else:
            self._send(200, {"id": "m", "type": "message", "role": "assistant", "model": "stub-model", "content": [{"type": "text", "text": text}], "stop_reason": "end_turn", "stop_sequence": None, "usage": {"input_tokens": 1, "output_tokens": 1}})
s = http.server.ThreadingHTTPServer(("127.0.0.1", 0), H); open(PORTF, "w").write(str(s.server_address[1])); s.serve_forever()
PY
start_stub() {  # start_stub <目錄> <主回合延遲秒>：在該目錄起 stub，設定 MODE／LOG／VERD／SP 與 OMMD_BASE_URL
  mkdir -p "$1"; MODE="$1/mode"; LOG="$1/stub.log"; VERD="$1/verdicts"; echo ok > "$MODE"; : > "$LOG"; : > "$VERD"
  timeout 280 python3 -I "$ROOT/stub.py" "$1/port" "$LOG" "$MODE" "$VERD" "$2" & SP=$!
  for _ in $(seq 1 30); do [ -s "$1/port" ] && break; sleep 0.3; done
  export OMMD_BASE_URL="http://127.0.0.1:$(cat "$1/port")"
}
export OMMD_AUTH_TOKEN="qa-sa110-fake-key" OMMD_MODEL=stub-model

# 互動 session：$1＝輸出檔，其餘＝依序送出的輸入行（每行間隔 4 秒，最後送 /exit）；額外 ommd 參數放在 EXTRA
session() {
  local out=$1; shift
  { sleep 5; for l in "$@"; do printf '%s\r' "$l"; sleep 4; done; printf '/exit\r'; sleep 3; } \
    | timeout 90 script -qec "timeout --foreground 80 $BIN --model stub-model ${EXTRA:-}" /dev/null 2>&1 \
    | head -400 | sed 's/\x1b\[[0-9;?]*[a-zA-Z]//g' | tr -d '\r' > "$out"
}
# 同 session，但每行前的等待秒數自訂：steps <輸出檔> <秒> <行> [<秒> <行>…]；最後等 3 秒送 /exit
steps() {
  local out=$1; shift
  { sleep 4; while [ $# -gt 1 ]; do sleep "$1"; printf '%s\r' "$2"; shift 2; done; sleep 3; printf '/exit\r'; sleep 3; } \
    | timeout 90 script -qec "timeout --foreground 80 $BIN --model stub-model ${EXTRA:-}" /dev/null 2>&1 \
    | head -400 | sed 's/\x1b\[[0-9;?]*[a-zA-Z]//g' | tr -d '\r' > "$out"
}
newid() { python3 -I -c 'import uuid;print(uuid.uuid4())'; }
events() { f=$(find "$HOME" -name "$1.messages.jsonl" | head -1); [ -n "$f" ] && jq -r 'select(.type=="goal") | .event' "$f" | paste -sd, -; }   # transcript 檔中的 goal 事件
goalrec() { f=$(find "$HOME" -name "$1.messages.jsonl" | head -1); jq -c "select(.type==\"goal\" and .event==\"$2\") | {event,condition,reason}" "$f" | tail -1; }

posts() { grep -c '^POST' "$LOG"; }
show() { grep -vE '^\s*$|^\s+[0-9]\. |Suggestions|│|╭|╰|Type /help|^0\.8' "$1" | sed 's/^/      /' | head -40; }

# 平行情境：各自的 HOME 與 stub，輸出收在 $ROOT/<名>.res，最後依序印出
g1() {  # AC-091-01＋transcript：Not yet met → Met
  printf 'Not yet met：還差一步\nMet：已完成\n' > "$VERD"; local id; id=$(newid); O="$D/o.txt"
  EXTRA="--session-id $id" steps "$O" 0 "/goal qa-sa110 g1" 7 "/goal"; show "$O"; E=$(events "$id")
  local tail_active; tail_active=$(sed -n '/Goal achieved/,$p' "$O" | grep -c '◎ /goal active')
  echo "    transcript goal 事件：$E；achieved 記錄：$(goalrec "$id" achieved)；達成後狀態列仍有 goal 的行數=$tail_active；主回合 $(grep -c ' main ' "$LOG") 次"
  if grep -q 'Goal achieved: qa-sa110 g1' "$O" && [ "$E" = set,not_yet_met,achieved ] && [ "$tail_active" -eq 0 ] && grep -q 'main qa-sa110 g1\|main .*qa-sa110 g1' "$LOG"; then
    ok 1 "立即開始回合；Not yet met 後自動續行，Met 後 Goal achieved、狀態列 goal 消失；transcript 檔有 $E"
  else ng 1 "達成流程或 transcript 不符（事件：${E:-無}）"; fi; }
g2() {  # AC-091-02＋transcript failed
  echo 'Impossible：條件互相矛盾' > "$VERD"; local id; id=$(newid); O="$D/o.txt"
  EXTRA="--session-id $id" steps "$O" 0 "/goal qa-sa110 g2" 5 "/goal"; show "$O"; E=$(events "$id")
  echo "    transcript goal 事件：$E；failed 記錄：$(goalrec "$id" failed)"
  if grep -q 'Goal failed (impossible): qa-sa110 g2' "$O" && ! grep -q 'Status: Active' "$O" && [ "$E" = set,failed ] && goalrec "$id" failed | grep -q '條件互相矛盾'; then
    ok 2 "Impossible → goal 結束，transcript 記錄 failed＋理由"
  else ng 2 "Impossible 流程或 transcript 不符（事件：${E:-無}）"; fi; }
g4() {  # AC-091-04＋/goal clear 的 transcript 事件
  echo 'Not yet met：還沒' > "$VERD"; local id; id=$(newid); O="$D/o.txt"
  EXTRA="--session-id $id" steps "$O" 0 "/goal qa-sa110 g4" 8 "/goal" 3 "/goal clear"; show "$O"; E=$(events "$id")
  echo "    transcript goal 事件：$E；主回合 $(grep -c ' main ' "$LOG") 次、評估 $(grep -c ' eval' "$LOG") 次"
  if grep -q 'Warning: /goal stopped after 3 consecutive rounds without tool use' "$O" && grep -q 'Status: Active' "$O" && grep -q 'Last reason: 還沒' "$O"; then
    ok 4 "連續 Not yet met 且無 tool use → 停止並警告，goal 仍 active；/goal 顯示最近理由"
  else ng 4 "卡死保護不符"; fi
  case $E in set,*,cleared) ok 4t "transcript 檔記錄 /goal clear：$E" ;; *) ng 4t "transcript 檔缺 set 或 cleared（事件：${E:-無}）" ;; esac; }
g6() {  # AC-091-06：resume 後 active、計時歸零；之後達成 → transcript 記錄 achieved
  echo 429 > "$MODE"; local id; id=$(newid); O="$D/a.txt"
  EXTRA="--session-id $id" steps "$O" 0 "/goal qa-sa110 g6" 10 "/goal"; T1=$(sed -n 's/^ *Elapsed: \([0-9]*\)s.*/\1/p' "$O" | tail -1)
  echo ok > "$MODE"; echo 'Met：resume 後完成' > "$VERD"; O2="$D/b.txt"
  EXTRA="--resume $id" steps "$O2" 0 "/goal" 2 "繼續" 3 "/goal"; show "$O2"; E=$(events "$id"); T2=$(sed -n 's/^ *Elapsed: \([0-9]*\)s.*/\1/p' "$O2" | head -1)
  echo "    離開前 Elapsed=${T1:-無}s；resume 後 Elapsed=${T2:-無}s；transcript goal 事件：$E"
  if grep -q 'Status: Active' "$O2" && [ "${T1:-0}" -ge 8 ] && [ "${T2:-99}" -lt "${T1:-0}" ] && [ "${T2:-99}" -le 6 ] && grep -q 'Goal achieved: qa-sa110 g6' "$O2" && [ "$E" = set,achieved ]; then
    ok 6b "resume 後 goal active、計時歸零（${T1}s → ${T2}s）；下一個 prompt 後達成，transcript 記錄 achieved"
  else ng 6b "resume 後計時或達成紀錄不符（事件：${E:-無}）"; fi; }
# PM 2026-12-20 Redo 範圍 3：goal 迴圈執行中的輸入排隊，不得遺失，迴圈結束後依序處理（主回合各延遲 3 秒）
g10() {  # 兩行一般文字：內容都要送到模型，順序不變
  printf 'Not yet met：還差一步\nMet：已完成\n' > "$VERD"; O="$D/o.txt"; local id; id=$(newid)
  EXTRA="--session-id $id" steps "$O" 0 "/goal qa-sa110 g10" 1 "QUEUED-ONE" 1 "QUEUED-TWO" 14 ""; show "$O"
  Q=$(jq -r 'select(.type=="user") | .text' "$(find "$HOME" -name "$id.messages.jsonl")" | grep -o 'QUEUED-[A-Z]*' | paste -sd, -)
  N=$(jq -r 'select(.type=="user") | .text | select(contains("QUEUED"))|1' "$(find "$HOME" -name "$id.messages.jsonl")" | wc -l)
  echo "    transcript 使用者輸入：$Q（分成 $N 則訊息）"
  if [ "$Q" = QUEUED-ONE,QUEUED-TWO ]; then ok 10 "迴圈執行中輸入的兩行都保留且順序不變（合計 $N 則訊息）"
  else ng 10 "輸入遺失或順序不符：${Q:-無}"; fi; }
g11() {  # 前次缺陷的原情境：迴圈中輸入 /goal stop、/goal 兩行，第二行也要當指令執行
  printf 'Not yet met：還差一步\nMet：已完成\n' > "$VERD"; O="$D/o.txt"
  EXTRA="" steps "$O" 0 "/goal qa-sa110 g11" 1 "/goal stop" 1 "/goal" 8 ""; show "$O"
  T=$(sed -n '/Goal achieved/,$p' "$O"); echo "    迴圈結束後的輸出：$(grep -vE '^\s*$|─|esc to' <<<"$T" | tr '\n' '|' | cut -c1-300)"
  if grep -q 'Goal cleared: qa-sa110 g11' <<<"$T" && grep -q 'No goal set' <<<"$T" && ! grep -q 'main .*/goal stop' "$LOG"; then ok 11 "兩行指令依序執行（/goal stop → Goal cleared；/goal → No goal set）"
  else ng 11 "第二行 /goal 沒有當成指令執行，或被併入前一行"; fi; }
g12() {  # 一般文字後接斜線指令：第二行要當指令執行，不可併進送給模型的訊息
  printf 'Not yet met：還差一步\nMet：已完成\n' > "$VERD"; O="$D/o.txt"
  EXTRA="" steps "$O" 0 "/goal qa-sa110 g12" 1 "QUEUED-TEXT" 1 "/goal" 14 ""; show "$O"
  T=$(sed -n '/Goal achieved/,$p' "$O"); echo "    送給模型的訊息結尾：$(grep 'main .*QUEUED-TEXT' "$LOG" | tail -1 | grep -o 'QUEUED-TEXT.*')"
  if grep -q 'Status: Met' <<<"$T" && ! grep -q 'main .*QUEUED-TEXT /goal' "$LOG"; then ok 12 "文字送模型、/goal 當指令執行"
  else ng 12 "/goal 被併入前一行文字送給模型，沒有執行"; fi; }
h3() {
# 3 AC-091-03：/goal（無參數）顯示條件、時長、回合數、token、最近理由；/goal clear 後再執行顯示 No goal set
echo "# AC-091-03（stub 429：回合失敗→goal 保留 active，供顯示與清除）"
echo 429 > "$MODE"; : > "$LOG"; O="$ROOT/ac03.txt"
session "$O" "/goal qa-sa110 condition A" "/goal" "/goal clear" "/goal"; show "$O"
if grep -q 'Goal: qa-sa110 condition A' "$O" && grep -q '^Elapsed: ' "$O" && grep -q '^Rounds: ' "$O" && grep -q '^Tokens: ' "$O" \
   && grep -q 'Goal cleared: qa-sa110 condition A' "$O" && grep -q 'No goal set' "$O"; then
  ok 3 "/goal 顯示條件/時長/回合/token；clear 後 No goal set（最近理由需評估器回合，見驗收檔 herdr 擷取）"
else ng 3 "/goal 顯示或清除不符"; fi
}
h6() {
# 6 AC-091-06：--resume 恢復含 active goal 的 session → goal 仍 active
echo "# AC-091-06"
SID=$(python3 -I -c 'import uuid;print(uuid.uuid4())')
echo 429 > "$MODE"; O="$ROOT/ac06a.txt"; EXTRA="--session-id $SID" session "$O" "/goal qa-sa110 resume condition" "/goal"
A1=no; grep -q 'Status: Active' "$O" && A1=yes
O2="$ROOT/ac06b.txt"; EXTRA="--resume $SID" session "$O2" "/goal"; show "$O2"
R1=no; grep -q 'Goal: qa-sa110 resume condition' "$O2" && R1=yes
echo "    離開前 goal active=$A1；--resume $SID 後 /goal 顯示原 goal=$R1；載入訊息：$(grep -o "Session: $SID ([a-z]*)" "$O2" | head -1)"
if [ $A1 = yes ] && [ $R1 = yes ]; then ok 6 "resume 後 goal 仍 active"; else ng 6 "resume 後 goal 未還原"; fi
}
h7() {
# 7 AC-091-07：disableAllHooks: true → /goal 回報不可用且不送任何評估請求
echo "# AC-091-07"
UDIR="$HOME/.$(printf 'o%smd' m)"; mkdir -p "$UDIR"; echo '{"disableAllHooks": true}' > "$UDIR/settings.json"
echo ok > "$MODE"; : > "$LOG"; O="$ROOT/ac07.txt"; session "$O" "/goal qa-sa110 condition B" "/goal"; show "$O"
N7=$(posts); echo "    stub POST 數=$N7（log：$(tr '\n' ';' < "$LOG")）"
rm -f "$UDIR/settings.json"
if grep -q '/goal is unavailable: disableAllHooks is set' "$O" && [ "$N7" -eq 0 ]; then ok 7 "不可用且 0 個請求"; else ng 7 "訊息或請求數不符"; fi
}
h8() {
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
}
h9() {
# 9 AC-091-09：auth 失敗（自管憑證）→ goal 自動清除，訊息含 Goal cleared after an unrecoverable error
echo "# AC-091-09"
echo 401 > "$MODE"; : > "$LOG"; O="$ROOT/ac09.txt"; session "$O" "/goal qa-sa110 condition F" "/goal"; show "$O"
if grep -q 'Goal cleared after an unrecoverable error' "$O" && grep -q 'No goal set' "$O"; then ok 9 "401 → goal 清除"; else ng 9 "401 未清除 goal"; fi
}
PIDS=""
for g in h3:0 h6:0 h7:0 h8:0 h9:0 g1:0 g2:0 g4:0 g6:0 g10:3 g11:3 g12:3; do
  ( D="$ROOT/${g%:*}"; export HOME="$D/home"; mkdir -p "$HOME" "$D/proj"; cd "$D/proj" || exit 2; fail=0
    start_stub "$D" "${g#*:}"; trap 'kill $SP 2>/dev/null' EXIT; echo "# ${g%:*}"; "${g%:*}"; exit $fail ) > "$ROOT/${g%:*}.res" 2>&1 &
  PIDS="$PIDS $!"
done

for p in $PIDS; do wait "$p" || fail=1; done
for g in h3 h6 h7 h8 h9 g1 g2 g4 g6 g10 g11 g12; do cat "$ROOT/$g.res"; done
skip 5 "依賴 SA-191（背景工作），該功能未部署時做不出「背景工作執行中」的狀態；PM 2026-12-20 裁決不計 FAIL"
exit $fail
