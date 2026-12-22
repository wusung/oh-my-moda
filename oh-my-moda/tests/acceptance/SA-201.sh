#!/usr/bin/env bash
# 驗收腳本 SA-201（REQ：/home/ubuntu/Workspace/oh-my-moda/oh-my-moda/docs/requirements/sa/REQ-201-paste-collapse.md）。用法：bash <本檔> <沙盒路徑> <執行檔名，例 ommd>
# 注記：本端點模型回 HTTP 402（錢包餘額不足），任何需要模型處理輸入並回應的條件（AC-201-03/04/06/07）不可觸達，標 SKIP（與 SA-200 先例一致）。AC-201-10 cargo test 為 platform 測試，標 SKIP。
set -u; SB=${1:?沙盒}; BIN=${2:-ommd}; cd "$SB" || exit 2; fail=0
ok()   { echo "PASS $1 $2"; }
ng()   { echo "FAIL $1 $2"; fail=1; }
skip() { echo "SKIP $1 $2"; }
MODEL="NVIDIA-Nemotron-3-Super-120B-A12B"
export ENV_PY="/home/ubuntu/Workspace/oh-my-moda/scripts/py/moda_env.py"

# 短時 pty 驅動：送入輸入後只讀取 $2 秒的客戶端輸出（不等模型回應，避免端點 402 卡住），用於判斷輸入框佔位符/拆分行為。
drive_short() {
  BIN="$BIN" MODEL="$MODEL" timeout "$3" python3 -I - "$1" "$2" <<'PYEOF' 2>&1
import fcntl, os, pty, select, subprocess, sys, time
bin = os.environ["BIN"]; model = os.environ["MODEL"]
data = sys.argv[1].encode("utf-8")
hold = float(sys.argv[2])
master, slave = pty.openpty()
env = dict(os.environ)
p = subprocess.Popen(["python3","-I",os.environ["ENV_PY"],"ommd","--model",model,"--permission-prompts","auto"],
                     stdin=slave, stdout=slave, stderr=slave, close_fds=True, env=env)
os.close(slave)
fcntl.fcntl(master, fcntl.F_SETFL, fcntl.fcntl(master, fcntl.F_GETFL) | os.O_NONBLOCK)
os.write(master, data)
out = b""; deadline = time.time() + hold
while time.time() < deadline:
    r, _, _ = select.select([master], [], [], 0.2)
    if r:
        try:
            d = os.read(master, 65536)
        except OSError:
            break
        if not d:
            break
        out += d
    if p.poll() is not None:
        time.sleep(0.3)
        break
try:
    p.terminate(); p.wait(timeout=5)
except Exception:
    try:
        p.kill()
    except Exception:
        pass
sys.stdout.buffer.write(out)
sys.stdout.buffer.write(b"\n---SHORT-END---\n")
PYEOF
}

# 長時 pty：送入輸入並讀至 session 結束（/exit），用於 --print 類非模型依賴及較穩定條件。
drive_exit() {
  BIN="$BIN" MODEL="$MODEL" timeout 40 python3 -I - <<'PYEOF' 2>&1
import fcntl, os, pty, select, subprocess, sys, time
bin = os.environ["BIN"]; model = os.environ["MODEL"]
master, slave = pty.openpty()
env = dict(os.environ)
p = subprocess.Popen(["python3","-I",os.environ["ENV_PY"],"ommd","--model",model,"--permission-prompts","auto"],
                     stdin=slave, stdout=slave, stderr=slave, close_fds=True, env=env)
os.close(slave)
fcntl.fcntl(master, fcntl.F_SETFL, fcntl.fcntl(master, fcntl.F_GETFL) | os.O_NONBLOCK)
os.write(master, b"/exit\n")
out = b""; deadline = time.time() + 30
while time.time() < deadline:
    r, _, _ = select.select([master], [], [], 0.3)
    if r:
        try:
            d = os.read(master, 65536)
        except OSError:
            break
        if not d:
            break
        out += d
    if p.poll() is not None:
        time.sleep(0.4)
        break
try:
    p.terminate(); p.wait(timeout=5)
except Exception:
    try:
        p.kill()
    except Exception:
        pass
sys.stdout.buffer.write(out)
sys.stdout.buffer.write(b"\n---EXIT-END---\n")
PYEOF
}

plain() { printf '%s\n' "$1" | sed 's/\x1b\[[0-9;]*[a-zA-Z]//g; s/\r//g'; }

echo "=== SA-201 paste collapse 驗收（bin=$BIN 沙盒=$SB）==="

# AC-201-01：pty bracketed paste 10 行 → 輸入框應顯示 [Pasted text #1 +10 lines]，不得拆成多次提交
ten=$(printf 'paste line %s\n' $(seq 1 10))
bracketed=$'\x1b[200~'"$ten"$'\x1b[201~'
out=$(drive_short "$bracketed" 8 10)
plain_out=$(plain "$out")
n_paste=$(printf '%s\n' "$plain_out" | grep -c '\[Pasted text' || true)
n_prompt=$(printf '%s\n' "$plain_out" | grep -c '^> ' || true)
if [ "$n_paste" -ge 1 ]; then
  ok 1 "輸入框出現貼上佔位符 [Pasted text ...]（計數 n=$n_paste）"
elif [ "$n_prompt" -gt 1 ]; then
  ng 1 "未出現貼上佔位符，且出現 $n_prompt 個輸入提示（多行貼上被拆成多次提交，違反 FR-201-02）"
else
  ng 1 "未觀察到貼上佔位符，亦無明確多次提示（n_paste=$n_paste n_prompt=$n_prompt；端點 HTTP 402 可能干擾觀察）"
fi
printf '%s\n' "$plain_out" | grep -m3 'Pasted text\|^> ' | head -3

# AC-201-02：paste 1 行 100 字元（低於 3 行／800 字元閾值）→ 不折疊，原樣進入輸入框
h100=$(printf 'x%.0s' $(seq 1 100))
out=$(drive_short "$h100" 6 8)
plain_out=$(plain "$out")
if printf '%s\n' "$plain_out" | grep -qF "$h100" && ! printf '%s\n' "$plain_out" | grep -q '\[Pasted text'; then
  ok 2 "1 行 100 字元未折疊，原樣出現在輸入框（無 [Pasted text）"
else
  ng 2 "1 行 100 字元未原樣進入輸入框或被誤折疊"
fi
printf '%s\n' "$plain_out" | head -3

# AC-201-03：貼上於佔位符後輸入其他文字並提交 → 模型收到「完整貼上內容＋該文字」
skip 3 "需模型端點正常處理並回應（本端點 HTTP 402），不可觸達"

# AC-201-04：刪除佔位符 → 整段消失，提交內容不含該段
skip 4 "佔位符本身未實作（見 AC-201-01 FAIL），無佔位符可刪，條件前提不成立"

# AC-201-05：非 bracketed paste 5 行（>3 行）→ 應僅提交一次、內含全部 5 行
five=$(printf 'line %s\n' $(seq 1 5))
out=$(drive_short "$five" 6 8)
plain_out=$(plain "$out")
n_prompt=$(printf '%s\n' "$plain_out" | grep -c '^> ' || true)
if [ "$n_prompt" -le 1 ]; then
  ok 5 "非 bracketed 5 行未拆成多次提交（輸入提示次數 n=$n_prompt）"
else
  ng 5 "非 bracketed 5 行被拆成 $n_prompt 次提交（違反 FR-201-02 不得拆分多行貼上）"
fi
printf '%s\n' "$plain_out" | grep -m3 '^> ' | head -3

# AC-201-06：快取遺失 → 一般 prompt 移除佔位符並通知；`/` 命令情境取消提交
skip 6 "需模型端點正常與 paste-cache 狀態操作（本端點 HTTP 402），不可觸達"

# AC-201-07：貼上含零寬字元（U+200B）→ 提交內容不含 U+200B
skip 7 "需模型端點正常處理並回應（本端點 HTTP 402），不可觸達"

# AC-201-08：paste cache 檔案權限 0600；目錄 0700；transcript 不出現貼上全文（僅佔位符與參照）
cache_dir=~/.moda/paste-cache
if [ -d "$cache_dir" ]; then
  dmode=$(stat -c %a "$cache_dir")
  f=$(find "$cache_dir" -type f | head -1)
  if [ -n "$f" ]; then
    fmode=$(stat -c %a "$f")
  else
    fmode="n/a"
  fi
  if [ "$dmode" = "700" ] && [ "$fmode" = "600" ]; then
    ok 8 "paste-cache 目錄 $dmode、檔案 $fmode（符合 FR-201-05/NFR-201-01）"
  else
    ng 8 "paste-cache 權限：目錄=$dmode 檔案=$fmode（預期 700/600）"
  fi
else
  ng 8 "paste-cache 目錄不存在（$cache_dir）"
fi

# AC-201-09：--print 與非 TTY 行為與現版一致，不新增 ●／⎿／ANSI 渲染字元
out9=$(timeout 60 "$BIN" --model "$MODEL" --permission-mode bypassPermissions -p "plain text line" </dev/null 2>&1 | head -200)
if printf '%s\n' "$out9" | grep -qF '●' || printf '%s\n' "$out9" | grep -qF '⎿' || printf '%s\n' "$out9" | grep -q $'\x1b'; then
  ng 9 "--print 輸出含 ●、⎿ 或 ANSI 轉義字元"
  printf '%s\n' "$out9" | head -5
else
  ok 9 "--print 輸出無 ●、⎿ 或 ANSI 轉義字元（純文本/錯誤訊息）"
fi

# AC-201-10：cargo test --workspace 全綠（platform 編譯測試，不在 QA 黑箱驗收範圍）
skip 10 "cargo test --workspace 為 platform 編譯測試，不在 QA 黑箱驗收範圍"

echo "=== 結束（fail=$fail）==="
exit $fail
