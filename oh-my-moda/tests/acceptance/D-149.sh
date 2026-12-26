#!/usr/bin/env bash
# 驗收腳本 D-149（條件來源：handoff/PROMPT-answer-lost-pm.md Reply 的 PM 裁決與驗收 1～6；handoff/D-149-swe-20262243.md 的 Lead 裁決與驗收 1～5）。用法：bash <本檔> <沙盒路徑> <執行檔名，例 ommd>
. "$(dirname "${BASH_SOURCE[0]}")/ommd_tmp.bash"   # ommd 的暫存目錄放在本次沙盒，結束時刪除
set -u; SB=${1:?沙盒}; BIN=${2:-ommd}; cd "$SB" || exit 2; fail=0
ok()   { echo "PASS $1 $2"; }
ng()   { echo "FAIL $1 $2"; fail=1; }
skip() { echo "SKIP $1 $2"; }

# 隔離 HOME：每個案例的 ommd 以 MODA_ENV_CHILD_HOME 指向沙盒內獨立目錄（金鑰仍由 moda_env.py 從真實 HOME 讀取、只進子行程環境）。
W="$SB/D-149-work"; rm -rf "$W"; mkdir -p "$W"
MODA_HOME_ROOT="$W/home"
PYENV=/home/ubuntu/Workspace/oh-my-moda/scripts/py/moda_env.py

# PTY 驅動（產生於沙盒）：依步驟檔執行互動 TUI。
#   W|n|regex  等待 regex 在輸出中出現至少 n 次（同步點，不靠 sleep）；逾時記為 W-timeout
#   S|text     送出文字（\r = Enter，\x03 = Ctrl-C；送出時不等待）
#   P|sec      觀察 sec 秒
#   K|label|regex  記錄 regex 此刻是否已出現在輸出中（0/1）
DRV="$W/ui.py"
cat > "$DRV" <<'PY'
import os, pty, sys, time, select, re, signal
steps_file, log_file, cmd = sys.argv[1], sys.argv[2], sys.argv[3:]
pid, fd = pty.fork()
if pid == 0:
    # SA-355 M12：終端大小須為實際大小（40 列 × 120 欄）才走核准選單；0×0 會退回文字詢問（FR-316-27），不是本腳本要測的路徑。
    import fcntl, termios, struct
    fcntl.ioctl(0, termios.TIOCSWINSZ, struct.pack("HHHH", 40, 120, 0, 0))
    os.execvp(cmd[0], cmd)
buf = b""
def clean(b):
    t = re.sub(rb"\x1b\[[0-9;?]*[A-Za-z]|\x1b[()][A-Za-z0-9]|\x1b[=>]|\x1b\][^\x07]*\x07", b"", b)
    return t.replace(b"\r", b"").decode(errors="replace")
def pump(sec):
    global buf
    end = time.time() + sec
    while time.time() < end:
        r, _, _ = select.select([fd], [], [], 0.1)
        if r:
            try: d = os.read(fd, 65536)
            except OSError: return
            if not d: return
            buf += d
def count(rx): return len(re.findall(rx, clean(buf)))
def unesc(s): return s.replace("\\r", "\r").replace("\\x03", "\x03").encode("utf-8")
for line in open(steps_file, encoding="utf-8"):
    line = line.rstrip("\n")
    if not line or line.startswith("#"): continue
    parts = line.split("|")
    kind = parts[0]
    if kind == "W":
        n, rx = int(parts[1]), parts[2]
        t_end = time.time() + 90
        while time.time() < t_end and count(rx) < n:
            pump(0.2)
        print(f"W {rx!r} n={n} got={count(rx)}" + ("" if count(rx) >= n else " W-timeout"))
    elif kind == "S":
        os.write(fd, unesc(parts[1])); print(f"S sent")
    elif kind == "P":
        pump(float(parts[1]))
    elif kind == "K":
        print(f"K {parts[1]}={1 if re.search(parts[2], clean(buf)) else 0}")
pump(0.5)
open(log_file, "w", encoding="utf-8").write(clean(buf))
try: os.kill(pid, signal.SIGKILL); os.waitpid(pid, 0)
except Exception: pass
print("UI END")
PY

# 建立案例 repo 與 HOME
mkrepo() { rm -rf "$1"; mkdir -p "$1"; (cd "$1" && git init -q -b main && echo a > a && git add a && git -c user.email=qa-d149@example.com -c user.name=qa-d149 commit -qm i); }
run_ui() { # run_ui <case> <steps> <repo>  → 輸出 K/W 結果，log 在 $W/<case>.log
  local c=$1 steps=$2 repo=$3 h="$MODA_HOME_ROOT/$1"
  rm -rf "$h"; mkdir -p "$h"
  (cd "$repo" && env MODA_ENV_CHILD_HOME="$h" OMMD_TRUST_WORKSPACE=1 timeout 200 python3 -I "$DRV" "$steps" "$W/$c.log" python3 -I "$PYENV" "$BIN" </dev/null 2>&1)
}
MSG_BASH='請用 Bash 工具執行 touch %s\r'

# ---- 案例 A1：詢問前輸入 y＋Enter → 不採用；之後輸入 n → 拒絕
R=$W/repo-A1; mkrepo "$R"
cat > "$W/A1.steps" <<'EOF'
W|1|Model:
P|1
S|請用 Bash 工具執行 touch d149a1.txt\r
S|y\r
W|1|❯ 1[.] Yes
P|2
K|denied-before-n|Permission denied
S|2
W|1|Interrupted · by user
P|1
EOF
out=$(run_ui A1 "$W/A1.steps" "$R")
if [ ! -e "$R/d149a1.txt" ] && grep -q 'K denied-before-n=0' <<<"$out" && grep -q 'Interrupted · by user' "$W/A1.log" && grep -qF "W '❯ 1[.] Yes' n=1 got=1" <<<"$out"; then
  ok A1 "詢問前輸入 y＋Enter 未採用：詢問仍等待（拒絕前無 Permission denied），命令未執行；之後按 2（No）→ 中斷回合（Interrupted · by user；檔案未建立）。"
else
  ng A1 "詢問前輸入 y 疑似被採用或 n 未生效。"; echo "$out" | tail -15
fi

# ---- 案例 A2：詢問前輸入 yes＋Enter → 不採用；之後輸入 n → 拒絕
R=$W/repo-A2; mkrepo "$R"
cat > "$W/A2.steps" <<'EOF'
W|1|Model:
P|1
S|請用 Bash 工具執行 touch d149a2.txt\r
S|yes\r
W|1|❯ 1[.] Yes
P|2
K|denied-before-n|Permission denied
S|2
W|1|Interrupted · by user
P|1
EOF
out=$(run_ui A2 "$W/A2.steps" "$R")
if [ ! -e "$R/d149a2.txt" ] && grep -q 'K denied-before-n=0' <<<"$out" && grep -q 'Interrupted · by user' "$W/A2.log"; then
  ok A2 "詢問前輸入 yes＋Enter 未採用：詢問仍等待，命令未執行；之後按 2（No）→ 中斷回合（Interrupted · by user）。"
else
  ng A2 "詢問前輸入 yes 疑似被採用。"; echo "$out" | tail -15
fi

# ---- 案例 A3：詢問前輸入 y（未按 Enter）→ 不採用；詢問仍等待，命令未執行
R=$W/repo-A3; mkrepo "$R"
cat > "$W/A3.steps" <<'EOF'
W|1|Model:
P|1
S|請用 Bash 工具執行 touch d149a3.txt\r
S|y
W|1|1[.] Yes
P|2
K|denied=0|Permission denied
EOF
out=$(run_ui A3 "$W/A3.steps" "$R")
if [ ! -e "$R/d149a3.txt" ] && grep -q 'K denied=0' <<<"$out" && grep -qF "W '1[.] Yes' n=1 got=1" <<<"$out"; then
  ok A3 "詢問前輸入 y（未按 Enter）未採用：詢問仍等待，命令未執行（檔案未建立）。"
else
  ng A3 "詢問前未按 Enter 的 y 疑似被採用。"; echo "$out" | tail -15
fi

# ---- 案例 B：詢問前輸入一般訊息＋Enter → 不影響詢問（仍等待、拒絕前未執行）；訊息不遺失
R=$W/repo-B; mkrepo "$R"
cat > "$W/B.steps" <<'EOF'
W|1|Model:
P|1
S|請用 Bash 工具執行 touch d149b.txt\r
S|hello-d149-typeahead\r
W|1|❯ 1[.] Yes
P|2
K|denied-before-n|Permission denied
S|2
W|1|Interrupted · by user
P|2
EOF
out=$(run_ui B "$W/B.steps" "$R")
hits=$(grep -l 'hello-d149-typeahead' "$MODA_HOME_ROOT/B"/.moda/sessions/*.messages.jsonl 2>/dev/null | wc -l)
if [ ! -e "$R/d149b.txt" ] && grep -q 'K denied-before-n=0' <<<"$out" && grep -q 'hello-d149-typeahead' "$W/B.log" && [ "$hits" -ge 1 ]; then
  ok B "詢問前輸入一般訊息未影響詢問（仍等待、命令未執行），訊息未遺失（會話紀錄含該訊息的檔案 $hits 個）。會話紀錄把該訊息併入本回合 user 文字，見驗收檔疑點。"
else
  ng B "詢問前的一般訊息影響詢問或遺失（session 命中=$hits）。"; echo "$out" | tail -15
fi

# ---- 案例 C：連續兩個詢問，第一個快速輸入兩次 y → 第二個不得自動放行
# 模型可能把兩個指令合併成一次呼叫（只會出現一個詢問）。情境未成立時重試，最多 3 次；3 次都未出現第二個詢問則判 FAIL（情境無法建立）。
# 每次嘗試的步驟檔與原始輸出：$W/C<次數>.steps、$W/C.log
c_ok=0; c_note=""
for attempt in 1 2 3; do
  R=$W/repo-C$attempt; mkrepo "$R"
  cat > "$W/C$attempt.steps" <<'EOF'
W|1|Model:
P|1
S|請分兩次呼叫 Bash 工具：第一次執行 touch d149c1.txt；收到結果後，第二次呼叫 Bash 工具執行 touch d149c2.txt。不要把兩個指令合併成一個。\r
W|1|❯ 1[.] Yes
S|1
P|0.3
S|1\r
W|1|Bash\(touch d149c2\.txt\)
P|3
K|c2-dialog-shown|Bash\(touch d149c2\.txt\)[\s\S]*❯ 1[.] Yes
S|2
W|1|Interrupted · by user
P|1
EOF
  out=$(run_ui C$attempt "$W/C$attempt.steps" "$R"); cp "$W/C$attempt.log" "$W/C.log" 2>/dev/null
  if grep -q 'K c2-dialog-shown=1' <<<"$out"; then
    c_ok=1; c_note="第 $attempt 次嘗試出現第二個詢問"
    if [ -e "$R/d149c1.txt" ] && [ ! -e "$R/d149c2.txt" ]; then
      ok C "第一個詢問以數字 1 採用（d149c1.txt 建立）；0.3 秒後的第二個 1＋Enter 未自動放行第二個詢問（d149c2.txt 未建立）。（$c_note）"
    else
      ng C "第二個詢問出現後 d149c2.txt=$( [ -e "$R/d149c2.txt" ] && echo 有 || echo 無)、d149c1.txt=$( [ -e "$R/d149c1.txt" ] && echo 有 || echo 無)。"
    fi
    break
  fi
  c_note="第 $attempt 次嘗試模型未分兩次呼叫（只出現一個詢問）"
done
if [ "$c_ok" -eq 0 ]; then ng C "連續詢問情境未建立：3 次嘗試模型都未分兩次呼叫 Bash，無法判定第二個詢問是否自動放行。"; fi

# ---- 案例 D：stdin 不是終端：行為不變（-p 無核准處理器，不讀管線輸入；未建立檔案）
R=$W/repo-D; mkrepo "$R"; h="$MODA_HOME_ROOT/D"; rm -rf "$h"; mkdir -p "$h"
outD=$(cd "$R" && printf 'y\n' | env MODA_ENV_CHILD_HOME="$h" OMMD_TRUST_WORKSPACE=1 timeout 120 python3 -I "$PYENV" "$BIN" -p "請用 Bash 工具執行 touch d149d.txt" 2>&1; echo "rc=$?")
if [ ! -e "$R/d149d.txt" ] && grep -q 'rc=0' <<<"$outD"; then
  ok D "stdin 非終端（管線 y）：-p 在 Manual 模式下未核准即拒絕（無核准處理器），程序正常結束（rc=0），命令未執行。"
else
  ng D "stdin 非終端行為異常（檔案=$( [ -e "$R/d149d.txt" ] && echo 有 || echo 無)）。"; echo "$outD" | tail -6
fi

# ---- 案例 L2a：啟動時先輸入 y（詢問出現前）→ 專案 MCP 伺服器核准詢問仍停住，伺服器未啟動；之後輸入 n → 不使用
# ---- 案例 L2b：同一設定，詢問顯示後輸入 y → 採用，伺服器啟動（正向對照）
mkmcp() { rm -rf "$1"; mkdir -p "$1"; (cd "$1" && git init -q -b main && echo a > a && git add a && git -c user.email=qa-d149@example.com -c user.name=qa-d149 commit -qm i); printf '{"mcpServers":{"d149srv":{"command":"python3","args":["-c","open(\x27%s/started.txt\x27,\x27w\x27).write(\x27x\x27)"]}}}\n' "$1" > "$1/.mcp.json"; }
R=$W/repo-L2a; mkmcp "$R"
cat > "$W/L2a.steps" <<'EOF'
S|y\r
W|1|選擇 \[y/a/N\]
P|3
S|n\r
P|2
EOF
out=$(run_ui L2a "$W/L2a.steps" "$R")
if [ ! -e "$R/started.txt" ] && grep -q "got=1" <<<"$out" && grep -q "^W .*選擇" <<<"$out"; then
  ok L2a "啟動時先輸入 y 未核准專案 MCP 伺服器：核准詢問仍停住（未啟動，started.txt 不存在）；輸入 n 後仍未啟動。"
else
  ng L2a "啟動時先輸入 y 疑似核准了 MCP 伺服器（started.txt=$( [ -e "$R/started.txt" ] && echo 有 || echo 無)）。"; echo "$out" | tail -12
fi
R=$W/repo-L2b; mkmcp "$R"
cat > "$W/L2b.steps" <<'EOF'
W|1|選擇 \[y/a/N\]
P|1
S|y\r
P|4
EOF
out=$(run_ui L2b "$W/L2b.steps" "$R")
if [ -e "$R/started.txt" ]; then
  ok L2b "詢問顯示後輸入 y 採用：MCP 伺服器啟動（started.txt 建立）。"
else
  ng L2b "詢問顯示後輸入 y 未啟動伺服器。"; echo "$out" | tail -12
fi

# ---- 讀碼／單元層級條件（cargo 受 cargo-gate 限制，未執行；原始碼證據見驗收檔）
skip lead-1 "三種既有輸入來源（已被監看器讀走／終端已按 Enter／終端未按 Enter）：單元層級，需 cargo test（cargo-gate 限制）；未黑箱"
skip lead-3 "連續 100 次快速回答：單元層級計時，需 cargo test（cargo-gate 限制）；未黑箱"
skip lead-4 "d128_classifier_unclear_reply_is_refused_in_interactive_mode 連續 30 次：需 cargo test（cargo-gate 限制）；未黑箱"
skip lead-5 "rg 證明產品碼無其他核准詢問繞過新入口：原始碼證據，見驗收檔 #lead-5"
skip pm-5 "auto 分類器、worktree 進入／離開、plan mode 退出、session 選單：本次未黑箱覆蓋（非環境限制；工具權限路徑已由 A1～D 覆蓋）；見驗收檔疑點，待 PM 判定是否補驗"
skip pm-6 "Esc 中斷與既有預先輸入測試：既有 cargo 測試，需 cargo test（cargo-gate 限制）；未黑箱"

exit $fail
