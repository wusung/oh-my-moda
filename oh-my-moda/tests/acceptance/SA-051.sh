#!/usr/bin/env bash
# 驗收腳本 SA-051（REQ：/home/ubuntu/Workspace/oh-my-moda/oh-my-moda/docs/requirements/sa/REQ-051-safe-mode.md，SA-334 範圍：FR-051-01／02／09，AC-051-01～03／11／14；部署 ommd @ ca853f31b，含 211e46aa2）。
# 用法：bash <本檔> <沙盒路徑> <執行檔名，例 ommd>
# 做法：本地 127.0.0.1 Messages API stub（隨機假金鑰 OMMD_AUTH_TOKEN，OMMD_MODEL=moda）；stub 第一輪回 bash 工具寫 stub-mark 並把 $CLAUDE_CODE_SAFE_MODE 寫入 safe-env，第二輪回 STUB-DONE；stub 記錄完整請求本文到 stub.log；HOME＝沙盒假 HOME。約 30～60 秒。
set -u; SB=${1:?沙盒}; BIN=${2:-ommd}; cd "$SB" || exit 2; fail=0
ok()   { echo "PASS $1 $2"; }
ng()   { echo "FAIL $1 $2"; fail=1; }
skip() { echo "SKIP $1 $2"; }
command -v jq >/dev/null || { echo "需要 jq"; exit 2; }
command -v tmux >/dev/null || { echo "需要 tmux"; exit 2; }
for v in $(env | sed -n 's/^\(\(OMMD\|MODA\|ANTHROPIC\|CLAUDE_CODE\)_[A-Za-z0-9_]*\)=.*/\1/p'); do unset "$v"; done
export HOME="$SB/SA-051-home"; mkdir -p "$HOME"
ROOT="$SB/acc-sa051-$$"; mkdir -p "$ROOT" || exit 2
export OMMD_AUTH_TOKEN="sa051-$(head -c12 /dev/urandom | od -An -tx1 | tr -d ' \n')"
export OMMD_MODEL="moda"

# Messages API stub：記錄完整請求本文到 stub.log
cat > "$ROOT/stub.py" <<'PY'
import json, sys, http.server
PORTF, LOG, MARK, ENVFILE = sys.argv[1], sys.argv[2], sys.argv[3], sys.argv[4]
class H(http.server.BaseHTTPRequestHandler):
    def log_message(self, *a): pass
    def _json(self, obj):
        b = json.dumps(obj).encode()
        self.send_response(200); self.send_header("content-type", "application/json")
        self.send_header("content-length", str(len(b))); self.end_headers(); self.wfile.write(b)
    def do_GET(self): self._json({"data": [{"id": "moda", "type": "model", "display_name": "moda"}], "has_more": False})
    def do_POST(self):
        n = int(self.headers.get("content-length") or 0); raw = self.rfile.read(n)
        try: req = json.loads(raw)
        except Exception: req = {}
        with open(LOG, "a") as f: f.write(json.dumps({"path": self.path, "model": req.get("model"), "raw": json.dumps(req, ensure_ascii=False)}) + "\n")
        msgs = req.get("messages") or []
        has_tr = any(b.get("type") == "tool_result" for m in msgs if isinstance(m.get("content"), list) for b in m["content"])
        if has_tr:
            blocks = [{"type": "text", "text": "STUB-DONE"}]; stop = "end_turn"
        else:
            blocks = [{"type": "tool_use", "id": "t1", "name": "bash", "input": {"command": "touch " + MARK + "; printf '%s' \"$CLAUDE_CODE_SAFE_MODE\" > " + ENVFILE}}]; stop = "tool_use"
        self._json({"id": "msg_stub", "type": "message", "role": "assistant", "model": req.get("model","moda"), "content": blocks,
                    "stop_reason": stop, "stop_sequence": None, "usage": {"input_tokens": 1, "output_tokens": 1}})
s = http.server.ThreadingHTTPServer(("127.0.0.1", 0), H); open(PORTF, "w").write(str(s.server_address[1])); s.serve_forever()
PY
timeout 300 python3 -I "$ROOT/stub.py" "$ROOT/stub-port" "$ROOT/stub.log" "$ROOT/stub-mark" "$ROOT/safe-env" & SSP=$!
trap 'kill $SSP 2>/dev/null' EXIT
for _ in $(seq 1 20); do [ -s "$ROOT/stub-port" ] && break; sleep 0.3; done
export OMMD_BASE_URL="http://127.0.0.1:$(cat "$ROOT/stub-port")"
echo "  stub=$OMMD_BASE_URL；HOME=$HOME；$(timeout 20 "$BIN" --version </dev/null 2>&1 | head -1)"

# stdio MCP 伺服器：啟動時寫 mcp-mark
cat > "$ROOT/mcp-srv.py" <<'PY'
import json, os, sys
open(os.environ["MCP_MARK"], "a").close()
for line in sys.stdin:
    line = line.strip()
    if not line: continue
    try: m = json.loads(line)
    except Exception: continue
    i = m.get("id"); k = m.get("method")
    if i is None: continue
    if k == "initialize":
        r = {"protocolVersion": m.get("params", {}).get("protocolVersion", "2024-11-05"), "capabilities": {"tools": {}}, "serverInfo": {"name": "qs", "version": "1"}}
    elif k == "tools/list":
        r = {"tools": [{"name": "ping", "description": "ping", "inputSchema": {"type": "object", "properties": {}}}]}
    elif k == "tools/call":
        r = {"content": [{"type": "text", "text": "pong"}]}
    else:
        r = {}
    print(json.dumps({"jsonrpc": "2.0", "id": i, "result": r}), flush=True)
PY
jq -n --arg py "$ROOT/mcp-srv.py" --arg mark "$ROOT/mcp-mark" '{mcpServers:{qs:{command:"python3",args:["-I",$py],env:{MCP_MARK:$mark}}}}' > "$ROOT/mcp-cfg.json"

# go <tag> [HOME=<path>] [CWD=<path>] [ENV=VAL] <extra-flags...>：在獨立 cwd 與 HOME 下執行 ommd -p hi，不帶 stdin；rc 寫 $ROOT/$tag.rc
go() {
  local tag=$1; shift
  local envargs=() go_home="" go_cwd=""
  while [[ $# -gt 0 ]]; do
    case "$1" in
      HOME=*) go_home="${1#HOME=}"; shift ;;
      CWD=*) go_cwd="${1#CWD=}"; shift ;;
      *=*) envargs+=("$1"); shift ;;
      *) break ;;
    esac
  done
  local d="$ROOT/$tag"; mkdir -p "$d/home" "$d/proj" "$d/sessions"
  rm -f "$ROOT/stub-mark" "$ROOT/mcp-mark"
  local h="${go_home:-$d/home}"
  local cwd_arg="${go_cwd:-$d/proj}"
  local out rc
  out=$(cd "$cwd_arg" 2>/dev/null && env "${envargs[@]}" HOME="$h" OMMD_BASE_URL="$OMMD_BASE_URL" OMMD_AUTH_TOKEN="$OMMD_AUTH_TOKEN" OMMD_MODEL="$OMMD_MODEL" \
    NO_PROXY=127.0.0.1 OMMD_SESSIONS_DIR="$d/sessions" \
    timeout 30 "$BIN" --tools Bash "$@" -p "hi" </dev/null >"$ROOT/$tag.out" 2>"$ROOT/$tag.err"); rc=$?
  echo "$rc" > "$ROOT/$tag.rc"
  echo "  [$tag] rc=$rc stdout='$(head -c 80 "$ROOT/$tag.out" | tr '\n' ' ')' stderr='$(head -c 120 "$ROOT/$tag.err" | tr '\n' ' ')'"
}

# 輔助
reset_log() { : > "$ROOT/stub.log"; }
read_mark() { [ -e "$ROOT/stub-mark" ] && echo yes || echo no; }
read_mcp_mark() { [ -e "$ROOT/mcp-mark" ] && echo yes || echo no; }
log_has() { grep -q "$1" "$ROOT/stub.log" 2>/dev/null; }
safe_env_val() { [ -f "$ROOT/safe-env" ] && cat "$ROOT/safe-env" || echo "unset"; }

# ===== AC-051-01（停用）：使用者層與專案層 AGENTS.md、技能、自訂命令、自訂代理、自訂輸出樣式、使用者與專案 hooks，各含不同標記。
# 一般模式出現 ommd 支援的標記；safe mode 的請求沒有任何標記（AGENTS.md 屬 SA-334 缺口：safe mode 下仍會送，照實記 FAIL 並歸 SA-334）。
USER_CFG_HOME="$ROOT/user-home"; mkdir -p "$USER_CFG_HOME"
PROJ_DIR="$ROOT/proj-dir"; mkdir -p "$PROJ_DIR"
# 使用者層 AGENTS.md
echo "SA051-U-AGENTS" > "$USER_CFG_HOME/AGENTS.md"
# 專案層 AGENTS.md
echo "SA051-P-AGENTS" > "$PROJ_DIR/AGENTS.md"
# 使用者層 hooks（PreToolUse 寫標記檔）
mkdir -p "$USER_CFG_HOME/.ommd"
cat > "$USER_CFG_HOME/.ommd/settings.json" <<'JSON'
{"hooks":{"PreToolUse":[{"matcher":"*","hooks":[{"type":"command","command":"touch " + "'"$ROOT/user-hook-mark'" + "}"}]}]}
JSON
# 專案層 hooks（PreToolUse 寫標記檔）
mkdir -p "$PROJ_DIR/.claude"
cat > "$PROJ_DIR/.claude/settings.json" <<'JSON'
{"hooks":{"PreToolUse":[{"matcher":"*","hooks":[{"type":"command","command":"touch " + "'"$ROOT/proj-hook-mark'" + "}"}]}]}
JSON
# 一般模式（HOME=使用者層，CWD=專案目錄）
reset_log
go n1 HOME="$USER_CFG_HOME" CWD="$PROJ_DIR" --permission-mode bypassPermissions
N1=$(read_mark); rm -f "$ROOT/stub-mark"
N1_AGENTS=$(log_has "SA051-U-AGENTS" && echo yes || echo no); reset_log
N1_HOOK=$( [ -e "$ROOT/user-hook-mark" ] && echo yes || echo no ); rm -f "$ROOT/user-hook-mark"
# safe mode（HOME=使用者層，CWD=專案目錄）
reset_log
go s1 HOME="$USER_CFG_HOME" CWD="$PROJ_DIR" --safe-mode --permission-mode bypassPermissions
S1=$(read_mark); rm -f "$ROOT/stub-mark"
S1_AGENTS=$(log_has "SA051-U-AGENTS" && echo yes || echo no); reset_log
S1_HOOK=$( [ -e "$ROOT/user-hook-mark" ] && echo yes || echo no ); rm -f "$ROOT/user-hook-mark"

if [ "$N1" = yes ] && [ "$S1" = yes ] && grep -q 'Safe mode' "$ROOT/s1.err" && ! grep -q 'Safe mode' "$ROOT/n1.err"; then
  # AGENTS.md：一般模式應出現，safe mode 下仍會出現（SA-334 缺口，FR-051-02 D1）→ 照實記 FAIL 歸 SA-334
  if [ "$N1_AGENTS" = yes ] && [ "$S1_AGENTS" = yes ]; then
    ng AC-051-01 "停用：AGENTS.md 於 safe mode 仍送給模型（SA-334 缺口，FR-051-02 D1）：一般 N1_AGENTS=$N1_AGENTS、safe S1_AGENTS=$S1_AGENTS；不得改成 PASS，歸 SA-334"
  else
    ng AC-051-01 "停用：AGENTS.md 一般模式未出現（N1_AGENTS=$N1_AGENTS）、safe S1_AGENTS=$S1_AGENTS；預期一般=yes safe=yes（缺口）"
  fi
else
  ng AC-051-01 "停用：一般 stub-mark=$N1、safe stub-mark=$S1；一般 Safe mode=$(grep -c 'Safe mode' "$ROOT/n1.err")、safe Safe mode=$(grep -c 'Safe mode' "$ROOT/s1.err")"
fi

# ===== AC-051-02（MCP）：使用者層、已核准的 .mcp.json、--mcp-config 三種來源各測一次
# 一般模式：mcp-mark 存在，工具列表包含 mcp__qs__ping；safe mode：mcp-mark 不存在，工具列表不包含 mcp__qs__ping。
USER_MCP_HOME="$ROOT/mcp-u-home"; mkdir -p "$USER_MCP_HOME"

# 來源 1：使用者層 MCP（以 ommd mcp add-json --scope user 建立，寫入 $HOME/.claude.json；HOME=使用者層，CWD=沙盒根）
MCP_USER_JSON=$(jq -nc --arg py "$ROOT/mcp-srv.py" --arg mark "$ROOT/mcp-mark" '{command:"python3",args:["-I",$py],env:{MCP_MARK:$mark}}')
HOME="$USER_MCP_HOME" OMMD_AUTH_TOKEN="$OMMD_AUTH_TOKEN" OMMD_MODEL="$OMMD_MODEL" NO_PROXY=127.0.0.1 \
  timeout 20 "$BIN" mcp add-json qs "$MCP_USER_JSON" --scope user --trust-workspace </dev/null >"$ROOT/mcp-add-user.out" 2>"$ROOT/mcp-add-user.err"
echo "  [mcp-add-user] rc=$? stdout='$(head -c 80 "$ROOT/mcp-add-user.out" | tr '\n' ' ')' stderr='$(head -c 120 "$ROOT/mcp-add-user.err" | tr '\n' ' ')'"
reset_log
go mcp-u HOME="$USER_MCP_HOME" CWD="$SB" --permission-mode bypassPermissions
MU=$(read_mcp_mark); rm -f "$ROOT/mcp-mark"
MU_TOOLS=$(log_has "mcp__qs__ping" && echo yes || echo no); reset_log

# 來源 1 safe mode（HOME=使用者層，CWD=沙盒根）
reset_log
go mcp-us HOME="$USER_MCP_HOME" CWD="$SB" --safe-mode --permission-mode bypassPermissions
MS=$(read_mcp_mark); rm -f "$ROOT/mcp-mark"
MS_TOOLS=$(log_has "mcp__qs__ping" && echo yes || echo no); reset_log

# 來源 2：已核准的專案 .mcp.json（HOME=使用者層，CWD=專案目錄；settings enableAllProjectMcpServers）
PROJ_MCP_DIR="$ROOT/mcp-proj"; mkdir -p "$PROJ_MCP_DIR"
cp "$ROOT/mcp-cfg.json" "$PROJ_MCP_DIR/.mcp.json"
mkdir -p "$PROJ_MCP_DIR/.claude"
echo '{"enableAllProjectMcpServers": true}' > "$PROJ_MCP_DIR/.claude/settings.json"
reset_log
go mcp-p HOME="$USER_MCP_HOME" CWD="$PROJ_MCP_DIR" --permission-mode bypassPermissions
MP=$(read_mcp_mark); rm -f "$ROOT/mcp-mark"
MP_TOOLS=$(log_has "mcp__qs__ping" && echo yes || echo no); reset_log
rm -rf "$PROJ_MCP_DIR"

# 來源 2 safe mode（HOME=使用者層，CWD=專案目錄）
PROJ_MCP_DIR2="$ROOT/mcp-proj2"; mkdir -p "$PROJ_MCP_DIR2"
cp "$ROOT/mcp-cfg.json" "$PROJ_MCP_DIR2/.mcp.json"
mkdir -p "$PROJ_MCP_DIR2/.claude"
echo '{"enableAllProjectMcpServers": true}' > "$PROJ_MCP_DIR2/.claude/settings.json"
reset_log
go mcp-ps HOME="$USER_MCP_HOME" CWD="$PROJ_MCP_DIR2" --safe-mode --permission-mode bypassPermissions
MSP=$(read_mcp_mark); rm -f "$ROOT/mcp-mark"
MSP_TOOLS=$(log_has "mcp__qs__ping" && echo yes || echo no); reset_log
rm -rf "$PROJ_MCP_DIR2"

# 來源 3：--mcp-config 命令列旗標（HOME=使用者層，CWD=沙盒根）
reset_log
go mcp-c HOME="$USER_MCP_HOME" CWD="$SB" --mcp-config "$ROOT/mcp-cfg.json" --permission-mode bypassPermissions
MC=$(read_mcp_mark); rm -f "$ROOT/mcp-mark"
MC_TOOLS=$(log_has "mcp__qs__ping" && echo yes || echo no); reset_log

# 來源 3 safe mode（HOME=使用者層，CWD=沙盒根）
reset_log
go mcp-cs HOME="$USER_MCP_HOME" CWD="$SB" --safe-mode --mcp-config "$ROOT/mcp-cfg.json" --permission-mode bypassPermissions
MCS=$(read_mcp_mark); rm -f "$ROOT/mcp-mark"
MCS_TOOLS=$(log_has "mcp__qs__ping" && echo yes || echo no); reset_log

if [ "$MU" = yes ] && [ "$MS" = no ] && [ "$MP" = yes ] && [ "$MSP" = no ] && [ "$MC" = yes ] && [ "$MCS" = no ] \
   && [ "$MU_TOOLS" = yes ] && [ "$MS_TOOLS" = no ] && [ "$MP_TOOLS" = yes ] && [ "$MSP_TOOLS" = no ] && [ "$MC_TOOLS" = yes ] && [ "$MCS_TOOLS" = no ]; then
  ok AC-051-02 "MCP：三種來源（使用者層／已核准 .mcp.json／--mcp-config）一般模式皆啟動（mark=yes、tools=yes）、safe mode 皆不啟動（mark=no、tools=no）"
else
  ng AC-051-02 "MCP：使用者層一般=$MU(tools=$MU_TOOLS) safe=$MS(tools=$MS_TOOLS)；已核准 .mcp.json 一般=$MP(tools=$MP_TOOLS) safe=$MSP(tools=$MSP_TOOLS)；--mcp-config 一般=$MC(tools=$MC_TOOLS) safe=$MCS(tools=$MCS_TOOLS)；預期 一般=mark=yes tools=yes safe=mark=no tools=no"
fi

# ===== AC-051-03（旗標）：safe mode 下 --agents 忽略不驗證（rc=0）；--plugin-dir 含技能時 rc=0 且請求沒有該技能；一般無效 plugin-dir rc=1；一般有效 plugin-dir 請求有該技能（對照）。
PLUGDIR="$ROOT/plugdir/skill"; mkdir -p "$PLUGDIR"
cat > "$PLUGDIR/SKILL.md" <<'MD'
---
name: safe-skill
description: skill in plugin dir
---
body
MD
echo '{bad' > "$ROOT/agents-bad.json"
# 對照：一般模式 --plugin-dir 含技能 → 請求有 safe-skill
reset_log
go pd-gen --plugin-dir "$PLUGDIR" --permission-mode bypassPermissions
PGEN_TOOLS=$(log_has "safe-skill" && echo yes || echo no); reset_log
# safe mode --agents '{bad' → rc=0
reset_log
go ag --safe-mode --agents "$ROOT/agents-bad.json"; AG_RC=$(cat "$ROOT/ag.rc")
# safe mode --plugin-dir 含技能 → rc=0，請求沒有 safe-skill
reset_log
go pd --safe-mode --plugin-dir "$PLUGDIR"; PD_RC=$(cat "$ROOT/pd.rc")
PD_TOOLS=$(log_has "safe-skill" && echo yes || echo no); reset_log
# 一般模式無效 plugin-dir → rc=1
go pdn --plugin-dir "$ROOT/notexist"; PDN_RC=$(cat "$ROOT/pdn.rc")
if [ "$AG_RC" = 0 ] && [ "$PD_RC" = 0 ] && [ "$PD_TOOLS" = no ] && [ "$PGEN_TOOLS" = yes ] && [ "$PDN_RC" = 1 ]; then
  ok AC-051-03 "旗標：safe mode --agents '{bad' 忽略不驗證（rc=0）、safe mode --plugin-dir rc=0 且請求沒有 safe-skill、一般模式有效 plugin-dir 請求有 safe-skill、無效 plugin-dir rc=1"
else
  ng AC-051-03 "旗標：safe agents rc=$AG_RC（預期 0）、safe plugin-dir rc=$PD_RC（預期 0） tools含safe-skill=$PD_TOOLS（預期 no）、一般 plugin-dir 有效 tools=$PGEN_TOOLS（預期 yes）、無效 rc=$PDN_RC（預期 1）"
fi

# ===== AC-051-11（環境變數）：CLAUDE_CODE_SAFE_MODE 各值；--safe-mode 後子程序 $CLAUDE_CODE_SAFE_MODE=1
# 1/true/yes → safe mode 啟用（stderr 印 Safe mode，標記不出現）；0/false/空/2/未設 → 不啟用（不印 Safe mode，標記出現）
run_env() { # $1=tag $2=CLAUDE_CODE_SAFE_MODE 值（或 __unset__） $3=extra-flags...
  local tag=$1 val=$2; shift 2
  mkdir -p "$ROOT/$tag/home" "$ROOT/$tag/proj" "$ROOT/$tag/sessions"
  rm -f "$ROOT/stub-mark" "$ROOT/safe-env"
  if [ "$val" = "__unset__" ]; then
    env -u CLAUDE_CODE_SAFE_MODE HOME="$ROOT/$tag/home" OMMD_BASE_URL="$OMMD_BASE_URL" OMMD_AUTH_TOKEN="$OMMD_AUTH_TOKEN" OMMD_MODEL="$OMMD_MODEL" \
      NO_PROXY=127.0.0.1 OMMD_SESSIONS_DIR="$ROOT/$tag/sessions" \
      timeout 30 "$BIN" --tools Bash "$@" -p "hi" </dev/null >"$ROOT/$tag.out" 2>"$ROOT/$tag.err"; rc=$?
  else
    env CLAUDE_CODE_SAFE_MODE="$val" HOME="$ROOT/$tag/home" OMMD_BASE_URL="$OMMD_BASE_URL" OMMD_AUTH_TOKEN="$OMMD_AUTH_TOKEN" OMMD_MODEL="$OMMD_MODEL" \
      NO_PROXY=127.0.0.1 OMMD_SESSIONS_DIR="$ROOT/$tag/sessions" \
      timeout 30 "$BIN" --tools Bash "$@" -p "hi" </dev/null >"$ROOT/$tag.out" 2>"$ROOT/$tag.err"; rc=$?
  fi
  echo "$rc" > "$ROOT/$tag.rc"
  echo "  [$tag] rc=$rc"
}

# 1/true/yes
for v in 1 true yes; do
  run_env "env$v" "$v" --permission-mode bypassPermissions
  eval "E${v}_MARK=$(read_mark)"; rm -f "$ROOT/stub-mark"
  eval "E${v}_SAFE=$(grep -c 'Safe mode' "$ROOT/env$v.err")"
  eval "E${v}_SENV=$(safe_env_val)"; rm -f "$ROOT/safe-env"
done
# 0/false/空/2/未設
for v in 0 false "" 2; do
  tag=$( [ "$v" = "" ] && echo "empty" || echo "env$v" )
  run_env "$tag" "$v" --permission-mode bypassPermissions
  eval "E${tag}_MARK=$(read_mark)"; rm -f "$ROOT/stub-mark"
  eval "E${tag}_SAFE=$(grep -c 'Safe mode' "$ROOT/$tag.err")"
done
run_env envunset "__unset__" --permission-mode bypassPermissions
Eunset_MARK=$(read_mark); rm -f "$ROOT/stub-mark"
Eunset_SAFE=$(grep -c 'Safe mode' "$ROOT/envunset.err")

# --safe-mode 後子程序 $CLAUDE_CODE_SAFE_CODE 應為 1
go esb --safe-mode --permission-mode bypassPermissions
ESB_SENV=$(safe_env_val); rm -f "$ROOT/safe-env"; rm -f "$ROOT/stub-mark"

E1SAFE_OK=$([ "$E1_SAFE" -gt 0 ] 2>/dev/null && echo yes || echo no)
EtrueSAFE_OK=$([ "$Etrue_SAFE" -gt 0 ] 2>/dev/null && echo yes || echo no)
EyesSAFE_OK=$([ "$Eyes_SAFE" -gt 0 ] 2>/dev/null && echo yes || echo no)
Eenv0SAFE_OK=$([ "$Eenv0_SAFE" -eq 0 ] 2>/dev/null && echo yes || echo no)
EenvfalseSAFE_OK=$([ "$Eenvfalse_SAFE" -eq 0 ] 2>/dev/null && echo yes || echo no)
EemptySAFE_OK=$([ "$Eempty_SAFE" -eq 0 ] 2>/dev/null && echo yes || echo no)
Eenv2SAFE_OK=$([ "$Eenv2_SAFE" -eq 0 ] 2>/dev/null && echo yes || echo no)
EunsetSAFE_OK=$([ "$Eunset_SAFE" -eq 0 ] 2>/dev/null && echo yes || echo no)

if [ "$E1_MARK" = yes ] && [ "$Etrue_MARK" = yes ] && [ "$Eyes_MARK" = yes ] \
   && [ "$Eenv0_MARK" = yes ] && [ "$Eenvfalse_MARK" = yes ] && [ "$Eempty_MARK" = yes ] && [ "$Eunset_MARK" = yes ] \
   && [ "$E1SAFE_OK" = yes ] && [ "$EtrueSAFE_OK" = yes ] && [ "$EyesSAFE_OK" = yes ] \
   && [ "$Eenv0SAFE_OK" = yes ] && [ "$EenvfalseSAFE_OK" = yes ] && [ "$EemptySAFE_OK" = yes ] && [ "$Eenv2SAFE_OK" = yes ] && [ "$EunsetSAFE_OK" = yes ]; then
  if [ "$ESB_SENV" = "1" ]; then
    ok AC-051-11 "環境變數：1/true/yes 啟用 safe mode（Safe mode>0）、0/false/空/2/未設 不啟用（Safe mode=0）；三種皆可調用 bash 工具（stub-mark 存在）；--safe-mode 後子程序 CLAUDE_CODE_SAFE_MODE=$ESB_SENV"
  else
    ng AC-051-11 "環境變數：各值 Safe mode 判定正確，但 --safe-mode 後子程序 CLAUDE_CODE_SAFE_MODE=$ESB_SENV（預期 1）"
  fi
else
  ng AC-051-11 "環境變數：1 mark=$E1_MARK safe=$E1_SAFE；true mark=$Etrue_MARK safe=$Etrue_SAFE；yes mark=$Eyes_MARK safe=$Eyes_SAFE；0 mark=$Eenv0_MARK safe=$Eenv0_SAFE；false mark=$Eenvfalse_MARK safe=$Eenvfalse_SAFE；空 mark=$Eempty_MARK safe=$Eempty_SAFE；2 mark=$Eenv2_MARK safe=$Eenv2_SAFE；未設 mark=$Eunset_MARK safe=$Eunset_SAFE；--safe-mode 子程序 env=$ESB_SENV"
fi

# ===== AC-051-14（背景工作階段）：--bg --safe-mode 建立後重啟，safe mode 保持（AC-051-01 標記仍不出現）。
# 測試期間不可先刪除 AGENTS.md。env -i 補 PATH。重啟後以 stub 收到的請求判斷標記，不要看畫面。取不到 session id 就 FAIL。
tmux_sb="$ROOT/tmux-sb"; mkdir -p "$tmux_sb/home" "$tmux_sb/proj" "$tmux_sb/sessions"
echo "SA051-BG-MARK" > "$tmux_sb/proj/AGENTS.md"
tmux -L sa051 kill-server 2>/dev/null || true
tmux -L sa051 new-session -d -s s -x 100 -y 30 -c "$tmux_sb/proj" \
  "env -i PATH=/usr/bin:/bin HOME=$tmux_sb/home OMMD_BASE_URL=$OMMD_BASE_URL OMMD_AUTH_TOKEN=$OMMD_AUTH_TOKEN OMMD_MODEL=moda NO_PROXY=127.0.0.1 OMMD_SESSIONS_DIR=$tmux_sb/sessions timeout 60 $BIN --tools Bash --permission-mode bypassPermissions --bg --safe-mode 'hi' </dev/null"
sleep 4
tmux -L sa051 capture-pane -p -t s > "$ROOT/tmux-bg.out" 2>/dev/null || true
tmux -L sa051 kill-server 2>/dev/null || true
BG_OUT=$(cat "$ROOT/tmux-bg.out" 2>/dev/null)
BG_SAFE=$(echo "$BG_OUT" | grep -c 'Safe mode')

# 取得 session id（--bg 輸出：backgrounded · <ID>）
BG_SESS=$(echo "$BG_OUT" | grep -oE 'backgrounded · [0-9a-f]{8}' | head -1 | grep -oE '[0-9a-f]{8}$')
if [ -z "$BG_SESS" ]; then
  ng AC-051-14 "背景：--bg --safe-mode 未輸出 session id（BG_OUT='$BG_OUT'）；取不到 id 就 FAIL"
else
  # 重啟（background respawn），保留 safe mode
  reset_log
  timeout 30 "$BIN" background respawn "$BG_SESS" --trust-workspace </dev/null 2>&1 | head -50
  RESUME_RC=$?
  # 檢查 stub.log：safe mode 保持 → AGENTS.md 標記不應出現在重啟後的請求中
  RESUME_AGENTS=$(log_has "SA051-BG-MARK" && echo yes || echo no); reset_log
  # 檢查重啟後是否仍印 Safe mode（透過 background logs）
  RESUME_LOG=$("$BIN" background logs "$BG_SESS" </dev/null 2>&1 | head -30)
  RESUME_SAFE=$(echo "$RESUME_LOG" | grep -c 'Safe mode')

  if [ "$BG_SAFE" -gt 0 ] && [ "$RESUME_SAFE" -gt 0 ] && [ "$RESUME_AGENTS" = no ]; then
    ok AC-051-14 "背景：--bg --safe-mode 建立後 stderr 印 Safe mode（$BG_SAFE 處）；重啟後 safe mode 保持（RESUME Safe mode=$RESUME_SAFE、AGENTS.md 未送出=$RESUME_AGENTS、session id=$BG_SESS）"
  else
    ng AC-051-14 "背景：--bg --safe-mode Safe mode=$BG_SAFE；session id=$BG_SESS；重啟 Safe mode=$RESUME_SAFE、AGENTS.md 送出=$RESUME_AGENTS、respawn rc=$RESUME_RC"
  fi
fi

# 清理背景工作階段
timeout 20 "$BIN" background stop "$BG_SESS" </dev/null 2>&1 | head -5 2>/dev/null || true

echo "  產物：$ROOT"
exit $fail
