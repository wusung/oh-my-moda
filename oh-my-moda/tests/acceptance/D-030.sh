#!/usr/bin/env bash
# 驗收腳本 D-030（REQ：/home/ubuntu/Workspace/oh-my-moda/handoff/D-030-swe-20261861.md；Source=defect，無 REQ）。用法：bash <本檔> <沙盒路徑> <執行檔名，例 ommd>
# 缺陷：swe-ommd session 記錄的 task 與實際派工 task 不符。修正（PR #404）：ommd 新增 --task <TASK_ID>，
# --session-id 新建／載入時以 --task 綁定 session task，並 fail-closed 驗證與 cwd 推導的 task 一致（不一致 exit 2）。
. "$(dirname "${BASH_SOURCE[0]}")/ommd_tmp.bash"   # ommd 的暫存目錄放在本次沙盒，結束時刪除
set -u; SB=${1:?沙盒}; BIN=${2:-ommd}; cd "$SB" || exit 2; fail=0
ok()   { echo "PASS $1 $2"; }
ng()   { echo "FAIL $1 $2"; fail=1; }
skip() { echo "SKIP $1 $2"; }

# RC1-v0.9.0-accept 共同規則：清掉繼承的 OMMD_*/MODA_*/ANTHROPIC_*/CLAUDE_CODE_*，只留下面明確設定者
for v in $(env | sed -n 's/^\(\(OMMD\|MODA\|ANTHROPIC\|CLAUDE_CODE\)_[A-Za-z0-9_]*\)=.*/\1/p'); do unset "$v"; done
# 隔離 HOME（INCIDENT-claude-json-purge）：所有 ~/$HOME 路徑落在沙盒，不碰真實 ~/.claude*、~/.moda、~/.ommd
export HOME="$SB/D-030-home"; mkdir -p "$HOME"
# 本 Task 專屬子目錄；session 檔以 OMMD_SESSIONS_DIR 導向此處
W="$SB/qa-D-030.$$"; mkdir -p "$W/sessions" \
  "$W/wt/D-9301-qa-alpha/oh-my-moda" "$W/wt/D-9302-qa-beta/oh-my-moda"
export OMMD_SESSIONS_DIR="$W/sessions"
# 模型請求一律送 127.0.0.1 stub（隨機假金鑰；stub 記錄 method/path 到 $W/req.log），OMMD_MODEL＝stub 清單內 id
export OMMD_API_KEY="d030-$(head -c12 /dev/urandom | od -An -tx1 | tr -d ' \n')" OMMD_MODEL=moda
cat > "$W/stub.py" <<'PY'
import json, sys, http.server
PORTF, LOG = sys.argv[1], sys.argv[2]
class H(http.server.BaseHTTPRequestHandler):
    def log_message(self, *a): pass
    def _log(self): open(LOG, "a").write("%s %s\n" % (self.command, self.path))
    def _json(self, obj):
        b = json.dumps(obj).encode()
        self.send_response(200); self.send_header("content-type", "application/json")
        self.send_header("content-length", str(len(b))); self.end_headers(); self.wfile.write(b)
    def do_GET(self): self._log(); self._json({"data": [{"id": "moda", "type": "model", "display_name": "moda"}], "has_more": False})
    def do_POST(self):
        self._log(); req = json.loads(self.rfile.read(int(self.headers.get("content-length") or 0)) or b"{}")
        model = req.get("model", "moda")
        if not req.get("stream"):
            return self._json({"id": "msg_stub", "type": "message", "role": "assistant", "model": model, "content": [{"type": "text", "text": "OK"}],
                               "stop_reason": "end_turn", "stop_sequence": None, "usage": {"input_tokens": 1, "output_tokens": 1}})
        self.send_response(200); self.send_header("content-type", "text/event-stream"); self.end_headers()
        for e, d in [("message_start", {"type": "message_start", "message": {"id": "msg_stub", "type": "message", "role": "assistant", "model": model, "content": [], "stop_reason": None, "stop_sequence": None, "usage": {"input_tokens": 1, "output_tokens": 0}}}),
                     ("content_block_start", {"type": "content_block_start", "index": 0, "content_block": {"type": "text", "text": ""}}),
                     ("content_block_delta", {"type": "content_block_delta", "index": 0, "delta": {"type": "text_delta", "text": "OK"}}),
                     ("content_block_stop", {"type": "content_block_stop", "index": 0}),
                     ("message_delta", {"type": "message_delta", "delta": {"stop_reason": "end_turn", "stop_sequence": None}, "usage": {"output_tokens": 1}}),
                     ("message_stop", {"type": "message_stop"})]:
            self.wfile.write(("event: %s\ndata: %s\n\n" % (e, json.dumps(d))).encode()); self.wfile.flush()
        self.close_connection = True
s = http.server.ThreadingHTTPServer(("127.0.0.1", 0), H); open(PORTF, "w").write(str(s.server_address[1])); s.serve_forever()
PY
timeout 300 python3 -I "$W/stub.py" "$W/port" "$W/req.log" & SP=$!
trap 'kill $SP 2>/dev/null; rm -rf "$W"' EXIT
for _ in $(seq 1 20); do [ -s "$W/port" ] && break; sleep 0.3; done
[ -s "$W/port" ] || { echo "stub 未啟動"; exit 2; }
export OMMD_BASE_URL="http://127.0.0.1:$(cat "$W/port")"
echo "  stub=$OMMD_BASE_URL；HOME=$HOME；OMMD_MODEL=$OMMD_MODEL"
A="$W/wt/D-9301-qa-alpha/oh-my-moda"; B="$W/wt/D-9302-qa-beta/oh-my-moda"
uuid() { python3 -I -c 'import uuid; print(uuid.uuid4())'; }
rec_task() { python3 -I -c 'import json,sys; print(json.load(open(sys.argv[1])).get("task"))' "$OMMD_SESSIONS_DIR/$1.json" 2>/dev/null; }
run_in() { local d=$1; shift; ( cd "$d" && timeout 60 "$BIN" "$@" </dev/null 2>&1 | head -200; exit "${PIPESTATUS[0]}" ); }

# 1 ommd 提供 --task <TASK_ID> 參數（swe-ommd 啟動／重載／確保腳本以此傳入指派 Task ID）
out=$(timeout 60 "$BIN" --help </dev/null 2>&1 | head -200)
grep -q -- '--task' <<<"$out" && ok 1 "--help 列出 --task" || ng 1 "--help 未列出 --task（$(grep -c . <<<"$out") 行說明中無 --task）"

# 2 新建 session：cwd 位於 D-9301-qa-alpha worktree、--task D-9301-qa-alpha → session 記錄 task＝指派 Task ID、cwd 指向該 worktree
S1=$(uuid)
out=$(run_in "$A" --session-id "$S1" --task D-9301-qa-alpha -p "Reply with exactly: OK"); rc=$?
t=$(rec_task "$S1")
cwdrec=$(python3 -I -c 'import json,sys; print(json.load(open(sys.argv[1])).get("cwd"))' "$OMMD_SESSIONS_DIR/$S1.json" 2>/dev/null)
if [ "$t" = "D-9301-qa-alpha" ] && [ "$cwdrec" = "$A" ] && grep -q "Session: $S1 (created)" <<<"$out"; then
  ok 2 "新建 session 記錄 task=D-9301-qa-alpha、cwd=該 worktree（rc=$rc）"
else
  ng 2 "新建 session 綁定不符：rc=$rc task=[$t] cwd=[$cwdrec]"; echo "$out" | head -8
fi

# 3 --task 與 cwd 推導的 task 不一致 → fail-closed 拒絕（exit 2），不得以錯誤 task 執行
S2=$(uuid)
out=$(run_in "$A" --session-id "$S2" --task D-9302-qa-beta -p "Reply with exactly: OK"); rc=$?
if [ "$rc" = 2 ] && grep -q 'does not match current worktree task' <<<"$out"; then
  ok 3 "--task D-9302-qa-beta 於 D-9301-qa-alpha worktree 被拒（exit 2，does not match）"
else
  ng 3 "task/cwd 不一致未被 fail-closed 拒絕：rc=$rc"; echo "$out" | head -8
fi

# 4 重載（同 session id＋同 --task，模擬 swe-ommd-reload/ensure）→ loaded，task 維持指派值
if [ -f "$OMMD_SESSIONS_DIR/$S1.json" ]; then
  out=$(run_in "$A" --session-id "$S1" --task D-9301-qa-alpha -p "Reply with exactly: OK"); rc=$?
  t=$(rec_task "$S1")
  if [ "$t" = "D-9301-qa-alpha" ] && grep -q "Session: $S1 (loaded)" <<<"$out"; then
    ok 4 "重載 session 為 loaded，task 維持 D-9301-qa-alpha（rc=$rc）"
  else
    ng 4 "重載後 task=[$t] rc=$rc"; echo "$out" | head -8
  fi
else
  ng 4 "前置：#2 未產生 session 記錄，無法驗證重載"
fi

# 5 跨 worktree 復用：task=D-9301-qa-alpha 的 session 於 D-9302-qa-beta worktree 以 --task D-9302-qa-beta 載入 → 拒絕（exit 2），記錄 task 不被改寫
if [ -f "$OMMD_SESSIONS_DIR/$S1.json" ]; then
  out=$(run_in "$B" --session-id "$S1" --task D-9301-qa-alpha -p "Reply with exactly: OK"); rc=$?
  t=$(rec_task "$S1")
  if [ "$rc" = 2 ] && grep -q 'does not match current worktree task' <<<"$out" && [ "$t" = "D-9301-qa-alpha" ]; then
    ok 5 "session(task=alpha) 於 beta worktree 被拒（exit 2），記錄 task 仍為 alpha"
  else
    ng 5 "跨 worktree 復用未被拒或記錄被改寫：rc=$rc task=[$t]"; echo "$out" | head -8
  fi
else
  ng 5 "前置：#2 未產生 session 記錄，無法驗證跨 worktree 拒絕"
fi

# 6 swe-ommd-start/reload/ensure 腳本傳入 --task（非 ommd 行為，原始碼證據見驗收檔）
skip 6 "原始碼證據，未黑箱：rg -n -- \"--task\" scripts/swe-ommd-{start,reload,ensure}.sh"
# 7 cargo check / cargo test 通過（CI 判定，非 qa 黑箱範圍）
skip 7 "CI 判定，未黑箱"
echo "  stub 請求紀錄（method path）：$(sort "$W/req.log" 2>/dev/null | uniq -c | tr '\n' ';')"
exit $fail
