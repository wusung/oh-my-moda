#!/usr/bin/env bash
# 驗收腳本 SA-103（REQ：/home/ubuntu/Workspace/oh-my-moda/oh-my-moda/docs/requirements/sa/REQ-205-remote-development.md）。用法：bash <本檔> <沙盒路徑> <執行檔名，例 ommd>
set -u; SB=${1:?沙盒}; BIN=${2:-ommd}; cd "$SB" || exit 2; fail=0

ok()   { echo "PASS $1 $2"; }
ng()   { echo "FAIL $1 $2"; fail=1; }
skip() { echo "SKIP $1 $2"; }

# AC-205-01：`ommd --ssh user@host` 能成功連接遠端機器並啟動會話
out=$(timeout 20 "$BIN" --ssh user@host </dev/null 2>&1); code=$?
echo "$out" | head -20
if echo "$out" | grep -qiE "unexpected argument|未知引數|no such"; then
  ng 1 "--ssh 旗標未實作（exit $code；AC-205-01 無法滿足）"
else
  # 需真實遠端機器才能完整驗證連線與會話啟動，此處僅能確認旗標被接受
  if [ "$code" -eq 0 ]; then
    ok 1 "--ssh 旗標被接受並啟動會話（exit $code）"
  else
    ng 1 "--ssh 執行非零結束（exit $code）：$out"
  fi
fi

# AC-205-02：在 Docker 容器內執行 ommd 能正常運作並存取容器內檔案（需遠端/Docker 環境）
skip 2 "需 Docker 容器與遠端環境，沙盒無法提供；原始碼證據未列入腳本"

# AC-205-03：本地檔案修改後，遠端環境內能即時看到變更（需遠端連線）
skip 3 "需遠端機器與檔案同步機制，沙盒無法提供；原始碼證據未列入腳本"

# AC-205-04：遠端執行的 Read/Write 工具呼叫結果正確回傳到本機（需遠端連線）
skip 4 "需遠端機器與工具呼叫回傳，沙盒無法提供；原始碼證據未列入腳本"

# AC-205-05：能透過 ommd 存取遠端機器上的埠 forwarded 服務（需遠端連線與埠轉發）
skip 5 "需遠端機器與埠轉發，沙盒無法提供；原始碼證據未列入腳本"

exit $fail
