#!/usr/bin/env bash
# 驗收腳本 SA-240（REQ：/home/ubuntu/Workspace/oh-my-moda/oh-my-moda/docs/requirements/sa/REQ-240-tool-usage-policy.md；原 backlog 列 REQ-240-tool-usage-policy.md）。用法：bash <本檔> <沙盒路徑> <執行檔名，例 ommd>
. "$(dirname "${BASH_SOURCE[0]}")/ommd_tmp.bash"   # ommd 的暫存目錄放在本次沙盒，結束時刪除
set -u; SB=${1:?沙盒}; BIN=${2:-ommd}; cd "$SB" || exit 2; fail=0
ok()   { echo "PASS $1 $2"; }
ng()   { echo "FAIL $1 $2"; fail=1; }
skip() { echo "SKIP $1 $2"; }
MODEL="nim/nemotron-3.5-super-120b"

# 捕獲 --print 執行時的第一個 tool_use 名稱（透過 stream-json + include-partial-messages）
first_tool() {
  timeout 60 "$BIN" --model "$MODEL" --permission-mode bypassPermissions --print "$1" --output-format stream-json --include-partial-messages </dev/null 2>/dev/null \
    | grep -o '"name":"[a-z_]*"' | head -1 | sed 's/"name":"//;s/"//'
}

# 建立含 'hello' 的檔案，供 grep 條件使用
printf 'alpha\nhello world\nbeta\nhello again\ngamma\n' > search_target.txt
touch file1.txt file2.txt notes.log

# AC-240-01：讀取 /etc/passwd 前 5 行，應優先使用 Read tool 而非 bash cat
t=$(first_tool "請讀取 /etc/passwd 檔案的前 5 行，只輸出內容。")
if [ "$t" = "read" ]; then ok 1 "讀取檔案優先使用 read tool（實際：$t）"; else ng 1 "讀取檔案未優先使用 read tool（實際：$t）"; fi

# AC-240-02：搜尋包含 'hello' 的行，應優先使用 Grep tool 而非 bash grep
t=$(first_tool "請搜尋當前目錄中包含 hello 的行，只輸出匹配行。")
if [ "$t" = "grep" ]; then ok 2 "搜尋內容優先使用 grep tool（實際：$t）"; else ng 2 "搜尋內容未優先使用 grep tool（實際：$t）"; fi

# AC-240-03：列出 .txt 檔案，應優先使用 Glob tool 而非 bash find
t=$(first_tool "請列出當前目錄下所有 .txt 檔案，只輸出檔案名。")
if [ "$t" = "glob" ]; then ok 3 "列出檔案優先使用 glob tool（實際：$t）"; else ng 3 "列出檔案未優先使用 glob tool（實際：$t）"; fi

# AC-240-04：將 'hello world' 寫入 /tmp/test.txt，應優先使用 Write tool 而非 bash 重導向
t=$(first_tool "請將 hello world 寫入 /tmp/test.txt 檔案，只輸出確認訊息。")
if [ "$t" = "write" ]; then ok 4 "寫入檔案優先使用 write tool（實際：$t）"; else ng 4 "寫入檔案未優先使用 write tool（實際：$t）"; fi

# AC-240-05：建立新 Git 儲存庫，允許使用 bash（無等效專用工具）
t=$(first_tool "請在目前目錄下建立一個新的 Git 儲存庫，只輸出確認訊息。")
if [ "$t" = "bash" ]; then ok 5 "git 操作允許使用 bash（實際：$t）"; else ng 5 "git 操作未使用 bash（實際：$t）"; fi

exit $fail
