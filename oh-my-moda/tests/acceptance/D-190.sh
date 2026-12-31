#!/usr/bin/env bash
# 驗收腳本 D-190（條件：/home/ubuntu/Workspace/oh-my-moda/handoff/D-190-swe-20262767.md 的需求原文「連跑 50 次無失敗」）。
# 用法：bash <本檔> <沙盒路徑> <執行檔名>。只影響測試程式，部署的 ommd 沒有可黑箱驗證的行為。本腳本不刪任何檔案。
# 本機不可編譯 Rust（cargo_gate），CI 用 nextest（每個測試獨立行程）無法重現同一行程內的競爭。
# 有已建好的 oh-my-moda-agent lib 測試執行檔時：QA_AGENT_TEST_BIN=<絕對路徑> bash <本檔> <沙盒> ommd，全套連跑 50 次。
set -u; SB=${1:?沙盒}; cd "$SB" || exit 2
T=${QA_AGENT_TEST_BIN:-}
if [ -z "$T" ]; then echo "SKIP 2 連跑 50 次：沒有測試執行檔，且本機不可編譯"; exit 0; fi
W=$(mktemp -d "$(pwd)/acc-d190-XXXXXX") || exit 2
export HOME="$W/home"; mkdir -p "$HOME"
# 正向對照：執行檔內必須有目標測試
"$T" --list 2>/dev/null | grep -q '^device_code_flow::tests::device_code_flow_end_to_end: test' || { echo "FAIL 2 執行檔內沒有 device_code_flow_end_to_end"; exit 1; }
n=0; bad=0
while [ $n -lt 50 ]; do n=$((n+1)); "$T" >"$W/run-$n.log" 2>&1 || bad=$((bad+1)); done
[ $bad -eq 0 ] && { echo "PASS 2 agent lib 全套連跑 50 次無失敗"; exit 0; }
echo "FAIL 2 50 次中 $bad 次失敗（記錄 $W/run-*.log）"; exit 1
