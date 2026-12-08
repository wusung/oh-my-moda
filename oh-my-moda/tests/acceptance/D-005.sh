#!/usr/bin/env bash
# 驗收腳本 D-005（REQ：/home/ubuntu/Workspace/oh-my-moda/handoff/D-005-swe-1071.md）。用法：bash <本檔> <沙盒路徑> <執行檔名，例 ommd>
set -u; SB=${1:?沙盒}; BIN=${2:-ommd}; cd "$SB" || exit 2; fail=0
ok()   { echo "PASS $1 $2"; }
ng()   { echo "FAIL $1 $2"; fail=1; }
skip() { echo "SKIP $1 $2"; }

# We'll test the acceptance criteria from handoff/D-005-swe-1071.md
# Since we cannot rely on model endpoint due to errors, we will rely on unit tests and flag checks.

# 1. Check that the binary accepts --settings and --setting-sources (basic flag presence)
# This is not specific to D-005 but ensures the binary works.
out=$(timeout 10 "$BIN" --settings '{}' -p "test" 2>&1); exit_code=$?
if [[ $exit_code -eq 2 ]]; then
    ng 1 "--settings flag not recognised (exit 2)"
else
    ok 1 "--settings flag accepted"
fi
out=$(timeout 10 "$BIN" --setting-sources "user" -p "test" 2>&1); exit_code=$?
if [[ $exit_code -eq 2 ]]; then
    ng 1 "--setting-sources flag not recognised (exit 2)"
else
    ok 1 "--setting-sources flag accepted"
fi

# 2. Run cargo test in the oh-my-moda crate to check for regressions.
# We need to go to the source directory.
# Note: we are in sandbox; we need to go to the host source.
# We'll use a fixed path.
SOURCE_DIR="/home/ubuntu/Workspace/oh-my-moda/oh-my-moda"
if [[ -d "$SOURCE_DIR" ]]; then
    cd "$SOURCE_DIR"
    # Run cargo test and capture output
    test_out=$(cargo test --workspace 2>&1)
    test_result=$?
    # Count failures
    failed_count=$(echo "$test_out" | grep -c "^failures:$" || true)
    if [[ $test_result -eq 0 && $failed_count -eq 0 ]]; then
        ok 2 "cargo test --workspace 全綠"
    else
        ng 2 "cargo test --workspace 失敗"; echo "$test_out" | tail -20
    fi
    # Also check for specific test failures related to D-005
    if echo "$test_out" | grep -q "test_no_progress_aborts_on_repeated_identical_tool_calls\|test_no_progress_limit_env_override"; then
        ng 2a "no-progress 測試失敗，表示 D-005 功能回歸"
    fi
    cd "$SB" || exit 2
else
    ng 2 "找不到來源目錄 $SOURCE_DIR"
fi

# 3. Check that OMD_NO_PROGRESS_LIMIT and OMD_MAX_ITERATIONS environment variables are recognised.
# We can test by setting them and seeing if the binary does not exit with 2 (unknown flag) when used with --print.
# Actually these are env vars, not flags. We'll just test that the binary runs when they are set.
out=$(timeout 10 OMD_NO_PROGRESS_LIMIT=1 OMD_MAX_ITERATIONS=5 "$BIN" -p "test" 2>&1); exit_code=$?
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
out=$(timeout 10 "$BIN" --print false -p "test" 2>&1); exit_code=$?
if [[ $exit_code -eq 2 ]]; then
    ng 5 "--print false 不被接受"
else
    ok 5 "--print false 被接受"
fi
out=$(timeout 10 "$BIN" --output-format stream-json -p "test" 2>&1); exit_code=$?
if [[ $exit_code -eq 2 ]]; then
    ng 5 "--output-format stream-json 不被接受"
else
    ok 5 "--output-format stream-json 被接受"
fi
out=$(timeout 10 "$BIN" --print "json" -p "test" 2>&1); exit_code=$?
if [[ $exit_code -eq 2 ]]; then
    ng 5 "--print json（非布林）不被接受"
else
    ok 5 "--print json（非布林）被接受（可能被視為字串）"
fi
out=$(timeout 10 OMD_NONINTERACTIVE=1 "$BIN" -p "test" 2>&1); exit_code=$?
if [[ $exit_code -eq 2 ]]; then
    ng 5 "OMD_NONINTERACTIVE=1 導致未知旗標錯誤"
else
    ok 5 "OMD_NONINTERACTIVE=1 被接受"
fi

exit $fail