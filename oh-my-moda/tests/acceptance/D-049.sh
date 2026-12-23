#!/usr/bin/env bash
# 驗收腳本 D-049（defect，無 REQ；依據：/home/ubuntu/Workspace/oh-my-moda/oh-my-moda/docs/requirements/backlog.md D-049 列＋/home/ubuntu/Workspace/oh-my-moda/handoff/RC10-accept-qa.md 項目 2）。
# 用法：bash <本檔> <沙盒路徑> <執行檔名，例 ommd>
# 模型請求只打 127.0.0.1 stub＋隨機假金鑰（不需 moda_env.py、不讀金鑰檔）。stub 以串流每 STEP 秒送一個 text_delta，總時間 > read_timeout（預設 120 秒）；
# 收到非串流請求（stream 不為 true）即回 400 並記錄，腳本判 FAIL。約 140 秒。
# 隔離 HOME（INCIDENT-claude-json-purge）：HOME=$SB/D-049-home；不碰真實 ~/.claude*、~/.moda、~/.ommd。
. "$(dirname "${BASH_SOURCE[0]}")/ommd_tmp.bash"   # ommd 的暫存目錄放在本次沙盒，結束時刪除
set -u; SB=${1:?沙盒}; BIN=${2:-ommd}; cd "$SB" || exit 2; fail=0
ok()   { echo "PASS $1 $2"; }
ng()   { echo "FAIL $1 $2"; fail=1; }
skip() { echo "SKIP $1 $2"; }
command -v jq >/dev/null || { echo "需要 jq"; exit 2; }

unset $(env | grep -oE '^(OMMD|MODA|ANTHROPIC)_[A-Z0-9_]*') 2>/dev/null   # 含 OMMD_MODEL_READ_TIMEOUT_SECS：用預設 120 秒
export OMMD_MODEL=moda   # D-064 起未設模型不送請求；值＝stub /v1/models 回的 id
ROOT="$SB/acc-d049"; rm -rf "$ROOT" "$SB/D-049-home"; mkdir -p "$ROOT/proj" || exit 2
export HOME="$SB/D-049-home"; mkdir -p "$HOME"
TK="d049-test-$(head -c6 /dev/urandom | od -An -tx1 | tr -d ' \n')"
STEP=5; PARTS=27   # 27 × 5 秒 ≈ 135 秒 > 120 秒

cat > "$ROOT/stub.py" <<'PY'
import json, os, sys, time, http.server
K = os.environ["STUB_KEY"]; STEP = float(os.environ["STUB_STEP"]); PARTS = int(os.environ["STUB_PARTS"]); PORTF, LOG = sys.argv[1], sys.argv[2]
def log(d):
    with open(LOG, "a") as f: f.write(json.dumps(d) + "\n")
class H(http.server.BaseHTTPRequestHandler):
    def log_message(self, *a): pass
    def do_GET(self):
        b = json.dumps({"data": [{"id": "moda", "type": "model"}]}).encode()
        self.send_response(200); self.send_header("content-length", str(len(b))); self.end_headers(); self.wfile.write(b)
    def do_POST(self):
        raw = self.rfile.read(int(self.headers.get("content-length") or 0))
        req = json.loads(raw or b"{}")
        key_ok = self.headers.get("x-api-key") == K or self.headers.get("authorization") == "Bearer " + K
        t0 = time.time()
        log({"ev": "request", "path": self.path, "key": "ok" if key_ok else "bad", "stream": req.get("stream"), "raw_has_stream_true": b'"stream":true' in raw.replace(b" ", b""), "t": t0})
        if not key_ok:
            self.send_response(401); self.send_header("content-length", "0"); self.end_headers(); return
        if req.get("stream") is not True:
            b = b'{"type":"error","error":{"type":"invalid_request_error","message":"D049 stub: non-streaming request rejected"}}'
            self.send_response(400); self.send_header("content-type", "application/json"); self.send_header("content-length", str(len(b))); self.end_headers(); self.wfile.write(b); return
        m = {"id": "msg_d049", "type": "message", "role": "assistant", "model": req.get("model"), "content": [], "stop_reason": None, "stop_sequence": None, "usage": {"input_tokens": 1, "output_tokens": 0}}
        self.send_response(200); self.send_header("content-type", "text/event-stream"); self.end_headers()
        def ev(e, d): self.wfile.write(f"event: {e}\ndata: {json.dumps(d)}\n\n".encode()); self.wfile.flush()
        try:
            ev("message_start", {"type": "message_start", "message": m})
            ev("content_block_start", {"type": "content_block_start", "index": 0, "content_block": {"type": "text", "text": ""}})
            for i in range(1, PARTS + 1):
                time.sleep(STEP)
                ev("content_block_delta", {"type": "content_block_delta", "index": 0, "delta": {"type": "text_delta", "text": "D049-PART-%02d " % i}})
            ev("content_block_delta", {"type": "content_block_delta", "index": 0, "delta": {"type": "text_delta", "text": "D049-END\n"}})
            ev("content_block_stop", {"type": "content_block_stop", "index": 0})
            ev("message_delta", {"type": "message_delta", "delta": {"stop_reason": "end_turn", "stop_sequence": None}, "usage": {"output_tokens": PARTS + 1}})
            ev("message_stop", {"type": "message_stop"})
            log({"ev": "stream_done", "secs": round(time.time() - t0, 1)})
        except Exception as e:
            log({"ev": "stream_broken", "secs": round(time.time() - t0, 1), "err": repr(e)})
        self.close_connection = True
s = http.server.ThreadingHTTPServer(("127.0.0.1", 0), H); open(PORTF, "w").write(str(s.server_address[1])); s.serve_forever()
PY
STUB_KEY="$TK" STUB_STEP=$STEP STUB_PARTS=$PARTS timeout 260 python3 -I "$ROOT/stub.py" "$ROOT/port" "$ROOT/stub.log" & SP=$!
trap 'kill $SP 2>/dev/null' EXIT
for _ in $(seq 20); do [ -s "$ROOT/port" ] && break; sleep 0.3; done
export OMMD_BASE_URL="http://127.0.0.1:$(cat "$ROOT/port")" OMMD_API_KEY="$TK"
echo "  stub=$OMMD_BASE_URL；HOME=$HOME；$(timeout 20 "$BIN" --version </dev/null 2>&1 | head -1)；串流 ${PARTS}×${STEP}s"

# 執行：-p 文字模式（不加 --output-format），stdout 與 stderr 分開收
cd "$ROOT/proj" || exit 2
t0=$(date +%s)
timeout 200 "$BIN" -p "Write a long answer for D-049." </dev/null 2>"$ROOT/err.txt" | head -200 > "$ROOT/out.txt"; rc=${PIPESTATUS[0]}
el=$(( $(date +%s) - t0 )); cd "$SB" || exit 2
ob=$(wc -c < "$ROOT/out.txt")
echo "  ommd rc=$rc 耗時 ${el}s stdout=${ob} bytes；stdout 頭尾：$(head -c 60 "$ROOT/out.txt" | tr '\n' ' ')…$(tail -c 60 "$ROOT/out.txt" | tr '\n' ' ')"
echo "  stderr：$(head -c 400 "$ROOT/err.txt" | tr '\n' ' ')"
echo "  stub 紀錄："; sed 's/^/    /' "$ROOT/stub.log"

# 1 stub 收到的請求都是串流（"stream":true）；收到任何非串流請求即 FAIL
nreq=$(jq -s '[.[]|select(.ev=="request")]|length' "$ROOT/stub.log")
nonstream=$(jq -s '[.[]|select(.ev=="request" and .stream!=true)]|length' "$ROOT/stub.log")
if [ "$nreq" -ge 1 ] && [ "$nonstream" -eq 0 ]; then ok 1 "stub 收到 $nreq 個請求，皆 \"stream\":true"
else ng 1 "stub 請求數=$nreq，非串流=$nonstream"; fi

# 2 生成總時間 > 120 秒（stub 串流送完），且未被 read_timeout 切斷
secs=$(jq -s -r '[.[]|select(.ev=="stream_done")|.secs][0] // empty' "$ROOT/stub.log")
if [ -n "$secs" ] && awk "BEGIN{exit !($secs>120)}"; then ok 2 "stub 串流完整送出，歷時 ${secs}s（> 120s），ommd 耗時 ${el}s"
else ng 2 "串流未完整送完或未超過 120 秒（stream_done=${secs:-無}；$(jq -c 'select(.ev=="stream_broken")' "$ROOT/stub.log" | head -1)）"; fi

# 3 exit 0
[ "$rc" -eq 0 ] && ok 3 "ommd exit 0" || ng 3 "ommd exit=$rc"

# 4 stdout 為完整文字（非 0 byte；含 PART-01..PART-NN 與 END）
miss=0; for i in $(seq -f %02g 1 $PARTS); do grep -q "D049-PART-$i" "$ROOT/out.txt" || miss=$((miss+1)); done
if [ "$ob" -gt 0 ] && [ $miss -eq 0 ] && grep -q 'D049-END' "$ROOT/out.txt"; then ok 4 "stdout ${ob} bytes，含全部 $PARTS 段與 D049-END"
else ng 4 "stdout ${ob} bytes，缺 $miss 段，END=$(grep -q D049-END "$ROOT/out.txt" && echo 有 || echo 無)"; fi

exit $fail
