#!/usr/bin/env bash
# 驗收腳本 SA-209-swe-ommd-edit-failure-defect（無 REQ；條件來源：/home/ubuntu/Workspace/oh-my-moda/handoff/SA-209-swe-ommd-edit-failure-defect-swe-20261858.md Acceptance Criteria）
# 用法：bash <本檔> <沙盒路徑> <執行檔名，例 ommd>（需經 moda_env.py 執行以注入金鑰）
# 黑箱：在沙盒內產生 CRLF / BOM+CRLF / LF 的 MCP 設定檔，以 ommd -p 只開放 Read、Edit 工具要求修改，
# 檢查 stream-json 工具呼叫（無 "String not found"、無重試迴圈、只用 read/edit）與檔案結果（內容、換行、BOM 保留）。
set -u; SB=${1:?沙盒}; BIN=${2:-ommd}; cd "$SB" || exit 2; fail=0
ok()   { echo "PASS $1 $2"; }
ng()   { echo "FAIL $1 $2"; fail=1; }
skip() { echo "SKIP $1 $2"; }
W="$SB/sa209-accept"; rm -rf "$W"; mkdir -p "$W"

mk_cfg() { # $1=檔案 $2=crlf|lf $3=bom|nobom
  local eol='\n'; [ "$2" = crlf ] && eol='\r\n'
  local bom=''; [ "$3" = bom ] && bom='\xef\xbb\xbf'
  printf "${bom}{${eol}  \"mcpServers\": {${eol}    \"demo\": {${eol}      \"command\": \"node\",${eol}      \"args\": [\"server.js\"],${eol}      \"timeout\": 30${eol}    }${eol}  }${eol}}${eol}" > "$1"
}

run_case() { # $1=case名 $2=相對路徑 $3=prompt；輸出 $W/$1.jsonl、$W/$1.err
  timeout 100 "$BIN" -p --permission-prompts auto --tools Read,Edit --max-turns 8 \
    --output-format stream-json --verbose "$3" </dev/null >"$W/$1.jsonl" 2>"$W/$1.err"
  echo $? >"$W/$1.rc"
}

tools_of() { rg '^\{' "$W/$1.jsonl" | jq -r 'select(.type=="assistant") | .message.content[]? | select(.type=="tool_use") | .name' 2>/dev/null; }
edit_inputs() { rg '^\{' "$W/$1.jsonl" | jq -c 'select(.type=="assistant") | .message.content[]? | select(.type=="tool_use" and (.name|ascii_downcase)=="edit") | .input' 2>/dev/null; }
results_of() { rg '^\{' "$W/$1.jsonl" | jq -c 'select(.type=="user") | .message.content[]? | select(.type=="tool_result") | {is_error, c: (.content|tostring|.[0:200])}' 2>/dev/null; }

check_case() { # $1=條件編號標籤 $2=case $3=檔案 $4=crlf|lf $5=bom|nobom
  local id=$1 c=$2 f=$3 eol=$4 bom=$5 nedit nf other
  nedit=$(tools_of "$c" | rg -ic '^edit$'); nedit=${nedit:-0}
  other=$(tools_of "$c" | rg -iv '^(read|edit)$' | sort -u | tr '\n' ' ')
  nf=$(rg -ic 'string not found|not found in file' "$W/$c.jsonl"); nf=${nf:-0}
  echo "  [$c] rc=$(cat "$W/$c.rc") tools=[$(tools_of "$c" | tr '\n' ' ')] edit_calls=$nedit not_found_hits=$nf"
  edit_inputs "$c" | sed 's/^/  [edit.input] /' | head -5
  results_of "$c" | sed 's/^/  [tool_result] /' | head -6
  echo "  [file od] $(od -An -c "$f" | tr -s ' ' | head -c 400)"
  # a：Edit 未回 String not found
  [ "$nf" -eq 0 ] && ok "$id.a" "$c：tool_result 無 \"String not found\"" || ng "$id.a" "$c：出現 String not found（$nf 處）"
  # b：無重試迴圈（Edit 呼叫 1~2 次、只用 read/edit）
  { [ "$nedit" -ge 1 ] && [ "$nedit" -le 2 ] && [ -z "$other" ]; } \
    && ok "$id.b" "$c：Edit 呼叫 $nedit 次、未改用其他工具、未卡重試" \
    || ng "$id.b" "$c：Edit 呼叫 $nedit 次、其他工具=[$other]"
  # c：檔案內容正確修改、換行與 BOM 保留
  local body crs lfs hasbom=no
  body=$(tr -d '\r' <"$f")
  crs=$(tr -cd '\r' <"$f" | wc -c); lfs=$(tr -cd '\n' <"$f" | wc -c)
  [ "$(head -c3 "$f" | od -An -tx1 | tr -d ' ')" = efbbbf ] && hasbom=yes
  local want_bom=no; [ "$bom" = bom ] && want_bom=yes
  local eol_ok=no
  if [ "$eol" = crlf ]; then [ "$crs" -eq "$lfs" ] && eol_ok=yes; else [ "$crs" -eq 0 ] && eol_ok=yes; fi
  if grep -q '"timeout": 60' <<<"$body" && grep -q '"command": "npx"' <<<"$body" && ! grep -q '"timeout": 30' <<<"$body" \
     && [ "$eol_ok" = yes ] && [ "$hasbom" = "$want_bom" ]; then
    ok "$id.c" "$c：timeout→60、command→npx；換行($eol CR=$crs LF=$lfs)、BOM($hasbom) 保留"
  else
    ng "$id.c" "$c：檔案結果不符（CR=$crs LF=$lfs BOM=$hasbom 預期 $eol/$want_bom）"; echo "$body" | head -12
  fi
}

# 1 cargo check --workspace --tests 與 cargo test --workspace --no-fail-fast 通過（CI 為最終判定）
skip 1 "編譯/單元測試由 CI 判定，非黑箱；見驗收檔說明"

PROMPT_TPL='Use the Read tool to read FILE first. Then make exactly ONE call to the Edit tool on FILE whose old_string spans the two consecutive lines containing "command" and "args" plus the "timeout" line (i.e. copy those three lines verbatim from the Read output as a multi-line old_string), replacing "node" with "npx" and 30 with 60, keeping everything else identical. Do not use any tool other than Read and Edit. Reply DONE when finished.'

# 2 ommd Edit 對 MCP 設定檔不再回 "String not found in file"，不導致 agent 卡在重試
# 2-1 CRLF 的 .mcp.json（多行 old_string 跨 CRLF）
mkdir -p "$W/crlf"; mk_cfg "$W/crlf/.mcp.json" crlf nobom
run_case crlf "sa209-accept/crlf/.mcp.json" "${PROMPT_TPL//FILE/sa209-accept/crlf/.mcp.json}"
check_case 2-1 crlf "$W/crlf/.mcp.json" crlf nobom
# 2-2 UTF-8 BOM + CRLF 的 .mcp.json
mkdir -p "$W/bomcrlf"; mk_cfg "$W/bomcrlf/.mcp.json" crlf bom
run_case bomcrlf "sa209-accept/bomcrlf/.mcp.json" "${PROMPT_TPL//FILE/sa209-accept/bomcrlf/.mcp.json}"
check_case 2-2 bomcrlf "$W/bomcrlf/.mcp.json" crlf bom
# 2-3 對照組：LF 無 BOM（回歸，原行為不得壞）
mkdir -p "$W/lf"; mk_cfg "$W/lf/.mcp.json" lf nobom
run_case lf "sa209-accept/lf/.mcp.json" "${PROMPT_TPL//FILE/sa209-accept/lf/.mcp.json}"
check_case 2-3 lf "$W/lf/.mcp.json" lf nobom
exit $fail
