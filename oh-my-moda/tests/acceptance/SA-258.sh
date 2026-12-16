#!/usr/bin/env bash
# 驗收腳本 SA-258（REQ：/home/ubuntu/Workspace/oh-my-moda/oh-my-moda/docs/requirements/sa/REQ-252-device-management-sign-in.md）。用法：bash <本檔> <沙盒路徑> <執行檔名，例 ommd>
set -u; SB=${1:?沙盒}; BIN=${2:-ommd}; cd "$SB" || exit 2; fail=0
ok()   { echo "PASS $1 $2"; }
ng()   { echo "FAIL $1 $2"; fail=1; }
skip() { echo "SKIP $1 $2"; }

# AC-252-01：設定 `inferenceIdpOidc` 與 `ANTHROPIC_BASE_URL` 後，應能透過 IdP 進行公司登入。
# 程式碼無 `inferenceIdpOidc` 設定鍵；managed settings 為 n 區段（/etc/oh-my-moda/n.json），未見 IdP/OIDC 欄位；--device-code-flow 僅列印模擬指令並自行宣告成功，不讀取 managed settings，亦無實際 IdP 登入流程可黑箱測試（原始碼證據詳驗收檔）。
skip 1 "AC-252-01 設定 inferenceIdpOidc／ANTHROPIC_BASE_URL 後 IdP 公司登入：程式碼無 inferenceIdpOidc 鍵，--device-code-flow 僅模擬，黑箱無可設定與可測之介面"

# AC-252-02：公司登入不得要求 `apiKeyHelper` 指令碼。
# 程式碼無 `apiKeyHelper` 機制；ommd 認證以金鑰權杖為主；亦無公司登入流程可黑箱驗證（原始碼證據詳驗收檔）。
skip 2 "AC-252-02 公司登入不得依賴 apiKeyHelper：程式碼無 apiKeyHelper 機制，亦無 IdP 登入流程，黑箱不可驗證"

exit $fail
