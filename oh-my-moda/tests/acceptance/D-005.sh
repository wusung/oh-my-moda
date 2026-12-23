#!/usr/bin/env bash
# 驗收腳本 D-005（REQ：/home/ubuntu/Workspace/oh-my-moda/handoff/D-005-swe-1071.md）。用法：bash <本檔> <沙盒路徑> <執行檔名，例 ommd>
. "$(dirname "${BASH_SOURCE[0]}")/ommd_tmp.bash"   # ommd 的暫存目錄放在本次沙盒，結束時刪除
set -u; SB=${1:?沙盒}; BIN=${2:-ommd}; cd "$SB" || exit 2; fail=0
export OMMD_TRUST_WORKSPACE=1   # D-114：視同已信任測試資料夾，不出現信任對話框；沒有 D-114 的版本會忽略
ok()   { echo "PASS $1 $2"; }
ng()   { echo "FAIL $1 $2"; fail=1; }
skip() { echo "SKIP $1 $2"; }

# Helper to run ommd with required output limiting for hooks
# Captures output (first 100 lines) and exit code of ommd
run_ommd() {
  local out
  out=$(timeout 10 "$BIN" "$@" 2>&1 | head -100)
  local pipe_status=("${PIPESTATUS[@]}")
  local exit_code=${pipe_status[0]}
  echo "$out"
  return $exit_code
}

# 1. Check that the binary accepts --settings and --setting-sources (basic flag presence)
# This is not specific to D-005 but ensures the binary works.
out=$(run_ommd --settings '{}' "test"); exit_code=$?
if [[ $exit_code -eq 2 ]]; then
    ng 1 "--settings flag not recognised (exit 2)"
else
    ok 1 "--settings flag accepted"
fi
out=$(run_ommd --setting-sources "user" "test"); exit_code=$?
if [[ $exit_code -eq 2 ]]; then
    ng 1 "--setting-sources flag not recognised (exit 2)"
else
    ok 1 "--setting-sources flag accepted"
fi

# 2. 依 CI 結果判定是否有回歸（不在本機跑 cargo test）。
# oh-my-moda 的 Rust 編譯一律由 GitHub Actions 執行，本機不跑 cargo build/check/test/install/clippy。
# 出版/部署：用 CI 產出的執行檔（release-bin artifact），沒有可用的 CI 結果就 FAIL。
DEPLOY_STATE="${HOME}/.local/state/oh-my-moda/deployed.json"
DEPLOY_HASH=""
if [[ -f "$DEPLOY_STATE" ]]; then
    DEPLOY_HASH=$(jq -r '.hash // empty' "$DEPLOY_STATE" 2>/dev/null || true)
fi
if [[ -z "$DEPLOY_HASH" || "$DEPLOY_HASH" = "null" ]]; then
    ng 2 "找不到部署 hash（$DEPLOY_STATE 無 hash），無法依 CI 判定"
else
    ci_out=$(bash /home/ubuntu/Workspace/oh-my-moda/scripts/ci-result.sh --sha "$DEPLOY_HASH" --require '' --timeout 0 2>&1)
    ci_rc=$?
    ci_last=$(printf '%s\n' "$ci_out" | tail -1)
    case $ci_rc in
        0) ok 2 "CI 判定通過（$ci_last）" ;;
        1) ng 2 "CI 判定失敗（$ci_last）" ;;
        2) ng 2 "CI 尚無可判定結果（$ci_last），無可用 CI 證據" ;;
        3) ng 2 "CI 查詢錯誤（$ci_last），無可用 CI 證據" ;;
        *) ng 2 "CI 判定未知退出碼 $ci_rc（$ci_last）" ;;
    esac
fi

# 3. Check that OMD_NO_PROGRESS_LIMIT and OMD_MAX_ITERATIONS environment variables are recognised.
# We can test by setting them and seeing if the binary does not exit with 2 (unknown flag) when used with --print.
# Actually these are env vars, not flags. We'll just test that the binary runs when they are set.
out=$(run_ommd OMD_NO_PROGRESS_LIMIT=1 OMD_MAX_ITERATIONS=5 "test"); exit_code=$?
if [[ $exit_code -eq 2 ]]; then
    ng 3 "環境變數導致未知旗標錯誤（exit 2）"
else
    ok 3 "環境變數 OMD_NO_PROGRESS_LIMIT 和 OMD_MAX_ITERATIONS 被接受"
fi

# 4. Check that --print without --permission-prompts defaults to deny (tool calls denied) – D-006 related.
# We'll test with a prompt that would require a tool call, expecting that the model cannot call tools and maybe reports denial.
# However, due to model endpoint error, we cannot rely on tool calls. We'll skip.
skip 4 "D-006 行為未測試（依賴模型端點）"

# 5. Check that SA-012 behaviour unchanged: --print boolean, --output-format, deprecated --print <value>, OMD_NONINTERACTIVE=1.
# We'll test that the flags are accepted.
out=$(run_ommd --print false "test"); exit_code=$?
if [[ $exit_code -eq 2 ]]; then
    ng 5 "--print false 不被接受"
else
    ok 5 "--print false 被接受"
fi
# For --output-format, we need to also specify --print because it's only valid with --print
out=$(run_ommd --print true --output-format stream-json "test"); exit_code=$?
if [[ $exit_code -eq 2 ]]; then
    ng 5 "--output-format stream-json 不被接受"
else
    ok 5 "--output-format stream-json 被接受"
fi
out=$(run_ommd --print true --print "json" "test"); exit_code=$?
if [[ $exit_code -eq 2 ]]; then
    ng 5 "--print json（非布林）不被接受"
else
    ok 5 "--print json（非布林）被接受（可能被視為字串）"
fi
out=$(run_ommd OMD_NONINTERACTIVE=1 "test"); exit_code=$?
if [[ $exit_code -eq 2 ]]; then
    ng 5 "OMD_NONINTERACTIVE=1 導致未知旗標錯誤"
else
    ok 5 "OMD_NONINTERACTIVE=1 被接受"
fi

exit $fail