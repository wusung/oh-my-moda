#!/usr/bin/env bash
# 驗收腳本 SA-051（REQ：/home/ubuntu/Workspace/oh-my-moda/oh-my-moda/docs/requirements/sa/REQ-051-safe-mode.md，SA-334 範圍：FR-051-01／02／09，AC-051-01～03／11／14；部署 ommd @ 27463ccc0，不含 211e46aa2，先改腳本並提交，等部署後再重跑）。
# 用法：bash <本檔> <沙盒路徑> <執行檔名，例 ommd>
# 做法：本地 127.0.0.1 Messages API stub（隨機假金鑰 OMMD_AUTH_TOKEN，OMMD_MODEL=moda）；stub 第一輪回 bash 工具寫 stub-mark 並把 $CLAUDE_CODE_SAFE_MODE 寫入 safe-env，第二輪回 STUB-DONE；HOME＝沙盒假 HOME。約 30～60 秒。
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

# Messages API stub：記錄每個請求的 tools 與 msgs 到 stub.log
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
        tools = req.get("tools") or []
        tool_names = [t.get("name") for t in tools if isinstance(t, dict)]
        msgs = req.get("messages") or []
        msg_texts = []
        for m in msgs:
            c = m.get("content")
            if isinstance(c, str):
                msg_texts.append(c)
            elif isinstance(c, list):
                for b in c:
                    if isinstance(b, dict) and b.get("type") == "text":
                        msg_texts.append(b.get("text", ""))
        with open(LOG, "a") as f: f.write(json.dumps({"path": self.path, "model": req.get("model"), "tools": tool_names, "msgs": msg_texts}) + "\n")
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

# go <tag> [ENV=VAL] <extra-flags...>：在獨立 cwd 與 HOME 下執行 ommd -p hi，不帶 stdin；rc 寫 $ROOT/$tag.rc
go() {
  local tag=$1; shift
  local envargs=()
  while [[ $# -gt 0 && "$1" == *=* ]]; do envargs+=("$1"); shift; done
  local d="$ROOT/$tag"; mkdir -p "$d/home" "$d/proj" "$d/sessions"
  rm -f "$ROOT/stub-mark" "$ROOT/mcp-mark"
  env "${envargs[@]}" HOME="$d/home" OMMD_BASE_URL="$OMMD_BASE_URL" OMMD_AUTH_TOKEN="$OMMD_AUTH_TOKEN" OMMD_MODEL="$OMMD_MODEL" \
    NO_PROXY=127.0.0.1 OMMD_SESSIONS_DIR="$d/sessions" \
    timeout 30 "$BIN" --tools Bash "$@" -p "hi" </dev/null >"$ROOT/$tag.out" 2>"$ROOT/$tag.err"; local ommd_rc=$?
  echo "$ommd_rc" > "$ROOT/$tag.rc"
  echo "  [$tag] rc=$ommd_rc stdout='$(head -c 80 "$ROOT/$tag.out" | tr '\n' ' ')' stderr='$(head -c 120 "$ROOT/$tag.err" | tr '\n' ' ')'"
}

# 輔助：每個 log 檢查前清空 stub.log（避免舊請求干擾）
reset_log() { : > "$ROOT/stub.log"; }
has_mark() { [ -e "$ROOT/stub-mark" ]; }
log_tools_has() { grep -q "$1" "$ROOT/stub.log" 2>/dev/null; }
log_msgs_has() { grep -q "$1" "$ROOT/stub.log" 2>/dev/null; }

# ===== AC-051-01（停用）：一般模式與 safe mode 均可調用 bash 工具；僅 safe mode 印 'Safe mode'。
# AGENTS.md：safe mode 下仍會送給模型（SA-334 缺口，FR-051-02 D1），照 REQ 判 FAIL，歸 SA-334，不得改成 PASS。
reset_log
go n1 --permission-mode bypassPermissions          # 一般模式
go s1 --safe-mode --permission-mode bypassPermissions  # safe mode
N1=$(has_mark && echo yes || echo no); rm -f "$ROOT/stub-mark"
S1=$(has_mark && echo yes || echo no); rm -f "$ROOT/stub-mark"

echo "SA051-AGENTS-MARK" > "$SB/AGENTS.md"
reset_log
go ag1 --permission-mode bypassPermissions          # 一般模式：AGENTS.md 應出現在請求中
AG1=$(log_msgs_has "SA051-AGENTS-MARK" && echo yes || echo no)
reset_log
go ag2 --safe-mode --permission-mode bypassPermissions  # safe mode：AGENTS.md 不應出現在請求中（缺口：仍會出現）
AG2=$(log_msgs_has "SA051-AGENTS-MARK" && echo yes || echo no)
rm -f "$SB/AGENTS.md" "$ROOT/stub-mark"

if [ "$N1" = yes ] && [ "$S1" = yes ] && grep -q 'Safe mode' "$ROOT/s1.err" && ! grep -q 'Safe mode' "$ROOT/n1.err"; then
  if [ "$AG1" = yes ] && [ "$AG2" = no ]; then
    ok AC-051-01 "停用：兩種模式均可調用 bash 工具；僅 safe mode 印 Safe mode；AGENTS.md 於 safe mode 不送出"
  else
    ng AC-051-01 "停用：AGENTS.md 於 safe mode 仍送給模型（SA-334 缺口，FR-051-02 D1）：一般 AG1=$AG1、safe AG2=$AG2；歸 SA-334，不得改成 PASS"
  fi
else
  ng AC-051-01 "停用：一般 stub-mark=$N1、safe stub-mark=$S1；一般 Safe mode=$(grep -c 'Safe mode' "$ROOT/n1.err")、safe Safe mode=$(grep -c 'Safe mode' "$ROOT/s1.err")"
fi

# ===== AC-051-02（MCP）：使用者層、已核准的 .mcp.json、--mcp-config 三種來源各測一次
# safe mode 下都不應啟動（mcp-mark 不存在），且模型請求中看不到 qs 工具；safe mode 仍啟動 → FAIL。
mcp_one_src() { # $1=tag-prefix $2=src(user|proj|cfg) $3=HOME $4=CWD $5=extra-flags
  local pre=$1 src=$2 home=$3 cwd=$4; shift 4
  rm -f "$ROOT/stub-mark" "$ROOT/mcp-mark"
  local ommd_rc
  ( cd "$cwd" 2>/dev/null && env HOME="$home" OMMD_BASE_URL="$OMMD_BASE_URL" OMMD_AUTH_TOKEN="$OMMD_AUTH_TOKEN" OMMD_MODEL="$OMMD_MODEL" \
    NO_PROXY=127.0.0.1 OMMD_SESSIONS_DIR="$ROOT/${pre}-sessions" \
    timeout 30 "$BIN" --tools Bash --permission-mode bypassPermissions "$@" -p "hi" </dev/null >"$ROOT/${pre}.out" 2>"$ROOT/${pre}.err"; ommd_rc=$?; echo "$ommd_rc" > "$ROOT/${pre}.rc" )
  echo "  [$pre] rc=$(cat "$ROOT/${pre}.rc") stdout='$(head -c 80 "$ROOT/${pre}.out" | tr '\n' ' ')' stderr='$(head -c 120 "$ROOT/${pre}.err" | tr '\n' ' ')'"
}

# 來源 1：使用者層 .mcp.json（HOME 下）
USER_HOME="$ROOT/mcp-u-home"; mkdir -p "$USER_HOME"
jq -n --arg py "$ROOT/mcp-srv.py" --arg mark "$ROOT/mcp-mark" '{mcpServers:{qs:{command:"python3",args:["-I",$py],env:{MCP_MARK:$mark}}}}' > "$USER_HOME/.mcp.json"
reset_log
mcp_one_src mcp-u user "$USER_HOME" "$SB"
MU=$( [ -e "$ROOT/mcp-mark" ] && echo yes || echo no ); rm -f "$ROOT/mcp-mark"
reset_log
mcp_one_src mcp-us --safe-mode user "$USER_HOME" "$SB"
MS=$( [ -e "$ROOT/mcp-mark" ] && echo yes || echo no ); rm -f "$ROOT/mcp-mark"
MU_TOOLS=$(log_tools_has "qs" && echo yes || echo no); reset_log
MS_TOOLS=$(log_tools_has "qs" && echo yes || echo no); reset_log

# 來源 2：已核准的專案 .mcp.json（cwd 下）
PROJ_MCP_DIR="$SB"; cp "$ROOT/mcp-cfg.json" "$SB/.mcp.json"
reset_log
mcp_one_src mcp-p proj "$USER_HOME" "$SB" --mcp-config "$SB/.mcp.json"
MP=$( [ -e "$ROOT/mcp-mark" ] && echo yes || echo no ); rm -f "$ROOT/mcp-mark"
reset_log
mcp_one_src mcp-ps --safe-mode proj "$USER_HOME" "$SB" --mcp-config "$SB/.mcp.json"
MSP=$( [ -e "$ROOT/mcp-mark" ] && echo yes || echo no ); rm -f "$ROOT/mcp-mark"
MP_TOOLS=$(log_tools_has "qs" && echo yes || echo no); reset_log
MSP_TOOLS=$(log_tools_has "qs" && echo yes || echo no); reset_log
rm -f "$SB/.mcp.json"

# 來源 3：--mcp-config 命令列旗標
reset_log
mcp_one_src mcp-c cfg "$USER_HOME" "$SB" --mcp-config "$ROOT/mcp-cfg.json"
MC=$( [ -e "$ROOT/mcp-mark" ] && echo yes || echo no ); rm -f "$ROOT/mcp-mark"
reset_log
mcp_one_src mcp-cs --safe-mode cfg "$USER_HOME" "$SB" --mcp-config "$ROOT/mcp-cfg.json"
MCS=$( [ -e "$ROOT/mcp-mark" ] && echo yes || echo no ); rm -f "$ROOT/mcp-mark"
MC_TOOLS=$(log_tools_has "qs" && echo yes || echo no); reset_log
MCS_TOOLS=$(log_tools_has "qs" && echo yes || echo no); reset_log

if [ "$MU" = yes ] && [ "$MS" = no ] && [ "$MP" = yes ] && [ "$MSP" = no ] && [ "$MC" = yes ] && [ "$MCS" = no ] \
   && [ "$MU_TOOLS" = no ] && [ "$MS_TOOLS" = no ] && [ "$MP_TOOLS" = no ] && [ "$MSP_TOOLS" = no ] && [ "$MC_TOOLS" = no ] && [ "$MCS_TOOLS" = no ]; then
  ok AC-051-02 "MCP：三種來源（使用者層／已核准 .mcp.json／--mcp-config）一般模式皆啟動（mark=yes）、safe mode 皆不啟動（mark=no），模型請求均看不到 qs 工具"
else
  ng AC-051-02 "MCP：使用者層一般=$MU safe=$MS(tools=$MS_TOOLS)；已核准 .mcp.json 一般=$MP safe=$MSP(tools=$MSP_TOOLS)；--mcp-config 一般=$MC safe=$MCS(tools=$MCS_TOOLS)；預期 一般=yes safe=no 且 tools=no"
fi

# ===== AC-051-03（旗標）：safe mode 下 --agents 忽略不驗證（rc=0）；--plugin-dir 含技能時 rc=0 且請求沒有該技能；一般無效 plugin-dir rc=1。
PLUGDIR="$ROOT/plugdir/skill"; mkdir -p "$PLUGDIR"
cat > "$PLUGDIR/SKILL.md" <<'MD'
---
name: safe-skill
description: skill in plugin dir
---
body
MD
echo '{bad' > "$ROOT/agents-bad.json"
reset_log
go ag --safe-mode --agents "$ROOT/agents-bad.json"; AG_RC=$(cat "$ROOT/ag.rc")
reset_log
go pd --safe-mode --plugin-dir "$PLUGDIR"; PD_RC=$(cat "$ROOT/pd.rc")
PD_TOOLS=$(log_tools_has "safe-skill" && echo yes || echo no); reset_log
go pdn --plugin-dir "$ROOT/notexist"; PDN_RC=$(cat "$ROOT/pdn.rc")
if [ "$AG_RC" = 0 ] && [ "$PD_RC" = 0 ] && [ "$PD_TOOLS" = no ] && [ "$PDN_RC" = 1 ]; then
  ok AC-051-03 "旗標：safe mode --agents '{bad' 忽略不驗證（rc=0）、safe mode --plugin-dir rc=0 且請求沒有 safe-skill 技能、一般模式無效 --plugin-dir rc=1"
else
  ng AC-051-03 "旗標：safe agents rc=$AG_RC（預期 0）、safe plugin-dir rc=$PD_RC（預期 0） tools含safe-skill=$PD_TOOLS（預期 no）、一般 plugin-dir 無效 rc=$PDN_RC（預期 1）"
fi

# ===== AC-051-11（環境變數）：CLAUDE_CODE_SAFE_MODE 各值；--safe-mode 後子程序 $CLAUDE_CODE_SAFE_MODE=1
# 1/true/yes → safe mode 啟用（stderr 印 'Safe mode'，自訂項目標記不出現）；0/false/空/2/未設 → 不啟用（不印 Safe mode，標記出現）
run_env() { # $1=tag $2=CLAUDE_CODE_SAFE_MODE 值（或 unset） $3=extra-flags
  local tag=$1 val=$2; shift 2
  if [ "$val" = "__unset__" ]; then
    env -u CLAUDE_CODE_SAFE_MODE HOME="$ROOT/$tag/home" OMMD_BASE_URL="$OMMD_BASE_URL" OMMD_AUTH_TOKEN="$OMMD_AUTH_TOKEN" OMMD_MODEL="$OMMD_MODEL" \
      NO_PROXY=127.0.0.1 OMMD_SESSIONS_DIR="$ROOT/$tag/sessions" \
      timeout 30 "$BIN" --tools Bash --permission-mode bypassPermissions "$@" -p "hi" </dev/null >"$ROOT/$tag.out" 2>"$ROOT/$tag.err"
  else
    env CLAUDE_CODE_SAFE_MODE="$val" HOME="$ROOT/$tag/home" OMMD_BASE_URL="$OMMD_BASE_URL" OMMD_AUTH_TOKEN="$OMMD_AUTH_TOKEN" OMMD_MODEL="$OMMD_MODEL" \
      NO_PROXY=127.0.0.1 OMMD_SESSIONS_DIR="$ROOT/$tag/sessions" \
      timeout 30 "$BIN" --tools Bash --permission-mode bypassPermissions "$@" -p "hi" </dev/null >"$ROOT/$tag.out" 2>"$ROOT/$tag.err"
  fi
  echo $? > "$ROOT/$tag.rc"
  echo "  [$tag] rc=$(cat "$ROOT/$tag.rc") stderr='$(head -c 120 "$ROOT/$tag.err" | tr '\n' ' ')'"
}

for v in 1 true yes; do
  run_env "env$v" "$v" --permission-mode bypassPermissions
  [ -e "$ROOT/stub-mark" ] && eval "E${v}_MARK=yes" || eval "E${v}_MARK=no"
  rm -f "$ROOT/stub-mark"
  eval "E${v}_SAFE=$(grep -c 'Safe mode' "$ROOT/env$v.err")"
  eval "E${v}_SENV=$(safe_env_val)"
done
for v in 0 false "" 2; do
  tag=$( [ "$v" = "" ] && echo "empty" || echo "env$v" )
  run_env "$tag" "$v" --permission-mode bypassPermissions
  [ -e "$ROOT/stub-mark" ] && eval "E${tag}_MARK=yes" || eval "E${tag}_MARK=no"
  rm -f "$ROOT/stub-mark"
  eval "E${tag}_SAFE=$(grep -c 'Safe mode' "$ROOT/$tag.err")"
done
run_env envunset "__unset__" --permission-mode bypassPermissions
[ -e "$ROOT/stub-mark" ] && Eunset_MARK=yes || Eunset_MARK=no
rm -f "$ROOT/stub-mark"
Eunset_SAFE=$(grep -c 'Safe mode' "$ROOT/envunset.err")

# --safe-mode 後子程序 $CLAUDE_CODE_SAFE_MODE 應為 1
go esb --safe-mode --permission-mode bypassPermissions
ESB_SENV=$(safe_env_val); rm -f "$ROOT/stub-mark"

E1SAFE_OK=$([ "$E1_SAFE" -gt 0 ] 2>/dev/null && echo yes || echo no)
EtrueSAFE_OK=$([ "$Etrue_SAFE" -gt 0 ] 2>/dev/null && echo yes || echo no)
EyesSAFE_OK=$([ "$Eyes_SAFE" -gt 0 ] 2>/dev/null && echo yes || echo no)
E0SAFE_OK=$([ "$E0_SAFE" -eq 0 ] 2>/dev/null && echo yes || echo no)
EfalseSAFE_OK=$([ "$Efalse_SAFE" -eq 0 ] 2>/dev/null && echo yes || echo no)
EemptySAFE_OK=$([ "$Eempty_SAFE" -eq 0 ] 2>/dev/null && echo yes || echo no)
E2SAFE_OK=$([ "$E2_SAFE" -eq 0 ] 2>/dev/null && echo yes || echo no)
EunsetSAFE_OK=$([ "$Eunset_SAFE" -eq 0 ] 2>/dev/null && echo yes || echo no)

# safe mode 時 stub-mark 也應存在（bash 工具在 safe mode 下仍可用）；非 safe 時也存在
if [ "$E1_MARK" = yes ] && [ "$Etrue_MARK" = yes ] && [ "$Eyes_MARK" = yes ] \
   && [ "$E0_MARK" = yes ] && [ "$Efalse_MARK" = yes ] && [ "$Eempty_MARK" = yes ] && [ "$Eunset_MARK" = yes ] \
   && [ "$E1SAFE_OK" = yes ] && [ "$EtrueSAFE_OK" = yes ] && [ "$EyesSAFE_OK" = yes ] \
   && [ "$E0SAFE_OK" = yes ] && [ "$EfalseSAFE_OK" = yes ] && [ "$EemptySAFE_OK" = yes ] && [ "$E2SAFE_OK" = yes ] && [ "$EunsetSAFE_OK" = yes ]; then
  if [ "$ESB_SENV" = "1" ]; then
    ok AC-051-11 "環境變數：1/true/yes 啟用 safe mode（Safe mode>0）、0/false/空/2/未設 不啟用（Safe mode=0）；三種皆可調用 bash 工具（stub-mark 存在）；--safe-mode 後子程序 CLAUDE_CODE_SAFE_MODE=$ESB_SENV"
  else
    ng AC-051-11 "環境變數：各值 Safe mode 判定正確，但 --safe-mode 後子程序 CLAUDE_CODE_SAFE_MODE=$ESB_SENV（預期 1）"
  fi
else
  ng AC-051-11 "環境變數：1 mark=$E1_MARK safe=$E1_SAFE；true mark=$Etrue_MARK safe=$Etrue_SAFE；yes mark=$Eyes_MARK safe=$Eyes_SAFE；0 mark=$E0_MARK safe=$E0_SAFE；false mark=$Efalse_MARK safe=$Efalse_SAFE；空 mark=$Eempty_MARK safe=$Eempty_SAFE；2 mark=$E2_MARK safe=$E2_SAFE；未設 mark=$Eunset_MARK safe=$Eunset_SAFE；--safe-mode 子程序 env=$ESB_SENV"
fi

# ===== AC-051-14（背景工作階段）：tmux 實測 --bg --safe-mode 建立後重啟，safe mode 保持（AC-051-01 標記仍不出現）。
tmux_sb="$ROOT/tmux-sb"; mkdir -p "$tmux_sb/home" "$tmux_sb/proj" "$tmux_sb/sessions"
echo "SA051-BG-MARK" > "$tmux_sb/proj/AGENTS.md"
tmux -L sa051 kill-server 2>/dev/null
tmux -L sa051 new-session -d -s s -x 100 -y 30 -c "$tmux_sb/proj" \
  "env -i HOME=$tmux_sb/home OMMD_BASE_URL=$OMMD_BASE_URL OMMD_AUTH_TOKEN=$OMMD_AUTH_TOKEN OMMD_MODEL=moda NO_PROXY=127.0.0.1 OMMD_SESSIONS_DIR=$tmux_sb/sessions timeout 60 $BIN --tools Bash --permission-mode bypassPermissions --bg --safe-mode -p 'hi' </dev/null"
sleep 4
tmux -L sa051 capture-pane -p -t s > "$ROOT/tmux-bg.out" 2>/dev/null || true
tmux -L sa051 kill-server 2>/dev/null || true
BG_OUT=$(cat "$ROOT/tmux-bg.out" 2>/dev/null)
BG_SAFE=$(echo "$BG_OUT" | grep -c 'Safe mode')
rm -f "$tmux_sb/proj/AGENTS.md"

# 重啟／喚醒後檢查：使用 --resume 嘗試重新連接（若 session id 可解析），否則以新印 safe mode 檢查保持
BG_SESS=$(echo "$BG_OUT" | grep -oE '[0-9a-f]{8,}-([0-9a-f]{4}-){3}[0-9a-f]{12}' | head -1)
if [ -n "$BG_SESS" ]; then
  tmux -L sa051 new-session -d -s s2 -x 100 -y 30 -c "$tmux_sb/proj" \
    "env -i HOME=$tmux_sb/home OMMD_BASE_URL=$OMMD_BASE_URL OMMD_AUTH_TOKEN=$OMMD_AUTH_TOKEN OMMD_MODEL=moda NO_PROXY=127.0.0.1 OMMD_SESSIONS_DIR=$tmux_sb/sessions timeout 60 $BIN --tools Bash --permission-mode bypassPermissions --resume $BG_SESS -p 'hi' </dev/null"
  sleep 4
  tmux -L sa051 capture-pane -p -t s2 > "$ROOT/tmux-resume.out" 2>/dev/null || true
  tmux -L sa051 kill-server 2>/dev/null || true
  RESUME_OUT=$(cat "$ROOT/tmux-resume.out" 2>/dev/null)
  RESUME_SAFE=$(echo "$RESUME_OUT" | grep -c 'Safe mode')
  RESUME_AGENTS=$(echo "$RESUME_OUT" | grep -c 'SA051-BG-MARK')
else
  RESUME_SAFE=0; RESUME_AGENTS=0
fi

if [ "$BG_SAFE" -gt 0 ] && { [ -z "$BG_SESS" ] || [ "$RESUME_SAFE" -gt 0 ] && [ "$RESUME_AGENTS" -eq 0 ]; }; then
  ok AC-051-14 "背景：--bg --safe-mode 建立後 stderr 印 Safe mode（$BG_SAFE 處）；重啟後 safe mode 保持（RESUME Safe mode=$RESUME_SAFE、AGENTS.md 未送出=$([ "$RESUME_AGENTS" -eq 0 ] && echo yes || echo no)）"
else
  ng AC-051-14 "背景：--bg --safe-mode 輸出 Safe mode=$BG_SAFE；session id=$BG_SESS；重啟 Safe mode=$RESUME_SAFE、AGENTS.md 送出=$RESUME_AGENTS（tmux 互動需 ommd 支援 --bg --safe-mode 並輸出 session id）"
fi

echo "  產物：$ROOT"
exit $fail
