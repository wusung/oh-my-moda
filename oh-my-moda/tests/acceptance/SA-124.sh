#!/usr/bin/env bash
# 驗收腳本 SA-124（REQ：/home/ubuntu/Workspace/oh-my-moda/oh-my-moda/docs/requirements/sa/REQ-115-denied-mcp-servers.md）。用法：bash <本檔> <沙盒路徑> <執行檔名，例 ommd>
# 鍵格式依 lead 裁決（handoff/SA-124-swe-20261881.md）：deniedMcpServers 為 [{ "serverName": … } | { "serverUrl": … }]。
# 所有設定（managed／user／project settings、.mcp.json）皆在沙盒內 sa124-acc/ 自行產生；HOME 指到沙盒內目錄。
# server 全為未核准狀態（mcp list 不做健康檢查）、URL 皆 .invalid 網域，不發網路請求。
. "$(dirname "${BASH_SOURCE[0]}")/ommd_tmp.bash"   # ommd 的暫存目錄放在本次沙盒，結束時刪除
set -u; SB=${1:?沙盒}; BIN=${2:-ommd}; cd "$SB" || exit 2; fail=0
ok()   { echo "PASS $1 $2"; }
ng()   { echo "FAIL $1 $2"; fail=1; }
skip() { echo "SKIP $1 $2"; }

# 隔離 HOME（INCIDENT-claude-json-purge）；清除外部 OMMD_*／MODA_*／ANTHROPIC_*／CLAUDE_CODE_* 環境變數
export HOME="$SB/SA-124-home"; mkdir -p "$HOME"
for v in $(env | sed -n 's/^\(\(OMMD\|MODA\|ANTHROPIC\|CLAUDE_CODE\)_[A-Za-z0-9_]*\)=.*/\1/p'); do unset "$v"; done
# 本腳本只用 mcp list／mcp get，不需模型；保險起見把 API 端點指向本機無人監聽的埠（不送外部請求）
export ANTHROPIC_BASE_URL=http://127.0.0.1:9; export ANTHROPIC_API_KEY="sk-stub-$RANDOM$RANDOM"
W="$SB/sa124-acc-$$-$RANDOM"; mkdir -p "$W/home/.ommd" "$W/.claude"; cd "$W" || exit 2
URL=https://connectors.example.invalid/mcp
cat > .mcp.json <<EOF
{ "mcpServers": {
  "example":  { "transport": "http", "url": "$URL" },
  "example2": { "transport": "http", "url": "$URL" },
  "other":    { "transport": "http", "url": "https://other.example.invalid/mcp" }
} }
EOF
# managed／user／project 三層設定；預設皆空，各條件再覆寫
setm() { printf '%s\n' "$1" > "$W/managed.json"; }
setu() { printf '%s\n' "$1" > "$W/home/.ommd/settings.json"; }
setp() { printf '%s\n' "$1" > "$W/.claude/settings.json"; }
reset_layers() { setm '{}'; setu '{}'; setp '{}'; }
run() { # 每次新行程＝重啟；輸出含 stderr；末行附 rc
  env -u OMMD_SETTINGS_FILE -u OMD_SETTINGS_FILE -u OMD_MANAGED_SETTINGS_FILE -u OMMD_SETTING_SOURCES \
    HOME="$W/home" OMMD_MANAGED_SETTINGS_FILE="$W/managed.json" OMMD_DEBUG=1 \
    timeout 20 "$BIN" "$@" </dev/null 2>&1 | head -200; echo "rc=${PIPESTATUS[0]}"
}
listed() { grep -Eq "^$1[[:space:]]" <<<"$2"; }   # mcp list 表格以名稱開頭

# 0 前置：未設任何 deniedMcpServers 時三個 server 都列出（確認測試設定有被讀到）
reset_layers; base=$(run mcp list)
if listed example "$base" && listed example2 "$base" && listed other "$base"; then ok 0 "前置：無拒絕規則時 example/example2/other 皆列出"
else ng 0 "前置：無拒絕規則時應列出三個 server"; echo "$base" | head -20; fi

# AC-115-01 名稱型 { serverName: example }：example 不出現；同 URL 的 example2 仍出現
reset_layers; setm '{ "deniedMcpServers": [ { "serverName": "example" } ] }'
out=$(run mcp list)
if ! listed example "$out" && listed example2 "$out" && listed other "$out"; then ok 1 "名稱型只隱藏 example，同 URL 的 example2 仍列出"
else ng 1 "名稱型：預期 example 隱藏、example2/other 列出"; echo "$out" | head -20; fi

# AC-115-02 URL 型 { serverUrl: https://connectors.example.invalid/mcp }：該 URL 下 example、example2 皆不出現；other 仍出現
reset_layers; setm "{ \"deniedMcpServers\": [ { \"serverUrl\": \"$URL\" } ] }"
out=$(run mcp list)
if ! listed example "$out" && ! listed example2 "$out" && listed other "$out"; then ok 2 "URL 型隱藏該 URL 下 example/example2，other 仍列出"
else ng 2 "URL 型：預期 example/example2 皆隱藏、other 列出"; echo "$out" | head -20; fi

# AC-115-03 name 與 URL 並存：serverUrl=$URL + serverName=other → 三者皆隱藏
reset_layers; setm "{ \"deniedMcpServers\": [ { \"serverUrl\": \"$URL\" }, { \"serverName\": \"other\" } ] }"
out=$(run mcp list)
if ! listed example "$out" && ! listed example2 "$out" && ! listed other "$out"; then ok 3 "name 與 URL 並存皆生效（三者皆隱藏）"
else ng 3 "並存：預期 example/example2/other 皆隱藏"; echo "$out" | head -20; fi

# AC-115-04 移除名稱型項目後（重啟＝新行程）對應 connector 重新出現；前提是移除前確實被隱藏
reset_layers; setu '{ "deniedMcpServers": [ { "serverName": "example" } ] }'
before=$(run mcp list)
setu '{ "deniedMcpServers": [] }'
after=$(run mcp list)
if ! listed example "$before" && listed example "$after"; then ok 4 "移除名稱型項目後重啟，example 重新出現"
else ng 4 "預期移除前 example 隱藏、移除後重新出現"; echo "--- 移除前"; echo "$before" | head -12; echo "--- 移除後"; echo "$after" | head -12; fi

# AC-115-05 project settings 的 deniedMcpServers（空陣列）不得覆寫 managed 的拒絕
reset_layers; setm '{ "deniedMcpServers": [ { "serverName": "example" } ] }'; setp '{ "deniedMcpServers": [] }'
out=$(run mcp list); g1=$(run mcp get example); g2=$(run mcp get example2)
if ! listed example "$out" && ! grep -q '^rc=0$' <<<"$g1" && grep -q '^rc=0$' <<<"$g2"; then ok 5 "project 空清單未放寬 managed 拒絕（list 不列、get example 失敗、get example2 成功）"
else ng 5 "預期 managed 拒絕 example 不被 project 覆寫"; echo "--- list"; echo "$out" | head -12; echo "--- get example"; echo "$g1" | head -8; echo "--- get example2"; echo "$g2" | head -8; fi

exit $fail
