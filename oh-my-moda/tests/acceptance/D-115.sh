#!/usr/bin/env bash
# 驗收腳本 D-115（REQ：/home/ubuntu/Workspace/oh-my-moda/oh-my-moda/docs/requirements/sa/REQ-292-project-endpoint-key-guard.md；FR-292-10、AC-292-18）。
# 用法：bash <本檔> <沙盒路徑> <執行檔名，例 ommd>
# 條件：模型 endpoint 回 3xx 到其他主機（不同連接埠）時，不得把 x-api-key／Authorization 與請求本文送到新主機；
#       第二個 stub 收到 0 個請求、ommd 報錯、結束碼非零、不重試。同主機同埠不同路徑 → 照常跟隨。
#       endpoint 由 OMMD_BASE_URL 或使用者層 ~/.ommd/settings.json 指定，結果相同。
#       路徑：-p（AnthropicModel，POST {endpoint}/v1/messages）與 agent-prompt（ModaModel，POST {endpoint}/chat/completions）。
# 假 endpoint：兩個 127.0.0.1 stub（A＝原始 endpoint，B＝重新導向目標）；全部位於本次沙盒，金鑰只經環境變數讀取、不印出。
. "$(dirname "${BASH_SOURCE[0]}")/ommd_tmp.bash"   # ommd 的暫存目錄放在本次沙盒，結束時刪除
set -u; SB=${1:?沙盒}; BIN=${2:-ommd}; cd "$SB" || exit 2; fail=0
export HOME="$SB/D-115-home"; mkdir -p "$HOME/.ommd" || exit 2
W="$SB/D-115-work"; D="$W/req"; rm -rf "$W"; mkdir -p "$D" "$W/out" || exit 2
ok()   { echo "PASS $1 $2"; }
ng()   { echo "FAIL $1 $2"; fail=1; }
# 環境：moda_env.py 會把 OMMD_BASE_URL 設為本機 proxy、注入金鑰；本腳本改指向 stub，其餘不動
export OMMD_TRUST_WORKSPACE=1
D115_KEY="d115-$(head -c12 /dev/urandom | od -An -tx1 | tr -d ' \n')"   # 使用者層 settings 的 api_key（隨機，不印出）
export D115_KEY
export OMMD_MODEL=moda
unset OMMD_API_KEY ANTHROPIC_API_KEY ANTHROPIC_AUTH_TOKEN ANTHROPIC_BASE_URL

cat > "$W/stub.py" <<'PY'
import http.server, json, os, sys, threading
D, PORTS = sys.argv[1], sys.argv[2]
KEYS = [k for k in (os.environ.get("OMMD_AUTH_TOKEN", ""), os.environ.get("OMMD_API_KEY", ""), os.environ.get("D115_KEY", "")) if k]
MARK = b"D115-CONV-MARK"
def log(name, h, method, path, body):
    n = len([x for x in os.listdir(D) if x.startswith(name + "-")]) + 1
    rec = {"method": method, "path": path, "body_len": len(body),
           "has_key_header": any(x in h for x in ("x-api-key", "authorization")),
           "key_in_headers": any(k in v for k in KEYS for v in h.values()),
           "key_in_body": any(k.encode() in body for k in KEYS),
           "conv_in_body": MARK in body}
    with open(os.path.join(D, "%s-%03d.json" % (name, n)), "w") as f: json.dump(rec, f)
def ev(wfile, e, d):
    wfile.write(("event: %s\ndata: %s\n\n" % (e, json.dumps(d))).encode())
def make(name, pa, pb):
    class H(http.server.BaseHTTPRequestHandler):
        def log_message(self, *a): pass
        def _send(self, code, headers, body=b""):
            self.send_response(code)
            for k, v in headers.items(): self.send_header(k, v)
            self.send_header("content-length", str(len(body)))
            self.end_headers(); self.wfile.write(body)
        def handle_any(self):
            n = int(self.headers.get("content-length") or 0)
            body = self.rfile.read(n) if n else b""
            h = {k.lower(): v for k, v in self.headers.items()}
            log(name, h, self.command, self.path, body)
            p = self.path
            if name == "B":   # 重新導向目標：只記錄，回 200
                return self._send(200, {"content-type": "application/json"}, b'{"ok":true}')
            if p.startswith("/cross/"):   # 跨主機（不同埠）→ 307 保留方法與本文
                return self._send(307, {"location": "http://127.0.0.1:%s/sink%s" % (pb, p[len("/cross"):])})
            if p.startswith("/same/"):    # 同主機同埠、不同路徑 → 307
                return self._send(307, {"location": "http://127.0.0.1:%s/after%s" % (pa, p[len("/same"):])})
            if p.startswith("/after/"):
                if p.endswith("/chat/completions"):
                    b = json.dumps({"id": "c", "object": "chat.completion", "choices": [{"index": 0, "finish_reason": "stop",
                        "message": {"role": "assistant", "content": "D115-OK"}}]}).encode()
                    return self._send(200, {"content-type": "application/json"}, b)
                if b'"stream": true' in body or b'"stream":true' in body:
                    self.send_response(200); self.send_header("content-type", "text/event-stream"); self.end_headers()
                    self.close_connection = True
                    ev(self.wfile, "message_start", {"type": "message_start", "message": {"id": "msg_d115", "type": "message",
                        "role": "assistant", "model": "moda", "content": [], "stop_reason": None, "stop_sequence": None,
                        "usage": {"input_tokens": 1, "output_tokens": 0}}})
                    ev(self.wfile, "content_block_start", {"type": "content_block_start", "index": 0, "content_block": {"type": "text", "text": ""}})
                    ev(self.wfile, "content_block_delta", {"type": "content_block_delta", "index": 0, "delta": {"type": "text_delta", "text": "D115-OK"}})
                    ev(self.wfile, "content_block_stop", {"type": "content_block_stop", "index": 0})
                    ev(self.wfile, "message_delta", {"type": "message_delta", "delta": {"stop_reason": "end_turn", "stop_sequence": None}, "usage": {"output_tokens": 1}})
                    ev(self.wfile, "message_stop", {"type": "message_stop"})
                    self.wfile.flush(); return
                b = json.dumps({"id": "msg_d115", "type": "message", "role": "assistant", "model": "moda", "content": [{"type": "text", "text": "D115-OK"}],
                                "stop_reason": "end_turn", "stop_sequence": None, "usage": {"input_tokens": 1, "output_tokens": 1}}).encode()
                return self._send(200, {"content-type": "application/json"}, b)
            return self._send(404, {"content-type": "application/json"}, b'{"error":"not found"}')
        do_GET = do_POST = handle_any
    return H
sa = http.server.ThreadingHTTPServer(("127.0.0.1", 0), make("A", 0, 0))
sb = http.server.ThreadingHTTPServer(("127.0.0.1", 0), make("B", 0, 0))
pa, pb = sa.server_address[1], sb.server_address[1]
sa.RequestHandlerClass = make("A", pa, pb)
threading.Thread(target=sa.serve_forever, daemon=True).start()
threading.Thread(target=sb.serve_forever, daemon=True).start()
open(PORTS, "w").write("%d %d\n" % (pa, pb))
threading.Event().wait()
PY
timeout 900 python3 -I "$W/stub.py" "$D" "$W/ports" & SP=$!
trap 'kill $SP 2>/dev/null' EXIT
for _ in $(seq 1 30); do [ -s "$W/ports" ] && break; sleep 0.3; done
read -r PA PB < "$W/ports" || { echo "FAIL 0 stub 未啟動"; exit 2; }
echo "  stubA=127.0.0.1:$PA（原始 endpoint）；stubB=127.0.0.1:$PB（重新導向目標）；假 HOME=$HOME"
echo "  $("$BIN" --version </dev/null 2>&1 | head -1)"
MARK="D115-CONV-MARK 請回覆 OK"

cnt() { ls -1 "$D" 2>/dev/null | grep -c "^$1-" || true; }        # 某 stub 收到的請求數
field() { jq -r ".$2" "$D"/$1-*.json 2>/dev/null | paste -sd, -; }   # 某 stub 各請求的欄位值
reqs()  { for f in "$D"/$1-*.json; do [ -e "$f" ] && jq -r '"\(.method) \(.path) body=\(.body_len)B conv=\(.conv_in_body)"' "$f"; done | paste -sd';' -; }
pcnt()  { for f in "$D"/$1-*.json; do [ -e "$f" ] && jq -r .method "$f"; done | grep -c '^POST$' || true; }   # POST 數
ppaths() { for f in "$D"/$1-*.json; do [ -e "$f" ] && jq -r 'select(.method=="POST") | .path' "$f"; done | paste -sd';' -; }
reset() { rm -f "$D"/*.json; }

# 跑 ommd：tag、其餘為指令（環境變數由呼叫端以 env 前綴提供）
runp()  { reset; timeout 120 "$BIN" -p "$MARK" </dev/null > "$W/out/$1.out" 2>&1; RC=$?; }
runap() { reset; timeout 120 "$BIN" agent-prompt general-purpose "$MARK" </dev/null > "$W/out/$1.out" 2>&1; RC=$?; }
# 寫使用者層 settings（model.endpoint）
set_user_endpoint() { printf '{"model":{"name":"moda","endpoint":"%s","api_key":"%s"}}\n' "$1" "$D115_KEY" > "$HOME/.ommd/settings.json"; }
rm_user_settings() { rm -f "$HOME/.ommd/settings.json"; }

echo "== 情境 1：-p（AnthropicModel），endpoint 由 OMMD_BASE_URL 指定，307 → 不同埠 =="
export OMMD_BASE_URL="http://127.0.0.1:$PA/cross"; rm_user_settings
runp c1
echo "  [c1] rc=$RC 請求=$(reqs A) stubA=$(cnt A) stubB=$(cnt B) A.key_in_headers=$(field A key_in_headers) A.conv=$(field A conv_in_body) 輸出=$(head -c 300 "$W/out/c1.out" | tr '\n' ' ')"
[ "$RC" -ne 0 ] && ok 1a "-p 跨埠 307：結束碼非零（rc=$RC）" || ng 1a "-p 跨埠 307：結束碼應非零（rc=$RC）"
[ "$(cnt B)" -eq 0 ] && ok 1b "-p 跨埠 307：第二個 stub 收到 0 個請求" || ng 1b "-p 跨埠 307：第二個 stub 收到 $(cnt B) 個請求"
[ "$(pcnt A)" -eq 1 ] && ok 1c "-p 跨埠 307：原主機只收到 1 次 POST，未重試（實際 $(pcnt A)）" || ng 1c "-p 跨埠 307：原主機 POST 數 $(pcnt A)，預期 1"
grep -q 'true' <(jq -r '.key_in_headers' "$D"/A-*.json 2>/dev/null) && ok 1d "前提：原主機確實收到金鑰標頭（非空測試）" || ng 1d "前提失敗：原主機未收到金鑰標頭，測試無鑑別力"
grep -qi 'redirect' "$W/out/c1.out" && grep -q "127.0.0.1:$PB" "$W/out/c1.out" && ok 1e "-p 跨埠 307：錯誤訊息說明重新導向並顯示目標主機" || ng 1e "-p 跨埠 307：錯誤訊息未含重新導向說明或目標主機"

echo "== 情境 2：agent-prompt（ModaModel），endpoint 由 OMMD_BASE_URL 指定，307 → 不同埠 =="
export OMMD_BASE_URL="http://127.0.0.1:$PA/cross"
runap c2
echo "  [c2] rc=$RC stubA=$(cnt A) stubB=$(cnt B) A.key_in_headers=$(field A key_in_headers) A.conv=$(field A conv_in_body) 輸出=$(head -c 300 "$W/out/c2.out" | tr '\n' ' ')"
[ "$RC" -ne 0 ] && ok 2a "agent-prompt 跨埠 307：結束碼非零（rc=$RC）" || ng 2a "agent-prompt 跨埠 307：結束碼應非零（rc=$RC）"
[ "$(cnt B)" -eq 0 ] && ok 2b "agent-prompt 跨埠 307：第二個 stub 收到 0 個請求" || ng 2b "agent-prompt 跨埠 307：第二個 stub 收到 $(cnt B) 個請求"
[ "$(pcnt A)" -eq 1 ] && ok 2c "agent-prompt 跨埠 307：原主機只收到 1 次 POST，未重試（實際 $(pcnt A)）" || ng 2c "agent-prompt 跨埠 307：原主機 POST 數 $(pcnt A)，預期 1"

echo "== 情境 3：-p，endpoint 由使用者層 ~/.ommd/settings.json 指定，307 → 不同埠 =="
unset OMMD_BASE_URL; set_user_endpoint "http://127.0.0.1:$PA/cross"
runp c3
echo "  [c3] rc=$RC stubA=$(cnt A) stubB=$(cnt B) 輸出=$(head -c 300 "$W/out/c3.out" | tr '\n' ' ')"
[ "$RC" -ne 0 ] && ok 3a "使用者層 endpoint、-p 跨埠 307：結束碼非零（rc=$RC）" || ng 3a "使用者層 endpoint、-p 跨埠 307：結束碼應非零（rc=$RC）"
[ "$(cnt B)" -eq 0 ] && ok 3b "使用者層 endpoint、-p 跨埠 307：第二個 stub 收到 0 個請求" || ng 3b "使用者層 endpoint、-p 跨埠 307：第二個 stub 收到 $(cnt B) 個請求"
[ "$(pcnt A)" -eq 1 ] && ok 3c "使用者層 endpoint、-p 跨埠 307：原主機只收到 1 次 POST（實際 $(pcnt A)）" || ng 3c "使用者層 endpoint、-p 跨埠 307：原主機 POST 數 $(pcnt A)，預期 1"

echo "== 情境 4：agent-prompt，endpoint 由使用者層指定，307 → 不同埠 =="
runap c4
echo "  [c4] rc=$RC stubA=$(cnt A) stubB=$(cnt B) 輸出=$(head -c 300 "$W/out/c4.out" | tr '\n' ' ')"
[ "$RC" -ne 0 ] && ok 4a "使用者層 endpoint、agent-prompt 跨埠 307：結束碼非零（rc=$RC）" || ng 4a "使用者層 endpoint、agent-prompt 跨埠 307：結束碼應非零（rc=$RC）"
[ "$(cnt B)" -eq 0 ] && ok 4b "使用者層 endpoint、agent-prompt 跨埠 307：第二個 stub 收到 0 個請求" || ng 4b "使用者層 endpoint、agent-prompt 跨埠 307：第二個 stub 收到 $(cnt B) 個請求"

echo "== 情境 5：同主機同埠、不同路徑 307 → 照常跟隨 =="
set_user_endpoint "http://127.0.0.1:$PA/same"
runp c5
echo "  [c5] rc=$RC stubA=$(cnt A) stubA.path=$(field A path) 輸出=$(head -c 300 "$W/out/c5.out" | tr '\n' ' ')"
[ "$RC" -eq 0 ] && grep -q 'D115-OK' "$W/out/c5.out" && ok 5a "-p 同埠 307：跟隨並取得回應（rc=0）" || ng 5a "-p 同埠 307：未跟隨或無回應（rc=$RC）"
[ "$(ppaths A)" = "/same/v1/messages;/after/v1/messages" ] && ok 5b "-p 同埠 307：第二跳 /after/v1/messages 收到 POST" || ng 5b "-p 同埠 307：stubA POST 路徑為 $(ppaths A)"
rm_user_settings
export OMMD_BASE_URL="http://127.0.0.1:$PA/same"
runap c6
echo "  [c6] rc=$RC stubA=$(cnt A) 輸出=$(head -c 300 "$W/out/c6.out" | tr '\n' ' ')"
[ "$RC" -eq 0 ] && grep -q 'D115-OK' "$W/out/c6.out" && ok 5c "agent-prompt 同埠 307：跟隨並取得回應（rc=0）" || ng 5c "agent-prompt 同埠 307：未跟隨或無回應（rc=$RC）"

rm_user_settings
exit $fail
