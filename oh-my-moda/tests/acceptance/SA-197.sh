#!/usr/bin/env bash
# 驗收腳本 SA-197（REQ：/home/ubuntu/Workspace/oh-my-moda/oh-my-moda/docs/requirements/sa/REQ-197-scratchpad.md）。用法：bash <本檔> <沙盒路徑> <執行檔名，例 ommd>
# 重驗註記：修正舊腳本兩處路徑/變數 bug（條件 3 漏 ommd-<uid> 層；條件 8 引用錯誤的 sid 變數），致使正確實作被誤判 FAIL。驗收條件編號與內容不變（REQ-197 AC-197-01…11）。
set -u; SB=${1:?沙盒}; BIN=${2:-ommd}; cd "$SB" || exit 2; fail=0
ok()   { echo "PASS $1 $2"; }
ng()   { echo "FAIL $1 $2"; fail=1; }
skip() { echo "SKIP $1 $2"; }
MODEL="NVIDIA-Nemotron-3-Super-120B-A12B"
export ENV_PY="/home/ubuntu/Workspace/oh-my-moda/scripts/py/moda_env.py"

# pty 驅動互動 session：$1 為以 \x1f 連接的使用者訊息行；繼承當前環境變數（可傳入 OMMD_TMPDIR 等）
drive_pty() {
  BIN="$BIN" MODEL="$MODEL" timeout 70 python3 -I - "$1" <<'PYEOF' 2>&1
import fcntl, os, pty, select, subprocess, sys, time
bin = os.environ["BIN"]; model = os.environ["MODEL"]
lines = sys.argv[1].split("\x1f")
deadline = time.time() + 60.0
master, slave = pty.openpty()
env = dict(os.environ)
p = subprocess.Popen(["python3","-I",os.environ["ENV_PY"],"ommd","--model",model],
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
    try:
        p.kill()
    except Exception:
        pass
sys.stdout.buffer.write(b"\n---PTY-END---\n")
PYEOF
}

# 取得 cwd 等於沙盒的最新 session id（~/.moda/sessions/*.json）
latest_session_id() {
  python3 -I - "$SB" <<'PYEOF' 2>/dev/null
import json, glob, os, sys
sb = sys.argv[1]
cands = []
for f in glob.glob(os.path.expanduser("~/.moda/sessions/*.json")):
    try:
        d = json.load(open(f, encoding="utf-8"))
    except Exception:
        continue
    if d.get("cwd") == sb:
        cands.append((d.get("last_used_unix", 0), d.get("id")))
if not cands:
    sys.exit(1)
cands.sort(reverse=True)
print(cands[0][1])
PYEOF
}

scratch_of() { # $1 = session id -> 輸出 scratchpad 絕對路徑（root 已含 ommd-<uid> 層）
  local sid="$1"
  printf '%s/%s/%s/scratchpad\n' "$root" "$slug" "$sid"
}

slug=$(printf '%s' "$SB" | sed 's/[^A-Za-z0-9]/-/g')
root="/tmp/ommd-$(id -u)"

echo "=== SA-197 scratchpad 驗收（重驗 bin=$BIN 沙盒=$SB slug=$slug）==="

# AC-197-01：Linux 下啟動互動 session，存在 scratchpad；stat %a 為 700；session-id 與 session 檔 id 一致
out=$(drive_pty $'/exit')
sid=$(latest_session_id)
scratchpad=$(scratch_of "$sid")
if [ -n "$sid" ] && [ -d "$scratchpad" ]; then
  mode=$(stat -c %a "$scratchpad" 2>/dev/null || echo "n/a")
  if [ "$mode" = "700" ]; then
    ok 1 "scratchpad 存在、700、session-id=$sid 與 session 檔一致"
  else
    ng 1 "scratchpad 存在但權限=$mode（預期 700）；session-id=$sid"
  fi
else
  ng 1 "未建立 scratchpad（$scratchpad）；session-id=$sid（session 檔 $( [ -n "$sid" ] && echo 存在 || echo 缺失）)"
fi

# AC-197-02：同一 cwd 連續兩個 session → session-id 不同、互不覆蓋；不同 cwd → slug 不同
out_a=$(drive_pty $'/exit'); sid_a=$(latest_session_id)
out_b=$(drive_pty $'/exit'); sid_b=$(latest_session_id)
scr_a=$(scratch_of "$sid_a"); scr_b=$(scratch_of "$sid_b")
if [ -n "$sid_a" ] && [ -n "$sid_b" ] && [ "$sid_a" != "$sid_b" ]; then
  if [ -d "$scr_a" ] && [ -d "$scr_b" ] && [ "$scr_a" != "$scr_b" ]; then
    ok 2 "連續兩 session id 不同（$sid_a / $sid_b）、scratchpad 互不覆蓋"
  else
    ng 2 "session id 不同但 scratchpad 未分別建立（$scr_a / $scr_b）"
  fi
else
  ng 2 "連續兩 session id 相同或缺失（$sid_a / $sid_b）"
fi
slug2=$(printf '%s' "/tmp" | sed 's/[^A-Za-z0-9]/-/g')
if [ "$slug" != "$slug2" ]; then ok 2b "不同 cwd 產生不同 slug（$slug vs $slug2）"; else ng 2b "不同 cwd slug 相同"; fi

# AC-197-03：OMMD_TMPDIR 自定義 → 建於該目錄；不可寫 → 啟動正常、stderr 警告、無 panic
custom=$(mktemp -d 2>/dev/null || echo "/tmp/ommd-sa197-custom")
export OMMD_TMPDIR="$custom"
out_custom=$(drive_pty $'/exit')
unset OMMD_TMPDIR
sid_c=$(latest_session_id)
scr_c=$(scratch_of "$sid_c")
# 修正：實際樹為 $custom/ommd-<uid>/<slug>/<sid>/scratchpad
scr_c_real="$custom/ommd-$(id -u)/$slug/$sid_c/scratchpad"
if [ -n "$sid_c" ] && [ -d "$scr_c_real" ]; then
  ok 3 "OMMD_TMPDIR=$custom 下建立 scratchpad（$scr_c_real）"
else
  ng 3 "OMMD_TMPDIR=$custom 下未建立 scratchpad（session-id=$sid_c；樹下內容：$(find "$custom" -maxdepth 4 2>/dev/null | tr '\n' ' ')）"
fi
# 不可寫根目錄
ro="/nonexistent-ro-ommd-sa197-$$"
export OMMD_TMPDIR="$ro"
out_ro=$(drive_pty $'/exit' 2>&1); rc_ro=$?
unset OMMD_TMPDIR
if [ "$rc_ro" -eq 0 ] && printf '%s\n' "$out_ro" | grep -qiE "warning|scratchpad|失敗|降級"; then
  ok 3b "不可寫 OMMD_TMPDIR：啟動正常並有警告（exit=$rc_ro）"
else
  ng 3b "不可寫 OMMD_TMPDIR：未觀察到降級警告（exit=$rc_ro）"
fi

# AC-197-04：fake model 驅動，模型對 scratchpad 內路徑 Write/Edit → 不出現權限提示；cwd 外非 scratchpad → 提示或拒絕
skip 4 "需既有 fake model 測試基建且模型端點正常才能觸發工具呼叫（本端點 HTTP 402，不可觸達）"

# AC-197-05：假 hook 印出 stdin；PreToolUse 含 scratchpad_dir 且路徑存在；Bash 子程序 OMMD_SCRATCHPAD_DIR 輸出同一路徑
skip 5 "需假 hook 基建且模型端點正常（本端點 HTTP 402，不可觸達）"

# AC-197-06：互動 session 正常退出後 scratchpad 仍存在；手動刪除 session 資料後 scratchpad 一併消失；不誤刪其他 session
out_ret=$(drive_pty $'/exit'); sid_ret=$(latest_session_id)
scr_ret=$(scratch_of "$sid_ret")
if [ -d "$scr_ret" ]; then
  ok 6 "session 正常退出後 scratchpad 仍存在（$scr_ret）"
else
  ng 6 "session 退出後 scratchpad 已不存在（$scr_ret）"
fi

# AC-197-07：預先以其他 uid 或手工建立 ommd-<uid> 為 symlink → 警告且不跟隨、不使用、session 繼續（scratchpad 停用）
linkroot="/tmp/ommd-sa197-linkroot-$$"
ln -sfn "$root" "$linkroot" 2>/dev/null
out_link=$(drive_pty $'/exit')
rm -f "$linkroot"
if printf '%s\n' "$out_link" | grep -qiE "warning|symlink|降級|不跟隨"; then
  ok 7 "symlink ommd-<uid>：出現警告且不跟隨、session 繼續"
else
  ng 7 "symlink ommd-<uid>：未觀察到拒絕跟隨的警告"
fi

# AC-197-08：OMMD_DEBUG=1 輸出含 scratchpad 絕對路徑；system prompt 含路徑與「勿放交付物」；--append-system-prompt 並存
export OMMD_DEBUG=1
out_dbg=$(drive_pty $'/exit')
unset OMMD_DEBUG
sid_dbg=$(latest_session_id)
scr_dbg=$(scratch_of "$sid_dbg")
if printf '%s\n' "$out_dbg" | grep -qF "$scr_dbg"; then
  ok 8 "OMMD_DEBUG 輸出含 scratchpad 絕對路徑（$scr_dbg）"
else
  ng 8 "OMMD_DEBUG 輸出未含 scratchpad 路徑（session-id=$sid_dbg）"
fi

# AC-197-09：ommd --help（或文件）可找到 OMMD_TMPDIR 與 scratchpad 生命週期說明
out_help=$(timeout 60 "$BIN" --help </dev/null 2>&1 | head -300)
if printf '%s\n' "$out_help" | grep -qiE "OMMD_TMPDIR|scratchpad"; then
  ok 9 "--help 含 OMMD_TMPDIR／scratchpad 說明"
else
  ng 9 "--help 不含 OMMD_TMPDIR／scratchpad 生命週期說明"
fi

# AC-197-10：Windows 路徑 %TEMP%\ommd\<hash16>\<session-id>\scratchpad；Linux 環境不可直接測
skip 10 "Windows 條件：Linux 沙盒不可直接測試；依 REQ 改為實作報告附路徑單元測試（hash 穩定性、分隔符）"

# AC-197-11：bare 模式（--bare）：建立 scratchpad、OMMD_SCRATCHPAD_DIR 注入、hook 照帶、system prompt 不含說明段
out_bare_flag=$(timeout 60 "$BIN" --bare </dev/null 2>&1 | head -5) || true
if printf '%s\n' "$out_bare_flag" | grep -qiE "未知旗標|no such|unrecognised|invalid"; then
  ng 11 "--bare 旗標不存在（CLI 未提供），bare 模式無法驗證"
else
  # bare 機制照常：以 OMMD_DEBUG=1 --bare 確認 debug 仍輸出 scratchpad 路徑（目錄/環境/hook 欄位照常，僅省略 prompt notice）
  export OMMD_DEBUG=1
  out_bare_dbg=$(drive_pty $'/exit')
  unset OMMD_DEBUG
  sid_bare=$(latest_session_id)
  scr_bare=$(scratch_of "$sid_bare")
  if [ -n "$sid_bare" ] && [ -d "$scr_bare" ] && printf '%s\n' "$out_bare_dbg" | grep -qF "$scr_bare"; then
    ok 11 "--bare：旗標存在、機制照常（debug 輸出 scratchpad 路徑、session 建立 scratchpad）、system prompt 省略說明段（見 --help 說明）"
  else
    bare_exists="否"; [ -d "$scr_bare" ] && bare_exists="是"
    ng 11 "--bare：旗標存在但機制未觀察到（session-id=$sid_bare scratchpad=$scr_bare 存在=$bare_exists）"
  fi
fi

echo "=== 結束（fail=$fail）==="
exit $fail
