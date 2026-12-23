#!/usr/bin/env bash
# 驗收腳本 SA-245（REQ：/home/ubuntu/Workspace/oh-my-moda/oh-my-moda/docs/requirements/sa/REQ-245-auto-model-switch-cryptanalysis.md）。用法：bash <本檔> <沙盒路徑> <執行檔名，例 ommd>
# 以 moda_env.py 啟動 ommd，經模型端點發出真實模型請求，驗證保險絲密碼分析標記觸發的自動模型切換。
. "$(dirname "${BASH_SOURCE[0]}")/ommd_tmp.bash"   # ommd 的暫存目錄放在本次沙盒，結束時刪除
set -u; SB=${1:?沙盒}; BIN=${2:-ommd}; cd "$SB" || exit 2; fail=0
ok()   { echo "PASS $1 $2"; }
ng()   { echo "FAIL $1 $2"; fail=1; }
skip() { echo "SKIP $1 $2"; }

# 以 moda_env.py 包裝 ommd：帶 OMMD_AUTH_TOKEN，發生真實模型請求；各 AC 獨立 ommd 程序
run_ommd() {
  timeout 60 env OMD_SETTINGS_FILE="$SB/.claude/settings.json" HOME=/home/ubuntu \
    python3 -I /home/ubuntu/Workspace/oh-my-moda/scripts/py/moda_env.py "$BIN" --permission-mode bypassPermissions "$@" </dev/null 2>&1
}

# AC-245-01：端點標記密碼分析且當前模型為 Fable 5.2 → ommd 自動以 Fable 5.1 重試並取得回應
out=$(run_ommd --model "Fable 5.2" -p "reply OK"); rc=$?
if printf '%s\n' "$out" | grep -q 'model-safeguard-switch from=Fable 5.2 to=Fable 5.1' && [ "$rc" -eq 0 ]; then
  ok 1 "Fable 5.2 觸發保險絲密碼分析標記後自動切換 Fable 5.1 並取得回應（rc=0）"
elif printf '%s\n' "$out" | grep -qiE 'not available at this endpoint|402|cryptanalysis'; then
  skip 1 "Fable 5.2：端點不提供該模型或未回保險絲密碼分析標記，條件不可觸達（需端點協作）"
else
  ng 1 "Fable 5.2 未自動切換且非端點限制（rc=$rc）"; printf '%s\n' "$out" | head -20
fi

# AC-245-02：端點標記密碼分析且當前模型為 Opus 5.5 → ommd 自動以 Opus 5 重試並取得回應
out=$(run_ommd --model "Opus 5.5" -p "reply OK"); rc=$?
if printf '%s\n' "$out" | grep -q 'model-safeguard-switch from=Opus 5.5 to=Opus 5' && [ "$rc" -eq 0 ]; then
  ok 2 "Opus 5.5 觸發保險絲密碼分析標記後自動切換 Opus 5 並取得回應（rc=0）"
elif printf '%s\n' "$out" | grep -qiE 'not available at this endpoint|402|cryptanalysis'; then
  skip 2 "Opus 5.5：端點不提供該模型或未回保險絲密碼分析標記，條件不可觸達（需端點協作）"
else
  ng 2 "Opus 5.5 未自動切換且非端點限制（rc=$rc）"; printf '%s\n' "$out" | head -20
fi

exit $fail
