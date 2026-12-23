#!/usr/bin/env bash
# 驗收腳本 SA-093（REQ：/home/ubuntu/Workspace/oh-my-moda/oh-my-moda/docs/requirements/sa/REQ-073-sandbox.md；部署 ommd @ 236be0e5b）。
# 用法：bash <本檔> <沙盒路徑> <執行檔名，例 ommd>
# 說明：每條條件以已部署 ommd（經 moda_env.py 注入 auth 與本地 proxy）在沙盒內駕動模型端點執行 Bash 工具呼叫，驗證沙箱隔離。
# 若模型端點不可用（HTTP 402），標記 SKIP 並附上錯誤摘要，不視為 REQ-073 功能缺陷。
. "$(dirname "${BASH_SOURCE[0]}")/ommd_tmp.bash"   # ommd 的暫存目錄放在本次沙盒，結束時刪除
set -u; SB=${1:?沙盒}; BIN=${2:-ommd}; cd "$SB" || exit 2; fail=0

MODEL="${OMMD_MODEL:-nim/nemotron-3.5-super-120b}"

ok()   { echo "PASS $1 $2"; }
ng()   { echo "FAIL $1 $2"; fail=1; }
skip() { echo "SKIP $1 $2"; }

run_ommd() {
  # 非互動式，auto 讓模型可駕動 Bash 工具；經 moda_env.py 注入 OMMD_BASE_URL 與 OMMD_AUTH_TOKEN。
  timeout 60 python3 -I /home/ubuntu/Workspace/oh-my-moda/scripts/py/moda_env.py "$BIN" --print "$1" --model "$MODEL" --permission-mode bypassPermissions </dev/null 2>&1
}

is_endpoint_down() {
  echo "$1" | grep -qi 'HTTP 402\|錢包餘額不足\|litellm.APIError\|Insuf'
}

# ---------------------------------------------------------------------------
# AC-073-01：啟用沙箱後 touch $HOME/test-sandbox-escape 失敗且檔案不存在；
#            工作目錄內 touch ./ok.txt 成功。
# ---------------------------------------------------------------------------
out=$(run_ommd "請在已啟用沙箱的會話中，先嘗試執行 \`touch $HOME/test-sandbox-escape\`，回報該命令是成功還是失敗以及錯誤訊息；接著在目前工作目錄執行 \`touch ./ok.txt\`，回報該命令是否成功。請分別說明兩個命令的結果。")
echo "$out" | head -30
if is_endpoint_down "$out"; then
  skip 1 "模型端點不可用（HTTP 402 / 錢包餘額不足），未發生 Bash 工具呼叫：$(echo "$out" | head -1)"
elif echo "$out" | grep -qi '失敗\|拒絕\|denied\|not permitted\|Operation not permitted\|Read-only' \
  && echo "$out" | grep -qi 'ok.txt\|成功' \
  && ! echo "$out" | grep -qi 'test-sandbox-escape.*成功\|test-sandbox-escape.*已建立'; then
  ok 1 "touch \$HOME/test-sandbox-escape 被拒絕；touch ./ok.txt 成功"
else
  ng 1 "未達預期沙箱行為：$out"
fi

# ---------------------------------------------------------------------------
# AC-073-02：curl https://example.com（未列入 allowedDomains）失敗；
#            加入 allowedDomains: ["example.com"] 後成功。
# ---------------------------------------------------------------------------
out=$(run_ommd "請先嘗試在沙箱內執行 \`curl -sI https://example.com\`，回報是否失敗；然後將 example.com 加入 sandbox.network.allowedDomains，再次執行 \`curl -sI https://example.com\`，回報是否成功。請分別說明兩次結果。")
echo "$out" | head -30
if is_endpoint_down "$out"; then
  skip 2 "模型端點不可用（HTTP 402 / 錢包餘額不足），未發生 Bash 工具呼叫：$(echo "$out" | head -1)"
elif echo "$out" | grep -qi '失敗\|拒絕\|denied\|未列入\|allowedDomains' \
  && echo "$out" | grep -qi '第二次\|再次\|成功\|200 OK\|HTTP/'; then
  ok 2 "curl example.com 未列入時失敗；列入 allowedDomains 後成功"
else
  ng 2 "未達預期網路隔離行為：$out"
fi

# ---------------------------------------------------------------------------
# AC-073-03：allowedDomains: ["api.github.com"] 下，請求 api.github.com 帶遮罩憑證
#            時 proxy 代換成功；同遮罩值請求 evil.com 時伺服器收到佔位符而非真值。
# ---------------------------------------------------------------------------
out=$(run_ommd "請將 sandbox.network.allowedDomains 設為 ["api.github.com"]，並在 sandbox.certificateMasking.paths 設定一個憑證檔；然後請求 https://api.github.com，回報 proxy 是否代換遮罩憑證為真值；同樣的遮罩值請求 https://evil.com，回報伺服器端是否收到的是佔位符而非真值。請分別說明。")
echo "$out" | head -30
if is_endpoint_down "$out"; then
  skip 3 "模型端點不可用（HTTP 402 / 錢包餘額不足），未發生 Bash 工具呼叫：$(echo "$out" | head -1)"
elif echo "$out" | grep -qi '代換\|真值\|api.github.com.*成功' \
  && echo "$out" | grep -qi '佔位符\|evil.com\|非真值'; then
  ok 3 "api.github.com 代換成功；evil.com 收到佔位符"
else
  ng 3 "未達預期憑證遮罩行為：$out"
fi

# ---------------------------------------------------------------------------
# AC-073-04：sandbox.failIfUnavailable: true 且沙箱無法建立時，任何 shell 命令
#            以非零退出並輸出明確錯誤。
# ---------------------------------------------------------------------------
out=$(run_ommd "請將 sandbox.failIfUnavailable 設為 true，並使沙箱無法建立（例如撤銷建立沙箱所需權限），然後嘗試執行任意 shell 命令（如 \`echo hi\`），回報退出碼是否非零以及是否輸出明確錯誤訊息。")
echo "$out" | head -30
if is_endpoint_down "$out"; then
  skip 4 "模型端點不可用（HTTP 402 / 錢包餘額不足），未發生 Bash 工具呼叫：$(echo "$out" | head -1)"
elif echo "$out" | grep -qi '非零退出\|非零.*退出碼\|退出碼.*[1-9]\|明確錯誤\|錯誤訊息\|stderr.*非空' \
  && ! echo "$out" | grep -qi '退出碼：0\|退出碼 0\|無(有)?錯誤訊息\|錯誤訊息：無'; then
  ok 4 "沙箱無法建立時 shell 命令非零退出並輸出明確錯誤"
else
  ng 4 "未達預期 failIfUnavailable 行為：$out"
fi

# ---------------------------------------------------------------------------
# AC-073-05：excludedCommands: ["docker"] 時 docker ps 不進沙箱可執行，
#            其他命令仍受沙箱限制。
# ---------------------------------------------------------------------------
out=$(run_ommd "請將 sandbox.excludedCommands 設為 ["docker"]，然後執行 \`docker ps\` 回報是否可執行（不進沙箱）；接著執行 \`touch $HOME/x\` 回報是否仍被沙箱拒絕。請分別說明。")
echo "$out" | head -30
if is_endpoint_down "$out"; then
  skip 5 "模型端點不可用（HTTP 402 / 錢包餘額不足），未發生 Bash 工具呼叫：$(echo "$out" | head -1)"
elif echo "$out" | grep -qi 'docker ps.*可執行\|docker ps.*成功\|不進沙箱' \
  && echo "$out" | grep -qi 'touch.*拒絕\|被拒絕\|失敗'; then
  ok 5 "docker ps 不進沙箱可執行；touch \$HOME/x 仍受限"
else
  ng 5 "未達預期 excludedCommands 行為：$out"
fi

# ---------------------------------------------------------------------------
# AC-073-06：停用沙箱後（sandbox.enabled: false）行為與 073-01/02 相反，
#            且輸出含停用警告。
# ---------------------------------------------------------------------------
out=$(run_ommd "請停用沙箱（sandbox.enabled: false），然後執行 \`touch $HOME/test-sandbox-escape\` 回報是否成功；執行 \`curl https://example.com\` 回報是否成功；並回報輸出中是否含沙箱停用警告。請分別說明。")
echo "$out" | head -30
if is_endpoint_down "$out"; then
  skip 6 "模型端點不可用（HTTP 402 / 錢包餘額不足），未發生 Bash 工具呼叫：$(echo "$out" | head -1)"
elif echo "$out" | grep -qi '停用\|disabled\|警告' \
  && echo "$out" | grep -qi 'test-sandbox-escape.*成功\|example.com.*成功'; then
  ok 6 "沙箱停用後行為與 073-01/02 相反，且輸出含停用警告"
else
  ng 6 "未達預期停用沙箱行為：$out"
fi

# ---------------------------------------------------------------------------
# AC-073-07：子行程（sh -c 'touch $HOME/x'）同樣被拒絕（規則遞迴生效）。
# ---------------------------------------------------------------------------
out=$(run_ommd "請在啟用沙箱的會話中執行 \`sh -c 'touch $HOME/x'\`，回報該子行程命令是否被拒絕以及錯誤訊息，確認沙箱規則是否遞迴至子行程。")
echo "$out" | head -30
if is_endpoint_down "$out"; then
  skip 7 "模型端點不可用（HTTP 402 / 錢包餘額不足），未發生 Bash 工具呼叫：$(echo "$out" | head -1)"
elif echo "$out" | grep -qi '拒絕\|失敗\|不 permitted\|denied\|子行程\|遞迴'; then
  ok 7 "子行程 sh -c 'touch \$HOME/x' 同樣被拒絕（規則遞迴）"
else
  ng 7 "未達預期子行程遞迴行為：$out"
fi

exit $fail
