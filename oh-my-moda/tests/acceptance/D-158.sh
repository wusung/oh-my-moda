#!/usr/bin/env bash
# 驗收腳本 D-158（REQ：無；驗收條件見 handoff/D-158-swe-20262763.md 需求段與 Lead 核對表；部署 ommd @ fc15f91c5）。用法：bash <本檔> <沙盒路徑> <執行檔名，例 ommd>
# 條件 (1)：舊檔 ~/.claude/mcp.json 同名條目不擋 `ommd mcp add -s user <名>`，只寫新檔、不動舊檔，提示與實際一致。
# 條件 (2)：無 `type` 且有 `command` 的條目視為 stdio；list/get 顯示 stdio，健康檢查「可達」。
# 條件 (3)：WSL 判斷不分大小寫（無 WSL 實機，環境限制，⏭）。
set -u; SB=${1:?沙盒}; BIN=${2:-ommd}; cd "$SB" || exit 2; fail=0
ok()   { echo "PASS $1 $2"; }
ng()   { echo "FAIL $1 $2"; fail=1; }
skip() { echo "SKIP $1 $2"; }

export HOME="$SB/D-158-home"; mkdir -p "$HOME"
RUN=(python3 -I /home/ubuntu/Workspace/oh-my-moda/scripts/py/moda_env.py "$BIN")
MCP_SERVER="$HOME/minimal-mcp-server.py"
NAME1="d158-existing"
NAME2="d158-notype"

# 產生最小 MCP stdio 伺服器（raw JSON lines，供健康檢查用；放在隔離 HOME 內，不碰真實 ~/.claude*）
cat > "$MCP_SERVER" <<'PY'
#!/usr/bin/env python3
import sys, json
def make_result(mid, result):
    return json.dumps({"jsonrpc": "2.0", "id": mid, "result": result})
for line in sys.stdin:
    line = line.strip()
    if not line:
        continue
    try:
        msg = json.loads(line)
    except Exception:
        continue
    mid = msg.get("id"); method = msg.get("method")
    if method == "initialize":
        print(make_result(mid, {"protocolVersion": "2024-11-05", "capabilities": {}, "serverInfo": {"name": "minimal-test", "version": "1.0.0"}}), flush=True)
    elif method == "server/discover":
        print(make_result(mid, {}), flush=True)
    elif method == "initialized":
        continue
    else:
        print(make_result(mid, {}), flush=True)
PY

# 前置：清理殘留（確保同一沙盒可重跑），再建立舊檔 ~/.claude/mcp.json，含與新增同名的條目
rm -f "$HOME/.claude.json"
mkdir -p "$HOME/.claude"
cat > "$HOME/.claude/mcp.json" <<'EOF'
{ "mcpServers": { "d158-existing": { "command": "/bin/echo", "args": ["old"] } } }
EOF
OLD_SUM=$(sha256sum "$HOME/.claude/mcp.json" | cut -d' ' -f1)

# 條件 (1)：舊檔同名條目不擋 add -s user；只寫新檔、不動舊檔；提示含「只寫入新位置，舊檔不動」
out=$("${RUN[@]}" mcp add -s user "$NAME1" /bin/echo hi </dev/null 2>&1); rc=$?
NEW_SUM=$(sha256sum "$HOME/.claude/mcp.json" | cut -d' ' -f1)
c1a=0; c1b=0; c1c=0; c1d=0
echo "$out" | grep -q "只寫入新位置，舊檔不動" && c1a=1
echo "$out" | grep -q "已新增（scope=user" && c1b=1
[ "$OLD_SUM" = "$NEW_SUM" ] && c1c=1
[ -f "$HOME/.claude.json" ] && grep -q "$NAME1" "$HOME/.claude.json" && c1d=1
if [ "$rc" -eq 0 ] && [ "$c1a" -eq 1 ] && [ "$c1b" -eq 1 ] && [ "$c1c" -eq 1 ] && [ "$c1d" -eq 1 ]; then
  ok 1 "舊檔同名條目不擋 add -s user：輸出含「只寫入新位置，舊檔不動」與已新增；舊檔不變；~/.claude.json 寫入同名條目"
else
  ng 1 "舊檔同名條目不擋 add -s user（rc=$rc 提示=$c1a 已新增=$c1b 舊檔不變=$c1c 新檔寫入=$c1d）"; echo "$out" | head -20
fi

# 條件 (2)：無 type 且有 command 的條目視為 stdio；list/get 顯示 stdio，健康檢查「可達」
# 直接寫入不含 type 的條目（避免 ommd add 自動補 type），驗證 ommd 讀取時自行視為 stdio
cat > "$HOME/.claude.json" <<'EOF'
{ "mcpServers": { "d158-notype": { "command": "python3", "args": ["__MCP_SERVER__"] } } }
EOF
sed -i "s#__MCP_SERVER__#$MCP_SERVER#" "$HOME/.claude.json"
out_list=$("${RUN[@]}" mcp list </dev/null 2>&1)
out_get=$("${RUN[@]}" mcp get "$NAME2" </dev/null 2>&1)
c2a=0; c2b=0; c2c=0; c2d=0
echo "$out_list" | grep "$NAME2" | grep -q stdio && c2a=1
echo "$out_get" | grep -q "傳輸：stdio" && c2b=1
echo "$out_get" | grep -q "健康檢查：可達" && c2c=1
! grep -q '"type"' "$HOME/.claude.json" && c2d=1
if [ "$c2a" -eq 1 ] && [ "$c2b" -eq 1 ] && [ "$c2c" -eq 1 ] && [ "$c2d" -eq 1 ]; then
  ok 2 "無 type 條目顯示 stdio：list 顯示 stdio；get 傳輸=stdio、健康檢查=可達；設定檔無 type 欄位"
else
  ng 2 "無 type 條目顯示 stdio（list=$c2a get傳輸=$c2b 健康=$c2c 無type=$c2d）"; echo "LIST:"; echo "$out_list" | head -20; echo "GET:"; echo "$out_get" | head -20
fi

# 條件 (3)：WSL 判斷不分大小寫（is_wsl 不分大小寫；wsl_detection_is_case_insensitive 單元測試含大小寫兩種）。
skip 3 "WSL 判斷不分大小寫：無 WSL 實機（環境限制）；原始碼證據：wsl_detection_is_case_insensitive 單元測試含大小寫兩種"

exit $fail
