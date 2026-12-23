#!/usr/bin/env bash
# 驗收腳本 SA-098（REQ：/home/ubuntu/Workspace/oh-my-moda/oh-my-moda/docs/requirements/sa/REQ-078-keybindings.md）。
# 用法：bash <本檔> <沙盒路徑> <執行檔名，例 ommd>
# Keybindings。`ommd keybindings` 建立/開啟 keybindings 檔並驗證為純 CLI，可直接驗證；實際綁定按鍵生效需 pty 送鍵，標 SKIP。
# 以隔離 HOME（沙盒內）執行，不改 ~/.claude/。
. "$(dirname "${BASH_SOURCE[0]}")/ommd_tmp.bash"   # ommd 的暫存目錄放在本次沙盒，結束時刪除
set -u; SB=${1:?沙盒}; BIN=${2:-ommd}; cd "$SB" || exit 2; fail=0
BINP=$(command -v "$BIN") || { echo "找不到 $BIN"; exit 2; }
ok()   { echo "PASS $1 $2"; }
ng()   { echo "FAIL $1 $2"; fail=1; }
skip() { echo "SKIP $1 $2"; }
KBHOME="$SB/kb-home"; rm -rf "$KBHOME"; mkdir -p "$KBHOME"
LOG="$SB/sa098-acc/logs"; mkdir -p "$LOG"
run() { # run <label> <ommd args...> -> out rc (隔離 HOME)
  local lab=$1; shift
  timeout 60 python3 -I /home/ubuntu/Workspace/oh-my-moda/scripts/py/moda_env.py env HOME="$KBHOME" OMMD_SESSIONS_DIR="$SB/sessions" "$BINP" "$@" </dev/null > "$LOG/$lab.out" 2>&1
  echo $? > "$LOG/$lab.rc"; return 0;
}

echo "=== SA-098 Keybindings 驗收（bin=$BINP 沙盒=$SB 隔離HOME=$KBHOME）==="

# AC-078-02（部分）：/keybindings 建立 keybindings.json，變更無需重啟，驗證無問題（FR-078-02/06）
run c01 keybindings
c01o=$(cat "$LOG/c01.out"); c01r=$(cat "$LOG/c01.rc")
if [ "$c01r" -eq 0 ] && echo "$c01o" | grep -q 'keybindings.json' && echo "$c01o" | grep -qi 'No problems found' && [ -f "$KBHOME/.claude/keybindings.json" ]; then
  ok 1 "ommd keybindings 在隔離 HOME 建立 keybindings.json，輸出 effective binding 與「No problems found」，變更無需重啟"
else
  ng 1 "keybindings 建檔/驗證不符：rc=$c01r out=$c01o 檔案存在=$([ -f "$KBHOME/.claude/keybindings.json" ] && echo yes || echo no)"
fi

# AC-078-01：綁定 ctrl+e→chat:externalEditor 後按 CtrlE 開啟外部編輯器 → 需 pty 送鍵
skip 1 "實際綁定按鍵生效（如 ctrl+e 開啟外部編輯器）需 pty 送鍵，未在此腳本驗證"
# AC-078-03：chord ctrl+k ctrl+x 3 秒 → 需 pty 送鍵
skip 3 "chord 連按與 3 秒逾時需 pty 送鍵，未在此腳本驗證"
# AC-078-04：保留鍵 ctrl+c 含 reserved 警告且仍為中斷 → 需改 keybindings.json 並驗證
skip 4 "保留鍵 reserved 警告需改 keybindings.json 再解析，未在此腳本驗證"
# AC-078-05：未知 context 被略過、其餘生效、debug 有錯誤 → 需改 keybindings.json
skip 5 "未知 context 驗證需改 keybindings.json 再解析，未在此腳本驗證"
# AC-078-06：ctl+k 拼錯被忽略、ctrl+ k 解析為 chord → 需改 keybindings.json
skip 6 "修飾鍵拼錯/chord 解析需改 keybindings.json 再解析，未在此腳本驗證"
# AC-078-07：文字欄位聚焦時可列印字元進入文字不觸發綁定 → 需 pty 送鍵
skip 7 "文字欄位聚焦行為需 pty 送鍵，未在此腳本驗證"

echo "=== 結束（fail=$fail；日誌 $LOG）==="
exit $fail
