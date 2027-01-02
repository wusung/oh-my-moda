#!/usr/bin/env bash
# 驗收腳本 D-048（串流中 API 錯誤不得被吞、回合不得以空回應 success 結束）。用法：bash <本檔> <沙盒路徑> <執行檔名，例 ommd>
# 依據：docs/requirements/backlog.md D-048 列（修法 1～4）；handoff/D-048-swe-20261914.md lead 指引 1～6；handoff/RC8-accept-qa.md 第 3 項。
# 127.0.0.1 stub（Anthropic Messages API）。情境 mode：
#   midstream  ：SSE 送 message_start＋部分文字後送 {"type":"error","error":{"type":<etype>,...}} 並斷線（非串流請求：HTTP 200 回 error 本體）
#   early      ：SSE 送 message_start 後、任何內容前送 error（可重試）；前 fail 次請求失敗，之後正常
#   truncate   ：SSE 送部分文字後直接斷線（無 message_delta／message_stop）
#   empty      ：完整串流但無任何內容區塊（end_turn）
#   normal     ：正常回 STUB-NORMAL-OK
# 每個請求 body 存檔（含 stream 欄位），用來算請求次數（驗重試）。金鑰隨機；HOME＝沙盒假 HOME。
. "$(dirname "${BASH_SOURCE[0]}")/ommd_tmp.bash"   # ommd 的暫存目錄放在本次沙盒，結束時刪除
set -u; SB=${1:?沙盒}; BIN=${2:-ommd}; cd "$SB" || exit 2; fail=0
for v in $(env | sed -n 's/^\(\(OMMD\|MODA\|ANTHROPIC\)_[A-Za-z0-9_]*\)=.*/\1/p'); do unset "$v"; done
export OMMD_MODEL=moda   # D-064 起未設模型不送請求；值＝stub /v1/models 回的 id
ok()   { echo "PASS $1 $2"; }
ng()   { echo "FAIL $1 $2"; fail=1; }

ROOT="$SB/acc-d048"; rm -rf "$ROOT"; mkdir -p "$ROOT/home/.claude" "$ROOT/proj" "$ROOT/out" "$ROOT/req" || exit 2
export HOME="$ROOT/home"; cd "$ROOT/proj" || exit 2
# D-390：API 錯誤的 subtype 改為 success。部署版含該 commit 才要求新值，之前的版本新舊都接受（is_error、結束碼照查）。
BUILD=$(OMMD_BASE_URL=http://127.0.0.1:1 timeout 60 "$BIN" doctor </dev/null 2>&1 | head -200 | sed -n 's/^Commit: \([0-9a-f]\{12,\}\).*/\1/p' | head -1)
if [ -n "$BUILD" ] && git -C /home/ubuntu/Workspace/oh-my-moda/oh-my-moda merge-base --is-ancestor 1bb91b53e "$BUILD" 2>/dev/null; then export D390_SUBTYPES='success'; else export D390_SUBTYPES='success|error_during_execution'; fi
echo "INFO 部署版 commit=${BUILD:-未知}；API 錯誤接受的 subtype：$D390_SUBTYPES"
export OMMD_API_KEY="d048-$(head -c12 /dev/urandom | od -An -tx1 | tr -d ' \n')"
echo '{}' > "$HOME/.claude/settings.json"; SCEN="$ROOT/scenario.json"; OUT="$ROOT/out"

cat > "$ROOT/stub.py" <<'PY'
import json, os, sys, http.server
PORTF, SCEN, REQD = sys.argv[1], sys.argv[2], sys.argv[3]
class H(http.server.BaseHTTPRequestHandler):
    def log_message(self, *a): pass
    def _json(self, code, obj):
        b = json.dumps(obj).encode()
        self.send_response(code); self.send_header("content-type", "application/json")
        self.send_header("content-length", str(len(b))); self.end_headers(); self.wfile.write(b)
    def do_GET(self):
        self._json(200, {"data": [{"id": "moda", "type": "model", "display_name": "moda"}], "has_more": False})
    def ev(self, e, d):
        self.wfile.write(("event: %s\ndata: %s\n\n" % (e, json.dumps(d))).encode()); self.wfile.flush()
    def do_POST(self):
        body = self.rfile.read(int(self.headers.get("content-length") or 0))
        n = len(os.listdir(REQD)) + 1
        with open(os.path.join(REQD, "%03d.json" % n), "wb") as f: f.write(body)
        try: req = json.loads(body or b"{}")
        except Exception: req = {}
        model = req.get("model", "moda"); sc = json.load(open(SCEN)); mode = sc.get("mode", "normal")
        if mode == "early" and n > sc.get("fail", 99): mode = "normal"
        err = {"type": "error", "error": {"type": sc.get("etype", "overloaded_error"), "message": sc.get("emsg", "Overloaded")}}
        stream = bool(req.get("stream"))
        if not stream:
            if mode in ("midstream", "early"): return self._json(200, err)
            if mode == "truncate":
                self.send_response(200); self.send_header("content-type", "application/json"); self.send_header("content-length", "500"); self.end_headers()
                self.wfile.write(b'{"id":"msg_stub","type":"message","content":[{"type":"text","text":"PART'); self.wfile.flush(); self.close_connection = True; return
            content = [] if mode == "empty" else [{"type": "text", "text": "STUB-NORMAL-OK"}]
            return self._json(200, {"id": "msg_stub", "type": "message", "role": "assistant", "model": model, "content": content,
                                    "stop_reason": "end_turn", "stop_sequence": None, "usage": {"input_tokens": 1, "output_tokens": 1}})
        self.send_response(200); self.send_header("content-type", "text/event-stream"); self.end_headers()
        self.close_connection = True
        self.ev("message_start", {"type": "message_start", "message": {"id": "msg_stub", "type": "message", "role": "assistant", "model": model, "content": [], "stop_reason": None, "stop_sequence": None, "usage": {"input_tokens": 1, "output_tokens": 0}}})
        if mode == "early": self.ev("error", err); return
        if mode != "empty":
            self.ev("content_block_start", {"type": "content_block_start", "index": 0, "content_block": {"type": "text", "text": ""}})
            self.ev("content_block_delta", {"type": "content_block_delta", "index": 0, "delta": {"type": "text_delta", "text": "PARTIAL-D048 " if mode != "normal" else "STUB-NORMAL-OK"}})
        if mode == "midstream": self.ev("error", err); return
        if mode == "truncate": return
        if mode != "empty": self.ev("content_block_stop", {"type": "content_block_stop", "index": 0})
        self.ev("message_delta", {"type": "message_delta", "delta": {"stop_reason": "end_turn", "stop_sequence": None}, "usage": {"output_tokens": 1}})
        self.ev("message_stop", {"type": "message_stop"})
s = http.server.ThreadingHTTPServer(("127.0.0.1", 0), H)
open(PORTF, "w").write(str(s.server_address[1])); s.serve_forever()
PY
echo '{}' > "$SCEN"
timeout 900 python3 -I "$ROOT/stub.py" "$ROOT/port" "$SCEN" "$ROOT/req" & SP=$!
trap 'kill $SP 2>/dev/null' EXIT
for _ in $(seq 1 20); do [ -s "$ROOT/port" ] && break; sleep 0.3; done
export OMMD_BASE_URL="http://127.0.0.1:$(cat "$ROOT/port")"
echo "  stub=$OMMD_BASE_URL；假 HOME=$HOME；$(timeout 60 "$BIN" --version </dev/null 2>&1 | head -200 | head -1)"

# run <tag> <scenario JSON> <fmt text|json|stream-json>：RC、NREQ、STREAM（請求的 stream 旗標）、OUTX（輸出非 TRACE/DEBUG 行）、RES（json/stream-json 最後 result 物件）
run() { local tag=$1 sc=$2 fmt=$3
  printf '%s\n' "$sc" > "$SCEN"; rm -f "$ROOT/req"/*.json
  if [ "$fmt" = text ]; then timeout 60 "$BIN" -p --max-turns 3 "D-048 test" </dev/null 2>&1 | head -200 > "$OUT/$tag.out"; RC=${PIPESTATUS[0]}
  else timeout 60 "$BIN" -p --output-format "$fmt" $([ "$fmt" = stream-json ] && echo --verbose) --max-turns 3 "D-048 test" </dev/null 2>&1 | head -200 > "$OUT/$tag.out"; RC=${PIPESTATUS[0]}; fi
  NREQ=$(ls "$ROOT/req" | wc -l)
  STREAM=$(cat "$ROOT/req"/*.json 2>/dev/null | jq -r '.stream // false' 2>/dev/null | sort -u | paste -sd/ -)
  OUTX=$(grep -v -E '^\S*(TRACE|DEBUG)|^\{' "$OUT/$tag.out" | head -5 | tr '\n' ' ' | cut -c1-260)
  RES=$(grep '^{' "$OUT/$tag.out" | jq -c 'select(.type=="result") | {subtype,is_error,result:((.result // "")|tostring|.[0:200])}' 2>/dev/null | tail -1)
  echo "    [$tag] rc=$RC 請求數=$NREQ stream=$STREAM 文字=「$OUTX」 result=$RES"
}
# chk <#> <說明> <錯誤關鍵字 regex>：依格式判定錯誤結束
chk() { local id=$1 d=$2 re=$3
  case $FMT in
    text) [ "$RC" -ne 0 ] && grep -qiE "$re" "$OUT/$TAG.out" && ok "$id" "$d：text rc=$RC，輸出「$(grep -iE -m1 "$re" "$OUT/$TAG.out" | cut -c1-160)」" || ng "$id" "$d：text rc=$RC 輸出=「$OUTX」" ;;
    *) [ "$(jq -r '.is_error' <<<"${RES:-null}")" = true ] && [ "$RC" = 1 ] && [[ "$(jq -r '.subtype' <<<"${RES:-null}")" =~ ^($D390_SUBTYPES)$ ]] && grep -qiE "$re" <<<"$RES" \
         && ok "$id" "$d：$FMT rc=$RC result=$RES" || ng "$id" "$d：$FMT rc=$RC result=${RES:-無 result} 文字=「$OUTX」" ;;
  esac
}
for FMT in text json stream-json; do
  f=${FMT//-/}
  # 1 串流中途 error（overloaded_error，已有部分文字 → 不重試）→ 錯誤結束、輸出含錯誤
  TAG=1-mid-$f; run $TAG '{"mode":"midstream","etype":"overloaded_error","emsg":"Overloaded"}' $FMT
  chk 1-$f "串流中途 overloaded_error（請求數 $NREQ）" 'overloaded'
  # 2 非 overloaded 的 API 錯誤（api_error）→ 錯誤結束、不重試
  TAG=2-apierr-$f; run $TAG '{"mode":"midstream","etype":"api_error","emsg":"upstream NIM failure d048"}' $FMT
  chk 2-$f "串流中途 api_error（請求數 $NREQ）" 'api_error|upstream NIM failure d048'
  [ "$NREQ" = 1 ] || ng 2r-$f "api_error 不應重試，請求數=$NREQ"
  # 3 截斷串流（無 message_stop）→ 錯誤。REQ-168 FR-168-27：沒有任何內容區塊完成時要重送，次數依 FR-168-16（預設 10，超過本腳本 60 秒）；
  #   以 CLAUDE_CODE_MAX_RETRIES=2 縮短，請求數應為 1＋2＝3
  TAG=3-trunc-$f; CLAUDE_CODE_MAX_RETRIES=2 run $TAG '{"mode":"truncate"}' $FMT
  chk 3-$f "截斷串流（請求數 $NREQ）" 'message_stop|stream ended|error|decode|EOF|incomplete'
  [ "$NREQ" = 3 ] || ng 3r-$f "截斷串流重試 2 次應共 3 個請求，實際 $NREQ"
  # 4 空回應 → 錯誤、不得 success
  TAG=4-empty-$f; run $TAG '{"mode":"empty"}' $FMT
  chk 4-$f "空回應（請求數 $NREQ）" 'empty response'
  # 6 正常串流無回歸
  TAG=6-normal-$f; run $TAG '{"mode":"normal"}' $FMT
  if [ "$FMT" = text ]; then [ "$RC" = 0 ] && grep -q STUB-NORMAL-OK "$OUT/$TAG.out" && ok 6-$f "正常回應 rc=0、輸出 STUB-NORMAL-OK" || ng 6-$f "正常回應 rc=$RC 輸出=「$OUTX」"
  else [ "$RC" = 0 ] && [ "$(jq -r '.subtype' <<<"${RES:-null}")" = success ] && [ "$(jq -r '.is_error' <<<"${RES:-null}")" = false ] && grep -q STUB-NORMAL-OK <<<"$RES" && ok 6-$f "正常回應 rc=0 result=$RES" || ng 6-$f "正常回應 rc=$RC result=$RES"; fi
done

# 3c 對照（FR-168-16）：同一截斷情境改設 1，請求數必須變成 2（證明次數由變數決定，拿掉就回到預設 10 次）
FMT=stream-json; TAG=3c-trunc-max1; CLAUDE_CODE_MAX_RETRIES=1 run $TAG '{"mode":"truncate"}' $FMT
[ "$NREQ" = 2 ] && ok 3c "CLAUDE_CODE_MAX_RETRIES=1 時請求數 2" || ng 3c "CLAUDE_CODE_MAX_RETRIES=1 時請求數應為 2，實際 $NREQ"

# 5 overloaded 重試（內容送出前）：(a) 前 1 次失敗、第 2 次成功 → success；(b) 一直失敗 → 最多重試 2 次（共 3 請求）後錯誤
FMT=stream-json; TAG=5a-retry-ok; run $TAG '{"mode":"early","fail":1,"etype":"overloaded_error","emsg":"Overloaded"}' $FMT
[ "$RC" = 0 ] && [ "$NREQ" = 2 ] && [ "$(jq -r '.subtype' <<<"${RES:-null}")" = success ] && grep -q STUB-NORMAL-OK <<<"$RES" && ok 5a "overloaded 一次後重試成功：請求數 2、result=$RES" || ng 5a "重試成功情境 rc=$RC 請求數=$NREQ result=$RES"
# D-106 起預設重試 10 次（FR-168-16）：5b／5c 明設 2 次，仍是 1＋2＝3 個請求；D-106 前的版本不認這個變數，預設就是重試 2 次
export CLAUDE_CODE_MAX_RETRIES=2
TAG=5b-retry-exhaust; t0=$(date +%s); run $TAG '{"mode":"early","fail":99,"etype":"overloaded_error","emsg":"Overloaded"}' $FMT; el=$(( $(date +%s) - t0 ))
chk 5b "overloaded 持續（請求數 $NREQ、耗時 ${el}s）" 'overloaded'
[ "$NREQ" = 3 ] || ng 5b-n "overloaded 持續時請求數應為 3（重試 2 次），實際 $NREQ"
FMT=text; TAG=5c-retry-text; run $TAG '{"mode":"early","fail":99,"etype":"overloaded_error","emsg":"Overloaded"}' $FMT
chk 5c "text 模式 overloaded 持續（請求數 $NREQ）" 'overloaded'

exit $fail
