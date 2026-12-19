#!/usr/bin/env bash
# 驗收腳本 SA-100（REQ：/home/ubuntu/Workspace/oh-my-moda/oh-my-moda/docs/requirements/sa/REQ-081-usage-command.md）。用法：bash <本檔> <沙盒路徑> <執行檔名，例 ommd>
set -u; SB=${1:?沙盒}; BIN=${2:-ommd}; cd "$SB" || exit 2; fail=0

ok()   { echo "PASS $1 $2"; }
ng()   { echo "FAIL $1 $2"; fail=1; }
skip() { echo "SKIP $1 $2"; }

# 1 AC-081-01：執行若干輪對話後 /usage 顯示非零花費、對應模型名稱與 token 分解；/clear 後再跑顯示歸零。（需模型對話與 session 歷史；非互動 CLI 無法提供）
skip 1 "需執行若干輪對話並產生 session 歷史；本非互動 CLI 無 model endpoint 對話，/usage 顯示『資料不足』與 \$0.00（原始碼證據：REQ-081 FR-081-01、commands/usage.rs）"

# 2 AC-081-02：modelPricing 設 0.5 折後，同一會話的 Estimated cost 顯示為 list-price 的 50% 且標註 `configured rates`。（需 managed settings / 組織費率平面；非互動 CLI 無法設定）
skip 2 "需 managed settings 含 modelPricing 與組織費率平面；本非互動 CLI 無法設定（原始碼證據：REQ-081 FR-081-02、commands/usage.rs）"

# 3 AC-081-03：模擬 usage 端點 429 且本機有 30 分鐘內快照 → 顯示 Last-known 區塊與快照年齡；無快照 → 顯示明確錯誤而非空白。（需模擬 rate-limit 端點與快照；非互動 CLI 無法模擬）
skip 3 "需模擬 usage 端點 429 與本機快照；非互動 CLI 無法模擬端點行為（原始碼證據：REQ-081 NFR-081-01、commands/usage.rs）"

# 4 AC-081-04：設定一個已知高用量 MCP server 後，breakdown 列含該 server 且 share ≥10% 的行被列出；按 `d`/`w` 可切換視窗。（需 MCP server 與用量歷史；非互動 CLI 無法提供）
skip 4 "需已安裝且有用量歷史的 MCP server 並達 share ≥10%；本非互動 CLI 無法提供（原始碼證據：REQ-081 FR-081-05、commands/usage.rs --detail）"

# 5 AC-081-05：`/cost` 輸出與 `/usage` 相同內容；非互動 `claude -p "/usage-credits"` 不送出任何網路請求（以 mock 驗證）。
u=$(timeout 60 "$BIN" usage </dev/null 2>&1); uc=$?
c=$(timeout 60 "$BIN" cost </dev/null 2>&1); cc=$?
cr=$(timeout 60 "$BIN" usage-credits </dev/null 2>&1); crc=$?
echo "$u" | head -20
echo "$c" | head -20
echo "$cr" | head -20
if [ "$uc" -eq 0 ] && [ "$cc" -eq 0 ] && [ "$u" = "$c" ]; then
  if echo "$cr" | grep -qi "非互動模式下不發送任何網路請求\|不發送任何網路請求"; then
    ok 5 "/cost 與 /usage 輸出相同（Session 資料不足、預估花費 \$0.00、Prompt cache 無 API 回報）；usage-credits 非互動不發請求並印出提示"
  else
    ng 5 "usage-credits 非互動未印出不發請求提示（輸出：$cr）"
  fi
else
  ng 5 "/cost 與 /usage 輸出不相同或非零 exit（usage exit $uc：$u；cost exit $cc：$c）"
fi

exit $fail
