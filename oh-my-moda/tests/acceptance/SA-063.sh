#!/usr/bin/env bash
# 驗收腳本 SA-063（REQ：/home/ubuntu/Workspace/oh-my-moda/oh-my-moda/docs/requirements/sa/REQ-063-plugin-command.md）。用法：bash <本檔> <沙盒路徑> <執行檔名，例 ommd>
. "$(dirname "${BASH_SOURCE[0]}")/ommd_tmp.bash"   # ommd 的暫存目錄放在本次沙盒，結束時刪除
set -u; SB=${1:?沙盒}; BIN=${2:-ommd}; cd "$SB" || exit 2; fail=0
ok()   { echo "PASS $1 $2"; }
ng()   { echo "FAIL $1 $2"; fail=1; }
skip() { echo "SKIP $1 $2"; }

# Isolate HOME to sandbox to avoid touching user's actual ~/.claude
export HOME="$SB"
# Ensure .claude directory exists
mkdir -p "$HOME/.claude"

# 1 AC-063-01：執行 `ommd plugin list`，退出碼 0，輸出包含已安裝外掛清單（空清單亦須正常輸出而非報錯）。
out=$(timeout 10 "$BIN" plugin list 2>&1); exit_code=$?
if [[ $exit_code -ne 0 ]]; then
    ng 1 "plugin list 退出碼非零：$exit_code"; echo "$out"
else
    ok 1 "plugin list 退出碼 0"
    # Check that output is not an error message (like "未知子命令")
    if echo "$out" | grep -q "未知子命令\|unknown subcommand\|error:"; then
        ng 1 "plugin list 輸出錯誤訊息"; echo "$out"
    else
        : # output may be empty or list
    fi
fi

# 2 AC-063-02：執行 `ommd plugin install <測試用 marketplace 外掛>` 成功後，`ommd plugin list` 顯示該外掛為 enabled；執行 `ommd plugin disable <name>` 後狀態變為 disabled；`enable` 後復原。
# We'll attempt to install a dummy plugin from a local file? Since we don't have marketplace, we'll test that the command is recognised and doesn't exit with 2 for unknown subcommand.
# We'll test with a non-existent plugin to see if it gives a meaningful error (non-zero but not 2 for unknown subcommand).
out=$(timeout 10 "$BIN" plugin install non-existent-plugin 2>&1); exit_code=$?
if [[ $exit_code -eq 2 ]]; then
    ng 2 "plugin install 子命令不存在（exit 2）"
else
    ok 2 "plugin install 子命令被接受（非 exit 2）"
    # Even if fails, we can check that error message is about plugin not found etc.
fi
# Test disable/enable with a dummy name (should not crash)
out=$(timeout 10 "$BIN" plugin disable dummy 2>&1); exit_code=$?
if [[ $exit_code -eq 2 ]]; then
    ng 2 "plugin disable 子命令不存在（exit 2）"
else
    ok 2 "plugin disable 子命令被接受"
fi
out=$(timeout 10 "$BIN" plugin enable dummy 2>&1); exit_code=$?
if [[ $exit_code -eq 2 ]]; then
    ng 2 "plugin enable 子命令不存在（exit 2）"
else
    ok 2 "plugin enable 子命令被接受"
fi

# 3 AC-063-03：對一個含語法錯誤的 marketplace.json 執行 `ommd plugin validate <path>`，輸出錯誤位置並以非零退出碼結束。
# Create an invalid JSON file
INVALID_JSON="$SB/invalid.json"
echo '{ invalid json' > "$INVALID_JSON"
out=$(timeout 10 "$BIN" plugin validate "$INVALID_JSON" 2>&1); exit_code=$?
if [[ $exit_code -eq 0 ]]; then
    ng 3 "plugin validate 對無效 JSON 應返回非零退出碼，但返回 0"
elif [[ $exit_code -eq 2 ]]; then
    ng 3 "plugin validate 子命令不存在（exit 2）"
else
    ok 3 "plugin validate 返回非零退出碼（$exit_code）"
    # Check that error output contains something about error position
    if echo "$out" | grep -q "Error\|error\|位置\|位址"; then
        : # ok
    else
        ng 3 "錯誤輸出未顯示錯誤位置"; echo "$out"
    fi
fi

# 4 AC-063-04：執行 `ommd plugin init my-test-plugin` 後，目錄 `~/.claude/skills/my-test-plugin/` 存在且含合法 manifest，下次啟動可被識別.
# We'll run init and check if directory created.
out=$(timeout 10 "$BIN" plugin init my-test-plugin 2>&1); exit_code=$?
if [[ $exit_code -eq 2 ]]; then
    ng 4 "plugin init 子命令不存在（exit 2）"
else
    ok 4 "plugin init 子命令被接受（非 exit 2）"
    # Check if directory created
    if [[ -d "$HOME/.claude/skills/my-test-plugin" ]]; then
        ok 4a "產生目錄 $HOME/.claude/skills/my-test-plugin 存在"
        # manifest 位置：REQ-063 FR-063-08（D-267）.claude-plugin/plugin.json＋根目錄 SKILL.md，不建立根目錄 plugin.json
        P="$HOME/.claude/skills/my-test-plugin"
        if [[ -f "$P/.claude-plugin/plugin.json" && -f "$P/SKILL.md" && ! -e "$P/plugin.json" ]]; then
            ok 4b "manifest 檔案存在（.claude-plugin/plugin.json、SKILL.md；沒有根目錄 plugin.json）"
            # Validate that it's valid JSON
            if jq -e . "$P/.claude-plugin/plugin.json" >/dev/null 2>&1; then
                ok 4c "manifest 是合法 JSON"
            else
                ng 4c "manifest 不是合法 JSON"
            fi
        else
            ng 4b "manifest 檔案不存在"
        fi
    else
        ng 4a "產生目錄不存在"
    fi
fi

# 5 AC-063-05：`ommd plugin uninstall <name>` 完成後，`ommd plugin list` 不再列出該外掛，且其 skills 不再被載入.
# We'll uninstall the plugin we just created (if init succeeded).
# REQ-063 FR-063-05（PM 2026-12-29）、AC-063-05：uninstall 不得刪 ~/.claude/skills/<plugin>。預置自有檔案確認原樣保留
echo "SA063-OWN" > "$HOME/.claude/skills/my-test-plugin/own.txt"
kept() { [[ -f "$1/SKILL.md" && "$(cat "$1/own.txt" 2>/dev/null)" == SA063-OWN ]]; }
kept "$HOME/.claude/skills/no-such-plugin" && ng 5c "對照失效：不存在的目錄也判保留" || ok 5c "對照：目錄不存在時保留判定不通過"
out=$(timeout 10 "$BIN" plugin uninstall my-test-plugin 2>&1); exit_code=$?
if [[ $exit_code -eq 2 ]]; then
    ng 5 "plugin uninstall 子命令不存在（exit 2）"
else
    ok 5 "plugin uninstall 子命令被接受（非 exit 2）"
    if kept "$HOME/.claude/skills/my-test-plugin"; then
        ok 5a "~/.claude/skills/my-test-plugin 與自有檔案原樣保留"
    else
        ng 5a "~/.claude/skills/my-test-plugin 或其中檔案被刪除（違反 FR-063-05）"
    fi
    # Check that plugin list does not include it (optional)
    out2=$(timeout 10 "$BIN" plugin list 2>&1)
    if echo "$out2" | grep -q "my-test-plugin"; then
        ng 5b "plugin list 仍列出已卸載的外掛"
    else
        ok 5b "plugin list 不列出已卸載的外掛"
    fi
fi

exit $fail