#!/usr/bin/env bash
# 驗收腳本 D-079（defect，無 REQ；依據 /home/ubuntu/Workspace/oh-my-moda/handoff/D-079-swe-20262095.md Acceptance Criteria＋/home/ubuntu/Workspace/oh-my-moda/oh-my-moda/docs/requirements/backlog.md D-079 列）。用法：bash <本檔> <沙盒路徑> <執行檔名，例 ommd>
set -u; SB=${1:?沙盒}; BIN=${2:-ommd}; cd "$SB" || exit 2; fail=0
ok()   { echo "PASS $1 $2"; }
ng()   { echo "FAIL $1 $2"; fail=1; }
skip() { echo "SKIP $1 $2"; }
info() { echo "INFO $1 $2"; }
for c in jq git tmux; do command -v $c >/dev/null || { echo "需要 $c"; exit 2; }; done
for v in $(env | sed -n 's/^\(\(OMMD\|OMD\|MODA\|ANTHROPIC\|CLAUDE_CODE\)_[A-Za-z0-9_]*\)=.*/\1/p'); do unset "$v"; done
unset TMUX; export LANG=C.UTF-8 LC_ALL=C.UTF-8 OMMD_MODEL=moda
ROOT="$SB/acc-D-079-$$"; mkdir -p "$ROOT"/{scen,log,out} || exit 2
export HOME="$SB/D-079-home"; mkdir -p "$HOME"
export OMMD_API_KEY="qa-$(head -c12 /dev/urandom | od -An -tx1 | tr -d ' \n')"

# 127.0.0.1 stub：base URL 帶情境名（http://127.0.0.1:PORT/<tag>），各情境互不干擾、可同時跑。
# scen/<tag>.json：{"turns":[…],"by":{"關鍵字":[…]},"sub":[…],"classifier":"deny|allow|500"}；turn＝{"tool","input"} 或 {"text","chunks","delay"}
# 回合序號＝最後一則使用者文字訊息之後的 tool_result 訊息數；log/<tag>.jsonl 逐請求記錄工具清單與 tool_result（含 is_error）。
cat > "$ROOT/stub.py" <<'PY'
import json, os, sys, time, http.server
ROOT = sys.argv[1]
def blocks(m):
    c = m.get("content"); return [{"type": "text", "text": c}] if isinstance(c, str) else [b for b in c or [] if isinstance(b, dict)]
class H(http.server.BaseHTTPRequestHandler):
    def log_message(self, *a): pass
    def _json(self, obj, code=200):
        b = json.dumps(obj).encode()
        self.send_response(code); self.send_header("content-type", "application/json")
        self.send_header("content-length", str(len(b))); self.end_headers(); self.wfile.write(b)
    def do_GET(self): self._json({"data": [{"id": "moda", "type": "model", "display_name": "moda"}], "has_more": False})
    def do_POST(self):
        raw = self.rfile.read(int(self.headers.get("content-length") or 0)) or b"{}"
        tag = self.path.split("/")[1]; req = json.loads(raw)
        if "count_tokens" in self.path: return self._json({"input_tokens": 1})
        sc = json.load(open(os.path.join(ROOT, "scen", tag + ".json"))); msgs = req.get("messages") or []
        rec = {"kind": "main", "tools": [t.get("name") for t in req.get("tools") or []], "results": []}
        if b"You are a permission classifier" in raw:
            rec["kind"] = "classifier"; self.log(tag, rec); v = sc.get("classifier", "deny")
            if v == "500": return self._json({"type": "error", "error": {"type": "api_error", "message": "stub 500"}}, 500)
            return self.reply(req, {"text": v})
        users = [m for m in msgs if m.get("role") == "user"]
        for b in blocks(msgs[-1]) if msgs else []:
            if b.get("type") == "tool_result":
                v = b.get("content"); v = v if isinstance(v, str) else "".join(x.get("text", "") for x in v or [] if isinstance(x, dict))
                rec["results"].append({"is_error": b.get("is_error"), "text": v})
        n, text = 0, ""
        for m in reversed(users):
            bs = blocks(m)
            if any(b.get("type") == "tool_result" for b in bs): n += 1; continue
            text = " ".join(b.get("text", "") for b in bs); break
        turns = sc.get("turns") or [{"text": "STUB-DONE"}]
        if users and any("SUBPROBE" in b.get("text", "") for b in blocks(users[0])): rec["kind"] = "sub"; turns = sc.get("sub") or turns
        for k, t in (sc.get("by") or {}).items():
            if k in text: turns = t
        rec["n"] = n; rec["user"] = text[-200:]; self.log(tag, rec); self.reply(req, turns[min(n, len(turns) - 1)])
    def log(self, tag, rec):
        with open(os.path.join(ROOT, "log", tag + ".jsonl"), "a") as f: f.write(json.dumps(rec, ensure_ascii=False) + "\n")
    def reply(self, req, t):
        model = req.get("model", "moda"); mid = "msg_%d" % time.time_ns()
        if "tool" in t: blk = {"type": "tool_use", "id": "toolu_%d" % time.time_ns(), "name": t["tool"], "input": t.get("input", {})}; stop = "tool_use"
        else: blk = {"type": "text", "text": t["text"]}; stop = "end_turn"
        k = t.get("chunks", 1); delay = t.get("delay", 0)
        if not req.get("stream"):
            time.sleep(k * delay)
            return self._json({"id": mid, "type": "message", "role": "assistant", "model": model, "content": [blk], "stop_reason": stop, "stop_sequence": None, "usage": {"input_tokens": 1, "output_tokens": 1}})
        self.send_response(200); self.send_header("content-type", "text/event-stream"); self.end_headers()
        def ev(e, d): self.wfile.write(("event: %s\ndata: %s\n\n" % (e, json.dumps(dict(d, type=e)))).encode()); self.wfile.flush()
        try:
            ev("message_start", {"message": {"id": mid, "type": "message", "role": "assistant", "model": model, "content": [], "stop_reason": None, "stop_sequence": None, "usage": {"input_tokens": 1, "output_tokens": 0}}})
            if "tool" in t:
                time.sleep(delay); ev("content_block_start", {"index": 0, "content_block": dict(blk, input={})})
                ev("content_block_delta", {"index": 0, "delta": {"type": "input_json_delta", "partial_json": json.dumps(blk["input"])}})
            else:
                ev("content_block_start", {"index": 0, "content_block": {"type": "text", "text": ""}}); s = blk["text"]; z = max(1, -(-len(s) // k))
                for i in range(0, len(s), z): ev("content_block_delta", {"index": 0, "delta": {"type": "text_delta", "text": s[i:i + z]}}); time.sleep(delay)
            ev("content_block_stop", {"index": 0})
            ev("message_delta", {"delta": {"stop_reason": stop, "stop_sequence": None}, "usage": {"output_tokens": 2100}})
            ev("message_stop", {})
        except (BrokenPipeError, ConnectionResetError): pass
        self.close_connection = True
s = http.server.ThreadingHTTPServer(("127.0.0.1", 0), H)
open(os.path.join(ROOT, "port.tmp"), "w").write(str(s.server_address[1])); os.rename(os.path.join(ROOT, "port.tmp"), os.path.join(ROOT, "port")); s.serve_forever()
PY
timeout 280 python3 -I "$ROOT/stub.py" "$ROOT" 2>"$ROOT/stub.err" & SP=$!
SOCK="$ROOT/t.sock"; tm() { tmux -u -S "$SOCK" -f /dev/null "$@"; }
trap 'tm kill-server 2>/dev/null; kill $SP 2>/dev/null' EXIT
for _ in $(seq 1 50); do [ -s "$ROOT/port" ] && break; sleep 0.2; done
URL="http://127.0.0.1:$(cat "$ROOT/port")"
# mk <tag> <settings JSON> <scen JSON>：獨立假 HOME 與 git 專案
HSUB=/home   # 假 HOME＝$ROOT/<tag>$HSUB；設為空字串時專案在 HOME 之下（歡迎框顯示 ~/proj）
mk() { mkdir -p "$ROOT/$1$HSUB/.ommd" "$ROOT/$1/proj"; printf '%s\n' "$2" > "$ROOT/$1$HSUB/.ommd/settings.json"; printf '%s\n' "$3" > "$ROOT/scen/$1.json"; : > "$ROOT/log/$1.jsonl"
  (cd "$ROOT/$1/proj" && git init -q -b qa-branch && echo base > README && git add README && git -c user.name=qa -c user.email=qa@sandbox.invalid commit -qm init); }
# run <tag> <ommd 參數…>：非互動執行；stdin 取 $IN（預設空），結果在 out/<tag>.{out,err,rc}
run() { local t=$1; shift; (cd "$ROOT/$t/proj" && printf '%s' "${IN:-}" | HOME="$ROOT/$t$HSUB" OMMD_BASE_URL="$URL/$t" timeout 60 "$BIN" "$@" 2>"$ROOT/out/$t.err" | head -c 1000000 > "$ROOT/out/$t.out"; echo "${PIPESTATUS[1]}" > "$ROOT/out/$t.rc"); }
rc()  { cat "$ROOT/out/$1.rc"; }
req() { jq -r "$2" "$ROOT/log/$1.jsonl" 2>/dev/null; }        # req <tag> <jq>
ncls() { req "$1" 'select(.kind=="classifier")|1' | wc -l; }
tr1() { req "$1" "select(.kind==\"${2:-main}\")|.results[]|\"is_error=\\(.is_error) \\(.text)\"" | tr '\n' ' ' | cut -c1-420; }
# tui <tag> <ommd 參數…>：120x40 tmux 真 TTY 互動；cap <tag>＝目前畫面；key <tag> <文字>＝輸入；wt <tag> <regex> <秒>＝等畫面出現
tui() { local t=$1; shift; tm new-session -d -s "$t" -x 120 -y 40 -c "$ROOT/$t/proj" -e HOME="$ROOT/$t$HSUB" -e OMMD_BASE_URL="$URL/$t" -e OMMD_API_KEY="$OMMD_API_KEY" -e OMMD_MODEL=moda -e LANG=C.UTF-8 -e LC_ALL=C.UTF-8 timeout 120 "$BIN" "$@"; }
cap() { tm capture-pane -p -t "$1" 2>/dev/null; }
hist() { tm capture-pane -p -S - -t "$1" 2>/dev/null; }
key() { tm send-keys -t "$1" -l "$2"; }
ent() { tm send-keys -t "$1" Enter; }
wt()  { local i; for i in $(seq 1 $(( $3 * 5 ))); do hist "$1" | grep -E -- "$2" >/dev/null && return 0; sleep 0.2; done; return 1; }
echo "  ROOT=$ROOT；stub=$URL；$(timeout 30 "$BIN" --version </dev/null 2>&1 | head -1)"

cat > "$ROOT/fake_mcp.py" <<'PY'
import json, sys
NAME = sys.argv[1]
def send(o): sys.stdout.write(json.dumps(o) + "\n"); sys.stdout.flush()
for line in sys.stdin:
    if not line.strip(): continue
    m = json.loads(line); mid = m.get("id"); p = m.get("params") or {}
    if mid is None: continue
    r = {"initialize": {"protocolVersion": p.get("protocolVersion"), "capabilities": {"tools": {}}, "serverInfo": {"name": NAME, "version": "0"}},
         "tools/list": {"tools": [{"name": "echo", "description": "echo", "inputSchema": {"type": "object"}}]},
         "tools/call": {"content": [{"type": "text", "text": "D079-ECHO-" + NAME}], "isError": False}}.get(m.get("method"))
    send({"jsonrpc": "2.0", "id": mid, "result": r} if r is not None else {"jsonrpc": "2.0", "id": mid, "error": {"code": -32601, "message": "nf"}})
PY
srv() { jq -nc --arg py "$ROOT/fake_mcp.py" --arg n "$1" '{type:"stdio",command:"python3",args:["-I",$py,$n],env:{}}'; }
# m <情境> <mcp 子命令參數…>：該情境假 HOME 下執行 ommd mcp；O＝stdout、E＝stderr、RC
m() { local t=$1; shift; H="$ROOT/$t/home"; O=$(cd "$ROOT/$t/proj" && HOME="$H" timeout 60 "$BIN" mcp "$@" </dev/null 2>"$ROOT/out/m.err" | head -200; exit ${PIPESTATUS[0]}); RC=$?; E=$(head -c 4000 "$ROOT/out/m.err"); }
# base <情境>：CC 風格的 ~/.claude.json（頂層其他鍵、projects、CC 既有 server 含 ommd 不認得的欄位），權限 0640
base() { mk "$1" '{}' "${2:-{\}}"; jq -n --argjson s "$(srv cc)" '{numStartups:7,theme:"dark",oauthAccount:{x:[1,2]},projects:{"/p":{allowedTools:["a"],mcpServers:{inner:{command:"q"}}}},mcpServers:{cc:($s+{timeout:5000,qaUnknown:{k:1}})},zUnknown:null}' > "$ROOT/$1/home/.claude.json"; chmod 640 "$ROOT/$1/home/.claude.json"; }
old() { mkdir -p "$ROOT/$1/home/.claude"; printf '%s\n' "$2" > "$ROOT/$1/home/.claude/mcp.json"; }
rest() { jq -S 'del(.mcpServers)' "$1"; }
DEP='舊檔 .*\.claude/mcp\.json'

# 1 add -s user 只寫 ~/.claude.json 頂層 mcpServers，保留其他鍵與未知欄位、權限；不建立舊檔、不留暫存檔
base a; J="$ROOT/a/home/.claude.json"; cp "$J" "$ROOT/out/a0.json"; m a add -s user -- newsrv python3 -I "$ROOT/fake_mcp.py" newsrv; echo "  [add] rc=$RC $O"
[ "$RC" = 0 ] && jq -e '.mcpServers.newsrv.command=="python3"' "$J" >/dev/null && [ ! -e "$ROOT/a/home/.claude/mcp.json" ] && ok 1a "寫入 ~/.claude.json 頂層 mcpServers，未建立舊檔" || ng 1a "rc=$RC $O $E"
[ "$(rest "$J")" = "$(rest "$ROOT/out/a0.json")" ] && ok 1b "頂層其他鍵（含 projects、未知鍵、null）完全相同" || ng 1b "頂層其他鍵被改動"
X=$(jq -Sc .mcpServers.cc "$ROOT/out/a0.json"); Y=$(jq -Sc .mcpServers.cc "$J"); echo "  [cc 條目] 前 $X"; echo "  [cc 條目] 後 $Y"
[ "$X" = "$Y" ] && ok 1c "新增他項後，CC 既有 server 條目不變" || ng 1c "新增 newsrv 時改寫了既有 cc 條目（未知欄位 timeout／qaUnknown：$(jq -c '.mcpServers.cc|[has("timeout"),has("qaUnknown")]' "$J")）"
[ "$(stat -c %a "$J")" = 640 ] && [ -z "$(find "$ROOT/a/home" -maxdepth 1 -name '*.tmp*')" ] && ok 1d "權限沿用 0640、無殘留暫存檔" || ng 1d "權限 $(stat -c %a "$J")、暫存檔 $(find "$ROOT/a/home" -maxdepth 1 -name '*.tmp*')"
# 2 檔不存在時建立只含 mcpServers 的物件
mk b '{}' '{}'; m b add -s user -- only python3 x; K=$(jq -c keys "$ROOT/b/home/.claude.json" 2>&1); [ "$K" = '["mcpServers"]' ] && ok 2 "新建檔只含 mcpServers（權限 $(stat -c %a "$ROOT/b/home/.claude.json")）" || ng 2 "keys=$K"
# 3 remove -s user 只移除該項
m a remove -s user newsrv; [ "$RC" = 0 ] && [ "$(jq -c '.mcpServers|keys' "$J")" = '["cc"]' ] && [ "$(rest "$J")" = "$(rest "$ROOT/out/a0.json")" ] && ok 3 "remove 後只剩 cc，頂層其他鍵不變" || ng 3 "rc=$RC keys=$(jq -c '.mcpServers|keys' "$J") $E"
# 4 讀取相容：新位置為主、同名以新位置為準；deprecation 每行程一次；不自動遷移；mcp list 標示來源
base c; old c "$(jq -nc --argjson o "$(srv oldonly)" '{mcpServers:{cc:{type:"stdio",command:"OLD-CMD"},oldonly:$o},keep:1}')"; cp "$ROOT/c/home/.claude/mcp.json" "$ROOT/out/c-old.json"; JC="$ROOT/c/home/.claude.json"; cp "$JC" "$ROOT/out/c0.json"
m c list; sed 's/^/    | /' <<<"$O"; N=$(grep -cE "$DEP" <<<"$E"); echo "  [list stderr] $E"
grep -q '^cc ' <<<"$O" && grep -q '^oldonly ' <<<"$O" && ! grep -q OLD-CMD <<<"$O" && ok 4a "list 同時列出新檔 cc 與舊檔 oldonly，同名 cc 以新位置為準" || ng 4a "list 內容不符"
[ "$N" = 1 ] && grep -q 'ommd mcp add -s user' <<<"$E" && ok 4b "deprecation 單一行程印一次，含舊檔路徑與重新加入指令" || ng 4b "deprecation $N 次"
L=$(grep -A2 '^oldonly ' <<<"$O" | sed '/^cc /,$d'); grep -qE 'mcp\.json|舊|legacy|deprecated' <<<"$L" && ok 4c "mcp list 標示 oldonly 來自舊檔" || ng 4c "mcp list 未標示來源：oldonly 列為「$(head -1 <<<"$L" | tr -s ' ')」，與新位置條目無從區分"
m c add -s user -- fresh python3 x; [ "$(jq -c '.mcpServers|keys' "$JC")" = '["cc","fresh"]' ] && cmp -s "$ROOT/c/home/.claude/mcp.json" "$ROOT/out/c-old.json" && ok 4d "add 後舊檔條目未遷入新檔、舊檔未改" || ng 4d "新檔 keys=$(jq -c '.mcpServers|keys' "$JC")"
# 5 remove -s user：兩檔同名一併移除，舊檔其餘保留
m c remove -s user cc; [ "$RC" = 0 ] && ! jq -e '.mcpServers.cc' "$JC" >/dev/null && [ "$(jq -c '[.keep,(.mcpServers|keys)]' "$ROOT/c/home/.claude/mcp.json")" = '[1,["oldonly"]]' ] && ok 5 "新舊檔的 cc 都移除，舊檔其餘條目與鍵保留" || ng 5 "rc=$RC 舊檔=$(jq -c . "$ROOT/c/home/.claude/mcp.json")"
# 6 session 載入：讀新位置、同名以新位置為準、舊檔仍可讀、deprecation 只印一次
call() { jq -nc --arg s "$1" '{tool:"mcp",input:{operation:"call_tool",server_name:$s,tool_name:"echo",tool_args:{}}}'; }
base s "$(jq -nc --argjson a "$(call cc)" --argjson b "$(call oldonly)" '{turns:[$a,$b,{text:"STUB-DONE"}]}')"; old s "$(jq -nc --argjson w "$(srv WRONG)" --argjson o "$(srv oldonly)" '{mcpServers:{cc:$w,oldonly:$o}}')"
run s --permission-mode bypassPermissions -p hi; R=$(tr1 s); N=$(grep -cE "$DEP" "$ROOT/out/s.err"); echo "  [session] rc=$(rc s) deprecation=$N tool_result=「$R」"
grep -q 'D079-ECHO-cc' <<<"$R" && ! grep -q WRONG <<<"$R" && ok 6a "-p session 載入 ~/.claude.json 的 cc，同名以新位置為準" || ng 6a "tool_result=$R"
grep -q 'D079-ECHO-oldonly' <<<"$R" && [ "$N" = 1 ] && ok 6b "舊檔 oldonly 仍可載入，deprecation 印一次" || ng 6b "deprecation=$N tool_result=$R"
exit $fail
