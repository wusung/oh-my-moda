#!/usr/bin/env bash
# 驗收腳本 SA-114（REQ：/home/ubuntu/Workspace/oh-my-moda/oh-my-moda/docs/requirements/sa/REQ-095-copy-command.md）。用法：bash <本檔> <沙盒路徑> <執行檔名，例 ommd>
. "$(dirname "${BASH_SOURCE[0]}")/ommd_tmp.bash"   # ommd 的暫存目錄放在本次沙盒，結束時刪除
set -u; SB=${1:?沙盒}; BIN=${2:-ommd}; cd "$SB" || exit 2; fail=0
ok()   { echo "PASS $1 $2"; }
ng()   { echo "FAIL $1 $2"; fail=1; }
skip() { echo "SKIP $1 $2"; }

# 隔離 HOME（INCIDENT-claude-json-purge）：所有 ~／$HOME 落在沙盒
export HOME="$SB/SA-114-home"; mkdir -p "$HOME"
export OMMD_TRUST_WORKSPACE=1          # 視同已信任測試資料夾，不出現信任對話框
DRV_BIN="$BIN"; export DRV_BIN
W="$SB/SA-114-work"; mkdir -p "$W/bin" "$W/work" "$HOME/a" "$HOME/b"
PATH0=$PATH
# 剪貼簿替身（僅用於「剪貼簿可用」的情境）：把 stdin 寫到 $CLIP_OUT
printf '#!/bin/sh\ncat > "$CLIP_OUT"\n' > "$W/bin/xclip"; chmod +x "$W/bin/xclip"
# PTY 驅動：以偽終端執行 ommd，依時間表送鍵，輸出存檔
cat > "$W/drive.py" <<'PY'
import os, pty, sys, time, select, fcntl, termios, struct, json
cwd, outfile, steps = sys.argv[1], sys.argv[2], json.loads(sys.argv[3])
argv = ["timeout", os.environ.get("DRV_TMO", "45"), os.environ.get("DRV_BIN", "ommd")] + sys.argv[4:]
pid, fd = pty.fork()
if pid == 0:
    os.chdir(cwd)
    os.execvpe(argv[0], argv, os.environ)
fcntl.ioctl(fd, termios.TIOCSWINSZ, struct.pack("HHHH", 40, 160, 0, 0))
buf = bytearray()
def pump(t):
    end = time.time() + t
    while time.time() < end:
        r, _, _ = select.select([fd], [], [], 0.1)
        if r:
            try:
                d = os.read(fd, 65536)
            except OSError:
                return False
            if not d:
                return False
            buf.extend(d)
    return True
alive = True
for delay, text in steps:
    alive = pump(float(delay)) and alive
    if not alive:
        break
    os.write(fd, text.encode("utf-8"))
if alive:
    end = time.time() + float(os.environ.get("DRV_WAIT", "3"))
    while alive and time.time() < end:
        alive = pump(min(1.0, end - time.time()))
try:
    os.killpg(pid, 9)
except OSError:
    pass
try:
    os.waitpid(pid, 0)
except OSError:
    pass
with open(outfile, "wb") as f:
    f.write(bytes(buf))
PY
# drive <cwd> <輸出檔> <按鍵時間表 JSON> [ommd 參數…]
drive() { local cwd=$1 out=$2 steps=$3; shift 3; timeout 230 python3 -I "$W/drive.py" "$cwd" "$out" "$steps" "$@" </dev/null >/dev/null 2>&1; }
# ask [ommd 參數…]：print 模式取得回應原文（stdout）
ask() { local n=0 o=""; while [ -z "$o" ] && [ "$n" -lt 4 ]; do n=$((n+1)); o=$(timeout 150 "$BIN" "$@" </dev/null 2>/dev/null); [ -z "$o" ] && sleep 20; done; printf "%s\n" "$o"; }
# 終端輸出去除控制碼
plain() { sed -e 's/\x1b\[[0-9;?]*[A-Za-z]//g' "$1" | tr '\r' '\n'; }
# 第 n 個程式碼區塊的內容（不含外層圍欄行）
block_n() { awk -v want="$2" '/^```/{ if(!inb){inb=1;n++;next} else {inb=0;next} } inb && n==want {print}' "$1"; }

cd "$W/work" || exit 2

# ---------- 情境 A：純文字回應兩則（AC-01、AC-02、AC-04、AC-05）----------
export HOME="$SB/SA-114-home/a"
ask -p "只回覆一行：FIRST-114 純文字，不要程式碼、不要引用、不要任何說明" > "$W/first.out"
ask -c -p "只回覆一行：SECOND-114 純文字，不要程式碼、不要引用、不要任何說明" > "$W/second.out"

# 1 AC-095-01：/copy 後剪貼簿等於最後一則助手訊息原文
export PATH="$W/bin:$PATH0" CLIP_OUT="$W/clip-1.txt"; : > "$CLIP_OUT"
drive "$W/work" "$W/o-1.bin" '[[7,"/copy\r"],[3,"/exit\r"]]' -c
if [ -s "$W/second.out" ] && [ "$(cat "$CLIP_OUT")" = "$(cat "$W/second.out")" ]; then
  ok 1 "/copy 後剪貼簿＝最後一則助手原文（SECOND-114）"
else
  ng 1 "/copy 後剪貼簿≠最後一則助手原文"; echo "剪貼簿：$(head -c 200 "$CLIP_OUT")"; echo "原文：$(head -c 200 "$W/second.out")"
fi

# 2 AC-095-02：/copy 2 複製倒數第二則；/copy 99 報錯且剪貼簿不變
export CLIP_OUT="$W/clip-2.txt"; : > "$CLIP_OUT"
drive "$W/work" "$W/o-2.bin" '[[7,"/copy 2\r"],[3,"/exit\r"]]' -c
if [ -s "$W/first.out" ] && [ "$(cat "$CLIP_OUT")" = "$(cat "$W/first.out")" ]; then
  ok "2a" "/copy 2 剪貼簿＝倒數第二則（FIRST-114）"
else
  ng "2a" "/copy 2 剪貼簿≠倒數第二則"; echo "剪貼簿：$(head -c 200 "$CLIP_OUT")"
fi
export CLIP_OUT="$W/clip-99.txt"; echo SENTINEL > "$CLIP_OUT"
drive "$W/work" "$W/o-99.bin" '[[7,"/copy 99\r"],[3,"/exit\r"]]' -c
if plain "$W/o-99.bin" | grep -q '找不到倒數第 99 則' && [ "$(cat "$CLIP_OUT")" = SENTINEL ]; then
  ok "2b" "/copy 99 顯示超出範圍錯誤，剪貼簿未變更"
else
  ng "2b" "/copy 99 未顯示錯誤或剪貼簿被改寫"; plain "$W/o-99.bin" | grep -a -E '找不到|剪貼簿' | head -5
fi

# 4 AC-095-04：SSH 無剪貼簿 → /copy 提示改用 w；按 w 輸入路徑 → 檔案建立且內容正確
export HOME="$SB/SA-114-home/a" PATH="$PATH0" SSH_CONNECTION="10.0.0.2 5000 10.0.0.1 22"
unset DISPLAY WAYLAND_DISPLAY
drive "$W/work" "$W/o-4.bin" "[[7,\"/copy\\r\"],[3,\"w\\r\"],[3,\"$W/out-a.md\\r\"],[3,\"/exit\\r\"]]" -c
unset SSH_CONNECTION
o4=$(plain "$W/o-4.bin")
if grep -q '無法寫入剪貼簿' <<<"$o4" && grep -q '輸入 w \[路徑\]' <<<"$o4" \
   && [ -s "$W/out-a.md" ] && [ "$(cat "$W/out-a.md")" = "$(cat "$W/second.out")" ]; then
  ok 4 "無剪貼簿時提示改用 w；w＋路徑寫入檔案，內容＝最後一則原文"
else
  ng 4 "無剪貼簿提示或 w 寫檔結果不符"; grep -a -E '無法寫入|輸入 w|寫入檔案|已將' <<<"$o4" | head -6
  echo "檔案：$(head -c 200 "$W/out-a.md" 2>/dev/null)"
fi

# 5 AC-095-05：回應進行中輸入 /copy → 回合結束後執行，複製剛完成的回應
export PATH="$W/bin:$PATH0" CLIP_OUT="$W/clip-5.txt" DRV_TMO=200 DRV_WAIT=190; : > "$CLIP_OUT"
drive "$W/work" "$W/o-5.bin" '[[7,"請用約五十字繁體中文說明什麼是快取，開頭必須是 MARK-114-Q，不要程式碼區塊\r"],[2,"/copy\r"],[2,"/exit\r"]]' -c
unset DRV_TMO DRV_WAIT
o5=$(plain "$W/o-5.bin")
if grep -q 'Queued' <<<"$o5" && head -1 "$CLIP_OUT" | grep -q '^MARK-114-Q'; then
  ok 5 "回應進行中的 /copy 被佇列，回合結束後複製剛完成的回應（MARK-114-Q）"
else
  ng 5 "未觀察到佇列，或剪貼簿非剛完成的回應"; echo "剪貼簿前 200 字：$(head -c 200 "$CLIP_OUT")"; grep -a -c 'Queued' <<<"$o5"
fi

# ---------- 情境 B：兩個程式碼區塊（AC-03）----------
export HOME="$SB/SA-114-home/b" PATH="$W/bin:$PATH0" CLIP_OUT="$W/clip-b1.txt"; : > "$CLIP_OUT"
ask -p "只輸出兩個程式碼區塊，不要任何其他文字：第一個為 python 程式碼 print(1)，第二個為 bash 程式碼 echo 2" > "$W/blocks.out"
drive "$W/work" "$W/o-3.bin" '[[7,"/copy\r"],[3,"1\r"],[3,"/exit\r"]]' -c
o3=$(plain "$W/o-3.bin")
b1=$(block_n "$W/blocks.out" 1)
if grep -q '\[1\] 區塊 1' <<<"$o3" && grep -q '\[2\] 區塊 2' <<<"$o3" && grep -q '\[3\] 整則回應' <<<"$o3" \
   && [ -n "$b1" ] && [ "$(cat "$CLIP_OUT")" = "$b1" ]; then
  ok 3 "兩個區塊列出三個選項（區塊1、區塊2、整則）；選區塊1 → 剪貼簿＝區塊1內容（不含外層圍欄）"
else
  ng 3 "選擇器選項或區塊1剪貼簿內容不符"; grep -a -E '\[[0-9]\]' <<<"$o3" | head -5
  echo "剪貼簿：$(head -c 200 "$CLIP_OUT")"; echo "區塊1原文：$b1"
fi

exit $fail
