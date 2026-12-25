#!/usr/bin/env bash
# 驗收腳本 D-155（條件來源：backlog D-155＋handoff/D-149-swe-20262243.md 文末裁決；獨立子命令的終端詢問不採用詢問出現前的輸入）。用法：bash <本檔> <沙盒路徑> <執行檔名，例 ommd>
. "$(dirname "${BASH_SOURCE[0]}")/ommd_tmp.bash"   # ommd 的暫存目錄放在本次沙盒，結束時刪除
set -u; SB=${1:?沙盒}; BIN=${2:-ommd}; cd "$SB" || exit 2; fail=0
ok()   { echo "PASS $1 $2"; }
ng()   { echo "FAIL $1 $2"; fail=1; }
skip() { echo "SKIP $1 $2"; }

# 隔離 HOME（INCIDENT-claude-json-purge）：所有使用者層路徑（~/.moda、~/.config/ommd、~/.ommd）都落在沙盒。
export HOME="$SB/D-155-home"; rm -rf "$HOME"; mkdir -p "$HOME"
W="$SB/D-155-work"; rm -rf "$W"; mkdir -p "$W"

# PTY 驅動（產生於沙盒，不進 repo）：spawn 子命令於 pty；--ta 於 spawn 後立刻送出（詢問出現前的輸入）；
# --wait 等詢問出現（同步點，不靠 sleep）；--then 詢問出現後才送出（正向對照）；--hold 秒數內觀察子行程是否仍在等待。
DRV="$W/drive.py"
cat > "$DRV" <<'PY'
import os, pty, sys, time, select, re, argparse, signal
ap = argparse.ArgumentParser()
ap.add_argument("--timeout", type=float, default=30)
ap.add_argument("--ta", default="-")
ap.add_argument("--wait", required=True)
ap.add_argument("--then", default="-")
ap.add_argument("--hold", type=float, default=3)
ap.add_argument("--log", required=True)
ap.add_argument("cmd", nargs=argparse.REMAINDER)
a = ap.parse_args()
cmd = a.cmd[1:] if a.cmd and a.cmd[0] == "--" else a.cmd
def unesc(s): return s.encode().decode("unicode_escape").encode()
pid, fd = pty.fork()
if pid == 0:
    os.execvp(cmd[0], cmd)
buf = b""; pat = re.compile(a.wait.encode())
def pump(sec):
    global buf
    got = 0; end = time.time() + sec
    while time.time() < end:
        r, _, _ = select.select([fd], [], [], 0.1)
        if r:
            try: d = os.read(fd, 65536)
            except OSError: return got, False
            if not d: return got, False
            buf += d; got += len(d)
        try:
            p, _ = os.waitpid(pid, os.WNOHANG)
            if p: return got, False
        except ChildProcessError: return got, False
    return got, True
def alive():
    try:
        p, _ = os.waitpid(pid, os.WNOHANG)
        return p == 0
    except ChildProcessError:
        return False
ta_pre = 0
if a.ta != "-":
    ta_pre = 0 if pat.search(buf) else 1
    os.write(fd, unesc(a.ta))
prompt = 0; hold_bytes = 0; answered = 0; t_end = time.time() + a.timeout
while time.time() < t_end:
    _, gone = pump(0.2)
    if pat.search(buf): prompt = 1; break
    if gone or not alive(): break
alive_hold = 0; hold_bytes = 0
if prompt:
    if a.then != "-":
        os.write(fd, unesc(a.then)); answered = 1
    else:
        hold_bytes, _ = pump(a.hold)
    alive_hold = 1 if alive() else 0
exit_s = "killed"
t_end = time.time() + (a.timeout if answered else 1)
while time.time() < t_end:
    _, gone = pump(0.2)
    try:
        p, st = os.waitpid(pid, os.WNOHANG)
        if p:
            exit_s = str(os.waitstatus_to_exitcode(st)); break
    except ChildProcessError:
        exit_s = "gone"; break
if exit_s == "killed":
    try: os.kill(pid, signal.SIGKILL); os.waitpid(pid, 0)
    except Exception: pass
with open(a.log, "wb") as f: f.write(buf)
clean = re.sub(rb"\x1b\[[0-9;?]*[A-Za-z]", b"", buf).decode(errors="replace")
print(clean[-1200:])
print(f"DRV ta_pre={ta_pre} prompt={prompt} answered={answered} alive_hold={alive_hold} hold_bytes={hold_bytes} exit={exit_s}")
PY
drv() { # drv <home> <cwd> <ta|-> <wait-regex> <then|-> <log> <cmd...>
  local h=$1 c=$2 ta=$3 wt=$4 th=$5 log=$6; shift 6
  (cd "$c" && env HOME="$h" timeout 120 python3 -I "$DRV" --timeout 25 --ta "$ta" --wait "$wt" --then "$th" --hold 3 --log "$log" -- "$@" </dev/null 2>&1)
}
drvline() { grep '^DRV ' <<<"$1" | tail -1; }

# ---- 測試資料：purge 需要已有專案資料（以一次模型呼叫產生 session），各案例複製同一份
PROJ="$W/proj"; mkdir -p "$PROJ"; (cd "$PROJ" && git init -q && echo x > a && git add a && git -c user.email=qa-d155@example.com -c user.name=qa-d155 commit -qm i)
BASE="$SB/D-155-home/base"; mkdir -p "$BASE"
(cd "$PROJ" && env HOME="$BASE" timeout 120 "$BIN" --permission-mode bypassPermissions -p "回覆 ok" </dev/null >/dev/null 2>&1)
nsess() { find "$1/.moda/sessions" -name '*.json' 2>/dev/null | wc -l; }
base_n=$(nsess "$BASE")
[ "$base_n" -ge 1 ] || echo "# 注意：基底沙盒未產生 session（$base_n），purge 案例會不成立"

# ==== 1～4 purge：詢問 "Proceed? [y/N]"
for case in "1 y\\n" "2 yes\\n" "3 y"; do
  id=${case%% *}; ta=${case#* }
  h="$SB/D-155-home/p$id"; rm -rf "$h"; mkdir -p "$h"; cp -a "$BASE/." "$h/"
  out=$(drv "$h" "$PROJ" "$ta" 'Proceed\? \[y/N\]' - "$W/purge-$id.log" "$BIN" purge "$PROJ")
  l=$(drvline "$out"); n=$(nsess "$h")
  if grep -q 'prompt=1' <<<"$l" && grep -q 'alive_hold=1' <<<"$l" && grep -q 'ta_pre=1' <<<"$l" && [ "$n" -ge 1 ]; then
    ok "$id" "purge：詢問前輸入「$ta」（ta_pre=1）未採用；詢問仍在等待（alive_hold=1），session 仍在（$n 個）。$l"
  else
    ng "$id" "purge：詢問前輸入「$ta」疑似被採用或判定不成立（session=$n）。$l"; echo "$out" | tail -12
  fi
done
# 4 purge 正向對照：詢問顯示後輸入 y → 採用、刪除
h="$SB/D-155-home/p4"; rm -rf "$h"; mkdir -p "$h"; cp -a "$BASE/." "$h/"
out=$(drv "$h" "$PROJ" - 'Proceed\? \[y/N\]' 'y\n' "$W/purge-4.log" "$BIN" purge "$PROJ")
l=$(drvline "$out"); n=$(nsess "$h")
if grep -q 'answered=1' <<<"$l" && [ "$n" -eq 0 ]; then
  ok 4 "purge 正向：詢問顯示後輸入 y → 刪除（session 0 個）。$l"
else
  ng 4 "purge 正向對照失敗（session=$n）。$l"; echo "$out" | tail -12
fi

# ==== 5～6 ultrareview：信任詢問 "... [y/N]"（trusted-folders 不得在未答覆前寫入）
UR="$W/ur"; rm -rf "$UR"; mkdir -p "$UR"
(cd "$UR" && git init -q -b main && git -c user.email=qa-d155@example.com -c user.name=qa-d155 commit -q --allow-empty -m m1 && git checkout -qb feat && echo x > f && git add f && git -c user.email=qa-d155@example.com -c user.name=qa-d155 commit -qm f2)
trust_has() { [ -f "$1/.config/ommd/trusted-folders" ] && grep -qF "$UR" "$1/.config/ommd/trusted-folders"; }
h="$SB/D-155-home/u5"; rm -rf "$h"; mkdir -p "$h"
out=$(drv "$h" "$UR" 'y\n' 'ultrareview sends its changes to the moda model\. \[y/N\]' - "$W/ur-5.log" "$BIN" ultrareview)
l=$(drvline "$out")
if grep -q 'prompt=1' <<<"$l" && grep -q 'alive_hold=1' <<<"$l" && grep -q 'ta_pre=1' <<<"$l" && ! trust_has "$h"; then
  ok 5 "ultrareview：詢問前輸入 y 未採用；仍在等待（alive_hold=1），trusted-folders 未寫入。$l"
else
  ng 5 "ultrareview：詢問前輸入 y 疑似被採用（trusted-folders 寫入=$(trust_has "$h" && echo yes || echo no)）。$l"; echo "$out" | tail -12
fi
h="$SB/D-155-home/u6"; rm -rf "$h"; mkdir -p "$h"
out=$(drv "$h" "$UR" - 'ultrareview sends its changes to the moda model\. \[y/N\]' 'y\n' "$W/ur-6.log" "$BIN" ultrareview)
l=$(drvline "$out")
if grep -q 'answered=1' <<<"$l" && trust_has "$h"; then
  ok 6 "ultrareview 正向：詢問顯示後輸入 y → 寫入 trusted-folders。$l"
else
  ng 6 "ultrareview 正向對照失敗（trusted-folders 寫入=$(trust_has "$h" && echo yes || echo no)）。$l"; echo "$out" | tail -12
fi

# ==== 7～8 auto-mode reset：詢問 "繼續嗎？[y/N]"（有 autoMode 區段才會詢問）
mkautomode() { mkdir -p "$1/.ommd"; printf '{"autoMode":{}}\n' > "$1/.ommd/settings.json"; }
has_am() { grep -q '"autoMode"' "$1/.ommd/settings.json" 2>/dev/null; }
h="$SB/D-155-home/a7"; rm -rf "$h"; mkdir -p "$h"; mkautomode "$h"
out=$(drv "$h" "$PROJ" 'y\n' '繼續嗎？\[y/N\]' - "$W/am-7.log" "$BIN" auto-mode reset)
l=$(drvline "$out")
if grep -q 'prompt=1' <<<"$l" && grep -q 'alive_hold=1' <<<"$l" && grep -q 'ta_pre=1' <<<"$l" && has_am "$h"; then
  ok 7 "auto-mode reset：詢問前輸入 y 未採用；仍在等待，autoMode 區段仍在。$l"
else
  ng 7 "auto-mode reset：詢問前輸入 y 疑似被採用（autoMode 仍在=$(has_am "$h" && echo yes || echo no)）。$l"; echo "$out" | tail -12
fi
h="$SB/D-155-home/a8"; rm -rf "$h"; mkdir -p "$h"; mkautomode "$h"
out=$(drv "$h" "$PROJ" - '繼續嗎？\[y/N\]' 'y\n' "$W/am-8.log" "$BIN" auto-mode reset)
l=$(drvline "$out")
if grep -q 'answered=1' <<<"$l" && ! has_am "$h"; then
  ok 8 "auto-mode reset 正向：詢問顯示後輸入 y → autoMode 區段移除。$l"
else
  ng 8 "auto-mode reset 正向對照失敗（autoMode 仍在=$(has_am "$h" && echo yes || echo no)）。$l"; echo "$out" | tail -12
fi

# ==== 9～10 import 確認詢問 "確定要匯入嗎？[y/N]"（指定來源 codex）
h="$SB/D-155-home/i9"; rm -rf "$h"; mkdir -p "$h"
out=$(drv "$h" "$PROJ" 'y\n' '確定要匯入嗎' - "$W/im-9.log" "$BIN" import codex)
l=$(drvline "$out")
if grep -q 'prompt=1' <<<"$l" && grep -q 'alive_hold=1' <<<"$l" && grep -q 'ta_pre=1' <<<"$l"; then
  ok 9 "import：詢問前輸入 y 未採用；仍在等待（alive_hold=1）。$l"
else
  ng 9 "import：詢問前輸入 y 疑似被採用。$l"; echo "$out" | tail -12
fi
h="$SB/D-155-home/i10"; rm -rf "$h"; mkdir -p "$h"
out=$(drv "$h" "$PROJ" - '確定要匯入嗎' 'y\n' "$W/im-10.log" "$BIN" import codex)
l=$(drvline "$out")
if grep -q 'answered=1' <<<"$l" && grep -q 'exit=0' <<<"$l"; then
  ok 10 "import 正向：詢問顯示後輸入 y → 結束（exit=0）。$l"
else
  ng 10 "import 正向對照失敗。$l"; echo "$out" | tail -12
fi

# ==== 11 import 來源選單 "請選擇來源"（偵測到 ~/.codex 時出現）：詢問前輸入 1 不得直接選取
h="$SB/D-155-home/i11"; rm -rf "$h"; mkdir -p "$h/.codex"
out=$(drv "$h" "$PROJ" '1\n' '請選擇來源' - "$W/im-11.log" "$BIN" import)
l=$(drvline "$out")
if grep -q 'prompt=1' <<<"$l" && grep -q 'alive_hold=1' <<<"$l" && grep -q 'ta_pre=1' <<<"$l" && ! grep -q '確定要匯入嗎' "$W/im-11.log"; then
  ok 11 "import 來源選單：詢問前輸入 1 未採用；仍在等待，未進入確認詢問。$l"
else
  ng 11 "import 來源選單：詢問前輸入 1 疑似被採用。$l"; echo "$out" | tail -12
fi

# ==== 12 stdin 不是終端：行為不變。purge 在非互動環境未帶 -y/--yes 時直接拒絕（不進入詢問），管線輸入不得刪除資料
h="$SB/D-155-home/p12"; rm -rf "$h"; mkdir -p "$h"; cp -a "$BASE/." "$h/"
out=$(printf 'y\n' | (cd "$PROJ" && env HOME="$h" timeout 60 "$BIN" purge "$PROJ" 2>&1); echo "rc=$?")
n=$(nsess "$h")
if [ "$n" -ge 1 ] && grep -q 'non-interactive mode without -y' <<<"$out"; then
  ok 12 "stdin 非終端：purge 拒絕執行（non-interactive，未帶 -y），管線輸入 y 未刪除（session 仍有 $n 個）。"
else
  ng 12 "stdin 非終端：行為改變（session=$n）。"; echo "$out" | tail -8
fi

# ==== 13～14 purge --all：全部專案的確認 "Proceed? [y/N]"（prompt_yes_no 第二處）
h="$SB/D-155-home/p13"; rm -rf "$h"; mkdir -p "$h"; cp -a "$BASE/." "$h/"
out=$(drv "$h" "$PROJ" 'y\n' 'Proceed\? \[y/N\]' - "$W/purge-13.log" "$BIN" purge --all)
l=$(drvline "$out"); n=$(nsess "$h")
if grep -q 'prompt=1' <<<"$l" && grep -q 'alive_hold=1' <<<"$l" && grep -q 'ta_pre=1' <<<"$l" && [ "$n" -ge 1 ]; then
  ok 13 "purge --all：詢問前輸入 y 未採用；仍在等待，session 仍在（$n 個）。$l"
else
  ng 13 "purge --all：詢問前輸入 y 疑似被採用（session=$n）。$l"; echo "$out" | tail -12
fi
h="$SB/D-155-home/p14"; rm -rf "$h"; mkdir -p "$h"; cp -a "$BASE/." "$h/"
out=$(drv "$h" "$PROJ" - 'Proceed\? \[y/N\]' 'y\n' "$W/purge-14.log" "$BIN" purge --all)
l=$(drvline "$out"); n=$(nsess "$h")
if grep -q 'answered=1' <<<"$l" && [ "$n" -eq 0 ]; then
  ok 14 "purge --all 正向：詢問顯示後輸入 y → 刪除（session 0 個）。$l"
else
  ng 14 "purge --all 正向對照失敗（session=$n）。$l"; echo "$out" | tail -12
fi

# ==== 15～16 purge -i：逐項確認 "Delete <路徑> (<類別>)? [y/N]"（prompt_yes_no 逐項路徑；路徑可能被終端換行，故用 [\s\S]）
h="$SB/D-155-home/p15"; rm -rf "$h"; mkdir -p "$h"; cp -a "$BASE/." "$h/"
out=$(drv "$h" "$PROJ" 'y\n' 'Delete [\s\S]*?\[y/N\]' - "$W/purge-15.log" "$BIN" purge -i "$PROJ")
l=$(drvline "$out"); n=$(nsess "$h")
if grep -q 'prompt=1' <<<"$l" && grep -q 'alive_hold=1' <<<"$l" && grep -q 'ta_pre=1' <<<"$l" && [ "$n" -ge 1 ]; then
  ok 15 "purge -i：詢問前輸入 y 未採用；仍在等待，session 仍在（$n 個）。$l"
else
  ng 15 "purge -i：詢問前輸入 y 疑似被採用（session=$n）。$l"; echo "$out" | tail -12
fi
h="$SB/D-155-home/p16"; rm -rf "$h"; mkdir -p "$h"; cp -a "$BASE/." "$h/"
out=$(drv "$h" "$PROJ" - 'Delete [\s\S]*?\[y/N\]' 'y\n' "$W/purge-16.log" "$BIN" purge -i "$PROJ")
l=$(drvline "$out"); n=$(nsess "$h")
if grep -q 'answered=1' <<<"$l" && [ "$n" -eq 0 ]; then
  ok 16 "purge -i 正向：詢問顯示後輸入 y → 刪除（session 0 個）。$l"
else
  ng 16 "purge -i 正向對照失敗（session=$n）。$l"; echo "$out" | tail -12
fi

exit $fail
