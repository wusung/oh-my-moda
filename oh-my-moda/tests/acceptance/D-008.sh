#!/usr/bin/env bash
# 驗收腳本 D-008（REQ：缺陷，無 REQ；依 /home/ubuntu/Workspace/oh-my-moda/oh-my-moda/docs/requirements/backlog.md D-008 列「驗收」＋handoff /home/ubuntu/Workspace/oh-my-moda/handoff/D-008-swe-20261864.md Acceptance Criteria）。用法：bash <本檔> <沙盒路徑> <執行檔名，例 ommd>
# 重驗版（rc.13 D-064 起未設模型不送請求）：模型請求只打 127.0.0.1 stub（OMMD_MODEL=qa-d008，/v1/models 回該 id），stub 記錄每個請求的 messages，
# 用以驗證 --resume 續接後的請求確實帶有前一輪歷史。HOME＝沙盒隔離 HOME（INCIDENT-claude-json-purge）。約 20 秒。
. "$(dirname "${BASH_SOURCE[0]}")/ommd_tmp.bash"   # ommd 的暫存目錄放在本次沙盒，結束時刪除
set -u; SB=${1:?沙盒}; BIN=${2:-ommd}; cd "$SB" || exit 2; fail=0
ok()   { echo "PASS $1 $2"; }
ng()   { echo "FAIL $1 $2"; fail=1; }
skip() { echo "SKIP $1 $2"; }
command -v jq >/dev/null || { echo "需要 jq"; exit 2; }
for v in $(env | sed -n 's/^\(\(OMMD\|MODA\|ANTHROPIC\|CLAUDE_CODE\)_[A-Za-z0-9_]*\)=.*/\1/p'); do unset "$v"; done
export OMMD_TRUST_WORKSPACE=1   # D-114：視同已信任測試資料夾，不出現信任對話框；沒有 D-114 的版本會忽略
export HOME="$SB/D-008-home"; mkdir -p "$HOME"
ROOT="$SB/acc-d008-$$"; mkdir -p "$ROOT/proj" || exit 2
export OMMD_API_KEY="d008-$(head -c12 /dev/urandom | od -An -tx1 | tr -d ' \n')"
export OMMD_MODEL=qa-d008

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
    def do_GET(self): self._json({"data": [{"id": "qa-d008", "type": "model", "display_name": "qa-d008"}], "has_more": False})
    def do_POST(self):
        req = json.loads(self.rfile.read(int(self.headers.get("content-length") or 0)) or b"{}")
        n[0] += 1
        with open(LOG, "a") as f: f.write(json.dumps({"path": self.path, "messages": req.get("messages")}) + "\n")
        model = req.get("model", "qa-d008"); txt = "D008-REPLY-%d" % n[0]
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
UUIDRE='[0-9a-f]\{8\}-[0-9a-f]\{4\}-[0-9a-f]\{4\}-[0-9a-f]\{4\}-[0-9a-f]\{12\}'
# 最後一個請求的 messages 是否含指定字串
lastreq_has() { tail -1 "$LOG" | jq -e --arg s "$1" '[.messages[]? | tostring | contains($s)] | any' >/dev/null 2>&1; }

# 1 --print 跑一輪後 `ommd session list` 可見該 session 並取得 id
before=$(timeout 30 "$BIN" session list </dev/null 2>&1 | grep -o "$UUIDRE" | sort -u)
pout=$(timeout 60 "$BIN" --print "D008-FIRST-PROMPT" </dev/null 2>&1); prc=$?
echo "  --print rc=$prc：$(grep -m1 'D008-REPLY' <<<"$pout")"
list=$(timeout 30 "$BIN" session list </dev/null 2>&1); lrc=$?
echo "  session list rc=$lrc："; printf '%s\n' "$list" | head -8 | sed 's/^/    | /'
ID=$(comm -13 <(printf '%s\n' "$before") <(grep -o "$UUIDRE" <<<"$list" | sort -u) | head -1)
SF=$(grep -rl -- "${ID:-__none__}" "$HOME" 2>/dev/null | head -1)
if [ $prc -eq 0 ] && [ $lrc -eq 0 ] && [ -n "$ID" ] && [ -n "$SF" ]; then
  ok 1 "--print 後 session list 新增一筆 id=$ID（行：$(grep -m1 "$ID" <<<"$list" | tr -s ' ' | cut -c1-140)）；session 檔 ${SF#$HOME/}"
else
  ng 1 "--print 後 session list 未見新 session（--print rc=$prc，list rc=$lrc，新 id=${ID:-無}，session 檔=${SF:-無}）"
fi

# 2 `ommd --resume <id>` 非互動續接成功
if [ -z "$ID" ]; then
  ng 2a "未取得 session id，--resume 無法執行"; ng 2b "同上"; ng 2c "同上"
else
  # 2a 上輪 ❌ 的原指令形態：--resume <id>，無 prompt、stdin 非終端（</dev/null）
  rout=$(timeout 60 "$BIN" --resume "$ID" </dev/null 2>&1); rrc=$?
  if [ $rrc -eq 0 ] && grep -q "$ID" <<<"$rout"; then ok 2a "--resume $ID </dev/null rc=0：$(grep -m1 "$ID" <<<"$rout" | cut -c1-120)"
  else ng 2a "--resume $ID </dev/null rc=$rrc"; printf '%s\n' "$rout" | head -8; fi
  # 2b --resume <id> --print "<prompt>"：續接後送出的請求須帶前一輪歷史（只驗內容存在；角色結構另印 INFO）
  n0=$(wc -l <"$LOG")
  bout=$(timeout 60 "$BIN" --resume "$ID" --print "D008-SECOND-PROMPT" </dev/null 2>&1); brc=$?
  if [ $brc -eq 0 ] && [ "$(wc -l <"$LOG")" -gt "$n0" ] && lastreq_has D008-FIRST-PROMPT && lastreq_has D008-REPLY-1 && lastreq_has D008-SECOND-PROMPT; then
    ok 2b "--resume $ID --print rc=0；請求內容帶前輪 prompt「D008-FIRST-PROMPT」＋前輪回覆「D008-REPLY-1」＋本輪 prompt（messages=$(tail -1 "$LOG" | jq '.messages|length')）；回覆 $(grep -m1 -o 'D008-REPLY-[0-9]*' <<<"$bout")"
  else
    ng 2b "--resume $ID --print rc=$brc；未帶前輪歷史（最後請求 messages：$(tail -1 "$LOG" | jq -c '[.messages[]?|tostring|.[0:60]]' 2>/dev/null | cut -c1-300)）"; printf '%s\n' "$bout" | head -8
  fi
  # 2c --resume <id> 無 prompt、stdin 管線送入 prompt
  n0=$(wc -l <"$LOG")
  cout=$(printf 'D008-THIRD-PIPED\n' | timeout 60 "$BIN" --resume "$ID" 2>&1); crc=$?
  if [ $crc -eq 0 ] && [ "$(wc -l <"$LOG")" -gt "$n0" ] && lastreq_has D008-FIRST-PROMPT && lastreq_has D008-SECOND-PROMPT && lastreq_has D008-THIRD-PIPED; then
    ok 2c "echo prompt | --resume $ID rc=0；請求帶前兩輪歷史＋管線 prompt（messages=$(tail -1 "$LOG" | jq '.messages|length')）；回覆 $(grep -m1 -o 'D008-REPLY-[0-9]*' <<<"$cout")"
  else
    ng 2c "管線 prompt | --resume $ID rc=$crc；請求未帶歷史或未送出"; printf '%s\n' "$cout" | head -8
  fi
fi

echo "INFO 最後請求 messages 角色序列：$(jq -c '[.messages[]?|.role+"×"+((.content|if type=="array" then length else 1 end)|tostring)]' <(tail -1 "$LOG") 2>/dev/null)（Claude Code 續接為 user/assistant 交替）"
exit $fail
