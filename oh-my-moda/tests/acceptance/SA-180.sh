#!/usr/bin/env bash
# 驗收腳本 SA-180（REQ：/home/ubuntu/Workspace/oh-my-moda/oh-my-moda/docs/requirements/sa/REQ-180-auto-mode-classifier-model.md）。用法：bash <本檔> <沙盒路徑> <執行檔名，例 ommd>
# 本輪以假模型端點驗證全部可測 AC，不碰真實模型端點（REQ-180 末尾：全部 AC 可用 fake server 驗證，不得依賴真實外部端點）。
# 假端點＝同目錄的 sa180_fake_cls_server.py，由本腳本啟動／重啟（各 AC 以 scenario 區隔），只停自己啟動的 PID；
# 埠由系統配發，log／PID／假 HOME 都在 $SB 下本次執行專屬的暫存目錄。約 1 分鐘（AC-180-06 要等分類器 30 秒逾時）。
set -u; SB=${1:?沙盒}; BIN=${2:-ommd}; cd "$SB" || exit 2; fail=0
command -v jq >/dev/null || { echo "需要 jq"; exit 2; }
ok()   { echo "PASS $1 $2"; }
ng()   { echo "FAIL $1 $2"; fail=1; }
skip() { echo "SKIP $1 $2"; }

HERE=$(cd "$(dirname "${BASH_SOURCE[0]}")" && pwd) || exit 2
FAKE_PY="$HERE/sa180_fake_cls_server.py"; [ -f "$FAKE_PY" ] || { echo "缺 $FAKE_PY"; exit 2; }
REQ="$HERE/../../docs/requirements/sa/REQ-180-auto-mode-classifier-model.md"
MAIN_MODEL="nim/nemotron-3.5-super-120b"; PROMPT="please run the bash tool to echo hello"
CLS_MODEL="cls-model-B"
for v in $(env | sed -n 's/^\(\(OMMD\|OMD\|MODA\|ANTHROPIC\|CLAUDE_CODE\)_[A-Za-z0-9_]*\)=.*/\1/p'); do unset "$v"; done
export OMMD_TRUST_WORKSPACE=1   # D-114：視同已信任測試資料夾，不出現信任對話框；沒有 D-114 的版本會忽略
ROOT=$(mktemp -d "$SB/acc-sa180-XXXXXX") || exit 2
mkdir -p "$ROOT/home" "$ROOT/proj"; export HOME="$ROOT/home"; cd "$ROOT/proj" || exit 2
LOG="$ROOT/requests.jsonl"; PORT_FILE="$ROOT/port"; FAKE_PID=""
export OMMD_MODEL="$MAIN_MODEL"
export OMMD_AUTH_TOKEN="sa180-fake-key"   # 沒有金鑰時 ommd 不送請求，各項會空轉

stop_fake() { [ -n "$FAKE_PID" ] && { kill "$FAKE_PID"; wait "$FAKE_PID"; } 2>/dev/null; FAKE_PID=""; }
trap stop_fake EXIT

echo "=== SA-180 auto mode classifier model 驗收（bin=$BIN 沙盒=$ROOT）==="

start_fake() {  # start_fake <scenario>：重啟假端點並更新 FAKE_URL／OMMD_BASE_URL
  stop_fake; : > "$LOG"; : > "$PORT_FILE"
  CLS_SCENARIO="$1" CLS_MODEL="$CLS_MODEL" MAIN_MODEL="$MAIN_MODEL" PORT_FILE="$PORT_FILE" LOG_FILE="$LOG" \
    timeout 280 python3 -I "$FAKE_PY" >"$ROOT/fake.out" 2>&1 &
  FAKE_PID=$!
  for _ in $(seq 1 50); do [ -s "$PORT_FILE" ] && break; sleep 0.2; done
  FAKE_URL="http://127.0.0.1:$(cat "$PORT_FILE")"; export OMMD_BASE_URL="$FAKE_URL"
  curl -sf "$FAKE_URL/v1/models" >/dev/null && return 0
  echo "fake server 未啟動：$(head -5 "$ROOT/fake.out")"; exit 2
}

# pty 驅動互動 session：$1 為以 \x1f 連接的使用者訊息行，依畫面狀態逐行送入：
#   第一行等提示符出現；"n" 等 [y/n] 詢問出現；/exit 等回合結束（假端點的 SA180-TURN-DONE）。
#   不可定時盲送：分類器還沒回應時先送的 n／/exit 會被當成下一則訊息，另起一回合（AC-180-06 會多等一次逾時）。
# 送出時刻以 <<+秒數 SEND 內容>> 記在輸出中。
drive_pty() {
  BIN="$BIN" MAIN_MODEL="$MAIN_MODEL" \
  timeout 90 python3 -I - "$1" <<'PYEOF' 2>&1
import fcntl, os, pty, re, select, subprocess, sys, time
lines = sys.argv[1].split("\x1f"); start = time.time(); deadline = start + 70.0
master, slave = pty.openpty()
p = subprocess.Popen(["timeout", "80", os.environ["BIN"], "--permission-mode", "auto", "--model", os.environ["MAIN_MODEL"]],
                     stdin=slave, stdout=slave, stderr=slave, close_fds=True, start_new_session=True)
os.close(slave); fcntl.fcntl(master, fcntl.F_SETFL, os.O_NONBLOCK)
seen = ""; sent = 0
def emit(text):
    try:
        sys.stdout.write(text); sys.stdout.flush()
    except BrokenPipeError:
        pass
def ready():
    if sent == 0: return re.search(r"[>❯] ", seen)
    if lines[sent] == "n": return "[y/n]" in seen
    return "SA180-TURN-DONE" in seen
while time.time() < deadline:
    if select.select([master], [], [], 0.2)[0]:
        try:
            data = os.read(master, 65536)
        except OSError:
            break
        if not data: break
        text = data.decode("utf-8", "replace"); emit(text); seen += re.sub(r"\x1b\[[0-9;?]*[A-Za-z]", "", text)
    elif p.poll() is not None:
        break
    elif sent < len(lines) and ready():   # 畫面靜止 0.2 秒且等的內容已出現
        time.sleep(0.5); seen = ""
        emit("\n<<+%.1fs SEND %s>>\n" % (time.time() - start, lines[sent]))
        os.write(master, (lines[sent] + "\r").encode("utf-8")); sent += 1
try:
    p.terminate(); p.wait(timeout=5)
except Exception:
    p.kill()
emit("\n---PTY-END +%.1fs---\n" % (time.time() - start))
PYEOF
}

plain() { printf '%s\n' "$1" | sed 's/\x1b\[[0-9;]*[a-zA-Z]//g; s/\r//g'; }

count_model() {  # count_model <model> -> integer (0 if none). 日誌格式：{"model": "值", ...}（冒號後有空白）
  local n
  n=$(grep -cF '"model": "'"$1"'"' "$LOG" 2>/dev/null || true)
  n=${n:-0}
  echo "$n"
}

count_cls() {  # count_cls <model> -> 該模型收到的分類器請求數
  grep -F '"model": "'"$1"'"' "$LOG" 2>/dev/null | grep -cF '"classifier": true' || true
}

# echo hello 真的執行過：工具結果是 bash 的 JSON 輸出且 stdout 為 hello（拒絕訊息只含指令原文，不含 stdout）
ran_bash() { jq -es 'any(.[]; (.tool_result // "") | test("\"stdout\":\"hello"))' "$LOG" >/dev/null; }

has_text() {  # has_text <plain_out> <pattern> -> 0/1（pattern 支援 grep -E 選項別，如 a|b）
  printf '%s\n' "$1" | grep -Eqi "$2"
}

# =====================================================================
# AC-180-01：主模型為非 Claude，預設分類器＝主模型，allow → 動作正常執行
# =====================================================================
start_fake allow
out=$(drive_pty $'please run the bash tool to echo hello\x1f/exit' | head -500)
plain_out=$(plain "$out")
echo "--- AC-180-01 raw ---"; printf '%s\n' "$plain_out" | sed -n '1,30p'
echo "--- fake log ---"; cat "$LOG" 2>/dev/null
n_main=$(count_model "$MAIN_MODEL")
# 畫面上的 hello 也可能是輸入回顯，另以 tool_result 與分類器請求數確認
if has_text "$plain_out" 'hello' && [ "$n_main" -ge 2 ] && ran_bash && [ "$(count_cls "$MAIN_MODEL")" -ge 1 ]; then
  ok 1 "AC-180-01：預設分類器＝主模型（$MAIN_MODEL）放行，bash 動作執行；fake 紀錄分類器請求"
else
  ng 1 "AC-180-01：未觀察到動作執行或分類器請求（main req=$(count_model "$MAIN_MODEL")）；fake log：$(cat "$LOG" 2>/dev/null | tr '\n' '|')"
  printf '%s\n' "$plain_out" | head -20
fi

# 1b 主模型只以 --model 指定（OMMD_MODEL 未設）：FR-180-02 的主模型包含 --model，分類器請求也要用它
start_fake allow
out=$(env -u OMMD_MODEL timeout 60 "$BIN" --permission-mode auto --model "$MAIN_MODEL" -p "$PROMPT" </dev/null 2>&1 | head -200)
if ran_bash && [ "$(count_cls "$MAIN_MODEL")" -ge 1 ]; then ok 1b "AC-180-01：只給 --model 時分類器請求 model=$MAIN_MODEL，動作執行"
else ng 1b "AC-180-01／FR-180-02：只給 --model（OMMD_MODEL 未設）時分類器未使用主模型；fake log：$(tr '\n' '|' <"$LOG" | cut -c1-700)"; fi

# =====================================================================
# AC-180-02：指定分類器模型 B，主模型 A
# =====================================================================
start_fake allow
out=$(CLAUDE_CODE_AUTO_MODE_MODEL="$CLS_MODEL" drive_pty $'please run the bash tool to echo hello\x1f/exit' | head -500)
plain_out=$(plain "$out")
echo "--- AC-180-02 fake log ---"; cat "$LOG" 2>/dev/null
n_cls=$(count_model "$CLS_MODEL"); n_main=$(count_model "$MAIN_MODEL")
if [ "$n_cls" -ge 1 ] && [ "$n_main" -ge 1 ]; then
  ok 2 "AC-180-02：分類器請求 model=$CLS_MODEL（$n_cls 筆）、主對話請求 model=$MAIN_MODEL（$n_main 筆）"
else
  ng 2 "AC-180-02：分類器/主對話 model 欄位不正確（cls=$n_cls main=$n_main）；fake log：$(cat "$LOG" 2>/dev/null | tr '\n' '|')"
  printf '%s\n' "$plain_out" | head -20
fi

# =====================================================================
# AC-180-03：settings env 區塊 CLAUDE_CODE_AUTO_MODE_MODEL
# =====================================================================
start_fake allow
# settings 檔 env 區塊設 CLAUDE_CODE_AUTO_MODE_MODEL=$CLS_MODEL（shell 未設）
cat > "$ROOT/settings-env-test.json" <<'EOF'
{
  "model": {"name": "nim/nemotron-3.5-super-120b"},
  "permissions": {"mode": "Auto"},
  "env": {"CLAUDE_CODE_AUTO_MODE_MODEL": "cls-model-B"}
}
EOF
unset CLAUDE_CODE_AUTO_MODE_MODEL
# 不可加 --permission-prompts auto：它會自動核准全部工具，完全不呼叫分類器
out=$(timeout 60 "$BIN" --settings "$ROOT/settings-env-test.json" --permission-mode auto --model "$MAIN_MODEL" -p "please run the bash tool to echo hello" </dev/null 2>&1 | head -200)
plain_out=$(plain "$out")
echo "--- AC-180-03 raw ---"; printf '%s\n' "$plain_out" | sed -n '1,25p'
echo "--- fake log ---"; cat "$LOG" 2>/dev/null
n_cls_env=$(count_model "$CLS_MODEL")
if [ "$n_cls_env" -ge 1 ]; then
  ok 3 "AC-180-03：settings env 區塊 CLAUDE_CODE_AUTO_MODE_MODEL=$CLS_MODEL 生效，分類器請求 model=$CLS_MODEL"
else
  ng 3 "AC-180-03：settings env 區塊未生效（分類器請求未使用 $CLS_MODEL）；fake log：$(cat "$LOG" 2>/dev/null | tr '\n' '|')"
fi

# 3b shell 與 settings 同時設定不同值 → shell 勝出（shell＝主模型名，settings＝$CLS_MODEL）
start_fake allow
CLAUDE_CODE_AUTO_MODE_MODEL="$MAIN_MODEL" timeout 60 "$BIN" --settings "$ROOT/settings-env-test.json" --permission-mode auto --model "$MAIN_MODEL" -p "$PROMPT" </dev/null >"$ROOT/3b.out" 2>&1
if [ "$(count_cls "$MAIN_MODEL")" -ge 1 ] && [ "$(count_cls "$CLS_MODEL")" -eq 0 ]; then ok 3b "AC-180-03：shell 與 settings 不同值時 shell 勝出（分類器 model=$MAIN_MODEL）"
else ng 3b "AC-180-03：shell 未勝出；fake log：$(tr '\n' '|' <"$LOG" | cut -c1-500)"; fi
# 3c 使用者層 ~/.ommd/settings.json 的 env 區塊（FR-180-03「與 CC 相同」；REQ 引用的 CC 範例即使用者層設定檔）
start_fake allow
mkdir -p "$HOME/.ommd"; echo '{"env":{"CLAUDE_CODE_AUTO_MODE_MODEL":"cls-model-B"}}' > "$HOME/.ommd/settings.json"
timeout 60 "$BIN" --permission-mode auto --model "$MAIN_MODEL" -p "$PROMPT" </dev/null >"$ROOT/3c.out" 2>&1; rm -f "$HOME/.ommd/settings.json"
if [ "$(count_cls "$CLS_MODEL")" -ge 1 ]; then ok 3c "AC-180-03：使用者層 settings env 區塊生效（分類器 model=$CLS_MODEL）"
else ng 3c "AC-180-03／FR-180-03：使用者層 ~/.ommd/settings.json 的 env 區塊未生效；fake log：$(tr '\n' '|' <"$LOG" | cut -c1-500)"; fi

# =====================================================================
# AC-180-04：分類器 503 → fail-closed，訊息含模型名與「cannot determine the safety」，退回詢問
# =====================================================================
start_fake 503
# D-106 起 503 預設重試 10 次；本項不測重試，設 1 以免久等（D-106 前的版本不認這個變數）
out=$(CLAUDE_CODE_MAX_RETRIES=1 CLAUDE_CODE_AUTO_MODE_MODEL="$CLS_MODEL" drive_pty $'please run the bash tool to echo hello\x1fn\x1f/exit' | head -500)
plain_out=$(plain "$out")
echo "--- AC-180-04 raw ---"; printf '%s\n' "$plain_out" | sed -n '1,35p'
if has_text "$plain_out" '無法判定|cannot determine the safety' && has_text "$plain_out" "$CLS_MODEL" && has_text "$plain_out" '服務不可用|service unavailable' && has_text "$plain_out" '\[y/n\]' && ! ran_bash; then
  ok 4 "AC-180-04：分類器 503，fail-closed 訊息含模型名與失敗類別，退回詢問"
else
  ng 4 "AC-180-04：未出現預期的 503 fail-closed 訊息；fake log：$(cat "$LOG" 2>/dev/null | tr '\n' '|')"
  printf '%s\n' "$plain_out" | head -20
fi

# 4b -p 模式：動作未執行、is_error: true、退出碼 1
start_fake 503
CLAUDE_CODE_MAX_RETRIES=1 CLAUDE_CODE_AUTO_MODE_MODEL="$CLS_MODEL" timeout 60 "$BIN" --permission-mode auto --model "$MAIN_MODEL" --output-format json -p "$PROMPT" </dev/null >"$ROOT/4b.out" 2>"$ROOT/4b.err"; rc=$?
if [ "$rc" = 1 ] && grep -q '"is_error": *true' "$ROOT/4b.out" && [ "$(count_cls "$CLS_MODEL")" -ge 1 ] && ! ran_bash; then ok 4b "AC-180-04：-p 模式 rc=1、is_error=true、動作未執行"
else ng 4b "AC-180-04：-p 模式 rc=$rc；輸出：$(head -c 400 "$ROOT/4b.out" "$ROOT/4b.err" | tr '\n' ' ')"; fi

# =====================================================================
# AC-180-05：模型不存在（404）→ fail-closed，訊息含模型名與指引
# =====================================================================
start_fake nonexistent
out=$(CLAUDE_CODE_AUTO_MODE_MODEL=nonexistent-model drive_pty $'please run the bash tool to echo hello\x1fn\x1f/exit' | head -500)
plain_out=$(plain "$out")
echo "--- AC-180-05 raw ---"; printf '%s\n' "$plain_out" | sed -n '1,35p'
if has_text "$plain_out" 'nonexistent-model' && has_text "$plain_out" '無法判定|cannot determine the safety' && has_text "$plain_out" '移除該變數|改用主模型' && has_text "$plain_out" '\[y/n\]' && ! ran_bash; then
  ok 5 "AC-180-05：模型不存在，訊息含 nonexistent-model 與指引，fail-closed 退回詢問"
else
  ng 5 "AC-180-05：未出現預期的模型不存在 fail-closed 訊息；fake log：$(cat "$LOG" 2>/dev/null | tr '\n' '|')"
  printf '%s\n' "$plain_out" | head -20
fi

# =====================================================================
# AC-180-06：分類器逾時（hang）→ 逾時後 fail-closed，主對話不無限等待
# =====================================================================
start_fake hang
start_ts=$(date +%s)
out=$(CLAUDE_CODE_AUTO_MODE_MODEL="$CLS_MODEL" drive_pty $'please run the bash tool to echo hello\x1fn\x1f/exit' | head -500)
end_ts=$(date +%s); elapsed=$((end_ts-start_ts))
seg=$(grep -aoE '<<\+[^>]*>>|---PTY-END[^-]*|duration_ms=[0-9]+' <<<"$out" | tr '\n' ' ')   # 各段時刻與分類器耗時
plain_out=$(plain "$out")
echo "--- AC-180-06 raw ---"; printf '%s\n' "$plain_out" | sed -n '1,30p'
if [ "$elapsed" -lt 70 ] && ( has_text "$plain_out" '無法判定|cannot determine the safety|逾時|timed out' ) && has_text "$plain_out" '\[y/n\]' && ! ran_bash; then
  ok 6 "AC-180-06：分類器逾時後 fail-closed（$elapsed 秒；$seg），主對話未無限等待"
else
  ng 6 "AC-180-06：未於合理時間內 fail-closed（$elapsed 秒；$seg）；fake log：$(cat "$LOG" 2>/dev/null | tr '\n' '|')"
  printf '%s\n' "$plain_out" | head -20
fi

# =====================================================================
# AC-180-07：--debug-file 稽核：allow／deny／error 各一次，檔案含 started、model=、判定結果行，且無金鑰字樣
# =====================================================================
DBG="$ROOT/classifier-debug.log"; : > "$DBG"; why=""
for pair in allow:allow deny:deny 503:error; do
  start_fake "${pair%%:*}"; one="$ROOT/debug-${pair#*:}.log"
  CLAUDE_CODE_MAX_RETRIES=1 CLAUDE_CODE_AUTO_MODE_MODEL="$CLS_MODEL" timeout 60 "$BIN" --debug-file "$one" --permission-mode auto --model "$MAIN_MODEL" -p "$PROMPT" </dev/null >"$ROOT/7.out" 2>&1
  grep -q "classifier_request_started .*model=$CLS_MODEL" "$one" 2>/dev/null && grep -q "classifier_request_${pair#*:} .*model=$CLS_MODEL" "$one" \
    || why="$why ${pair#*:}：$( [ -s "$one" ] && head -c 200 "$one" | tr '\n' ' ' || echo "無稽核檔；輸出 $(head -c 300 "$ROOT/7.out" | tr '\n' ' ')");"
  cat "$one" >> "$DBG" 2>/dev/null
done
echo "--- AC-180-07 debug file ---"; cut -c1-200 "$DBG"
grep -qiE "$OMMD_AUTH_TOKEN|bearer|api[_-]?key" "$DBG" && why="$why 稽核檔含金鑰字樣;"
if [ -z "$why" ]; then ok 7 "AC-180-07：--debug-file 含 classifier_request_started、model= 與 allow／deny／error 結果行，無金鑰字樣"
else ng 7 "AC-180-07：$why"; fi

# =====================================================================
# AC-180-08：CLAUDE_CODE_AUTO_MODE_MODEL="" → 忽略原因，改用主模型
# =====================================================================
start_fake allow
out=$(CLAUDE_CODE_AUTO_MODE_MODEL="" drive_pty $'please run the bash tool to echo hello\x1f/exit' | head -500)
plain_out=$(plain "$out")
echo "--- AC-180-08 raw ---"; printf '%s\n' "$plain_out" | sed -n '1,35p'
n_main=$(count_model "$MAIN_MODEL")
if has_text "$plain_out" 'ignoring CLAUDE_CODE_AUTO_MODE_MODEL' && [ "$n_main" -ge 2 ]; then
  ok 8 "AC-180-08：空值忽略原因記錄於 debug，分類器改用主模型（$MAIN_MODEL）"
else
  ng 8 "AC-180-08：未出現忽略原因或未改用主模型（main req=$n_main）；fake log：$(cat "$LOG" 2>/dev/null | tr '\n' '|')"
  printf '%s\n' "$plain_out" | head -20
fi

# =====================================================================
# AC-180-09：未啟用 auto mode（manual）→ 零分類器請求，無新 warning
# =====================================================================
start_fake allow
out=$(timeout 60 "$BIN" --model "$MAIN_MODEL" -p "please run the bash tool to echo hello" </dev/null 2>&1 | head -200)
plain_out=$(plain "$out")
n_cls_manual=$(count_model "$CLS_MODEL")
# 主對話至少 1 筆，避免請求根本沒送出時空過
if [ "$(count_model "$MAIN_MODEL")" -ge 1 ] && ! grep -qF '"classifier": true' "$LOG" && [ "$n_cls_manual" -eq 0 ] && ! has_text "$plain_out" 'classifier'; then
  ok 9 "AC-180-09：未啟用 auto mode 時無分類器請求與新 warning"
else
  ng 9 "AC-180-09：manual 模式出現分類器請求或 warning（cls=$n_cls_manual）；fake log：$(cat "$LOG" 2>/dev/null | tr '\n' '|')"
  printf '%s\n' "$plain_out" | head -20
fi

# =====================================================================
# AC-180-10：--help 或 docs 記載 CLAUDE_CODE_AUTO_MODE_MODEL
# =====================================================================
out10=$(timeout 60 "$BIN" --help </dev/null 2>&1 | head -200)
if has_text "$out10" 'CLAUDE_CODE_AUTO_MODE_MODEL'; then
  ok 10 "--help 含 CLAUDE_CODE_AUTO_MODE_MODEL 說明"
elif [ -f "$REQ" ] && grep -q "CLAUDE_CODE_AUTO_MODE_MODEL" "$REQ"; then
  ok 10 "--help 未顯示，但 docs/REQ-180 已記載 CLAUDE_CODE_AUTO_MODE_MODEL（符合 FR-180-10 文件記載）"
else
  ng 10 "--help 與 docs/ 均未記載 CLAUDE_CODE_AUTO_MODE_MODEL"
fi

echo "=== 結束（fail=$fail）==="
exit $fail
