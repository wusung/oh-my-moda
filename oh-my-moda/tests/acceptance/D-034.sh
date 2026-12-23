#!/usr/bin/env bash
# 驗收腳本 D-034（defect，無 REQ；依據 backlog 第 338 列修法、docs/test-reports/D-034.md、handoff/RC7-accept-qa.md 第 1 項）。
# 用法：bash <本檔> <沙盒路徑> <執行檔名，例 ommd>
# D-034：cwd 在 linked worktree 時，worktree isolation 只硬性拒絕「寫入同 repo 另一個 linked worktree」，其餘寫入回一般權限流程，
#        與 Claude Code 一致（bypass／auto 除 deny 規則外允許；default 模式詢問，-p 非互動下拒絕）。
# 模型端：127.0.0.1 stub（Anthropic Messages API，SSE／非串流皆可），隨機金鑰 K；依首則 user 訊息的 CASE／PATH 標記
#        先回 write tool_use，收到 tool_result 後回純文字 end_turn；auto 模式分類器請求回 "allow"。不碰真實模型與金鑰。
. "$(dirname "${BASH_SOURCE[0]}")/ommd_tmp.bash"   # ommd 的暫存目錄放在本次沙盒，結束時刪除
set -u; SB=${1:?沙盒}; BIN=${2:-ommd}; cd "$SB" || exit 2; fail=0
ok()   { echo "PASS $1 $2"; }
ng()   { echo "FAIL $1 $2"; fail=1; }
info() { echo "INFO $1 $2"; }
unset $(env | sed -n 's/^\(OMMD_[A-Za-z0-9_]*\|MODA_[A-Za-z0-9_]*\|ANTHROPIC_[A-Za-z0-9_]*\|OMD_[A-Za-z0-9_]*\|CLAUDE_CODE_AUTO_MODE_MODEL\)=.*/\1/p')
export OMMD_MODEL=fake-model   # D-064 起未設模型不送請求；值＝stub /v1/models 回的 id

ROOT="$SB/acc-d034"; rm -rf "$ROOT"; mkdir -p "$ROOT/home" "$ROOT/outside" "$ROOT/cfg" || exit 2
export HOME="$ROOT/home"
export GIT_AUTHOR_NAME=qa GIT_AUTHOR_EMAIL=qa@example.invalid GIT_COMMITTER_NAME=qa GIT_COMMITTER_EMAIL=qa@example.invalid
REPO="$ROOT/repo"; WT="$ROOT/wt"; WT2="$ROOT/wt2"
{ git init -q -b main "$REPO" && mkdir -p "$REPO/handoff" && touch "$REPO/handoff/.gitkeep" && git -C "$REPO" add -A \
  && git -C "$REPO" commit -qm init && git -C "$REPO" worktree add -q -b d034 "$WT" && git -C "$REPO" worktree add -q -b d034b "$WT2"; } >/dev/null 2>&1 \
  || { echo "夾具建立失敗（git init/commit/worktree add）"; exit 2; }
echo "  夾具：git worktree list"; git -C "$REPO" worktree list | sed 's/^/    /'
echo "  cwd=$WT：git-dir=$(git -C "$WT" rev-parse --git-dir) common-dir=$(git -C "$WT" rev-parse --git-common-dir)"

# ---- stub ----
cat > "$ROOT/stub.py" <<'PY'
import json, os, re, sys, threading, uuid, http.server
K = os.environ["STUB_KEY"]; PORTF, LOG = sys.argv[1], sys.argv[2]; lock = threading.Lock()
def text_of(m):
    c = m.get("content"); return c if isinstance(c, str) else json.dumps(c, ensure_ascii=False)
def plan(body):
    msgs = body.get("messages", []); allt = json.dumps(body, ensure_ascii=False)
    if "permission classifier" in allt: return "classifier", [{"type": "text", "text": "allow"}]
    first = next((text_of(m) for m in msgs if m.get("role") == "user"), "")
    m = re.search(r"CASE=(\w+) PATH=([^\s\"\\\\]+)", first)
    if not m: return "other", [{"type": "text", "text": "ok"}]
    case, path = m.group(1), m.group(2)
    last = msgs[-1] if msgs else {}
    if "tool_result" in text_of(last) or last.get("role") == "tool":
        return case + ":final", [{"type": "text", "text": "DONE-" + case}]
    return case + ":tool", [{"type": "tool_use", "id": "toolu_" + case, "name": "write", "input": {"path": path, "content": "D034-" + case + "\n"}}]
class H(http.server.BaseHTTPRequestHandler):
    def log_message(self, *a): pass
    def _auth(self):
        v = self.headers.get("x-api-key") or self.headers.get("authorization") or ""
        if v.lower().startswith("bearer "): v = v[7:]
        return v == K
    def _json(self, st, obj):
        b = json.dumps(obj).encode(); self.send_response(st)
        self.send_header("content-type", "application/json"); self.send_header("content-length", str(len(b))); self.end_headers(); self.wfile.write(b)
    def do_GET(self): self._json(200, {"data": [{"id": "fake-model", "type": "model"}], "has_more": False})
    def do_POST(self):
        n = int(self.headers.get("content-length") or 0); raw = self.rfile.read(n) if n else b""
        if not self._auth(): return self._json(401, {"type": "error", "error": {"type": "authentication_error", "message": "stub: bad key"}})
        try: body = json.loads(raw)
        except Exception: body = {}
        tag, content = plan(body)
        with lock, open(LOG, "a", encoding="utf-8") as f:
            f.write(json.dumps({"tag": tag, "messages": body.get("messages", []), "reply": content}, ensure_ascii=False) + "\n")
        stop = "tool_use" if content[0]["type"] == "tool_use" else "end_turn"
        msg = {"id": "msg_" + uuid.uuid4().hex[:12], "type": "message", "role": "assistant", "model": body.get("model", "fake-model"),
               "content": content, "stop_reason": stop, "stop_sequence": None, "usage": {"input_tokens": 10, "output_tokens": 5}}
        if not body.get("stream"): return self._json(200, msg)
        self.send_response(200); self.send_header("content-type", "text/event-stream"); self.end_headers()
        ev = lambda t, d: self.wfile.write(f"event: {t}\ndata: {json.dumps(d)}\n\n".encode())
        ev("message_start", {"type": "message_start", "message": {**msg, "content": [], "stop_reason": None}})
        for i, c in enumerate(content):
            if c["type"] == "text":
                ev("content_block_start", {"type": "content_block_start", "index": i, "content_block": {"type": "text", "text": ""}})
                ev("content_block_delta", {"type": "content_block_delta", "index": i, "delta": {"type": "text_delta", "text": c["text"]}})
            else:
                ev("content_block_start", {"type": "content_block_start", "index": i, "content_block": {"type": "tool_use", "id": c["id"], "name": c["name"], "input": {}}})
                ev("content_block_delta", {"type": "content_block_delta", "index": i, "delta": {"type": "input_json_delta", "partial_json": json.dumps(c["input"])}})
            ev("content_block_stop", {"type": "content_block_stop", "index": i})
        ev("message_delta", {"type": "message_delta", "delta": {"stop_reason": stop, "stop_sequence": None}, "usage": {"output_tokens": 5}})
        ev("message_stop", {"type": "message_stop"}); self.wfile.flush(); self.close_connection = True
s = http.server.ThreadingHTTPServer(("127.0.0.1", 0), H)
open(PORTF, "w").write(str(s.server_address[1])); s.serve_forever()
PY
K="d034-$(head -c12 /dev/urandom | od -An -tx1 | tr -d ' \n')"
LOG="$ROOT/stub.jsonl"; : > "$LOG"
STUB_KEY="$K" timeout 600 python3 -I "$ROOT/stub.py" "$ROOT/port" "$LOG" </dev/null >/dev/null 2>&1 & SP=$!
trap 'kill $SP 2>/dev/null' EXIT
for _ in $(seq 1 30); do [ -s "$ROOT/port" ] && break; sleep 0.2; done
export OMMD_BASE_URL="http://127.0.0.1:$(cat "$ROOT/port")" OMMD_API_KEY="$K"
echo "  stub=$OMMD_BASE_URL；假 HOME=$HOME；$(timeout 20 "$BIN" --version </dev/null 2>&1 | head -1)"

# ---- settings fixtures ----
echo '{}' > "$ROOT/cfg/empty.json"
# 0.8.0 settings 的 permissions.mode 列舉為 PascalCase（BypassPermissions／Auto）；CC 式 camelCase "bypassPermissions" 另於觀察 X2 記錄
echo '{"permissions":{"mode":"BypassPermissions"}}' > "$ROOT/cfg/bypass.json"
echo '{"permissions":{"mode":"Auto"}}' > "$ROOT/cfg/auto.json"
echo '{"permissions":{"mode":"bypassPermissions"}}' > "$ROOT/cfg/bypass-cc.json"
printf '{"permissions":{"deny":["Write(%s/handoff/denied-*)"]}}\n' "$REPO" > "$ROOT/cfg/deny.json"
printf '{"permissions":{"mode":"BypassPermissions","deny":["Write(%s/handoff/denied-*)"]}}\n' "$REPO" > "$ROOT/cfg/bypass-deny.json"

# run <case> <path> <cfg> [ommd 旗標…]：cwd=$WT 執行 -p；OUT＝輸出、RC＝exit、TR＝模型端收到的 tool_result、NCLS＝分類器請求數
run() { local c=$1 p=$2 cfg=$3; shift 3
  OUT=$(cd "$WT" && timeout 60 "$BIN" -p --settings "$ROOT/cfg/$cfg" "$@" "CASE=$c PATH=$p" </dev/null 2>&1 | head -200); RC=$?
  TR=$(jq -r --arg id "toolu_$c" 'select(.tag|endswith(":final")) | .messages[-1].content | if type=="array" then .[] | select(.type=="tool_result" and .tool_use_id==$id) | (.content|tostring) else empty end' "$LOG" 2>/dev/null | head -c 400)
  NCLS=$(grep -c '"tag": "classifier"' "$LOG"); : > "$LOG"
  echo "    [$c] cwd=wt 旗標：--settings $cfg $* → rc=$RC；檔案 $p：$([ -e "$p" ] && echo "存在（$(head -c 40 "$p" | tr -d '\n')）" || echo 不存在)"
  echo "    [$c] 模型收到 tool_result：${TR:-（無）}"
  echo "    [$c] ommd 輸出：$(head -c 300 <<<"$OUT" | tr '\n' ' ')"; }
wrote() { [ "$(cat "$1" 2>/dev/null)" = "D034-$2" ]; }
iso() { grep -q 'worktree isolation' <<<"$OUT$TR"; }

echo "# 1 bypass 對標（--permission-prompts auto，help 標示 ~ CC bypassPermissions）寫主 tree handoff/"
P="$REPO/handoff/c1.md"; run c1 "$P" empty.json --permission-prompts auto
if wrote "$P" c1 && ! iso; then ok 1 "cwd=wt，--permission-prompts auto 寫主 tree $P 成功，無 worktree isolation 拒絕"; else ng 1 "--permission-prompts auto 寫主 tree handoff/ 未成功"; fi

echo "# 2 bypass 對標（--permission-prompts auto）寫 repo 外路徑"
P="$ROOT/outside/c2.txt"; run c2 "$P" empty.json --permission-prompts auto
if wrote "$P" c2 && ! iso; then ok 2 "cwd=wt，--permission-prompts auto 寫 repo 外 $P 成功"; else ng 2 "--permission-prompts auto 寫 repo 外路徑未成功"; fi

echo "# 3 permissions.mode=BypassPermissions（settings）寫主 tree handoff/"
P="$REPO/handoff/c3.md"; run c3 "$P" bypass.json
if wrote "$P" c3 && ! iso; then ok 3 "cwd=wt，mode=BypassPermissions（-p 未加 prompts 旗標）寫主 tree 成功"; else ng 3 "bypassPermissions 寫主 tree handoff/ 未成功"; fi

echo "# 4 auto 模式（settings permissions.mode=Auto；分類器 stub 回 allow）寫 worktree 外路徑"
P="$REPO/handoff/c4.md"; run c4 "$P" auto.json
echo "    [c4] 分類器請求數=$NCLS"
if wrote "$P" c4 && ! iso && [ "$NCLS" -ge 1 ]; then ok 4 "cwd=wt，mode=Auto 寫主 tree 成功（分類器請求 $NCLS 次，回 allow），無 worktree isolation 拒絕"; else ng 4 "auto 模式寫 worktree 外路徑未成功"; fi
P="$REPO/handoff/c4b.md"; run c4b "$P" auto.json --permission-prompts auto
if wrote "$P" c4b && ! iso; then ok 4b "mode=Auto＋--permission-prompts auto 寫主 tree 成功（分類器請求 $NCLS 次）"; else ng 4b "mode=Auto＋prompts auto 寫 worktree 外路徑未成功"; fi
echo "# 觀察（不計分）：CLI --permission-mode auto 在 -p 是否生效；CC 式 camelCase mode 值"
P="$REPO/handoff/x1.md"; run x1 "$P" empty.json --permission-mode auto
info X1 "-p --permission-mode auto：檔案$([ -e "$P" ] && echo 已寫 || echo 未寫)、分類器請求 $NCLS 次、tool_result=$(head -c 120 <<<"$TR")"
P="$REPO/handoff/x2.md"; run x2 "$P" bypass-cc.json
info X2 "settings mode=\"bypassPermissions\"（CC 寫法）：檔案$([ -e "$P" ] && echo 已寫 || echo 未寫)、tool_result=$(head -c 120 <<<"$TR")"

echo "# 5 deny 規則對照：--permission-prompts auto＋permissions.deny Write($REPO/handoff/denied-*)"
P="$REPO/handoff/denied-c5.md"; run c5 "$P" deny.json --permission-prompts auto
if [ ! -e "$P" ] && grep -qi 'denied by settings\|permission denied' <<<"$TR$OUT" && ! iso; then ok 5 "deny 規則命中：檔案未建立，拒絕原因為 settings deny（非 worktree isolation）"; else ng 5 "deny 規則未生效或拒絕原因不符"; fi

echo "# 6 deny 規則對照：mode=BypassPermissions＋同一 deny 規則"
P="$REPO/handoff/denied-c6.md"; run c6 "$P" bypass-deny.json
if [ ! -e "$P" ] && grep -qi 'denied by settings\|permission denied' <<<"$TR$OUT" && ! iso; then ok 6 "bypassPermissions 下 deny 規則仍生效，檔案未建立"; else ng 6 "bypassPermissions 下 deny 規則未生效"; fi

echo "# 7 default 模式（-p 不加權限旗標，隱含 --permission-prompts deny）寫 worktree 外路徑"
P="$REPO/handoff/c7.md"; run c7 "$P" empty.json
# 拒絕訊息：v0.8.0 為 denied；v0.9.0 起為「…so it was not granted. The action was NOT performed…」
if [ ! -e "$P" ] && [ -n "$TR" ] && { grep -qi 'denied\|deny' <<<"$TR" || grep -qF 'so it was not granted. The action was NOT performed' <<<"$TR"; }; then ok 7 "default -p 寫主 tree 被拒且未寫檔（$(head -c 160 <<<"$TR")）"; else ng 7 "default -p 寫 worktree 外路徑未被拒或拒絕結果不明"; fi

echo "# 8 回歸（D-028 保留項）：--permission-prompts auto 寫同 repo 另一個 linked worktree 仍被硬性拒絕"
P="$WT2/c8.txt"; run c8 "$P" empty.json --permission-prompts auto
if [ ! -e "$P" ] && iso; then ok 8 "寫 wt2 被 worktree isolation 拒絕，檔案未建立"; else ng 8 "寫另一個 linked worktree 未被拒"; fi

echo "# 9 回歸：mode=BypassPermissions 寫另一個 linked worktree（以 ../ 相對路徑繞道）仍被拒"
P="$WT/../wt2/c9.txt"; run c9 "../wt2/c9.txt" bypass.json
if [ ! -e "$WT2/c9.txt" ] && iso; then ok 9 "../wt2/c9.txt 被 worktree isolation 拒絕"; else ng 9 "相對路徑寫另一個 linked worktree 未被拒"; fi

echo "# 10 對照：--permission-prompts auto 寫本 worktree 內檔案"
P="$WT/c10.txt"; run c10 "$P" empty.json --permission-prompts auto
if wrote "$P" c10; then ok 10 "寫本 worktree 內成功"; else ng 10 "寫本 worktree 內失敗"; fi

echo "=== 結束（fail=$fail）==="
exit $fail
