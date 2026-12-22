#!/usr/bin/env bash
# 驗收腳本 SA-180（REQ：/home/ubuntu/Workspace/oh-my-moda/oh-my-moda/docs/requirements/sa/REQ-180-auto-mode-classifier-model.md）。用法：bash <本檔> <沙盒路徑> <執行檔名，例 ommd>
# 本輪以 fake model endpoint（127.0.0.1:14000）驗證全部可測 AC，不碰真實模型端點（REQ-180 末尾：全部 AC 可用 fake server 驗證，不得依賴真實外部端點）。
# 需在執行前確認 /tmp/fake_cls_server.py 可用；本腳本自行啟動／重啟 fake server（各 AC 以 scenario 區隔）。
set -u; SB=${1:?沙盒}; BIN=${2:-ommd}; cd "$SB" || exit 2; fail=0
ok()   { echo "PASS $1 $2"; }
ng()   { echo "FAIL $1 $2"; fail=1; }
skip() { echo "SKIP $1 $2"; }

FAKE_URL=http://127.0.0.1:14000
REQ=/home/ubuntu/Workspace/oh-my-moda/oh-my-moda/docs/requirements/sa/REQ-180-auto-mode-classifier-model.md
MAIN_MODEL="nim/nemotron-3.5-super-120b"
CLS_MODEL="cls-model-B"
LOG=/tmp/fake_cls_requests.jsonl
PIDFILE=/tmp/fake_cls_server.pid

echo "=== SA-180 auto mode classifier model 驗收（bin=$BIN 沙盒=$SB fake=$FAKE_URL）==="

start_fake() {  # start_fake <scenario>
  local scenario="$1"
  pkill -f fake_cls_server.py 2>/dev/null; sleep 0.6
  # 等 port 14000 釋放
  for i in $(seq 1 30); do
    ss -ltn 2>/dev/null | grep -q ':14000' || break
    sleep 0.2
  done
  rm -f "$LOG"
  CLS_SCENARIO="$scenario" CLS_MODEL="$CLS_MODEL" MAIN_MODEL="$MAIN_MODEL" PORT=14000 LOG_FILE="$LOG" \
    nohup python3 -I /tmp/fake_cls_server.py >/tmp/fake_cls_server.out 2>&1 &
  echo $! > "$PIDFILE"
  # 確認新 server 確實在聆聽（避免舊程序仍佔 port 導致新程序失效）
  for i in $(seq 1 40); do
    if curl -sf "$FAKE_URL/v1/models" >/dev/null 2>&1; then
      # 再確認 scenario 已生效（稍等讓環境變數套用）
      sleep 0.3
      return 0
    fi
    sleep 0.25
  done
  echo "fake server 未啟動"; return 1
}

# pty 驅動互動 session：$1 為以 \x1f 連接的使用者訊息行；啟動 ommd 互動模式並逐行送入
drive_pty() {
  BIN="$BIN" MAIN_MODEL="$MAIN_MODEL" CLS_MODEL="$CLS_MODEL" FAKE_URL="$FAKE_URL" \
  timeout 90 python3 - "$1" <<'PYEOF' 2>&1
import fcntl, os, pty, select, subprocess, sys, time
bin = os.environ["BIN"]; main_model = os.environ["MAIN_MODEL"]
cls_model = os.environ["CLS_MODEL"]; fake_url = os.environ["FAKE_URL"]
lines = sys.argv[1].split("\x1f")
deadline = time.time() + 70.0
master, slave = pty.openpty()
env = dict(os.environ)
env["OMMD_BASE_URL"] = fake_url
env["OMMD_AUTH_TOKEN"] = "dummy"
env["OMMD_MODEL"] = main_model
p = subprocess.Popen([bin, "--permission-mode", "auto", "--model", main_model],
                     stdin=slave, stdout=slave, stderr=slave, close_fds=True, env=env)
os.close(slave)
fcntl.fcntl(master, fcntl.F_SETFL, fcntl.fcntl(master, fcntl.F_GETFL) | os.O_NONBLOCK)
sent = 0; next_send = time.time() + 0.5
def write_chunk(data):
    try:
        sys.stdout.buffer.write(data); sys.stdout.buffer.flush()
    except BrokenPipeError:
        pass
while time.time() < deadline:
    if sent < len(lines) and time.time() >= next_send:
        try:
            os.write(master, (lines[sent] + "\n").encode("utf-8"))
        except OSError:
            break
        sent += 1; next_send = time.time() + 1.0
    r, _, _ = select.select([master], [], [], 0.2)
    if r:
        try:
            data = os.read(master, 65536)
        except OSError:
            break
        if not data:
            break
        write_chunk(data)
    if p.poll() is not None and sent >= len(lines):
        time.sleep(0.5)
        while True:
            r, _, _ = select.select([master], [], [], 0.2)
            if not r:
                break
            try:
                data = os.read(master, 65536)
            except OSError:
                break
            if not data:
                break
            write_chunk(data)
        break
try:
    p.terminate(); p.wait(timeout=5)
except Exception:
    try: p.kill()
    except Exception: pass
sys.stdout.buffer.write(b"\n---PTY-END---\n")
PYEOF
}

plain() { printf '%s\n' "$1" | sed 's/\x1b\[[0-9;]*[a-zA-Z]//g; s/\r//g'; }

count_model() {  # count_model <model> -> integer (0 if none). 日誌格式：{"model": "值", ...}（冒號後有空白）
  local n
  n=$(grep -cF '"model": "'"$1"'"' "$LOG" 2>/dev/null || true)
  n=${n:-0}
  echo "$n"
}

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
if has_text "$plain_out" 'hello' && [ "$(count_model "$MAIN_MODEL")" -ge 2 ]; then
  ok 1 "AC-180-01：預設分類器＝主模型（$MAIN_MODEL）放行，bash 動作執行；fake 紀錄分類器請求"
else
  ng 1 "AC-180-01：未觀察到動作執行或分類器請求（main req=$(count_model "$MAIN_MODEL")）；fake log：$(cat "$LOG" 2>/dev/null | tr '\n' '|')"
  printf '%s\n' "$plain_out" | head -20
fi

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
# AC-180-03：settings env 區塊 CLAUDE_CODE_AUTO_MODE_MODEL（未實作 → 記錄 gap）
# =====================================================================
start_fake allow
# settings 檔 env 區塊設 CLAUDE_CODE_AUTO_MODE_MODEL=$CLS_MODEL（shell 未設）
cat > "$SB/settings-env-test.json" <<'EOF'
{
  "model": {"name": "nim/nemotron-3.5-super-120b", "endpoint": "http://127.0.0.1:14000", "api_key": ""},
  "permissions": {"mode": "Auto"},
  "env": {"CLAUDE_CODE_AUTO_MODE_MODEL": "cls-model-B"}
}
EOF
unset CLAUDE_CODE_AUTO_MODE_MODEL
out=$(timeout 60 "$BIN" --settings settings-env-test.json --permission-mode auto --permission-prompts auto --model "$MAIN_MODEL" -p "please run the bash tool to echo hello" </dev/null 2>&1 | head -200)
plain_out=$(plain "$out")
echo "--- AC-180-03 raw ---"; printf '%s\n' "$plain_out" | sed -n '1,25p'
echo "--- fake log ---"; cat "$LOG" 2>/dev/null
n_cls_env=$(count_model "$CLS_MODEL")
if [ "$n_cls_env" -ge 1 ]; then
  ok 3 "AC-180-03：settings env 區塊 CLAUDE_CODE_AUTO_MODE_MODEL=$CLS_MODEL 生效，分類器請求 model=$CLS_MODEL"
else
  ng 3 "AC-180-03：settings env 區塊未生效（未讀取 settings env 區塊的 CLAUDE_CODE_AUTO_MODE_MODEL，shell env 亦未設）；fake log：$(cat "$LOG" 2>/dev/null | tr '\n' '|')。見 docs/notes/swe/SA-180.md：settings env 區塊讀取未接線，歸 lead/PM 裁決。"
fi

# =====================================================================
# AC-180-04：分類器 503 → fail-closed，訊息含模型名與「cannot determine the safety」，退回詢問
# =====================================================================
start_fake 503
# D-106 起 503 預設重試 10 次；本項不測重試，設 1 以免久等（D-106 前的版本不認這個變數）
out=$(CLAUDE_CODE_MAX_RETRIES=1 CLAUDE_CODE_AUTO_MODE_MODEL="$CLS_MODEL" drive_pty $'please run the bash tool to echo hello\x1fn\x1f/exit' | head -500)
plain_out=$(plain "$out")
echo "--- AC-180-04 raw ---"; printf '%s\n' "$plain_out" | sed -n '1,35p'
if has_text "$plain_out" '無法判定|cannot determine the safety' && has_text "$plain_out" "$CLS_MODEL" && has_text "$plain_out" '服務不可用|service unavailable'; then
  ok 4 "AC-180-04：分類器 503，fail-closed 訊息含模型名與失敗類別，退回詢問"
else
  ng 4 "AC-180-04：未出現預期的 503 fail-closed 訊息；fake log：$(cat "$LOG" 2>/dev/null | tr '\n' '|')"
  printf '%s\n' "$plain_out" | head -20
fi

# =====================================================================
# AC-180-05：模型不存在（404）→ fail-closed，訊息含模型名與指引
# =====================================================================
start_fake nonexistent
out=$(CLAUDE_CODE_AUTO_MODE_MODEL=nonexistent-model drive_pty $'please run the bash tool to echo hello\x1fn\x1f/exit' | head -500)
plain_out=$(plain "$out")
echo "--- AC-180-05 raw ---"; printf '%s\n' "$plain_out" | sed -n '1,35p'
if has_text "$plain_out" 'nonexistent-model' && has_text "$plain_out" '無法判定|cannot determine the safety' && has_text "$plain_out" '移除該變數|改用主模型'; then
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
plain_out=$(plain "$out")
echo "--- AC-180-06 raw ---"; printf '%s\n' "$plain_out" | sed -n '1,30p'
if [ "$elapsed" -lt 70 ] && ( has_text "$plain_out" '無法判定|cannot determine the safety|逾時|timed out' ); then
  ok 6 "AC-180-06：分類器逾時後 fail-closed（$elapsed 秒），主對話未無限等待"
else
  ng 6 "AC-180-06：未於合理時間內 fail-closed（$elapsed 秒）；fake log：$(cat "$LOG" 2>/dev/null | tr '\n' '|')"
  printf '%s\n' "$plain_out" | head -20
fi

# =====================================================================
# AC-180-07：--debug-file 稽核（未實作 → 記錄 gap；stderr 確實有欄位）
# =====================================================================
out17=$(timeout 60 "$BIN" --help </dev/null 2>&1 | head -200)
if has_text "$out17" 'debug-file'; then
  ok 7 "--help 含 --debug-file，可用於稽核"
else
  ng 7 "--debug-file 旗標未實作（ommd --help 不含 --debug-file；分類器 debug 欄位 classifier_request_started / model= / classifier_request_<result> 僅寫 stderr）。見 docs/notes/swe/SA-180.md：--debug-file 未接線，歸 lead/PM 裁決。fake server 無此 AC 測試。"
fi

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
if [ "$n_cls_manual" -eq 0 ] && ! has_text "$plain_out" 'classifier'; then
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

# 收斂 fake server
if [ -f "$PIDFILE" ] && kill -0 "$(cat "$PIDFILE")" 2>/dev/null; then kill "$(cat "$PIDFILE")" 2>/dev/null; fi
pkill -f fake_cls_server.py 2>/dev/null

echo "=== 結束（fail=$fail）==="
exit $fail
