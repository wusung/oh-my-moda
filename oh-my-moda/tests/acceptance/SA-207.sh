#!/usr/bin/env bash
# 驗收腳本 SA-207（REQ：/home/ubuntu/Workspace/oh-my-moda/oh-my-moda/docs/requirements/sa/REQ-205-remote-development.md）。用法：bash <本檔> <沙盒路徑> <執行檔名，例 ommd>
# 重驗註記：舊腳本以 --cloud / REQ-103-* 執行，與本 REQ（遠端開發：SSH／Docker／檔案同步／埠轉發）不符；此輪以 REQ-205 AC-205-01…05 為準。
. "$(dirname "${BASH_SOURCE[0]}")/ommd_tmp.bash"   # ommd 的暫存目錄放在本次沙盒，結束時刪除
set -u; SB=${1:?沙盒}; BIN=${2:-ommd}; cd "$SB" || exit 2; fail=0
ok()   { echo "PASS $1 $2"; }
ng()   { echo "FAIL $1 $2"; fail=1; }
skip() { echo "SKIP $1 $2"; }

# 1 AC-205-01：使用 ommd --ssh user@host 能成功連接遠端機器並啟動會話
timeout 60 "$BIN" --ssh user@host </dev/null > "$SB/.sa207-1.raw" 2>&1; rc=$?
out=$(head -200 "$SB/.sa207-1.raw"); rm -f "$SB/.sa207-1.raw"
if [ "$rc" -eq 0 ] && printf '%s\n' "$out" | grep -qiE 'session|連接|created|attached'; then
  ok 1 "--ssh user@host 成功連接遠端機器並啟動會話"
else
  ng 1 "--ssh 旗標未受理（rc=$rc），無法連接遠端機器並啟動會話"
  printf '%s\n' "$out" | head -20
fi

# 2 AC-205-02：在 Docker 容器中執行 ommd 能正常運作並存取容器內檔案
if command -v docker >/dev/null 2>&1; then
  skip 2 "沙盒有 Docker 但未提供遠端容器與 ommd 鏡像，AC-205-02 需實體容器環境"
else
  skip 2 "沙盒未安裝 Docker，不可執行容器內 ommd（REQ-205 需遠端／容器基礎設施）"
fi

# 3 AC-205-03：本地檔案修改後，遠端環境內能即時看到變更
skip 3 "需遠端主機與檔案同步環境，沙盒內不可建立"

# 4 AC-205-04：遠端執行的 Read/Write 工具呼叫結果正確回傳到本機
skip 4 "需遠端機器與工具呼叫結果回傳，沙盒內不可建立"

# 5 AC-205-05：能透過 ommd 存取遠端機器上的埠 forwarded 服務
skip 5 "需遠端機器與埠轉發服務，沙盒內不可建立"

exit $fail
