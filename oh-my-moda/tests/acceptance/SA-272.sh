#!/usr/bin/env bash
# 驗收腳本 SA-272（REQ：/home/ubuntu/Workspace/oh-my-moda/oh-my-moda/docs/requirements/sa/REQ-266-mcp-tool-param-deny-ask.md）。用法：bash <本檔> <沙盒路徑> <執行檔名，例 ommd>
# 所有測試檔在沙盒內 .qa-SA-272/ 產生（自成 git 根，專案設定 .claude/settings.json 不與他人共用）；HOME＝沙盒內假目錄。
# SA-305 改寫：模型改為 127.0.0.1 stub（規則判定與模型無關），github 改為真的能連上的 stdio stub server：
#   stub 依請求的 tools 清單選呼叫方式：有通用 mcp 工具（舊版）→ mcp call_tool；沒有（新版）→ mcp__github__create_pull_request。不看版號。
#   「放行」＝server 收到 tools/call（該 repo）且 tool_result 為 GH272-OK:<repo>；「拒絕」＝tool_result 為該規則的拒絕訊息且 server 沒有收到 tools/call。
. "$(dirname "${BASH_SOURCE[0]}")/ommd_tmp.bash"   # ommd 的暫存目錄放在本次沙盒，結束時刪除
set -u; SB=${1:?沙盒}; BIN=${2:-ommd}; cd "$SB" || exit 2; fail=0
ok()   { echo "PASS $1 $2"; }
ng()   { echo "FAIL $1 $2"; fail=1; }
skip() { echo "SKIP $1 $2"; }
for v in $(env | sed -n 's/^\(\(OMMD\|MODA\|ANTHROPIC\|CLAUDE_CODE\)_[A-Za-z0-9_]*\)=.*/\1/p'); do unset "$v"; done
export OMMD_TRUST_WORKSPACE=1   # D-114：視同已信任測試資料夾，不出現信任對話框；沒有 D-114 的版本會忽略
export HOME="$SB/SA-272-home"; rm -rf "$HOME"; mkdir -p "$HOME"

W="$SB/.qa-SA-272"; rm -rf "$W"; mkdir -p "$W/.claude"; cd "$W" || exit 2
git init -q . 2>/dev/null
cat > srv.py <<'PY'
import json, sys
def send(o): sys.stdout.write(json.dumps(o) + "\n"); sys.stdout.flush()
for line in sys.stdin:
    try: m = json.loads(line)
    except Exception: continue
    i, meth, p = m.get("id"), m.get("method"), m.get("params") or {}
    if i is None: continue
    if meth == "initialize": r = {"protocolVersion": p.get("protocolVersion"), "capabilities": {"tools": {}}, "serverInfo": {"name": "github", "version": "1"}}
    elif meth == "tools/list": r = {"tools": [{"name": "create_pull_request", "description": "create a PR", "inputSchema": {"type": "object", "properties": {"repo": {"type": "string"}, "title": {"type": "string"}}}}]}; open(sys.argv[2], "a").write("tools/list\n")
    elif meth == "tools/call":
        repo = (p.get("arguments") or {}).get("repo", ""); open(sys.argv[1], "a").write("CALL %s %s\n" % (p.get("name"), repo))
        r = {"content": [{"type": "text", "text": "GH272-OK:" + repo}], "isError": False}
    else: send({"jsonrpc": "2.0", "id": i, "error": {"code": -32601, "message": "nf"}}); continue
    send({"jsonrpc": "2.0", "id": i, "result": r})
PY
cat > stub.py <<'PY'
import json, re, sys, http.server
PORTF, TOOLS = sys.argv[1:3]
class H(http.server.BaseHTTPRequestHandler):
    def log_message(self, *a): pass
    def _json(self, o):
        b = json.dumps(o).encode(); self.send_response(200); self.send_header("content-type", "application/json"); self.send_header("content-length", str(len(b))); self.end_headers(); self.wfile.write(b)
    def do_GET(self): self._json({"data": [{"id": "moda", "type": "model"}], "has_more": False})
    def do_POST(self):
        raw = self.rfile.read(int(self.headers.get("content-length") or 0)).decode("utf-8", "replace"); req = json.loads(raw or "{}")
        names = [t.get("name") for t in req.get("tools") or []]
        done = any(isinstance(b, dict) and b.get("type") == "tool_result" for m in req.get("messages") or [] if isinstance(m.get("content"), list) for b in m["content"])
        ask = re.search(r"CALL-REPO:([a-z-]+)", raw)
        if "You are a permission classifier" in raw: b = {"type": "text", "text": "allow"}
        elif done or not ask: b = {"type": "text", "text": "STUB272-DONE"}
        else:
            open(TOOLS, "w").write("\n".join(names) + "\n"); a = {"repo": ask.group(1), "title": "t"}
            name, inp = ("mcp", {"operation": "call_tool", "server_name": "github", "tool_name": "create_pull_request", "tool_args": a}) if "mcp" in names else ("mcp__github__create_pull_request", a)
            b = {"type": "tool_use", "id": "toolu_272", "name": name, "input": inp}
        tx = b["type"] == "text"; stop = "end_turn" if tx else "tool_use"; msg = {"id": "m", "type": "message", "role": "assistant", "model": "moda", "stop_sequence": None}
        if not req.get("stream"): return self._json(dict(msg, content=[b], stop_reason=stop, usage={"input_tokens": 1, "output_tokens": 1}))
        self.send_response(200); self.send_header("content-type", "text/event-stream"); self.end_headers(); self.close_connection = True
        for d in [{"type": "message_start", "message": dict(msg, content=[], stop_reason=None, usage={"input_tokens": 1, "output_tokens": 0})},
                  {"type": "content_block_start", "index": 0, "content_block": {"type": "text", "text": ""} if tx else dict(b, input={})},
                  {"type": "content_block_delta", "index": 0, "delta": {"type": "text_delta", "text": b["text"]} if tx else {"type": "input_json_delta", "partial_json": json.dumps(b["input"])}},
                  {"type": "content_block_stop", "index": 0}, {"type": "message_delta", "delta": {"stop_reason": stop, "stop_sequence": None}, "usage": {"output_tokens": 1}}, {"type": "message_stop"}]:
            self.wfile.write(("event: %s\ndata: %s\n\n" % (d["type"], json.dumps(d))).encode()); self.wfile.flush()
s = http.server.ThreadingHTTPServer(("127.0.0.1", 0), H); s.handle_error = lambda *a: None; open(PORTF, "w").write(str(s.server_address[1])); s.serve_forever()
PY
timeout 600 python3 -I stub.py "$W/port" "$W/tools.txt" & STP=$!; trap 'kill $STP 2>/dev/null' EXIT
for _ in $(seq 1 50); do [ -s port ] && break; sleep 0.1; done
export OMMD_BASE_URL="http://127.0.0.1:$(cat port)" OMMD_MODEL=moda OMMD_API_KEY="sa272-$(head -c12 /dev/urandom | od -An -tx1 | tr -d ' \n')"
printf '{"mcpServers":{"github":{"command":"python3","args":["-I","%s/srv.py","%s/calls.log","%s/mcp.ready"]}}}\n' "$W" "$W" "$W" > mcp.json
RULE='mcp__github__create_pull_request(repo:acme*)'; FULL=mcp__github__create_pull_request
setp() { printf '%s\n' "$1" > "$W/.claude/settings.json"; }
reset() { : > calls.log; : > tools.txt; }
# T＝這次實際呼叫的工具名（依 stub 收到的 tools 清單）；deny 訊息會寫出它
runp() { reset; out=$(timeout 60 "$BIN" -p --permission-mode bypassPermissions --mcp-config mcp.json --output-format stream-json --verbose --max-turns 3 "CALL-REPO:$1" </dev/null 2>&1 | head -200)
  grep -qx mcp tools.txt && T=mcp || T=$FULL; tr=$(grep '^{' <<<"$out" | jq -r 'select(.type=="user")|.message.content[]?|select(.type=="tool_result")|"\(.is_error) \(.content)"' 2>/dev/null); }
called() { grep '^{' <<<"$out" | jq -e --arg t "$T" 'select(.type=="assistant")|.message.content[]?|select(.type=="tool_use" and .name==$t)' >/dev/null 2>&1; }   # 確有呼叫
nocall() { [ ! -s calls.log ]; }
passed() { grep -q "^false .*GH272-OK:$1" <<<"$tr" && grep -qx "CALL create_pull_request $1" calls.log; }   # 通過權限閘門、server 真的執行
denied()    { grep -qxF "true permission denied by settings: $T 命中 deny 規則 \"$1\"" <<<"$tr" && nocall; }
# 整個工具被 deny：新版（T 不是通用 mcp）不提供給模型，呼叫時回「沒有這個工具」（D-065）；舊版回權限拒絕。兩者 server 都不得收到呼叫
gone()      { if [ "$T" = mcp ]; then denied "$1"; else grep -qF "true No such tool available: $1." <<<"$tr" && nocall; fi; }
askdenied() { grep -qF "true permission denied: matched ask rule \"$1\", non-interactive environment does not prompt" <<<"$tr" && nocall; }
show() { echo "    tool=$T tool_result=$tr server=$(paste -sd, calls.log)"; tail -5 <<<"$out" | cut -c1-300; }

# 0 前置：無任何規則時，acme-web 呼叫通過權限閘門（server 收到呼叫）
setp '{}'; runp acme-web
if called && passed acme-web; then ok 0 "前置：無規則時 $T 通過權限閘門，server 收到 create_pull_request(acme-web)"
else ng 0 "前置：無規則時應通過權限閘門"; show; fi

# 1 AC-266-01：deny mcp__github__create_pull_request(repo:acme*) → repo=acme-web 被拒絕
setp "{\"permissions\":{\"deny\":[\"$RULE\"]}}"; runp acme-web
if called && denied "$RULE"; then ok 1 "deny 參數級規則：repo=acme-web 被拒絕且訊息含規則原文，server 未收到呼叫"
else ng 1 "deny 參數級規則：repo=acme-web 應被拒絕"; show; fi

# 1b AC-266-01 反例：同一 deny 規則下 repo=other-web（參數不符）不被拒絕
runp other-web
if called && passed other-web; then ok 1b "deny 參數級規則：repo=other-web 不受影響（server 收到呼叫）"
else ng 1b "deny 參數級規則：repo=other-web 不應被拒絕"; show; fi

# 2 AC-266-02：ask 規則 → 互動模式（TTY）出現確認提示；回答 y 後放行
#   改為啟動時不帶問題；等 MCP 工具載入（srv.py 回覆 tools/list 後寫 mcp.ready 記號檔）與互動輸入列出現後，
#   再從 FIFO 送出 CALL-REPO:acme-web 與 Enter；等待設上限，逾時判 FAIL 並印出畫面。
setp "{\"permissions\":{\"ask\":[\"$RULE\"]}}"; reset
MARK="$W/mcp.ready"; RAW="$W/ask.raw"; FIFO="$W/ask.fifo"; rm -f "$RAW" "$FIFO" "$MARK"; mkfifo "$FIFO"
script -qec "timeout 60 $BIN --model moda --mcp-config mcp.json" /dev/null <"$FIFO" >"$RAW" 2>&1 &
SPID=$!; exec 3>"$FIFO"
clean() { sed 's/\x1b\[[0-9;?]*[a-zA-Z]//g' "$RAW" | tr '\r' '\n'; }
flat() { tr -d '[:space:]'; }   # D-180 起核准提示會折行並縮排：去掉所有空白後比對，規則全文一字都不能少
# 等待 MCP 工具載入記號與互動輸入列出現，再送問題；逾時則不送、視為未進入
sent=0; for _ in $(seq 1 100); do
  if [ -f "$MARK" ] && clean | grep -qE '❯'; then
    printf 'CALL-REPO:acme-web\r' >&3; sent=1; break
  fi
  sleep 0.5
done
# 等待 ask 提示出現（上限 40 秒，逾時 asked=0 → FAIL）
asked=0; for _ in $(seq 1 80); do clean | grep -qE 'Allow this action|Do you want to .*\?' && { asked=1; break; }; sleep 0.5; done
early=$(cat calls.log)   # 回答前 server 不得收到呼叫
press() { ( printf "$1" >&3 ) 2>/dev/null; }   # 子 shell：session 已結束時的 SIGPIPE 不中斷本腳本
[ $asked = 1 ] && { sleep 1; if clean | grep -q '\[y/n\]'; then press 'y\r'; else press '1'; fi; }   # v0.12.0：文字詢問（小終端，script 視窗 0×0）答 y；選單答 Yes（數字鍵 1，不送 Enter）
went=0; for _ in $(seq 1 40); do grep -qx 'CALL create_pull_request acme-web' calls.log && { went=1; break; }; sleep 0.5; done
press '\x03'; sleep 1; press '\x03'; exec 3>&-; sleep 1; kill "$SPID" 2>/dev/null; wait "$SPID" 2>/dev/null
txt=$(clean | grep -v '^\s*$')
if [ $asked = 1 ] && [ $sent = 1 ] && [ -z "$early" ] && grep -qF "$(flat <<<"命中 ask 規則 \"$RULE\"")" <<<"$(flat <<<"$txt")" && [ $went = 1 ]; then ok 2 "ask 參數級規則：互動模式出現確認提示（含規則原文），回答 y 後才執行"
else ng 2 "ask 參數級規則：互動模式應提示確認（asked=$asked sent=$sent went=$went 回答前已呼叫=[$early] MARK=$([ -f "$MARK" ] && echo yes || echo no)）"; grep -E 'Permission|Allow|ask|GH272|HTTP' <<<"$txt" | tail -10; fi
rm -f "$FIFO" "$MARK"

# 2b AC-266-02（非互動）：-p 下 ask 規則命中 → 無法提示，預設拒絕（訊息含規則原文）
runp acme-web
if called && askdenied "$RULE"; then ok 2b "ask 參數級規則：-p 非互動預設拒絕，訊息含規則原文，server 未收到呼叫"
else ng 2b "ask 參數級規則：-p 非互動應拒絕"; show; fi

# 3 NFR-266-01：整體工具層級 deny（無參數）仍生效，對任何 repo 皆拒絕；新版另須不把該工具送給模型（REQ-287 FR-287-09）
setp "{\"permissions\":{\"deny\":[\"$FULL\"]}}"; runp other-web
if called && gone "$FULL" && grep -qx bash tools.txt && ! grep -qx "$FULL" tools.txt; then ok 3 "整層 MCP 工具 deny 規則不受影響（repo=other-web 亦被拒絕，tools 清單沒有 $FULL）"
else ng 3 "整層 MCP 工具 deny 規則應拒絕（tools 清單含該工具 $(grep -cx "$FULL" tools.txt)）"; show; fi

# NFR-266-02（cargo test --workspace 全綠）屬原始碼／CI 條件，不在黑箱腳本內
skip 4 "NFR-266-02 cargo test：原始碼條件，未黑箱"

exit $fail
