#!/usr/bin/env bash
# 驗收腳本 D-305（REQ：/home/ubuntu/Workspace/oh-my-moda/oh-my-moda/docs/requirements/backlog.md 第 606 行；測試執行檔合併驗收）。用法：bash <本檔> <沙盒路徑> <執行檔名，例 ommd>
set -u; SB=${1:?沙盒}; BIN=${2:-ommd}; cd "$SB" || exit 2; fail=0
ok()   { echo "PASS $1 $2"; }
ng()   { echo "FAIL $1 $2"; fail=1; }
skip() { echo "SKIP $1 $2"; }

REPO=/home/ubuntu/Workspace/oh-my-moda/oh-my-moda

# 1 oh-my-moda-cli：autotests=false，1 個 [[test]] (it)
CLI_AUTO=$(rg '^autotests' "$REPO/crates/oh-my-moda-cli/Cargo.toml")
CLI_TESTS=$(grep -c '^\[\[test\]\]' "$REPO/crates/oh-my-moda-cli/Cargo.toml")
if [ "$CLI_AUTO" = "autotests = false" ] && [ "$CLI_TESTS" = "1" ]; then
  ok 1 "oh-my-moda-cli：autotests=false，$CLI_TESTS 個測試執行檔（it）"
else
  ng 1 "oh-my-moda-cli：autotests='$CLI_AUTO'，$CLI_TESTS 個測試執行檔"
fi

# 2 oh-my-moda-agent：autotests=false，1 個 [[test]] (it)
AGENT_AUTO=$(rg '^autotests' "$REPO/crates/oh-my-moda-agent/Cargo.toml")
AGENT_TESTS=$(grep -c '^\[\[test\]\]' "$REPO/crates/oh-my-moda-agent/Cargo.toml")
if [ "$AGENT_AUTO" = "autotests = false" ] && [ "$AGENT_TESTS" = "1" ]; then
  ok 2 "oh-my-moda-agent：autotests=false，$AGENT_TESTS 個測試執行檔（it）"
else
  ng 2 "oh-my-moda-agent：autotests='$AGENT_AUTO'，$AGENT_TESTS 個測試執行檔"
fi

# 3 oh-my-moda-config：2 個 [[test]]（it + d194_expansion_limits，config 多保留 1 個）
CONFIG_TESTS=$(grep -c '^\[\[test\]\]' "$REPO/crates/oh-my-moda-config/Cargo.toml")
if [ "$CONFIG_TESTS" = "2" ]; then
  ok 3 "oh-my-moda-config：$CONFIG_TESTS 個測試執行檔（it + d194_expansion_limits）"
else
  ng 3 "oh-my-moda-config：$CONFIG_TESTS 個測試執行檔（預期 2）"
fi

# 4 總計測試執行檔數量（預期 15 個，合併前 342 個）
TOTAL=$((CLI_TESTS + AGENT_TESTS + CONFIG_TESTS))
if [ "$TOTAL" -le 15 ]; then
  ok 4 "總計 $TOTAL 個測試執行檔（合併前 342 個，≤15 符合預期）"
else
  ng 4 "總計 $TOTAL 個測試執行檔（超過 15 個）"
fi

exit $fail
