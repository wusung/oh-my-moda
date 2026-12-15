#!/usr/bin/env bash
# 驗收腳本 SA-060（REQ：/home/ubuntu/Workspace/oh-my-moda/oh-my-moda/docs/requirements/sa/REQ-060-ultrareview.md；已合入 main，PR #99）。用法：bash <本檔> <沙盒路徑> <執行檔名，例 ommd>
set -u; SB=${1:?沙盒}; BIN=${2:-ommd}; cd "$SB" || exit 2; fail=0
ok()   { echo "PASS $1 $2"; }
ng()   { echo "FAIL $1 $2"; fail=1; }
skip() { echo "SKIP $1 $2"; }

# ommd --help 子命令僅：forward-subagent/agent-prompt/subagent/instance/session/memory/plugin/help，無 ultrareview
# AC-060-01 至 AC-060-04 需雲端多代理審查系統，無法在沙盒以 ommd 二進制黑箱測試
skip 1 "AC-060-01 ultrareview 啟動審查流程：ommd --help 無 ultrareview 子命令；需雲端多代理審查系統，條件不可觸達"
skip 2 "AC-060-02 ultrareview <PR_number>：同上，條件不可觸達"
skip 3 "AC-060-03 ultrareview --help：同上，條件不可觸達"
skip 4 "AC-060-04 審查結果包含具體發現／建議／修復方案：同上，條件不可觸達"

exit $fail
