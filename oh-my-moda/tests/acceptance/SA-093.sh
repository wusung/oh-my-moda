#!/usr/bin/env bash
# 驗收腳本 SA-093（REQ：/home/ubuntu/Workspace/oh-my-moda/oh-my-moda/docs/requirements/sa/REQ-073-sandbox.md）。用法：bash <本檔> <沙盒路徑> <執行檔名，例 ommd>
# 注記：REQ-073 所有驗收條件均需模型端點觸發 shell 工具呼叫（touch/curl/子行程）才能黑箱驗證沙箱隔離；本端點模型回 HTTP 402（錢包餘額不足），無法發生任何工具呼叫，故全部條件標 SKIP（與 SA-200 先例一致）。sandbox 子命令本身已於 --help 可見（--enable/--disable），但不構成對沙箱隔離行為的黑箱驗證。
set -u; SB=${1:?沙盒}; BIN=${2:-ommd}; cd "$SB" || exit 2; fail=0
ok()   { echo "PASS $1 $2"; }
ng()   { echo "FAIL $1 $2"; fail=1; }
skip() { echo "SKIP $1 $2"; }

echo "=== SA-093 sandbox 驗收（bin=$BIN 沙盒=$SB）==="

skip 1 "AC-073-01：啟用沙箱後 touch $HOME/test-sandbox-escape 應失敗；工作目錄 touch ./ok.txt 應成功。需模型端點正常觸發 Bash 工具呼叫（本端點 HTTP 402），不可觸達"
skip 2 "AC-073-02：curl https://example.com（未列入 allowedDomains）在沙箱內應失敗；加入 allowedDomains 後應成功。需模型端點正常，不可觸達"
skip 3 "AC-073-03：憑證遮蔽（允許網域請求由 proxy 代換真值；非允許網域收到佔位符）。需模型端點正常，不可觸達"
skip 4 "AC-073-04：sandbox.failIfUnavailable=true 且沙箱無法建立時，shell 命令非零退出並輸出明確錯誤。需模型端點正常，不可觸達"
skip 5 "AC-073-05：excludedCommands: ["docker"] 時 docker ps 不進沙箱，其他命令仍受沙箱限制。需模型端點正常，不可觸達"
skip 6 "AC-073-06：停用沙箱後行為與 073-01/02 相反，且輸出含停用警告。需模型端點正常，不可觸達（sandbox --disable 子命令僅輸出停用警告，不構成隔離行為驗證）"
skip 7 "AC-073-07：子行程（sh -c 'touch $HOME/x'）同樣被拒絕（規則遞迴生效）。需模型端點正常，不可觸達"

echo "=== 結束（fail=$fail）==="
exit $fail
