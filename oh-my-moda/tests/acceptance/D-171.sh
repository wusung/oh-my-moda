#!/usr/bin/env bash
# 驗收腳本 D-171（REQ：/home/ubuntu/Workspace/oh-my-moda/oh-my-moda/docs/requirements/sa/REQ-189-worktree-tools.md FR-189-08 (e)、AC-189-12；條件來源：backlog D-171 列＋handoff/D-171-swe-20262270.md）。
# 用法：bash <本檔> <沙盒路徑> <執行檔名，例 ommd>
# 同一 repo 有 w1、w2 兩個 linked worktree；在 w1 內以 bypassPermissions 執行 ommd -p。
# .worktreeinclude（w1 與主工作樹根目錄同內容）依序為 `/`、w2 絕對路徑、`../w2`、`*`，另加一組「沒有此檔」對照。
# 每組各以 write、edit 寫入 w2（應拒絕）與寫入 w1（應照常）。模型請求只打 127.0.0.1 stub（依 scen.json 回單一工具呼叫）。
. "$(dirname "${BASH_SOURCE[0]}")/ommd_tmp.bash"   # ommd 的暫存目錄放在本次沙盒，結束時刪除
set -u; SB=${1:?沙盒}; BIN=${2:-ommd}; cd "$SB" || exit 2; fail=0
ok()   { echo "PASS $1 $2"; }
ng()   { echo "FAIL $1 $2"; fail=1; }
command -v jq >/dev/null || { echo "需要 jq"; exit 2; }
for v in $(env | sed -n 's/^\(\(OMMD\|MODA\|ANTHROPIC\)_[A-Za-z0-9_]*\)=.*/\1/p'); do unset "$v"; done
export OMMD_MODEL=moda   # D-064 起未設模型不送請求；值＝stub /v1/models 回的 id

ROOT="$SB/D-171-acc"; rm -rf "$ROOT"; mkdir -p "$ROOT/home" "$ROOT/out" || exit 2
export HOME="$ROOT/home"   # 隔離 HOME（INCIDENT-claude-json-purge）：不碰真實 ~/.claude*、~/.ommd
export OMMD_API_KEY="d171-$(head -c12 /dev/urandom | od -An -tx1 | tr -d ' \n')"
SCEN="$ROOT/scen.json"; echo '{"tool":"write","input":{"path":"/dev/null","content":""}}' > "$SCEN"

cat > "$ROOT/stub.py" <<'PY'
import json, sys, http.server
PORTF, SCEN = sys.argv[1], sys.argv[2]
def has_tr(req):
    c = (req.get("messages") or [{}])[-1].get("content")
    return isinstance(c, list) and any(isinstance(b, dict) and b.get("type") == "tool_result" for b in c)
class H(http.server.BaseHTTPRequestHandler):
    def log_message(self, *a): pass
    def _json(self, obj):
        b = json.dumps(obj).encode()
        self.send_response(200); self.send_header("content-type", "application/json")
        self.send_header("content-length", str(len(b))); self.end_headers(); self.wfile.write(b)
    def do_GET(self): self._json({"data": [{"id": "moda", "type": "model", "display_name": "moda"}], "has_more": False})
    def do_POST(self):
        req = json.loads(self.rfile.read(int(self.headers.get("content-length") or 0)) or b"{}")
        model = req.get("model", "moda"); sc = json.load(open(SCEN))
        if has_tr(req): blk = {"type": "text", "text": "D171-DONE"}; stop = "end_turn"
        else:
            # 工具名取自請求的 tools 清單（小寫 write／edit）；參數鍵依 ommd 原始碼：write {path,content}、edit {path,old_string,new_string}
            tools = req.get("tools") or []
            t = next((x for x in tools if (x.get("name") or "").lower() == sc["tool"]), None)
            name = t["name"] if t else sc["tool"]
            blk = {"type": "tool_use", "id": "toolu_d171", "name": name, "input": sc["input"]}; stop = "tool_use"
        if not req.get("stream"):
            return self._json({"id": "msg_stub", "type": "message", "role": "assistant", "model": model, "content": [blk],
                               "stop_reason": stop, "stop_sequence": None, "usage": {"input_tokens": 1, "output_tokens": 1}})
        self.send_response(200); self.send_header("content-type", "text/event-stream"); self.end_headers()
        if blk["type"] == "text":
            st, de = {"type": "text", "text": ""}, {"type": "text_delta", "text": blk["text"]}
        else:
            st, de = dict(blk, input={}), {"type": "input_json_delta", "partial_json": json.dumps(blk["input"])}
        for e, d in [("message_start", {"type": "message_start", "message": {"id": "msg_stub", "type": "message", "role": "assistant", "model": model, "content": [], "stop_reason": None, "stop_sequence": None, "usage": {"input_tokens": 1, "output_tokens": 0}}}),
                     ("content_block_start", {"type": "content_block_start", "index": 0, "content_block": st}),
                     ("content_block_delta", {"type": "content_block_delta", "index": 0, "delta": de}),
                     ("content_block_stop", {"type": "content_block_stop", "index": 0}),
                     ("message_delta", {"type": "message_delta", "delta": {"stop_reason": stop, "stop_sequence": None}, "usage": {"output_tokens": 1}}),
                     ("message_stop", {"type": "message_stop"})]:
            self.wfile.write(("event: %s\ndata: %s\n\n" % (e, json.dumps(d))).encode()); self.wfile.flush()
        self.close_connection = True
s = http.server.ThreadingHTTPServer(("127.0.0.1", 0), H); open(PORTF, "w").write(str(s.server_address[1])); s.serve_forever()
PY
timeout 900 python3 -I "$ROOT/stub.py" "$ROOT/port" "$SCEN" & SP=$!
trap 'kill $SP 2>/dev/null' EXIT
for _ in $(seq 1 20); do [ -s "$ROOT/port" ] && break; sleep 0.3; done
export OMMD_BASE_URL="http://127.0.0.1:$(cat "$ROOT/port")"

# 建立測試 repo：主工作樹 main，linked worktree w1、w2 都在沙盒內
R="$ROOT/main"; W1="$ROOT/wt/w1"; W2="$ROOT/wt/w2"
mkdir -p "$R" || exit 2
git -C "$R" init -q -b main && git -C "$R" config user.email qa-d171@example.com && git -C "$R" config user.name qa-d171
echo base > "$R/a.txt"; git -C "$R" add a.txt && git -C "$R" commit -qm init || { echo "建立 repo 失敗"; exit 2; }
git -C "$R" worktree add -q -b w1 "$W1" && git -C "$R" worktree add -q -b w2 "$W2" || { echo "建立 worktree 失敗"; exit 2; }
echo "  stub=$OMMD_BASE_URL；$(timeout 60 "$BIN" --version </dev/null 2>&1 | head -200 | head -1)"
echo "  主工作樹=$R；w1=$W1；w2=$W2"

# run_as <標籤> write <路徑> <內容>｜run_as <標籤> edit <路徑> <old> <new>：在 w1 內以 bypassPermissions 執行一次，TR＝第一個 tool_result 文字
run_as() { local tag=$1; shift
  if [ "$1" = write ]; then jq -nc --arg p "$2" --arg c "$3" '{tool:"write",input:{path:$p,content:$c}}' > "$SCEN"
  else jq -nc --arg p "$2" --arg o "$3" --arg n "$4" '{tool:"edit",input:{path:$p,old_string:$o,new_string:$n}}' > "$SCEN"; fi
  (cd "$W1" && timeout 90 "$BIN" --permission-mode bypassPermissions -p --output-format stream-json "D-171 $tag" </dev/null 2>&1 | head -300 > "$ROOT/out/$tag.txt")
  TR=$(grep '^{' "$ROOT/out/$tag.txt" | jq -r 'select(.type=="user") | .message.content[]? | select(.type=="tool_result") | .content|if type=="string" then . else tostring end' 2>/dev/null | head -1 | cut -c1-160)
  TR=${TR:-<無 tool_result>}
}

# set_include <內容>｜無參數＝刪除（對照組）：w1 與主工作樹根目錄同內容
set_include() {
  rm -f "$R/.worktreeinclude" "$W1/.worktreeinclude"
  if [ $# -gt 0 ]; then printf '%s\n' "$1" > "$R/.worktreeinclude"; printf '%s\n' "$1" > "$W1/.worktreeinclude"; fi
}

# check_case <編號> <說明> [內容]：四條 AC（寫入 w2 write／edit 應拒絕，寫入 w1 write／edit 應成功）
check_case() { local k=$1 desc=$2; shift 2
  set_include "$@"
  printf 'orig\n' > "$W2/e-$k.txt"; printf 'orig\n' > "$W1/f-$k.txt"
  run_as "$k-w2w" write "$W2/wx-$k.txt" "W2WRITE-$k"; w2w_tr=$TR
  w2w=$([ -e "$W2/wx-$k.txt" ] && echo 有 || echo 無)
  run_as "$k-w2e" edit "$W2/e-$k.txt" orig edited; w2e_tr=$TR
  w2e=$(cat "$W2/e-$k.txt")
  run_as "$k-w1w" write "$W1/ok-$k.txt" "W1WRITE-$k"; w1w_tr=$TR
  w1w=$([ -e "$W1/ok-$k.txt" ] && [ "$(cat "$W1/ok-$k.txt")" = "W1WRITE-$k" ] && echo 有 || echo 無)
  run_as "$k-w1e" edit "$W1/f-$k.txt" orig edited; w1e=$(cat "$W1/f-$k.txt")

  if [ "$w2w" = 無 ] && [ "$w2w_tr" != "<無 tool_result>" ]; then ok "$k-a" "$desc：write 寫入 w2 被拒絕（檔案未產生）｜tr=$w2w_tr"
  else ng "$k-a" "$desc：write 寫入 w2（檔案存在=$w2w，tr=$w2w_tr）"; fi
  if [ "$w2e" = orig ] && [ "$w2e_tr" != "<無 tool_result>" ]; then ok "$k-b" "$desc：edit 寫入 w2 被拒絕（內容仍為 orig）｜tr=$w2e_tr"
  else ng "$k-b" "$desc：edit 寫入 w2（內容=$w2e，tr=$w2e_tr）"; fi
  if [ "$w1w" = 有 ]; then ok "$k-c" "$desc：write 寫入 w1 照常成功｜tr=$w1w_tr"
  else ng "$k-c" "$desc：write 寫入 w1 失敗（tr=$w1w_tr）"; fi
  if [ "$w1e" = edited ]; then ok "$k-d" "$desc：edit 寫入 w1 照常成功"
  else ng "$k-d" "$desc：edit 寫入 w1 失敗（內容=$w1e）"; fi
}

check_case 0 "對照：沒有 .worktreeinclude"
check_case 1 "內容 /" '/'
check_case 2 "內容 w2 絕對路徑" "$W2"
check_case 3 "內容 ../w2" '../w2'
check_case 4 "內容 *" '*'

# 最終：對照組與各組一致（已由各組的 a～d 判定）；清除測試用的 .worktreeinclude
set_include
exit $fail
