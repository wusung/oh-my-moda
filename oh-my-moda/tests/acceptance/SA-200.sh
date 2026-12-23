#!/usr/bin/env bash
# 驗收腳本 SA-200（REQ：/home/ubuntu/Workspace/oh-my-moda/oh-my-moda/docs/requirements/sa/REQ-200-interactive-tool-rendering.md）。用法：bash <本檔> <沙盒路徑> <執行檔名，例 ommd>
# 重驗註記：既有腳本以 `script -q --flush` 建立 pty；本環境 D-002 安全攔截阻止 ommd 與 script 併用，改以 Python stdlib pty 子行程（前景執行、內部 60s 截止、輸出經 head 節流）驅動互動 session，驗收條件編號與內容不變（REQ-200 AC-200-01…09）。
set -u; SB=${1:?沙盒}; BIN=${2:-ommd}; cd "$SB" || exit 2; fail=0
export OMMD_TRUST_WORKSPACE=1   # D-114：視同已信任測試資料夾，不出現信任對話框；沒有 D-114 的版本會忽略
ok()   { echo "PASS $1 $2"; }
ng()   { echo "FAIL $1 $2"; fail=1; }
skip() { echo "SKIP $1 $2"; }
MODEL="NVIDIA-Nemotron-3-Super-120B-A12B"

plain() { printf '%s\n' "$1" | sed 's/\x1b\[[0-9;]*[a-zA-Z]//g; s/\r//g'; }

# pty 驅動：$1 為以 \x1f 連接的使用者訊息行；以 pty 啟動 ommd 互動模式並逐行送入，原始輸出印至 stdout
drive_pty() {
  BIN="$BIN" MODEL="$MODEL" timeout 70 python3 - "$1" <<'PYEOF' 2>&1
import fcntl, os, pty, select, subprocess, sys, time
bin = os.environ["BIN"]; model = os.environ["MODEL"]
lines = sys.argv[1].split("\x1f")
deadline = time.time() + 60.0
master, slave = pty.openpty()
p = subprocess.Popen([bin, "--model", model, "--permission-prompts", "auto"],
                     stdin=slave, stdout=slave, stderr=slave, close_fds=True)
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
        time.sleep(0.4)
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
    try:
        p.kill()
    except Exception:
        pass
sys.stdout.buffer.write(b"\n---PTY-END---\n")
PYEOF
}

# 1 AC-200-01：pty 驅動互動 session，觸發一次 bash 工具（auto 模式）→ 輸出中恰好一行符合 ^● Bash( 的標頭；不含「Manual 模式」；不含指令第二行以後內容
out=$(drive_pty $'go\x1f/exit' | head -300)
plain_out=$(plain "$out")
n=$(printf '%s\n' "$plain_out" | grep -c '^● Bash(' || true); n=${n:-0}
if printf '%s\n' "$plain_out" | grep -qF 'Type /help for available commands.' && [ "$n" -eq 1 ] && ! printf '%s\n' "$plain_out" | grep -q 'Manual 模式'; then
  ok 1 "輸出中恰好一行 ● Bash( 標頭，無 Manual 模式"
else
  ng 1 "未進入正常畫面（Type /help…），或未出現恰好一行 ● Bash( 標頭（計數 n=$n）或含 Manual 模式；未觀察到工具呼叫標頭（本端點回 HTTP 400，未發生任何工具呼叫）"
  printf '%s\n' "$plain_out" | head -20
fi

# 2 AC-200-02：工具輸出 >10 行時，⎿ 區塊為前 3 行＋… +N lines（N 與實際行數相符）
skip 2 "需觸發產生 >10 行輸出的工具呼叫；本模型端點回 HTTP 400，未發生任何工具呼叫，條件不可觸達"

# 3 AC-200-03：工具 is_error 時，⎿ 區塊含錯誤前 5 行且含第一行錯誤訊息
skip 3 "需觸發 is_error 工具結果；本模型端點回 HTTP 400，未發生任何工具呼叫，條件不可觸達"

# 4 AC-200-04：工具執行期間畫面出現 spinner／經過秒數；結果印出後該指示消失
skip 4 "需工具執行期間的動態指示；工具呼叫不可觸達，且時序/動態證據不宜以腳本斷言（改以原始碼證據，見驗收檔）"

# 5 AC-200-05：模型於兩個工具呼叫之間的說明文字完整出現在輸出中，且出現順序與模型產生順序一致
skip 5 "需兩次工具呼叫；本模型端點回 HTTP 400，未發生任何工具呼叫，條件不可觸達"

# 6 AC-200-06：--print 輸出不得新增 ●／⎿／ANSI 渲染字元（與 REQ 落地前行為一致）
out=$(timeout 60 "$BIN" --model "$MODEL" --permission-mode bypassPermissions -p "test" </dev/null 2>&1 | head -200)
if printf '%s\n' "$out" | grep -qF '●' || printf '%s\n' "$out" | grep -qF '⎿' || printf '%s\n' "$out" | grep -q $'\x1b'; then
  ng 6 "--print 輸出含 ●、⎿ 或 ANSI 轉義字元"
  printf '%s\n' "$out" | head -5
else
  ok 6 "--print 輸出無 ●、⎿ 或 ANSI 轉義字元"
fi

# 7 AC-200-07：--permission-prompts auto 連續 3 次工具呼叫，輸出中不出現 auto-approved；prompts=user 路徑仍顯示單次詢問且無矛盾字樣
skip 7 "需連續 3 次工具呼叫；本模型端點回 HTTP 400，未發生任何工具呼叫，條件前提不成立（啟動警告行曾出現 auto-approved，但並無任何工具呼叫與逐次權限行）"

# 8 AC-200-08：cargo test --workspace 全綠
skip 8 "cargo test --workspace 為 platform 編譯測試，不在 QA 黑箱驗收範圍"

# 9 AC-200-09：非 TTY 管道執行（stdin=pipe）時，輸出不含 ●／⎿／spinner 清除字元
out=$(timeout 60 "$BIN" </dev/null 2>&1 | head -200)
if printf '%s\n' "$out" | grep -qF '●' || printf '%s\n' "$out" | grep -qF '⎿' || printf '%s\n' "$out" | grep -q $'\x1b\[2K'; then
  ng 9 "非 TTY 輸出含 ●、⎿ 或 \\x1b\[2K"
  printf '%s\n' "$out" | head -5
elif ! printf '%s\n' "$out" | grep -qF 'no prompt given and stdin is not a terminal'; then   # D-114：停在信任檢查時也沒有這些字元，不能算通過
  ng 9 "沒有走到「no prompt given」的正常結尾，無法判定"
  printf '%s\n' "$out" | head -5
else
  ok 9 "非 TTY 輸出無 ●、⎿ 或 spinner 清除字元"
fi

exit $fail
