#!/usr/bin/env bash
# 驗收腳本 D-033（defect，無 REQ；驗收條件：/home/ubuntu/Workspace/oh-my-moda/handoff/D-033-swe-20261889.md）。用法：bash <本檔> <沙盒路徑> <執行檔名，例 ommd>
# 2026-12-23 改寫：#1、#3 原以真實模型碰運氣超過 30 秒，端點慢時會被腳本自己的 timeout 切斷（歷次回歸多次假失敗）。
#   要驗的是用戶端不會在 30 秒切斷，與模型無關，改由 127.0.0.1 stub 精確製造：#1 沉默 35 秒後才回應；#3 串流持續 35 秒以上。
#   判定不變：須超過 30 秒且成功。三項並行，全部約 45 秒；不連真實模型，不需金鑰。
# 隔離：ommd 在 $SB/.qa-d033/proj 執行，HOME 指向 $SB/.qa-d033/home（空）；不碰 ~/.claude、~/.ommd；不讀不印金鑰。結束時刪除 .qa-d033。
. "$(dirname "${BASH_SOURCE[0]}")/ommd_tmp.bash"   # ommd 的暫存目錄放在本次沙盒，結束時刪除
set -u; SB=${1:?沙盒}; BIN=${2:-ommd}; cd "$SB" || exit 2; fail=0
ok()   { echo "PASS $1 $2"; }
ng()   { echo "FAIL $1 $2"; fail=1; }
skip() { echo "SKIP $1 $2"; }
command -v jq >/dev/null || { echo "需要 jq"; exit 2; }
command -v socat >/dev/null || { echo "需要 socat"; exit 2; }

W="$SB/.qa-d033"; rm -rf "$W"; mkdir -p "$W/home" "$W/proj/.claude"
SPID=""
trap '[ -n "$SPID" ] && kill "$SPID" 2>/dev/null; rm -rf "$W"' EXIT
mkdir -p "$W/p1/.claude" "$W/p3"; cd "$W/proj" || exit 2
for v in $(env | sed -n 's/^\(\(OMMD\|OMD\|MODA\|ANTHROPIC\|CLAUDE_CODE\)_[A-Za-z0-9_]*\)=.*/\1/p'); do unset "$v"; done
export OMMD_MODEL=moda OMMD_API_KEY=d033-fake
now() { date +%s; }

# stub：/slow 沉默 35 秒後回應；/drip 每秒一段、共 36 段的串流。其他行為相同；記錄每個請求的實際秒數
cat >"$W/stub.py" <<'PY'
import http.server, json, sys, time
PORTF, LOG = sys.argv[1:3]
class H(http.server.BaseHTTPRequestHandler):
    def log_message(self, *a): pass
    def out(self, o):
        b = json.dumps(o).encode(); self.send_response(200); self.send_header("content-type", "application/json"); self.send_header("content-length", str(len(b))); self.end_headers(); self.wfile.write(b)
    def do_GET(self): self.out({"data": [{"id": "moda", "type": "model"}], "has_more": False})
    def do_POST(self):
        t = time.time(); req = json.loads(self.rfile.read(int(self.headers.get("content-length") or 0)) or b"{}"); drip = self.path.startswith("/drip"); done = False
        try:
            if not drip: time.sleep(35)
            parts = ["D033-PART%02d " % i for i in range(36)] if drip else ["D033-SLOW-REPLY"]; m = {"id": "m", "type": "message", "role": "assistant", "model": "moda", "stop_sequence": None}
            if "chat/completions" in self.path:
                if req.get("stream"): raise ValueError("stub 不支援 chat/completions 串流")
                self.out({"id": "c", "object": "chat.completion", "created": 1, "model": "moda", "choices": [{"index": 0, "finish_reason": "stop", "message": {"role": "assistant", "content": "".join(parts)}}], "usage": {"prompt_tokens": 1, "completion_tokens": 1, "total_tokens": 2}})
            elif not req.get("stream"): self.out(dict(m, content=[{"type": "text", "text": "".join(parts)}], stop_reason="end_turn", usage={"input_tokens": 1, "output_tokens": 1}))
            else:
                self.send_response(200); self.send_header("content-type", "text/event-stream"); self.end_headers(); self.close_connection = True
                def ev(d): self.wfile.write(("event: %s\ndata: %s\n\n" % (d["type"], json.dumps(d))).encode()); self.wfile.flush()
                ev({"type": "message_start", "message": dict(m, content=[], stop_reason=None, usage={"input_tokens": 1, "output_tokens": 0})}); ev({"type": "content_block_start", "index": 0, "content_block": {"type": "text", "text": ""}})
                for p in parts:
                    if drip: time.sleep(1)
                    ev({"type": "content_block_delta", "index": 0, "delta": {"type": "text_delta", "text": p}})
                ev({"type": "content_block_stop", "index": 0}); ev({"type": "message_delta", "delta": {"stop_reason": "end_turn", "stop_sequence": None}, "usage": {"output_tokens": 36}}); ev({"type": "message_stop"})
            done = True
        except OSError: pass
        finally: open(LOG, "a").write("%s stream=%s %.0fs 送完=%s\n" % (self.path, bool(req.get("stream")), time.time() - t, done))
s = http.server.ThreadingHTTPServer(("127.0.0.1", 0), H); open(PORTF, "w").write(str(s.server_address[1])); s.serve_forever()
PY
timeout 280 python3 -I "$W/stub.py" "$W/port" "$W/stub.log" & STP=$!
trap '[ -n "$SPID" ] && kill "$SPID" 2>/dev/null; kill "$STP" 2>/dev/null; rm -rf "$W"' EXIT
for _ in $(seq 1 50); do [ -s "$W/port" ] && break; sleep 0.1; done; U="http://127.0.0.1:$(cat "$W/port")"

# 背景並行：#1 critique（SA-067 情境：設定 autoMode.allow=[bash:any]）、#3 主對話串流
# REQ-067 FR-067-07（D-191）：專案層 autoMode 不採用，規則寫在假 HOME 的使用者層
mkdir -p "$W/h1/.ommd" "$W/h3"
cat >"$W/h1/.ommd/settings.json" <<'EOF'
{ "autoMode": { "allow": [ { "label": "bash:any", "description": "允許任何 bash", "tool": "bash", "pattern": "*" } ] } }
EOF
( cd "$W/p1" && t0=$(now) && { HOME="$W/h1" OMMD_BASE_URL="$U/slow" timeout 120 "$BIN" auto-mode critique </dev/null >"$W/c.out" 2>"$W/c.err"; echo "$? $(( $(now)-t0 ))" >"$W/c.rc"; } ) & J1=$!
( cd "$W/p3" && t0=$(now) && { HOME="$W/h3" OMMD_BASE_URL="$U/drip" timeout 120 "$BIN" -p --output-format stream-json --include-partial-messages "D-033 stream" </dev/null >"$W/s.out" 2>"$W/s.err"; echo "$? $(( $(now)-t0 ))" >"$W/s.rc"; } ) & J3=$!

# AC-2 後端完全不回應時，ommd 在 read_timeout 後以明確錯誤結束，不無限等待
# 本機假後端：socat 接受連線但永不回應；OMMD_MODEL_READ_TIMEOUT_SECS=5 縮短等待（預設 120s）
PORT=$(( 40000 + RANDOM % 20000 ))
socat TCP-LISTEN:$PORT,bind=127.0.0.1,reuseaddr,fork SYSTEM:'sleep 120' >/dev/null 2>&1 &
SPID=$!; sleep 1
a2=""; a2ok=1
for mode in print critique; do
  [ $mode = critique ] && mkdir -p "$W/home/.ommd" && cat >"$W/home/.ommd/settings.json" <<'EOF'
{ "autoMode": { "allow": [ { "label": "bash:any", "description": "允許任何 bash", "tool": "bash", "pattern": "*" } ] } }
EOF
  t0=$(now)
  if [ $mode = print ]; then
    HOME="$W/home" OMMD_BASE_URL="http://127.0.0.1:$PORT" OMMD_MODEL_READ_TIMEOUT_SECS=5 timeout 60 "$BIN" -p "只回覆 OK" </dev/null >"$W/n.out" 2>"$W/n.err"; rc=$?
  else
    HOME="$W/home" OMMD_BASE_URL="http://127.0.0.1:$PORT" OMMD_MODEL_READ_TIMEOUT_SECS=5 timeout 60 "$BIN" auto-mode critique </dev/null >"$W/n.out" 2>"$W/n.err"; rc=$?
  fi
  el=$(( $(now)-t0 )); msg=$(grep -m1 'timeout' "$W/n.err" | cut -c1-160)
  a2="$a2 [$mode rc=$rc ${el}s：$msg]"
  if [ $rc -eq 0 ] || [ $rc -eq 124 ] || [ $el -lt 4 ] || [ $el -gt 30 ] || ! grep -q 'read timeout' "$W/n.err"; then a2ok=0; cat "$W/n.out" "$W/n.err" | head -5; fi
done
kill "$SPID" 2>/dev/null; SPID=""; rm -f "$W/home/.ommd/settings.json"
[ $a2ok = 1 ] && ok 2 "假後端不回應，read_timeout=5s 後明確失敗：$a2" || ng 2 "預期 5s 後以 read timeout 錯誤結束：$a2"

# AC-1 模型回應超過 30 秒時，`ommd auto-mode critique` 能取得回饋
wait "$J1" "$J3"; read -r rc el <"$W/c.rc"; cb=$(wc -c <"$W/c.out")
if [ "$rc" -eq 0 ] && [ "$el" -gt 30 ] && grep -q 'D033-SLOW-REPLY' "$W/c.out" && ! grep -q 'failed' "$W/c.err"; then ok 1 "critique rc=0 耗時 ${el}s（stub 沉默 35 秒，未被切斷），取得回饋 D033-SLOW-REPLY（stdout ${cb} bytes）"
else ng 1 "critique rc=$rc 耗時 ${el}s stdout=${cb} bytes；stub：$(grep '^/slow' "$W/stub.log" 2>/dev/null | paste -sd'|')"; head -5 "$W/c.err"; fi

# AC-3 主對話串流超過 30 秒的回應不被切斷（-p --output-format stream-json 走串流 generate_with_events）
read -r rc el <"$W/s.rc"
grep '^{' "$W/s.out" >"$W/s.json"
nd=$(jq -r 'select(.type=="stream_event" and .event.type=="content_block_delta")|1' "$W/s.json" 2>/dev/null | wc -l)
res=$(jq -c 'select(.type=="result")|{subtype,is_error,out:.usage.output_tokens,chars:(.result|length)}' "$W/s.json" 2>/dev/null | tail -1)
if [ "$rc" -eq 0 ] && [ "$el" -gt 30 ] && [ "$nd" -ge 36 ] && jq -e 'select(.type=="result")|select(.subtype=="success" and .is_error==false and (.result|contains("D033-PART00") and contains("D033-PART35")))' "$W/s.json" >/dev/null 2>&1; then
  ok 3 "stream-json rc=0 耗時 ${el}s（>30s 未被切斷），content_block_delta ${nd} 個，首段到末段完整，result=$res"
else ng 3 "stream-json rc=$rc 耗時 ${el}s delta=${nd} result=$res；stub：$(grep '^/drip' "$W/stub.log" 2>/dev/null | paste -sd'|')"; head -5 "$W/s.err"; fi

# AC-4 cargo test 全通過，新增測試涵蓋 Scope 第 3 點：原始碼／CI 證據，未黑箱（見驗收檔）
skip 4 "原始碼證據，未黑箱：tests/d033_client_timeouts.rs（見驗收檔）"

exit $fail
