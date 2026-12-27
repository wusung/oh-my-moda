#!/usr/bin/env bash
# 驗收腳本 SA-042（REQ：/home/ubuntu/Workspace/oh-my-moda/oh-my-moda/docs/requirements/sa/REQ-042-session-id.md，AC-042-01～03；部署 ommd @ bdb058347）。
# 用法：bash <本檔> <沙盒路徑> <執行檔名，例 ommd>
# 做法：本地 127.0.0.1 Messages API stub（隨機假金鑰 OMMD_AUTH_TOKEN，OMMD_MODEL=moda）；第一輪回 STUB-DONE；SESSIONS_DIR 放在沙盒內；HOME＝沙盒假 HOME。約 10～20 秒。
set -u; SB=${1:?沙盒}; BIN=${2:-ommd}; cd "$SB" || exit 2; fail=0
ok()   { echo "PASS $1 $2"; }
ng()   { echo "FAIL $1 $2"; fail=1; }
skip() { echo "SKIP $1 $2"; }
command -v jq >/dev/null || { echo "需要 jq"; exit 2; }
for v in $(env | sed -n 's/^\(\(OMMD\|MODA\|ANTHROPIC\|CLAUDE_CODE\)_[A-Za-z0-9_]*\)=.*/\1/p'); do unset "$v"; done
export HOME="$SB/SA-042-home"; mkdir -p "$HOME"
ROOT="$SB/acc-sa042-$$"; mkdir -p "$ROOT" || exit 2
export OMMD_SESSIONS_DIR="$ROOT/sessions"; mkdir -p "$ROOT/sessions"
export OMMD_AUTH_TOKEN="sa042-$(head -c12 /dev/urandom | od -An -tx1 | tr -d ' \n')"
export OMMD_MODEL="moda"

cat > "$ROOT/stub.py" <<'PY'
import json, sys, http.server
PORTF, LOG = sys.argv[1], sys.argv[2]
class H(http.server.BaseHTTPRequestHandler):
    def log_message(self, *a): pass
    def _json(self, obj):
        b = json.dumps(obj).encode()
        self.send_response(200); self.send_header("content-type", "application/json")
        self.send_header("content-length", str(len(b))); self.end_headers(); self.wfile.write(b)
    def do_GET(self): self._json({"data": [{"id": "moda", "type": "model", "display_name": "moda"}], "has_more": False})
    def do_POST(self):
        self.rfile.read(int(self.headers.get("content-length") or 0))
        with open(LOG, "a") as f: f.write(json.dumps({"path": self.path}) + "\n")
        self._json({"id": "msg_stub", "type": "message", "role": "assistant", "model": "moda",
                    "content": [{"type": "text", "text": "STUB-DONE"}],
                    "stop_reason": "end_turn", "stop_sequence": None, "usage": {"input_tokens": 1, "output_tokens": 1}})
s = http.server.ThreadingHTTPServer(("127.0.0.1", 0), H); open(PORTF, "w").write(str(s.server_address[1])); s.serve_forever()
PY

timeout 300 python3 -I "$ROOT/stub.py" "$ROOT/port" "$ROOT/req.log" & SP=$!
trap 'kill $SP 2>/dev/null' EXIT
for _ in $(seq 1 20); do [ -s "$ROOT/port" ] && break; sleep 0.3; done
export OMMD_BASE_URL="http://127.0.0.1:$(cat "$ROOT/port")"
echo "  stub=$OMMD_BASE_URL；HOME=$HOME；SESSIONS_DIR=$OMMD_SESSIONS_DIR；$(timeout 20 "$BIN" --version </dev/null 2>&1 | head -1)"

UUID1="11111111-1111-1111-1111-111111111111"
UUID2="22222222-2222-2222-2222-222222222222"

# ===== AC-042-01：現有會話 → (loaded)，輸出測試結果 =====
rm -f "$ROOT/sessions/$UUID1.json"
timeout 30 "$BIN" --session-id "$UUID1" --print "first" </dev/null >"$ROOT/a1.out" 2>"$ROOT/a1.err"; RC1=$?
timeout 30 "$BIN" --session-id "$UUID1" --print "test" </dev/null >"$ROOT/a2.out" 2>"$ROOT/a2.err"; RC2=$?
if [ $RC1 = 0 ] && grep -q '(created)' "$ROOT/a1.err" && [ $RC2 = 0 ] && grep -q '(loaded)' "$ROOT/a2.err" && grep -q 'STUB-DONE' "$ROOT/a2.out" && [ -e "$ROOT/sessions/$UUID1.json" ]; then
  ok AC-042-01 "現有會話：第 1 次 (created) rc=$RC1、第 2 次 (loaded) rc=$RC2、stdout 含 STUB-DONE、session 檔已建立"
else
  ng AC-042-01 "現有會話：rc1=$RC1 err1=$(head -c120 "$ROOT/a1.err")；rc2=$RC2 err2=$(head -c120 "$ROOT/a2.err") stdout2=$(head -c120 "$ROOT/a2.out")"
fi

# ===== AC-042-02：不存在的有效 UUID → (created)，建立新會話 =====
rm -f "$ROOT/sessions/$UUID2.json"
timeout 30 "$BIN" --session-id "$UUID2" --print "hello" </dev/null >"$ROOT/b.out" 2>"$ROOT/b.err"; RC=$?
if [ $RC = 0 ] && grep -q '(created)' "$ROOT/b.err" && grep -q 'STUB-DONE' "$ROOT/b.out" && [ -e "$ROOT/sessions/$UUID2.json" ]; then
  ok AC-042-02 "不存在的有效 UUID：(created) rc=$RC、stdout 含 STUB-DONE、session 檔已建立"
else
  ng AC-042-02 "不存在的有效 UUID：rc=$RC err=$(head -c120 "$ROOT/b.err") stdout=$(head -c120 "$ROOT/b.out")"
fi

# ===== AC-042-03：非 UUID 格式 → 驗證錯誤，exit 2，不建立 session 檔 =====
rm -f "$ROOT/sessions/not-a-uuid.json"
timeout 30 "$BIN" --session-id "not-a-uuid" --print "test" </dev/null >"$ROOT/c.out" 2>"$ROOT/c.err"; RC=$?
if [ $RC = 2 ] && grep -qi 'UUID' "$ROOT/c.err" && [ ! -e "$ROOT/sessions/not-a-uuid.json" ] && [ -z "$(ls -A "$ROOT/sessions" 2>/dev/null | grep 'not-a-uuid')" ]; then
  ok AC-042-03 "非 UUID 格式：rc=$RC、stderr 含 UUID、未建立 session 檔：$(head -c160 "$ROOT/c.err")"
else
  ng AC-042-03 "非 UUID 格式：rc=$RC err=$(head -c160 "$ROOT/c.err")；sessions 目錄內容：$(ls "$ROOT/sessions" 2>/dev/null | tr '\n' ' ')"
fi

echo "  產物：$ROOT"
exit $fail
