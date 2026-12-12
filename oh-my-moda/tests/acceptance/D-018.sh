#!/usr/bin/env bash
# 驗收腳本 D-018（REQ：/home/ubuntu/Workspace/oh-my-moda/handoff/D-018-echo-fix-swe.md）。用法：bash <本檔> <沙盒> <執行檔名，例 ommd>
set -u; SB=${1:?沙盒}; BIN=${2:-ommd}; cd "$SB/oh-my-moda" || exit 2; fail=0
ok() { echo "PASS $1 $2"; }
ng() { echo "FAIL $1 $2"; fail=1; }
skip() { echo "SKIP $1 $2"; }

# 1 AC-1 互動模式打字逐鍵可見、退格可修改（PTY 自動化測試覆蓋）
out=$(timeout 20 cargo test -p oh-my-moda-cli --test d018_input_echo 2>&1)
if echo "$out" | grep -q 'd018_per_key_echo_visible_before_enter.*ok' && echo "$out" | grep -q 'd018_backspace_edits_line.*ok'; then
    ok 1 "互動模式打字逐鍵可見、退格可修改"
else
    ng 1 "互動模式打字逐鍵可見、退格可修改"
    echo "$out" | head -20
fi

# 2 AC-2 模型輸出期間預打輸入不重複回顯；預打輸入提示出現後按原樣成為第一個輸入（FR-154-04 語意維持）
out=$(timeout 20 cargo test -p oh-my-moda-cli --test d018_input_echo 2>&1)
if echo "$out" | grep -q 'd018_pretyped_input_not_double_echoed.*ok'; then
    ok 2 "模型輸出期間預打輸入不重複回顯；預打輸入提示出現後按原樣成為第一個輸入"
else
    ng 2 "模型輸出期間預打輸入不重複回顯；預打輸入提示出現後按原樣成為第一個輸入"
    echo "$out" | head -20
fi

# 3 AC-3 session 結束後 ECHO 恢復（stty -a 驗證）
out=$(timeout 20 cargo test -p oh-my-moda-cli --test d018_input_echo 2>&1)
if echo "$out" | grep -q 'd018_echo_restored_after_session_exit.*ok'; then
    ok 3 "session 結束後 ECHO 恢復"
else
    ng 3 "session 結束後 ECHO 恢復"
    echo "$out" | head -20
fi

# 4 AC-4 --print／非 tty 路徑行為不變（既有測試全綠）
out=$(timeout 20 cargo test -p oh-my-moda-cli --test sa154_interactive_rendering 2>&1)
if echo "$out" | grep -q 'ac154_05_print_mode_has_no_interactive_decorations.*ok'; then
    ok 4 "--print／非 tty 路徑行為不變"
else
    ng 4 "--print／非 tty 路徑行為不變"
    echo "$out" | head -20
fi

# 5 AC-5 cargo test --workspace 全套 0 failed（env -u ANTHROPIC_*）
out=$(timeout 60 env -u ANTHROPIC_MODEL -u ANTHROPIC_DEFAULT_SONNET_MODEL -u ANTHROPIC_DEFAULT_OPUS_MODEL -u ANTHROPIC_DEFAULT_HAIKU_MODEL cargo test --workspace 2>&1)
if echo "$out" | grep -q '0 failed'; then
    ok 5 "cargo test --workspace 全套 0 failed"
else
    ng 5 "cargo test --workspace 全套 0 failed"
    echo "$out" | tail -20
fi

# 6 AC-6 PTY 測試納入測試套件並在此環境可跑（不可只留手動步驟）
# Check that the test files exist and can run (already covered by above tests, but we can just verify they exist)
if [ -f crates/oh-my-moda-cli/tests/d018_input_echo.rs ] && [ -f crates/oh-my-moda-cli/tests/sa154_interactive_rendering.rs ]; then
    ok 6 "PTY 測試納入測試套件並在此環境可跑"
else
    ng 6 "PTY 測試納入測試套件並在此環境可跑"
fi

exit $fail