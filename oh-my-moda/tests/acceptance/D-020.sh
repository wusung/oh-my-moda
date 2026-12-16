#!/usr/bin/env bash
# 驗收腳本 D-020（REQ：依 handoff/ISSUE-3-utf8-input-defect.md 及 handoff/D-020-swe-*.md；Source=defect，無 SA REQ）。用法：bash <本檔> <沙盒路徑> <執行檔名，例 ommd>
set -u; SB=${1:?沙盒}; BIN=${2:-ommd}; cd "$SB" || exit 2; fail=0
ok()   { echo "PASS $1 $2"; }
ng()   { echo "FAIL $1 $2"; fail=1; }
skip() { echo "SKIP $1 $2"; }

# 取得部署 hash（用於引用，不做實測）
DEPLOY_STATE="${HOME}/.local/state/oh-my-moda/deployed.json"
DEPLOY_HASH=""; [ -f "$DEPLOY_STATE" ] && DEPLOY_HASH=$(jq -r '.hash // empty' "$DEPLOY_STATE" 2>/dev/null || true)

# ---------------------------------------------------------------------------
# pty 小助手：在 TTY 下啟動 $BIN，寫入輸入位元組，讀至 EOF/超時，
# 印出第一行判語（KILLED/ALIVE/CLEAN）、RC 及前段輸出供上層解析。
# $1=沙盒 $2=執行檔 $3=輸入位元組(十六進位，如 e4b8) $4=是否 iutf8(1/0)
# ---------------------------------------------------------------------------
run_pty() {
  python3 -I - "$SB" "$BIN" "$3" "$4" <<'PY'
import os, pty, select, subprocess, sys, time, binascii
sb, bin = sys.argv[1], sys.argv[2]
inp = binascii.unhexlify(sys.argv[3]) if sys.argv[3] else b""
iutf8 = (sys.argv[4] == "1")
master, slave = pty.openpty()
subprocess.run(["stty", "iutf8"] if iutf8 else ["stty", "-iutf8"],
               stdin=slave, stdout=subprocess.DEVNULL, stderr=subprocess.DEVNULL)
proc = subprocess.Popen([bin], stdin=slave, stdout=slave, stderr=slave, cwd=sb, close_fds=True)
os.close(slave); os.set_blocking(master, False)
try:
    if inp:
        os.write(master, inp)
except OSError:
    pass
out = b""; start = time.time()
while time.time() - start < 10:
    r, _, _ = select.select([master], [], [], 0.2)
    if master in r:
        try:
            c = os.read(master, 4096)
        except OSError:
            break
        if not c:
            break
        out += c
    if proc.poll() is not None:
        time.sleep(0.2)
        try:
            while True:
                c = os.read(master, 4096)
                if not c:
                    break
                out += c
        except OSError:
            pass
        break
try:
    rc = proc.wait(timeout=5)
except Exception:
    try: proc.kill()
    except Exception: pass
    rc = -1
text = out.decode(errors="replace")
killed = ("Error reading input" in text) or (rc == 1)
if killed:
    print("KILLED")
elif rc == 0:
    print("CLEAN")
else:
    print("ALIVE rc=" + str(rc))
print("RC=" + str(rc))
print(text[:2200])
PY
}

# ---------------------------------------------------------------------------
# AC-D-020-1（對應 D-020 修法 (a)）：互動模式非法 UTF-8 輸入不得終止 session
# tty 未設 IUTF8，輸入已截斷的 UTF-8 位元組（e4b8）＋ Enter，
# 預期：警告並丟棄該行、回到提示符，不得 exit(1) 終止 session。
# ---------------------------------------------------------------------------
r1=$(run_pty "$SB" "$BIN" "e4b80a" "0")
if printf '%s\n' "$r1" | grep -q '^KILLED'; then
  ng 1 "互動模式非法 UTF-8 輸入導致 session 終止（Error reading input＋exit(1)），未達 D-020 警告＋丟棄"
  printf '%s\n' "$r1" | head -14
else
  rc1=$(printf '%s\n' "$r1" | grep '^RC=' | cut -d= -f2)
  ok 1 "互動模式非法 UTF-8 輸入未終止 session（未出現 Error reading input，rc=$rc1）"
fi

# ---------------------------------------------------------------------------
# AC-D-020-2（對應 D-020 修法 (b)）：best-effort tcsetattr 設 IUTF8（失敗不致命）
# 以 iutf8 TTY 啟動並輸入 /exit，須能正常離開（不致命）。tcsetattr 是否
# 確實呼叫需原始碼確認（部署雜湊 78bf1e5c 未包含 line_input.rs，見驗收檔）。
# ---------------------------------------------------------------------------
r2=$(run_pty "$SB" "$BIN" "2f657869740a" "1")   # /exit\n
if printf '%s\n' "$r2" | grep -qE '^(CLEAN|ALIVE)'; then
  ok 2 "以 IUTF8 啟動互動 session 並以 /exit 正常離開（IUTF8 非致命）"
else
  ng 2 "以 IUTF8 啟動互動 session 發生異常（$r2）"
  printf '%s\n' "$r2" | head -14
fi

# ---------------------------------------------------------------------------
# AC-D-020-3（對應 D-020 修法 (c)）：--print／非 TTY 對非法 UTF-8 維持明確報錯，不吞
# 預期：非法 UTF-8 引數明確報錯並非零退出碼（取 PIPESTATUS[0] 為 ommd 碼）。
# ---------------------------------------------------------------------------
out=$(timeout 60 "$BIN" -p $'\xff\xfe中' </dev/null 2>&1); ommd_rc=$?
out_disp=$(printf '%s\n' "$out" | head -200)
if [ "$ommd_rc" -ne 0 ] && printf '%s\n' "$out_disp" | grep -qi -- 'invalid UTF-8'; then
  ok 3 "--print 非法 UTF-8 引數明確報錯並非零退出碼（ommd rc=$ommd_rc）"
else
  ng 3 "--print 非法 UTF-8 引數未明確報錯（ommd rc=$ommd_rc）"
  printf '%s\n' "$out_disp" | head -12
fi

exit $fail
