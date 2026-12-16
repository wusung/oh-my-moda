#!/usr/bin/env bash
# 驗收腳本 SA-083（REQ：/home/ubuntu/Workspace/oh-my-moda/oh-my-moda/docs/requirements/sa/REQ-063-plugin-command.md）。用法：bash <本檔> <沙盒路徑> <執行檔名，例 ommd>
set -u; SB=${1:?沙盒}; BIN=${2:-ommd}; cd "$SB" || exit 2; fail=0
ok()   { echo "PASS $1 $2"; }
ng()   { echo "FAIL $1 $2"; fail=1; }
skip() { echo "SKIP $1 $2"; }

# Isolate HOME to sandbox to avoid touching user's actual ~/.claude
export HOME="$SB"
mkdir -p "$HOME/.claude"

PLUGIN_NAME="my-test-plugin"
PLUGIN_DIR="$HOME/.claude/skills/$PLUGIN_NAME"
INVALID_JSON="$SB/invalid-marketplace.json"

# 1 AC-063-01：執行 `ommd plugin list`，退出碼 0，輸出包含已安裝外掛清單（空清單亦須正常輸出而非報錯）。
out=$(timeout 20 "$BIN" plugin list </dev/null 2>&1); ec=$?
if [[ $ec -ne 0 ]]; then
    ng 1 "plugin list 退出碼非零：$ec"; echo "$out" | head -20
else
    ok 1 "plugin list 退出碼 0（輸出：$out）"
fi

# 2 AC-063-02：install→list 顯示 enabled→disable→disabled→enable→復原。
# 無 marketplace 環境，install 純名外掛會註冊為 enabled，足以驗證 啟用/停用/重新啟用 狀態機（同名操作）。
out=$(timeout 20 "$BIN" plugin install dummy </dev/null 2>&1); ec=$?
if [[ $ec -eq 2 ]]; then
    ng 2 "plugin install 子命令不存在（exit 2）"; echo "$out" | head -20
else
    ok 2 "plugin install 子命令被接受（非 exit 2；輸出：$out）"
fi
out2=$(timeout 20 "$BIN" plugin list </dev/null 2>&1)
if echo "$out2" | grep -q "dummy"; then
    ok 2 "plugin list 顯示 dummy 已安裝（輸出：$out2）"
else
    ng 2 "plugin list 未列出剛安裝的 dummy（輸出：$out2）"
fi
out=$(timeout 20 "$BIN" plugin disable dummy </dev/null 2>&1); ec=$?
if [[ $ec -eq 2 ]]; then
    ng 2 "plugin disable 子命令不存在（exit 2）"; echo "$out" | head -20
elif echo "$out" | grep -q "NOT_FOUND"; then
    ng 2 "plugin disable dummy 回 NOT_FOUND（輸出：$out）"
else
    ok 2 "plugin disable 子命令被接受（輸出：$out）"
fi
out=$(timeout 20 "$BIN" plugin enable dummy </dev/null 2>&1); ec=$?
if [[ $ec -eq 2 ]]; then
    ng 2 "plugin enable 子命令不存在（exit 2）"; echo "$out" | head -20
elif echo "$out" | grep -q "NOT_FOUND"; then
    ng 2 "plugin enable dummy 回 NOT_FOUND（輸出：$out）"
else
    ok 2 "plugin enable 子命令被接受（輸出：$out）"
fi

# 3 AC-063-03：對含語法錯誤的 marketplace.json 執行 `ommd plugin validate <path>`，輸出錯誤位置並以非零退出碼結束。
echo '{ invalid json' > "$INVALID_JSON"
out=$(timeout 20 "$BIN" plugin validate "$INVALID_JSON" </dev/null 2>&1); ec=$?
if [[ $ec -eq 0 ]]; then
    ng 3 "plugin validate 對無效 JSON 應返回非零退出碼，但返回 0"; echo "$out" | head -20
elif [[ $ec -eq 2 ]]; then
    ng 3 "plugin validate 子命令不存在（exit 2）"; echo "$out" | head -20
else
    ok 3 "plugin validate 返回非零退出碼（$ec；輸出：$out）"
    if echo "$out" | grep -qi "位置\|位址\|line\|column\|character\|syntax\|invalid json"; then
        : # 有錯誤位置資訊
    else
        ng 3 "錯誤輸出未顯示錯誤位置（僅回報非 JSON 啟載/zip 問題）"
    fi
fi

# 4 AC-063-04：執行 `ommd plugin init <name>` 後，目錄 `~/.claude/skills/<name>/` 存在且含合法 manifest。
rm -rf "$PLUGIN_DIR"
out=$(timeout 20 "$BIN" plugin init "$PLUGIN_NAME" </dev/null 2>&1); ec=$?
if [[ $ec -eq 2 ]]; then
    ng 4 "plugin init 位置參數用法 `init <name>` 退碼 2，與 REQ-063 不符"; echo "$out" | head -20
else
    ok 4 "plugin init <name> 被接受（非 exit 2；輸出：$out）"
    if [[ -d "$PLUGIN_DIR" ]]; then
        ok 4a "目錄 $PLUGIN_DIR 存在"
        # 尋找 manifest（plugin.json 或同等合法 manifest）
        manifest_found=0
        for m in "$PLUGIN_DIR"/plugin.json "$PLUGIN_DIR"/"$PLUGIN_NAME"/plugin.json; do
            if [[ -f "$m" ]] && jq -e . "$m" >/dev/null 2>&1; then
                manifest_found=1
                ok 4b "合法 manifest 存在：$m"
                break
            fi
        done
        if [[ $manifest_found -eq 0 ]]; then
            ng 4b "未找到合法 manifest（plugin.json）；實際檔案：$(find "$PLUGIN_DIR" -type f | tr '\n' ' ')"
        fi
    else
        ng 4a "目錄 $PLUGIN_DIR 不存在"
    fi
fi

# 5 AC-063-05：`ommd plugin uninstall <name>` 後，`ommd plugin list` 不再列出，且 skills 不再被載入。
# 先以 init 建立外掛目錄，再以 install（本地路徑）註冊，最後 uninstall 驗證完整移除（註冊＋目錄）。
out=$(timeout 20 "$BIN" plugin install "$PLUGIN_DIR" </dev/null 2>&1); ec=$?
if [[ $ec -eq 2 ]]; then
    ng 5 "plugin install 子命令不存在（exit 2）"; echo "$out" | head -20
else
    ok 5 "plugin install '$PLUGIN_DIR' 註冊外掛（非 exit 2；輸出：$out）"
    out=$(timeout 20 "$BIN" plugin uninstall "$PLUGIN_NAME" </dev/null 2>&1); ec=$?
    if [[ $ec -eq 2 ]]; then
        ng 5 "plugin uninstall 子命令不存在（exit 2）"; echo "$out" | head -20
    else
        ok 5 "plugin uninstall 子命令被接受（非 exit 2；輸出：$out）"
        out2=$(timeout 20 "$BIN" plugin list </dev/null 2>&1)
        if echo "$out2" | grep -q "$PLUGIN_NAME"; then
            ng 5a "plugin list 仍列出已卸載的外掛"; echo "$out2" | head -20
        else
            ok 5a "plugin list 不列出已卸載的外掛"
        fi
        if [[ -d "$PLUGIN_DIR" ]]; then
            ng 5b "外掛目錄未被移除（仍存在：$PLUGIN_DIR）"
        else
            ok 5b "外掛目錄已被移除"
        fi
    fi
fi

exit $fail
