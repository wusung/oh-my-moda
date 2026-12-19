#!/usr/bin/env bash
# 驗收腳本 OMMD-UTF8-ERROR（defect，無 REQ；驗收條件：/home/ubuntu/Workspace/oh-my-moda/handoff/OMMD-UTF8-ERROR-pm.md、/home/ubuntu/Workspace/oh-my-moda/handoff/OMMD-UTF8-ERROR-swe-20261850.md；修正 PR #401）。
# 用法：bash <本檔> <沙盒路徑> <執行檔名，例 ommd>（需經 moda_env.py 執行以注入金鑰）
set -u; SB=${1:?沙盒}; BIN=${2:-ommd}; cd "$SB" || exit 2; fail=0
ok()   { echo "PASS $1 $2"; }
ng()   { echo "FAIL $1 $2"; fail=1; }
skip() { echo "SKIP $1 $2"; }
ERR='stream did not contain valid UTF-8'

# 測試資料：沙盒內自建，含非 UTF-8 位元組（Latin-1 0xE9、0xFF 0xFE、NUL）與一個正常 UTF-8 檔
T=.qa-utf8; rm -rf "$T"; mkdir -p "$T/dir"
printf 'caf\xe9 NEEDLE_LATIN1\n\xff\xfe\x00bin\n' > "$T/dir/bad.txt"
printf 'hello NEEDLE_OK\n' > "$T/dir/good.txt"

# 以 -p + stream-json 觸發 grep 工具，取出 tool_use 與 tool_result 原文
run_grep() { # $1=path $2=log
  timeout 120 "$BIN" -p --tools grep --output-format stream-json --max-turns 3 \
    "Call the grep tool exactly once with pattern NEEDLE and path $1. Then reply with the exact raw tool result or error text verbatim." \
    </dev/null >"$2" 2>&1
}
tool_used()   { jq -Rrc 'fromjson? | select(.type=="assistant")|.message.content[]?|select(.type=="tool_use")|.input' "$1" 2>/dev/null | head -1; }
tool_result() { jq -Rr 'fromjson? | select(.type=="user")|.message.content[]?|select(.type=="tool_result")|.content|tostring' "$1" 2>/dev/null; }

# PM-1 backlog 登錄 Source=defect、Task ID=OMMD-UTF8-ERROR（文件條件，非 ommd 行為）
skip PM-1 "backlog 登錄屬文件條件，原始碼證據見驗收檔（rg -n '^| OMMD-UTF8-ERROR |' backlog.md）"
# SWE-1 cargo check --workspace --tests 通過
skip SWE-1 "建置條件，需原始碼與 CI，未黑箱（證據見驗收檔）"
# SWE-2 cargo test --workspace --no-fail-fast 通過
skip SWE-2 "建置條件，需原始碼與 CI，未黑箱（證據見驗收檔）"

# SWE-3a Grep 對含無效 UTF-8 檔的目錄不再回傳 'stream did not contain valid UTF-8'，且正常檔仍可比對
L=$T/run-dir.jsonl; run_grep "$T/dir" "$L"
used=$(tool_used "$L"); res=$(tool_result "$L")
if [ -z "$used" ]; then ng SWE-3a "目錄搜尋：模型未呼叫 grep 工具（無法判定）"; head -c 1500 "$L"; echo
elif grep -qF "$ERR" <<<"$res"; then ng SWE-3a "目錄搜尋：grep 工具回傳 '$ERR'"; echo "tool_use=$used"; echo "tool_result=$res" | head -c 800; echo
elif grep -q 'NEEDLE_OK' <<<"$res"; then ok SWE-3a "目錄搜尋：無 UTF-8 錯誤，good.txt 比對成功"
else ng SWE-3a "目錄搜尋：無 UTF-8 錯誤但未比對到 good.txt NEEDLE_OK"; echo "tool_result=$res" | head -c 800; echo
fi

# SWE-3b Grep 指定單一無效 UTF-8 檔不再回傳 'stream did not contain valid UTF-8'
L=$T/run-file.jsonl; run_grep "$T/dir/bad.txt" "$L"
used=$(tool_used "$L"); res=$(tool_result "$L")
if [ -z "$used" ]; then ng SWE-3b "單檔搜尋：模型未呼叫 grep 工具（無法判定）"; head -c 1500 "$L"; echo
elif grep -qF "$ERR" <<<"$res"; then ng SWE-3b "單檔搜尋：grep 工具回傳 '$ERR'"; echo "tool_use=$used"; echo "tool_result=$res" | head -c 800; echo
else ok SWE-3b "單檔搜尋：無 UTF-8 錯誤（tool_result=$(head -c 200 <<<"$res"))"
fi

exit $fail
