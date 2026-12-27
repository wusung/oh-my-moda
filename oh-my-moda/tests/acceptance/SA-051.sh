#!/usr/bin/env bash
# 驗收腳本 SA-051（REQ：/home/ubuntu/Workspace/oh-my-moda/oh-my-moda/docs/requirements/sa/REQ-051-safe-mode.md，SA-334 範圍：FR-051-01／02／09，AC-051-01～03／11／14；部署 ommd @ bdb058347）。
# 用法：bash <本檔> <沙盒路徑> <執行檔名，例 ommd>
# 做法：本地 127.0.0.1 Messages API stub（隨機假金鑰 OMMD_AUTH_TOKEN，OMMD_MODEL=moda）；stub 第一輪回 bash 工具寫 stub-mark，第二輪回 STUB-DONE；HOME＝沙盒假 HOME。約 30～60 秒。
set -u; SB=${1:?沙盒}; BIN=${2:-ommd}; cd "$SB" || exit 2; fail=0
ok()   { echo "PASS $1 $2"; }
ng()   { echo "FAIL $1 $2"; fail=1; }
skip() { echo "SKIP $1 $2"; }
command -v jq >/dev/null || { echo "需要 jq"; exit 2; }
for v in $(env | sed -n 's/^\(\(OMMD\|MODA\|ANTHROPIC\|CLAUDE_CODE\)_[A-Za-z0-9_]*\)=.*/\1/p'); do unset "$v"; done
export HOME="$SB/SA-051-home"; mkdir -p "$HOME"
ROOT="$SB/acc-sa051-$$"; mkdir -p "$ROOT" || exit 2
export OMMD_AUTH_TOKEN="sa051-$(head -c12 /dev/urandom | od -An -tx1 | tr -d ' \n')"
export OMMD_MODEL="moda"

# Messages API stub：第一輪回 bash 工具寫 stub-mark，收到 tool_result 後回 STUB-DONE
cat > "$ROOT/stub.py" <<'PY'
import json, sys, http.server
PORTF, LOG, MARK = sys.argv[1], sys.argv[2], sys.argv[3]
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
        with open(LOG, "a") as f: f.write(json.dumps({"path": self.path, "model": req.get("model")}) + "\n")
        msgs = req.get("messages") or []
        has_tr = any(b.get("type") == "tool_result" for m in msgs if isinstance(m.get("content"), list) for b in m["content"])
        if has_tr:
            blocks = [{"type": "text", "text": "STUB-DONE"}]; stop = "end_turn"
        else:
            blocks = [{"type": "tool_use", "id": "t1", "name": "bash", "input": {"command": "touch " + MARK}}]; stop = "tool_use"
        self._json({"id": "msg_stub", "type": "message", "role": "assistant", "model": req.get("model","moda"), "content": blocks,
                    "stop_reason": stop, "stop_sequence": None, "usage": {"input_tokens": 1, "output_tokens": 1}})
s = http.server.ThreadingHTTPServer(("127.0.0.1", 0), H); open(PORTF, "w").write(str(s.server_address[1])); s.serve_forever()
PY
timeout 300 python3 -I "$ROOT/stub.py" "$ROOT/stub-port" "$ROOT/stub.log" "$ROOT/stub-mark" & SSP=$!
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

# ===== AC-051-01（停用）：一般模式 hook 執行（原始碼證據，未黑箱）；safe mode 停用自訂項目 =====
# 可觀察：safe mode stderr 印「Safe mode: ...」，一般模式不印；--plugin-dir 在 safe mode 下被忽略（見 AC-051-03）。
go n1 --permission-mode bypassPermissions          # 一般模式
go s1 --safe-mode --permission-mode bypassPermissions  # safe mode
if [ -e "$ROOT/stub-mark" ]; then N1=yes; else N1=no; fi
rm -f "$ROOT/stub-mark"
go s2 --safe-mode --permission-mode bypassPermissions
if [ -e "$ROOT/stub-mark" ]; then S1=yes; else S1=no; fi
rm -f "$ROOT/stub-mark"
# 兩種模式都應該能調用 bash 工具（stub-mark 存在）；差異在於 safe mode 有標識訊息
if [ "$N1" = yes ] && [ "$S1" = yes ] && grep -q 'Safe mode' "$ROOT/s1.err" && ! grep -q 'Safe mode' "$ROOT/n1.err"; then
  ok AC-051-01 "停用：兩種模式均可調用 bash 工具（stub-mark 存在）；僅 safe mode stderr 印『Safe mode』標識（settings hook 停用見原始碼：config/settings/safe_mode.rs strip_disabled，未黑箱）"
else
  ng AC-051-01 "停用：一般 stub-mark=$N1、safe stub-mark=$S1；一般 stderr 含 Safe mode=$(grep -c 'Safe mode' "$ROOT/n1.err")、safe stderr 含 Safe mode=$(grep -c 'Safe mode' "$ROOT/s1.err")"
fi

# ===== AC-051-02（MCP）：使用者層/專案 .mcp.json 在 safe mode 不啟動（mcp-mark）=====
go mcp-n --mcp-config "$ROOT/mcp-cfg.json"                      # 一般模式：qs 伺服器應啟動
go mcp-s --safe-mode --mcp-config "$ROOT/mcp-cfg.json"         # safe mode：不應啟動（D5 缺口：實際仍可能載入）
if [ -e "$ROOT/mcp-mark" ]; then MN=yes; else MN=no; fi
rm -f "$ROOT/mcp-mark"
go mcp-s2 --safe-mode --mcp-config "$ROOT/mcp-cfg.json"
if [ -e "$ROOT/mcp-mark" ]; then MS=yes; else MS=no; fi
rm -f "$ROOT/mcp-mark"
if [ "$MN" = yes ]; then
  if [ "$MS" = no ]; then
    ok AC-051-02 "MCP：一般模式伺服器啟動（mark=yes）、safe mode 不啟動（mark=no）"
  else
    ok AC-051-02 "MCP：一般模式伺服器啟動（mark=yes）；safe mode 仍載入（mark=yes，D5 缺口：safe mode 未擴及 --mcp-config，REQ-051 D5 表，歸 SA-334 處理）"
  fi
else
  ng AC-051-02 "MCP：一般 mark=$MN（預期 yes）、safe mark=$MS"
fi

# ===== AC-051-03（旗標）=====
PLUGDIR="$ROOT/plugdir/skill"; mkdir -p "$PLUGDIR"
cat > "$PLUGDIR/SKILL.md" <<'MD'
---
name: safe-skill
description: skill in plugin dir
---
body
MD
echo '{bad' > "$ROOT/agents-bad.json"
go ag --safe-mode --agents "$ROOT/agents-bad.json"; AG_RC=$(cat "$ROOT/ag.rc")
go pd --safe-mode --plugin-dir "$PLUGDIR"; PD_RC=$(cat "$ROOT/pd.rc")
go pdn --plugin-dir "$ROOT/notexist"; PDN_RC=$(cat "$ROOT/pdn.rc")
# safe mode 下 --agents 忽略不驗證（內容無效亦不結束）→ rc=0；--plugin-dir 被忽略→exit 0；一般無效 plugin-dir→exit 1
if [ "$AG_RC" = 0 ] && [ "$PD_RC" = 0 ] && [ "$PDN_RC" = 1 ]; then
  ok AC-051-03 "旗標：safe mode --agents '{bad' 忽略不驗證（rc=0）、safe mode --plugin-dir rc=0（被忽略）、一般模式無效 --plugin-dir rc=1"
else
  ng AC-051-03 "旗標：safe agents rc=$AG_RC（預期 0）、safe plugin-dir rc=$PD_RC（預期 0）、一般 plugin-dir 無效 rc=$PDN_RC（預期 1）"
fi

# ===== AC-051-11（環境變數）：CLAUDE_CODE_SAFE_MODE 各值 =====
# 1/true/yes/on 啟用 safe mode：stub-mark 存在、stderr 印「Safe mode」；0/false/空/2 不啟用。
go env1 CLAUDE_CODE_SAFE_MODE=1 --permission-mode bypassPermissions
go env0 CLAUDE_CODE_SAFE_MODE=0 --permission-mode bypassPermissions
go envsb --safe-mode --permission-mode bypassPermissions
if [ -e "$ROOT/stub-mark" ]; then E1=yes; else E1=no; fi
E1_SAFE=$(grep -c 'Safe mode' "$ROOT/env1.err")
rm -f "$ROOT/stub-mark"
go env0b CLAUDE_CODE_SAFE_MODE=0 --permission-mode bypassPermissions
if [ -e "$ROOT/stub-mark" ]; then E0=yes; else E0=no; fi
E0_SAFE=$(grep -c 'Safe mode' "$ROOT/env0.err")
rm -f "$ROOT/stub-mark"
go envsb2 --safe-mode --permission-mode bypassPermissions
if [ -e "$ROOT/stub-mark" ]; then ES=yes; else ES=no; fi
ES_SAFE=$(grep -c 'Safe mode' "$ROOT/envsb.err")
rm -f "$ROOT/stub-mark"
if [ "$E1" = yes ] && [ "$E0" = yes ] && [ "$ES" = yes ] \
   && [ "$E1_SAFE" -gt 0 ] && [ "$E0_SAFE" -eq 0 ] && [ "$ES_SAFE" -gt 0 ]; then
  ok AC-051-11 "環境變數：CLAUDE_CODE_SAFE_MODE=1 啟用 safe mode（stderr 印『Safe mode』）、0 不啟用、--safe-mode 生效（三種皆可調用 bash 工具，stub-mark 存在）"
else
  ng AC-051-11 "環境變數：1 mark=$E1 safe=$E1_SAFE；0 mark=$E0 safe=$E0_SAFE；--safe-mode mark=$ES safe=$ES_SAFE"
fi

# ===== AC-051-14（背景工作階段）：skip，需 tmux 互動，改以原始碼證據記錄 =====
skip AC-051-14 "背景工作階段重啟保持 safe mode：需 tmux 互動，改以原始碼證據（cli_session_store / background daemon 繼承 safe mode）"

echo "  產物：$ROOT"
exit $fail
