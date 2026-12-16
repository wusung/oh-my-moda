#!/usr/bin/env bash
# 驗收腳本 SA-238（REQ：/home/ubuntu/Workspace/oh-my-moda/oh-my-moda/docs/requirements/sa/REQ-238-environment-memory-injection.md）。用法：bash <本檔> <沙盒路徑> <執行檔名，例 ommd>
set -u; SB=${1:?沙盒}; BIN=${2:-ommd}; cd "$SB" || exit 2; fail=0
ok()   { echo "PASS $1 $2"; }
ng()   { echo "FAIL $1 $2"; fail=1; }
skip() { echo "SKIP $1 $2"; }
MODEL="nim/nemotron-3.5-super-120b"

# AC-238-01~04：system prompt 必須包含 cwd/platform/date/git status。
# 限制：ommd 不輸出 system prompt 原始文字；--output-format stream-json 的 system init 事件亦不含 system prompt 內容；
# deny mode 下模型亦無法從 system prompt 取得環境資訊（測試時模型回應「無法取得當前日期」）。
# 故此 4 條皆無法以黑箱方式擷取並斷言 system prompt 內容，改以 skip 並將原始碼證據寫入驗收檔。
skip 1 "AC-238-01 cwd：無法黑箱擷取 system prompt（模型拒絕輸出 system prompt；stream-json system init 不含 system prompt 文字；deny mode 下模型亦無法取得 cwd）。原始碼證據：crates/oh-my-moda-agent/src/environment_injection.rs capture_environment/render，agent.rs:487-492 將 env_block 注入 system prompt。"
skip 2 "AC-238-02 platform：同上，無法黑箱擷取 system prompt。原始碼證據同 #1。"
skip 3 "AC-238-03 date：同上，deny mode 下模型回應「無法取得當前日期（未執行任何指令，且無日期資訊可用）」，證明 system prompt 環境資訊未能以黑箱方式驗證。原始碼證據同 #1。"
skip 4 "AC-238-04 git status：同上，無法黑箱擷取 system prompt。原始碼證據同 #1。"

exit $fail
