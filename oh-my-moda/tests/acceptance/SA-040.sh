#!/usr/bin/env bash
# 驗收腳本 SA-040（REQ-040 `--from-pr` 恢復語義；依 oh-my-moda/docs/requirements/sa/REQ-040-from-pr.md AC-040-01～03 與「恢復」語義一節）。
# 用法：bash <本檔> <沙盒路徑> <執行檔名，例 ommd>
# 比照 D-008.sh：模型請求只打 127.0.0.1 stub 並記錄 messages；HOME＝沙盒隔離 HOME；假金鑰。
# 判定重點：`--from-pr <PR>` 找到會話後，最後一個模型請求要帶前次對話（FIRST 標記）與本次提問；stdout 只有模型回覆。
. "$(dirname "${BASH_SOURCE[0]}")/ommd_tmp.bash"   # ommd 的暫存目錄放在本次沙盒，結束時刪除
set -u; SB=${1:?沙盒}; BIN=${2:-ommd}; cd "$SB" || exit 2; fail=0
ok()   { echo "PASS $1 $2"; }
ng()   { echo "FAIL $1 $2"; fail=1; }
command -v jq >/dev/null || { echo "需要 jq"; exit 2; }
for v in $(env | sed -n 's/^\(\(OMMD\|MODA\|ANTHROPIC\|CLAUDE_CODE\)_[A-Za-z0-9_]*\)=.*/\1/p'); do unset "$v"; done
export OMMD_TRUST_WORKSPACE=1   # D-114：視同已信任測試資料夾
export HOME="$SB/SA-040-home"; mkdir -p "$HOME"
ROOT="$SB/acc-sa040-$$"; mkdir -p "$ROOT/proj" || exit 2
export OMMD_API_KEY="sa040-$(head -c12 /dev/urandom | od -An -tx1 | tr -d ' \n')"
export OMMD_MODEL=qa-sa040
UUID="123e4567-e89b-12d3-a456-426655440040"

cat > "$ROOT/stub.py" <<'PY'
import json, sys, http.server
PORTF, LOG = sys.argv[1], sys.argv[2]
n = [0]
class H(http.server.BaseHTTPRequestHandler):
    def log_message(self, *a): pass
    def _json(self, obj):
        b = json.dumps(obj).encode()
        self.send_response(200); self.send_header("content-type", "application/json")
        self.send_header("content-length", str(len(b))); self.end_headers(); self.wfile.write(b)
    def do_GET(self): self._json({"data": [{"id": "qa-sa040", "type": "model", "display_name": "qa-sa040"}], "has_more": False})
    def do_POST(self):
        req = json.loads(self.rfile.read(int(self.headers.get("content-length") or 0)) or b"{}")
        n[0] += 1
        with open(LOG, "a") as f: f.write(json.dumps({"path": self.path, "messages": req.get("messages")}) + "\n")
        model = req.get("model", "qa-sa040"); txt = "SA040-REPLY-%d" % n[0]
        if not req.get("stream"):
            return self._json({"id": "msg_stub", "type": "message", "role": "assistant", "model": model,
                               "content": [{"type": "text", "text": txt}], "stop_reason": "end_turn", "stop_sequence": None,
                               "usage": {"input_tokens": 1, "output_tokens": 1}})
        self.send_response(200); self.send_header("content-type", "text/event-stream"); self.end_headers()
        for e, d in [("message_start", {"type": "message_start", "message": {"id": "msg_stub", "type": "message", "role": "assistant", "model": model, "content": [], "stop_reason": None, "stop_sequence": None, "usage": {"input_tokens": 1, "output_tokens": 0}}}),
                     ("content_block_start", {"type": "content_block_start", "index": 0, "content_block": {"type": "text", "text": ""}}),
                     ("content_block_delta", {"type": "content_block_delta", "index": 0, "delta": {"type": "text_delta", "text": txt}}),
                     ("content_block_stop", {"type": "content_block_stop", "index": 0}),
                     ("message_delta", {"type": "message_delta", "delta": {"stop_reason": "end_turn", "stop_sequence": None}, "usage": {"output_tokens": 1}}),
                     ("message_stop", {"type": "message_stop"})]:
            self.wfile.write(("event: %s\ndata: %s\n\n" % (e, json.dumps(d))).encode()); self.wfile.flush()
        self.close_connection = True
s = http.server.ThreadingHTTPServer(("127.0.0.1", 0), H); open(PORTF, "w").write(str(s.server_address[1])); s.serve_forever()
PY
LOG="$ROOT/req.log"; : > "$LOG"
timeout 300 python3 -I "$ROOT/stub.py" "$ROOT/port" "$LOG" & SP=$!
trap 'kill $SP 2>/dev/null' EXIT
for _ in $(seq 1 20); do [ -s "$ROOT/port" ] && break; sleep 0.3; done
export OMMD_BASE_URL="http://127.0.0.1:$(cat "$ROOT/port")"
cd "$ROOT/proj" || exit 2
echo "  stub=$OMMD_BASE_URL；HOME=$HOME；$(timeout 20 "$BIN" --version </dev/null 2>&1 | head -1)"

# 最後一個請求的 messages 是否含指定字串
lastreq_has() { tail -1 "$LOG" | jq -e --arg s "$1" '[.messages[]? | tostring | contains($s)] | any' >/dev/null 2>&1; }
reqs() { wc -l <"$LOG" | tr -d ' '; }

# 0 前置：以 --session-id＋--pr 123 建立並標記會話
t=$(timeout 60 "$BIN" --session-id "$UUID" --pr 123 -p "SA040-FIRST-PROMPT" </dev/null 2>&1); trc=$?
if [ $trc -ne 0 ]; then echo "  前置標記失敗 rc=$trc"; printf '%s\n' "$t" | head -5; echo "FAIL 0 前置標記失敗，後續不可判定"; exit 1; fi
echo "  前置：會話 $UUID 已標記 PR 123"

# AC-040-01：有效 PR 號 → 恢復並呼叫模型，最後請求含前次對話＋本次提問
n0=$(reqs)
out=$(timeout 60 "$BIN" --from-pr 123 -p "SA040-SECOND-PROMPT" </dev/null 2>"$ROOT/err1"); rc=$?
if [ $rc -eq 0 ] && [ "$(reqs)" -eq $((n0 + 1)) ] && lastreq_has SA040-FIRST-PROMPT && lastreq_has SA040-SECOND-PROMPT \
   && ! grep -q "Print output" <<<"$out" && grep -q "Session: $UUID (loaded)" "$ROOT/err1"; then
  ok AC-040-01 "--from-pr 123 -p rc=0；1 個模型請求，帶 FIRST＋SECOND；stdout=$(tr -d '\n' <<<"$out")"
else
  ng AC-040-01 "--from-pr 123 -p rc=$rc，新請求 $(( $(reqs) - n0 ))，最後請求未同時含 FIRST 與 SECOND；stdout=$(tr -d '\n' <<<"$out")；stderr=$(tr -d '\n' <"$ROOT/err1" | cut -c1-200)"
fi

# AC-040-03：PR URL 查詢 → 同一會話
n0=$(reqs)
out=$(timeout 60 "$BIN" --from-pr "https://github.com/foo/bar/pull/123" -p "SA040-THIRD-PROMPT" </dev/null 2>"$ROOT/err3"); rc=$?
if [ $rc -eq 0 ] && [ "$(reqs)" -eq $((n0 + 1)) ] && lastreq_has SA040-FIRST-PROMPT && lastreq_has SA040-THIRD-PROMPT; then
  ok AC-040-03 "--from-pr <PR_URL> -p rc=0；帶 FIRST＋THIRD，同一會話"
else
  ng AC-040-03 "--from-pr <PR_URL> -p rc=$rc；未恢復前次對話或未呼叫模型（stderr=$(tr -d '\n' <"$ROOT/err3" | cut -c1-200)）"
fi

# AC-040-02：找不到會話 → rc=1 且 0 個模型請求；格式錯誤 → rc=2
n0=$(reqs)
out=$(timeout 60 "$BIN" --from-pr 999 -p "x" </dev/null 2>&1); rc=$?
if [ $rc -eq 1 ] && grep -q "No session found for PR identifier" <<<"$out" && [ "$(reqs)" -eq "$n0" ]; then
  ok AC-040-02a "--from-pr 999 rc=1，訊息 No session found，0 個模型請求"
else
  ng AC-040-02a "--from-pr 999 rc=$rc（應為 1），模型請求新增 $(( $(reqs) - n0 ))（應為 0）；$(tr -d '\n' <<<"$out" | cut -c1-200)"
fi
out=$(timeout 60 "$BIN" --from-pr notapr -p "x" </dev/null 2>&1); rc=$?
if [ $rc -eq 2 ] && grep -q "invalid PR identifier" <<<"$out"; then
  ok AC-040-02b "--from-pr notapr rc=2，訊息 invalid PR identifier"
else
  ng AC-040-02b "--from-pr notapr rc=$rc（應為 2）；$(tr -d '\n' <<<"$out" | cut -c1-200)"
fi

exit $fail
