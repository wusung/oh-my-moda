#!/usr/bin/env bash
# 驗收腳本 D-297（REQ：/home/ubuntu/Workspace/oh-my-moda/oh-my-moda/docs/requirements/sa/REQ-207-interactive-layout.md，AC-207-16 #3；部署 ommd @ e88564be6）
# 用法：bash <本檔> <沙盒路徑> <執行檔名，例 ommd>
# 作法：Python pty 前景 PTY（非 tmux/script 分離執行），每個情境獨立啟動 ommd，送單一 /resume 命令並檢查。
set -u; SB=${1:?沙盒}; BIN=${2:-ommd}; cd "$SB" || exit 2; fail=0

ok()   { echo "PASS $1 $2"; }
ng()   { echo "FAIL $1 $2"; fail=1; }
skip() { echo "SKIP $1 $2"; }

# 全新隔離 home，避免舊會話殘留
HOME=$(mktemp -d "$SB/D-297-home-XXXXXX"); mkdir -p "$HOME/.ommd"
echo '{}' > "$HOME/.ommd/settings.json"

run_one() {
  # $1 = 情境標籤，$2 = 要送的命令；輸出 RESULT 行到 stdout
  local tag="$1" cmd="$2"
  local TMPD
  TMPD=$(mktemp -d "$SB/acc-D297-XXXXXX") || return 1
  mkdir -p "$TMPD/proj" "$TMPD/tmpd"
  cat > "$TMPD/drive.py" <<'PYEOF'
import os, pty, sys, time, select, re
BIN = sys.argv[1]; HOME = sys.argv[2]; PROJ = sys.argv[3]; TMPD = sys.argv[4]; CMD = sys.argv[5]
env = dict(os.environ)
env.update(HOME=HOME, SHELL="/bin/bash", TERM="xterm-256color", LANG="C.UTF-8",
           OMMD_TRUST_WORKSPACE="1", OMMD_TMPDIR=TMPD)
os.makedirs(HOME + "/.ommd", exist_ok=True)
with open(HOME + "/.ommd/settings.json", "w") as f:
    f.write("{}")
ansi = re.compile(r"\x1b\[[0-9;]*[A-Za-z]")
pid, fd = pty.fork()
if pid == 0:
    os.execvpe(BIN, [BIN, "--name", "work", "--trust-workspace"], env)
else:
    state = {"out": ""}
    def drain(t=12):
        t0 = time.time()
        while time.time() - t0 < t:
            r, _, _ = select.select([fd], [], [], 0.3)
            if r:
                try:
                    data = os.read(fd, 8192)
                except OSError:
                    break
                if not data:
                    break
                state["out"] += data.decode("utf-8", errors="replace")
            _, st = os.waitpid(pid, os.WNOHANG)
            if st != 0:
                break
    def clean(s): return ansi.sub("", s)
    def has_unknown(): return "Unknown command" in clean(state["out"])
    def has_not_found_any(): return "找不到會話:" in clean(state["out"])
    def has_not_found(name): return ("找不到會話: " + name) in clean(state["out"])
    def divider_is_full():
        for l in clean(state["out"]).splitlines():
            if re.fullmatch(r"─+", l.strip()): return True
        return False
    def divider_has(name):
        pat = re.compile(r"─+\s+" + re.escape(name) + r"\s*─\s*$")
        for l in clean(state["out"]).splitlines():
            if pat.search(l): return True
        return False
    try:
        drain(12)  # ready
        if CMD:
            os.write(fd, CMD.encode())
            time.sleep(1.5)
            drain(12)
        print("RESULT unknown=" + str(has_unknown()))
        print("RESULT divider_full=" + str(divider_is_full()))
        print("RESULT divider_done=" + str(divider_has("done")))
        print("RESULT notfound_any=" + str(has_not_found_any()))
        print("RESULT notfound_Done=" + str(has_not_found("Done")))
        print("RESULT picker=" + str(("Resume which session" in clean(state["out"]))))
    finally:
        try: os.close(fd)
        except: pass
        try: os.kill(pid, 9)
        except: pass
    sys.exit(0)
PYEOF
  python3 -I "$TMPD/drive.py" "$BIN" "$HOME" "$TMPD/proj" "$TMPD" "$cmd" > "$TMPD/result.txt" 2>&1
  local rc=$?
  cat "$TMPD/result.txt"
  rm -rf "$TMPD"
  return $rc
}

get_var() {
  # $1 = 結果文件內容，$2 = 變數名
  echo "$1" | grep "^RESULT $2=" | head -1 | cut -d= -f2-
}

# 情境 A：/clear done → 分隔線應為整列
A_OUT=$(run_one "A" $'/clear done\n')
A_unknown=$(get_var "$A_OUT" unknown)
A_divider_full=$(get_var "$A_OUT" divider_full)

# 情境 B：/resume nonexistent-session-xyz → 不回 Unknown command，輸出找不到會話
B_OUT=$(run_one "B" $'/resume nonexistent-session-xyz\n')
B_unknown=$(get_var "$B_OUT" unknown)
B_notfound=$(get_var "$B_OUT" notfound_any)

# 情境 C：/resume Done（大小寫差異） → 精確比對，找不到會話
C_OUT=$(run_one "C" $'/resume Done\n')
C_unknown=$(get_var "$C_OUT" unknown)
C_notfound=$(get_var "$C_OUT" notfound_Done)

# 情境 D：/resume（無參數） → 開啟選單
D_OUT=$(run_one "D" $'/resume\n')
D_picker=$(get_var "$D_OUT" picker)

# 判定
# 條件 1：/clear done 不回 Unknown，分隔線整列
if [ "${A_unknown:-False}" = "False" ] && [ "${A_divider_full:-False}" = "True" ]; then
  ok 1 "/clear done：不回 Unknown command，分隔線整列 ─"
else
  ng 1 "/clear done：unknown=${A_unknown:-<unset>} divider_full=${A_divider_full:-<unset>}"
fi

# 條件 2：/resume <不存在> 不回 Unknown，輸出找不到會話
if [ "${B_unknown:-False}" = "False" ] && [ "${B_notfound:-False}" = "True" ]; then
  ok 2 "/resume <不存在>：不回 Unknown command，輸出「找不到會話」"
else
  ng 2 "/resume <不存在>：unknown=${B_unknown:-<unset>} notfound_done=${B_notfound:-<unset>}"
fi

# 條件 3：/resume 無參數開選單
if [ "${D_picker:-False}" = "True" ]; then
  ok 3 "/resume（無參數）：開啟選單，行為不變"
else
  ng 3 "/resume（無參數）：未開啟選單（picker=${D_picker:-<unset>}）"
fi

# 條件 4：名稱精確比對（大小寫差異視為找不到）
if [ "${C_unknown:-False}" = "False" ] && [ "${C_notfound:-False}" = "True" ]; then
  ok 4 "/resume Done（大小寫差異）：精確比對，視為找不到會話"
else
  ng 4 "/resume Done：unknown=${C_unknown:-<unset>} notfound_Done=${C_notfound:-<unset>}"
fi

# 條件 5（主要條件）：/resume <存在的名稱> 切換成功，分隔線為 ` done ─`；對照：送出前（/clear done 之後）沒有該字串
# 分隔線以游標定位繪製，原始位元組流比對不可靠，改用 tmux 私有 socket 的 capture-pane 還原畫面
E=$(mktemp -d "$SB/E-XXXX"); mkdir -p "$E/h/.ommd" "$E/p" "$E/t"; echo '{}' > "$E/h/.ommd/settings.json"
T() { tmux -S "$E/s" -f /dev/null "$@"; }
T new-session -d -s q297 -x 100 -y 30 -c "$E/p" "env -i PATH='$PATH' SHELL=/bin/bash TERM=xterm-256color LANG=C.UTF-8 HOME='$E/h' OMMD_TRUST_WORKSPACE=1 OMMD_TMPDIR='$E/t' OMMD_BASE_URL='${OMMD_BASE_URL:-http://127.0.0.1:9}' OMMD_API_KEY=qa-fake-key OMMD_MODEL=moda '$(command -v "$BIN")' --name work; sleep 60"
say() { T send-keys -t q297 -l "$1"; sleep 1; T send-keys -t q297 C-m; sleep 3; }
for i in $(seq 1 40); do T capture-pane -p -t q297 | grep -q '^❯' && break; sleep 0.5; done; sleep 2
say '/clear done'; before=$(T capture-pane -p -t q297)
say '/resume done'; after=$(T capture-pane -p -t q297)
T kill-server
if ! grep -q '─ done ─$' <<<"$before" && grep -q '─ done ─$' <<<"$after" && ! grep -q 'Unknown command' <<<"$after"; then
  ok 5 "/resume done：送出前無「 done ─」分隔線，送出後出現；無 Unknown command"
else
  ng 5 "/resume done：畫面如下"; echo "--- before"; echo "$before" | tail -8; echo "--- after"; echo "$after" | tail -8
fi

# 對照：不存在的命令必須出現 Unknown command，證明上列「沒有 Unknown」的偵測有效
F_OUT=$(run_one "F" $'/nosuchcmd-d297\n'); F_unknown=$(get_var "$F_OUT" unknown)
if [ "${F_unknown:-False}" = "True" ]; then ok 0 "對照：/nosuchcmd-d297 出現 Unknown command"; else ng 0 "對照：偵測不到 Unknown command（unknown=${F_unknown:-<unset>}）"; fi

rm -rf "$HOME"
exit $fail
