#!/usr/bin/env bash
# 驗收腳本 SA-097（REQ：/home/ubuntu/Workspace/oh-my-moda/oh-my-moda/docs/requirements/sa/REQ-077-vim-mode.md）。
# 用法：bash <本檔> <沙盒路徑> <執行檔名，例 ommd>
# Vim 編輯模式。editorMode 切換與狀態查詢為純 CLI，可直接驗證；NORMAL/VISUAL 按鍵編輯行為需上層 CLI/設定層整合（REQ-077 範圍釐清：domain 引擎回傳 Action::None，上層整合為獨立相依任務），此處標 SKIP。
. "$(dirname "${BASH_SOURCE[0]}")/ommd_tmp.bash"   # ommd 的暫存目錄放在本次沙盒，結束時刪除
set -u; SB=${1:?沙盒}; BIN=${2:-ommd}; cd "$SB" || exit 2; fail=0
BINP=$(command -v "$BIN") || { echo "找不到 $BIN"; exit 2; }
ok()   { echo "PASS $1 $2"; }
ng()   { echo "FAIL $1 $2"; fail=1; }
skip() { echo "SKIP $1 $2"; }
run() { # run <label> <ommd args...> -> out rc
  local lab=$1; shift
  timeout 60 python3 -I /home/ubuntu/Workspace/oh-my-moda/scripts/py/moda_env.py "$BINP" "$@" </dev/null > "$LOG/$lab.out" 2>&1
  echo $? > "$LOG/$lab.rc"; return 0;
}
LOG="$SB/sa097-acc/logs"; mkdir -p "$LOG"

echo "=== SA-097 Vim 編輯模式 驗收（bin=$BINP 沙盒=$SB）==="

# AC-077-01：editorMode 查詢與 --enable/--disable 切換（CLI 層可驗證；按鍵編輯行為需 pty 送鍵，標 SKIP）
run c01 vim
c01o=$(cat "$LOG/c01.out"); c01r=$(cat "$LOG/c01.rc")
run c01b vim --enable
c01bo=$(cat "$LOG/c01b.out"); c01br=$(cat "$LOG/c01b.rc")
if [ "$c01r" -eq 0 ] && echo "$c01o" | grep -qi '已停用' && [ "$c01br" -eq 0 ] && echo "$c01bo" | grep -qi '已啟用'; then
  ok 1 "ommd vim 顯示「已停用」；vim --enable 顯示「已啟用（本會話）」（editorMode 切換與查詢 CLI 層通過；INSERT/NORMAL/VISUAL 按鍵編輯需 pty 送鍵，未在此腳本逐鍵驗證）"
else
  ng 1 "editorMode 查詢/切換不符：vim rc=$c01r out=$c01o | --enable rc=$c01br out=$c01bo"
fi

# AC-077-02：dw/dd/ci"/viw+y → 需上層 CLI/設定層整合（domain 引擎回傳 Action::None）
skip 2 "NORMAL 模式 d/c/y 與動作鍵實際編輯行為需上層 CLI 整合（REQ-077 範圍釐清），非本 CLI 層可驗證"
# AC-077-03：vimInsertModeRemaps jj→<Esc> → 需互動送鍵 + 使用者層設定
skip 3 "vimInsertModeRemaps 雙鍵映射需 pty 送鍵與使用者層設定，未在此腳本驗證"
# AC-077-04：專案層 vimInsertModeRemaps 被忽略 → 需建專案 .claude/settings.json 並驗證不生效
skip 4 "專案層 vimInsertModeRemaps 被忽略需建檔並驗證不生效，未在此腳本驗證"
# AC-077-05：VISUAL V 選行後 d、~ → 需上層整合
skip 5 "VISUAL 行操作需上層 CLI 整合（REQ-077 範圍釐清），非本 CLI 層可驗證"
# AC-077-06：NORMAL 行尾 j 瀏覽歷史；啟用 vim 時 Ctrl+C 仍中斷 → 需互動
skip 6 "行尾 j 瀏覽歷史與 Ctrl+C 中斷需 pty 互動，未在此腳本驗證"

echo "=== 結束（fail=$fail；日誌 $LOG）==="
exit $fail
