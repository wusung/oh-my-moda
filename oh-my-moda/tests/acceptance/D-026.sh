#!/usr/bin/env bash
# 驗收腳本 D-026（交接：/home/ubuntu/Workspace/oh-my-moda/handoff/D-026-qa-retest.md；AC 來源 handoff/D-026-merge-platform.md）。用法：bash <本檔> <沙盒路徑> <執行檔名，例 ommd>
# D-026：session 與工作樹 task 不符時拒絕復用（fail-closed），且不發模型請求。--session-id／--resume 不符 → exit 2；
# --continue 不符 → 視為沒有可續接的會話：exit 1＋'no recent session to continue'（PM 2026-12-20 06:26:20 裁決，見 docs/acceptance/D-026.md，與 Claude Code `claude -c` 一致）。
# #4 以沙盒內 fake Anthropic 端點（127.0.0.1 隨機埠）計算模型請求次數；HOME、OMMD_SESSIONS_DIR 都在沙盒內，不讀寫 ~/.ommd、~/.moda。
. "$(dirname "${BASH_SOURCE[0]}")/ommd_tmp.bash"   # ommd 的暫存目錄放在本次沙盒，結束時刪除
set -u; SB=${1:?沙盒}; BIN=${2:-ommd}; cd "$SB" || exit 2; fail=0
ok()   { echo "PASS $1 $2"; }
ng()   { echo "FAIL $1 $2"; fail=1; }
skip() { echo "SKIP $1 $2"; }

# 1／2／3：本地編譯由 cargo-gate 攔截；#1/#2 證據為 rc.4 CI run 50540180476 build-test job，#3 為 git show f69d92fff（見 docs/acceptance/D-026.md）。
skip 1 "cargo check --workspace --tests：沙盒不放行本地編譯，證據為 CI run 50540180476 build-test（見驗收檔）"
skip 2 "cargo test --workspace --no-fail-fast：沙盒不放行本地編譯，證據為 CI run 50540180476 build-test（見驗收檔）"
skip 3 "commit 訊息含 D-026 與 Co-Authored-By 結尾：證據為 git show -s f69d92fff（見驗收檔）"

# ---------- 4：fail-closed 黑箱 ----------
W="$SB/.d026-accept"; rm -rf "$W"; mkdir -p "$W/home" "$W/sessions" "$W/SA-001-swe-ommd" "$W/SA-204-swe-ommd"
W=$(cd "$W" && pwd -P); cd "$W" || exit 2
OK_DIR="$W/SA-001-swe-ommd"; BAD_DIR="$W/SA-204-swe-ommd"; SESS="$W/sessions"

cat > fake.py <<'PY'
import json, os, uuid
from http.server import BaseHTTPRequestHandler, ThreadingHTTPServer
PORT = int(os.environ["PORT"]); LOG = os.environ["LOG_FILE"]
class H(BaseHTTPRequestHandler):
    def log_message(self, *a): pass
    def send_json(self, st, obj):
        b = json.dumps(obj).encode(); self.send_response(st)
        self.send_header("content-type", "application/json"); self.send_header("content-length", str(len(b))); self.end_headers(); self.wfile.write(b)
    def do_GET(self): self.send_json(200, {"data": [{"id": "fake-model", "type": "model"}]})
    do_PATCH = do_GET
    def do_POST(self):
        n = int(self.headers.get("content-length") or 0); raw = self.rfile.read(n) if n else b""
        try: body = json.loads(raw)
        except Exception: body = {}
        with open(LOG, "a", encoding="utf-8") as f: f.write(json.dumps({"path": self.path}) + "\n")
        msg = {"id": "msg_" + uuid.uuid4().hex[:12], "type": "message", "role": "assistant", "model": body.get("model", "fake-model"),
               "content": [{"type": "text", "text": "D026_FAKE_OK"}], "stop_reason": "end_turn", "stop_sequence": None,
               "usage": {"input_tokens": 10, "output_tokens": 5}}
        if not body.get("stream"): return self.send_json(200, msg)
        self.send_response(200); self.send_header("content-type", "text/event-stream"); self.end_headers()
        ev = lambda t, d: self.wfile.write(f"event: {t}\ndata: {json.dumps(d)}\n\n".encode())
        ev("message_start", {"type": "message_start", "message": {**msg, "content": [], "stop_reason": None}})
        ev("content_block_start", {"type": "content_block_start", "index": 0, "content_block": {"type": "text", "text": ""}})
        ev("content_block_delta", {"type": "content_block_delta", "index": 0, "delta": {"type": "text_delta", "text": "D026_FAKE_OK"}})
        ev("content_block_stop", {"type": "content_block_stop", "index": 0})
        ev("message_delta", {"type": "message_delta", "delta": {"stop_reason": "end_turn", "stop_sequence": None}, "usage": {"output_tokens": 5}})
        ev("message_stop", {"type": "message_stop"})
ThreadingHTTPServer(("127.0.0.1", PORT), H).serve_forever()
PY
PORT=$(python3 -I -c 'import socket;s=socket.socket();s.bind(("127.0.0.1",0));print(s.getsockname()[1])')
LOG="$W/fake.jsonl"; : > "$LOG"
PORT=$PORT LOG_FILE="$LOG" timeout 180 python3 -I fake.py >/dev/null 2>&1 </dev/null &
FAKE=$!; trap 'kill $FAKE 2>/dev/null' EXIT
for i in $(seq 1 40); do curl -sf "http://127.0.0.1:$PORT/v1/models" >/dev/null && break; sleep 0.25; done

export HOME="$W/home" OMMD_SESSIONS_DIR="$SESS" OMMD_BASE_URL="http://127.0.0.1:$PORT" OMMD_AUTH_TOKEN=dummy OMMD_MODEL=fake-model
unset OMMD_SETTINGS_FILE OMD_SETTINGS_FILE OMMD_MANAGED_SETTINGS_FILE OMMD_API_KEY MODA_API_KEY

# 種子會話（格式同 SA-101.sh）：task 一律 SA-001-swe-ommd
#   SID_A：cwd=SA-001 目錄（--session-id 不符組從 SA-204 目錄取用；對照組從 SA-001 目錄取用）
#   SID_B：cwd=SA-204 目錄（--continue 不符組：cwd 相同但 task 不同）
SID_A=02600000-0000-4000-8000-00000000000a; SID_B=02600000-0000-4000-8000-00000000000b
seed() {  # seed <id> <cwd>
  local ts=$(( $(date +%s) - 60 ))
  printf '{"id":"%s","created_unix":%d,"last_used_unix":%d,"runs":1,"pr":null,"name":null,"cwd":"%s","task":"SA-001-swe-ommd"}\n' "$1" "$ts" "$ts" "$2" > "$SESS/$1.json"
  printf '{"type":"user","text":"seed"}\n{"type":"assistant","text":"seed ok"}\n' > "$SESS/$1.messages.jsonl"
}
reseed() { rm -f "$SESS"/*; seed $SID_A "$OK_DIR"; seed $SID_B "$BAD_DIR"; }
# run <label> <dir> <args…>：記錄 rc、stdout、stderr、該次模型請求數
run() {
  local lab=$1 dir=$2; shift 2; local n0; n0=$(wc -l < "$LOG")
  ( cd "$dir" && timeout 60 "$BIN" "$@" </dev/null >"$W/$lab.out" 2>"$W/$lab.err" ); echo $? > "$W/$lab.rc"
  echo $(( $(wc -l < "$LOG") - n0 )) > "$W/$lab.req"
}
show() { echo "  [$1] rc=$(cat "$W/$1.rc") 模型請求=$(cat "$W/$1.req") stderr=$(head -c 300 "$W/$1.err" | tr '\n' ' ') stdout=$(head -c 120 "$W/$1.out" | tr '\n' ' ')"; }

reseed; shaA=$(sha256sum "$SESS/$SID_A.json" | awk '{print $1}')
run bad_sid  "$BAD_DIR" --session-id $SID_A -p hi; show bad_sid
shaA2=$(sha256sum "$SESS/$SID_A.json" | awk '{print $1}')
reseed; run bad_cont "$BAD_DIR" --continue -p hi; show bad_cont
reseed; run ok_sid   "$OK_DIR"  --session-id $SID_A -p hi; show ok_sid
reseed; run ok_cont  "$OK_DIR"  --continue -p hi; show ok_cont

mismatch_err() { grep -q 'Error' "$W/$1.err" && grep -q 'does not match current worktree task' "$W/$1.err"; }
# 4a：--session-id 不符 → exit 2、stderr 含 Error（task 不符訊息）、0 次模型請求
if [ "$(cat "$W/bad_sid.rc")" = 2 ] && mismatch_err bad_sid && [ "$(cat "$W/bad_sid.req")" = 0 ]; then
  ok 4a "--session-id 於 SA-204 目錄取用 task=SA-001 會話 → exit 2、Error task 不符、0 次模型請求"
else ng 4a "--session-id 不符組不符預期（rc=$(cat "$W/bad_sid.rc") 請求=$(cat "$W/bad_sid.req")）"; fi
# 觀察（非 AC，不計 PASS/FAIL）：被拒絕的會話檔是否被改寫（load_or_create 先記 runs／last_used 再做 task 檢查）
echo "  [觀察] --session-id 不符被拒後，會話檔 $([ "$shaA" = "$shaA2" ] && echo 未改寫 || echo "已改寫（runs／last_used_unix 被更新）")"
# 4b：--continue 不符 → most_recent_for_cwd 先濾掉 task 不符會話 → exit 1、stderr 含 no recent session、0 次模型請求
#     （PM 2026-12-20 06:26:20 裁決：exit 2 只適用 --session-id／--resume；--continue 以 exit 1 回報沒有可續接的會話）
if [ "$(cat "$W/bad_cont.rc")" = 1 ] && grep -q 'no recent session' "$W/bad_cont.err" && [ "$(cat "$W/bad_cont.req")" = 0 ]; then
  ok 4b "--continue 於 SA-204 目錄（會話 task=SA-001）→ exit 1、no recent session to continue、0 次模型請求"
else ng 4b "--continue 不符組不符預期（預期 exit 1＋no recent session＋0 次請求；實際 rc=$(cat "$W/bad_cont.rc") 請求=$(cat "$W/bad_cont.req") stderr=$(head -c 200 "$W/bad_cont.err" | tr '\n' ' ')）"; fi
# 4c：對照組（SA-001 目錄）兩條指令正常進入：rc≠2、無 task 不符訊息、有模型請求並取得假端點回覆
okc=1
for l in ok_sid ok_cont; do
  if [ "$(cat "$W/$l.rc")" != 2 ] && ! mismatch_err $l && [ "$(cat "$W/$l.req")" -ge 1 ] && grep -q D026_FAKE_OK "$W/$l.out"; then :; else okc=0; fi
done
if [ $okc = 1 ]; then ok 4c "對照組 SA-001 目錄：--session-id 與 --continue 皆正常續接並取得模型回覆（rc=$(cat "$W/ok_sid.rc")/$(cat "$W/ok_cont.rc")）"
else ng 4c "對照組未正常進入（ok_sid rc=$(cat "$W/ok_sid.rc") 請求=$(cat "$W/ok_sid.req")；ok_cont rc=$(cat "$W/ok_cont.rc") 請求=$(cat "$W/ok_cont.req")）"; fi

cd "$SB"; rm -rf "$W"
exit $fail
