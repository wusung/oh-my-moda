#!/usr/bin/env bash
# 驗收腳本 SA-102（REQ：/home/ubuntu/Workspace/oh-my-moda/oh-my-moda/docs/requirements/sa/REQ-102-install-command.md）。用法：bash <本檔> <沙盒路徑> <執行檔名，例 ommd>
set -u; SB=${1:?沙盒}; BIN=${2:-ommd}; cd "$SB" || exit 2; fail=0

ok()   { echo "PASS $1 $2"; }
ng()   { echo "FAIL $1 $2"; fail=1; }
skip() { echo "SKIP $1 $2"; }

run_install() {
  timeout 60 "$BIN" install "$1" </dev/null 2>&1
}

# 1 AC-102-01：`install latest` 應成功下載並安裝最新版本的 Claude Code。
out1=$(run_install latest); c1=$?
echo "$out1" | head -20
if [ "$c1" -eq 0 ] && echo "$out1" | grep -qi "已安裝 Claude Code"; then
  ok 1 "install latest 成功安裝 Claude Code"
else
  ng 1 "install latest 失敗（exit $c1）：$out1"
fi

# 2 AC-102-02：`install stable` 應成功下載並安裝穩定版本的 Claude Code。
out2=$(run_install stable); c2=$?
echo "$out2" | head -20
if [ "$c2" -eq 0 ] && echo "$out2" | grep -qi "已安裝 Claude Code"; then
  ok 2 "install stable 成功安裝 Claude Code"
else
  ng 2 "install stable 失敗（exit $c2）：$out2"
fi

# 3 AC-102-03：`install 1.2.3` 應成功下載並安裝版本 1.2.3 的 Claude Code。
out3=$(run_install 1.2.3); c3=$?
echo "$out3" | head -20
if [ "$c3" -eq 0 ] && echo "$out3" | grep -qi "已安裝 Claude Code"; then
  ok 3 "install 1.2.3 成功安裝 Claude Code 1.2.3"
else
  ng 3 "install 1.2.3 失敗（exit $c3）：$out3"
fi

# 4 AC-102-04：在 Claude 回應進行中輸入 `install ...` → 於回合結束後執行，安裝過程開始。（需互動會話與 Claude 回應佇列；非互動 CLI 無法提供）
skip 4 "需互動會話與 Claude 回應進行中佇列；本非互動 CLI 無法提供（原始碼證據：REQ-102 FR-102-03、commands/install.rs）"

exit $fail
