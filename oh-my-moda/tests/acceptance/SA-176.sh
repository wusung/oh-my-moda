#!/usr/bin/env bash
# 驗收腳本 SA-176（REQ：/home/ubuntu/Workspace/oh-my-moda/oh-my-moda/docs/requirements/sa/REQ-176-session-retention.md）。
# 用法：bash <本檔> <沙盒路徑> <執行檔名，例 ommd>
# rc.7 重驗版（部署 82b21a054）：#8 改為兩個 -p 並行實測（& + wait）；#12 改為 script -qec 實操 /resume picker。
# - 每個情境各用獨立假 HOME（$SB/acc-sa176/<情境>/home），互不污染；HOME 一律指向沙盒。
# - 模型請求打 127.0.0.1 stub（只接受本次隨機產生的 K）；OMMD_BASE_URL、OMMD_API_KEY=K。
# - 預置資料同時含非 UUID id（沿用前次 FAIL 的 exp-0001 等）與 UUID id（ommd 實際檔名形狀）；
#   record 檔 mtime 以 touch -d 對齊 last_used_unix。
# - 啟動路徑兩種都驗：`-p`（headless，打 stub）與 `session list`（短命子命令，前次 FAIL 的路徑）。
# - 每個 ommd 呼叫：timeout 60 緊接 ommd、</dev/null、2>&1 或分流至檔、前景執行。
set -u; SB=${1:?沙盒}; BIN=${2:-ommd}; cd "$SB" || exit 2; fail=0
export HOME="$SB/SA-176-home"; mkdir -p "$HOME"   # 隔離 HOME（INCIDENT-claude-json-purge 2026-12-20）；各情境另以 HOME="$H"（皆在 $SB 下）覆寫
ok()   { echo "PASS $1 $2"; }
ng()   { echo "FAIL $1 $2"; fail=1; }
skip() { echo "SKIP $1 $2"; }
for v in $(compgen -e | grep -E '^(OMMD_|MODA_|ANTHROPIC_|OMD_)'); do unset "$v"; done
export OMMD_TRUST_WORKSPACE=1   # D-114：視同已信任測試資料夾，不出現信任對話框；沒有 D-114 的版本會忽略
export OMMD_TMPDIR="$SB/SA-176-tmp"; mkdir -p "$OMMD_TMPDIR"   # SA-197：保留期清理也會刪 scratchpad，不得碰到真實的 /tmp/ommd-<uid>
export OMMD_MODEL=moda   # D-064 後未設模型不送請求；stub /v1/models 回 moda

ROOT="$SB/acc-sa176"; rm -rf "$ROOT"; mkdir -p "$ROOT/out" || exit 2
NOW=$(date +%s); DAY=86400
K="sa176-$(head -c12 /dev/urandom | od -An -tx1 | tr -d ' \n')"

# ---- stub 端點（只接受 K；回固定文字 STUB-OK）----
cat > "$ROOT/stub.py" <<'PY'
import json, os, sys, http.server
K = os.environ["STUB_VALID_KEY"]; PORTF, LOG = sys.argv[1], sys.argv[2]
def okkey(h):
    xa, au = h.get("x-api-key"), h.get("authorization") or ""
    if au.lower().startswith("bearer "): au = au[7:]
    return K in (xa, au)
class H(http.server.BaseHTTPRequestHandler):
    def log_message(self, *a): pass
    def _send(self, code, obj):
        b = json.dumps(obj).encode()
        self.send_response(code); self.send_header("content-type", "application/json")
        self.send_header("content-length", str(len(b))); self.end_headers(); self.wfile.write(b)
    def _ok(self):
        good = okkey(self.headers)
        with open(LOG, "a") as f: f.write(f"{self.command} {self.path} key={'==K' if good else '!=K'}\n")
        if not good: self._send(401, {"type": "error", "error": {"type": "authentication_error", "message": "stub"}})
        return good
    def do_GET(self):
        if self._ok(): self._send(200, {"data": [{"id": "moda", "type": "model", "display_name": "moda"}], "has_more": False})
    def do_POST(self):
        body = self.rfile.read(int(self.headers.get("content-length") or 0))
        if not self._ok(): return
        try: req = json.loads(body or b"{}")
        except Exception: req = {}
        model = req.get("model", "moda")
        if req.get("stream"):
            self.send_response(200); self.send_header("content-type", "text/event-stream"); self.end_headers()
            ev = [("message_start", {"type": "message_start", "message": {"id": "msg_stub", "type": "message", "role": "assistant", "model": model, "content": [], "stop_reason": None, "stop_sequence": None, "usage": {"input_tokens": 1, "output_tokens": 0}}}),
                  ("content_block_start", {"type": "content_block_start", "index": 0, "content_block": {"type": "text", "text": ""}}),
                  ("content_block_delta", {"type": "content_block_delta", "index": 0, "delta": {"type": "text_delta", "text": "STUB-OK"}}),
                  ("content_block_stop", {"type": "content_block_stop", "index": 0}),
                  ("message_delta", {"type": "message_delta", "delta": {"stop_reason": "end_turn", "stop_sequence": None}, "usage": {"output_tokens": 1}}),
                  ("message_stop", {"type": "message_stop"})]
            for e, d in ev:
                self.wfile.write(f"event: {e}\ndata: {json.dumps(d)}\n\n".encode()); self.wfile.flush()
            self.close_connection = True
        else:
            self._send(200, {"id": "msg_stub", "type": "message", "role": "assistant", "model": model, "content": [{"type": "text", "text": "STUB-OK"}], "stop_reason": "end_turn", "stop_sequence": None, "usage": {"input_tokens": 1, "output_tokens": 1}})
s = http.server.ThreadingHTTPServer(("127.0.0.1", 0), H)
open(PORTF, "w").write(str(s.server_address[1])); s.serve_forever()
PY
STUB_VALID_KEY="$K" timeout 600 python3 -I "$ROOT/stub.py" "$ROOT/port" "$ROOT/stub.log" & SP=$!
trap 'kill $SP 2>/dev/null' EXIT
for _ in $(seq 1 20); do [ -s "$ROOT/port" ] && break; sleep 0.2; done
export OMMD_BASE_URL="http://127.0.0.1:$(cat "$ROOT/port")" OMMD_API_KEY="$K"
echo "  stub=$OMMD_BASE_URL；$(timeout 60 "$BIN" --version </dev/null 2>&1 | head -1)"

# ---- 共用 ----
U() { cat /proc/sys/kernel/random/uuid; }
newhome() { # newhome <情境>；設定 H、S（sessions）、P（plans）、D（情境目錄）並 cd 進專案目錄
  D="$ROOT/$1"; H="$D/home"; S="$H/.moda/sessions"; P="$H/.moda/plans"
  mkdir -p "$S" "$P" "$D/proj"; cd "$D/proj" || exit 2; }
mkrec() { # mkrec <id> <last_used_unix> [nomsg]：record＋messages，mtime 對齊 last_used
  printf '{"id":"%s","created_unix":%s,"last_used_unix":%s,"runs":1,"pr":null,"name":null,"cwd":"%s","task":null}\n' "$1" "$2" "$2" "$H" > "$S/$1.json"
  touch -d "@$2" "$S/$1.json"
  if [ "${3:-}" != nomsg ]; then printf '{"role":"user","content":"t"}\n' > "$S/$1.messages.jsonl"; touch -d "@$2" "$S/$1.messages.jsonl"; fi; }
setf() { printf '%s\n' "$2" > "$D/$1.json"; echo "$D/$1.json"; }
# runp <設定檔> [額外旗標…]：-p 打 stub；stdout→$D/stdout，stderr→$D/stderr；RC
runp() { local s=$1; shift
  HOME="$H" timeout 60 "$BIN" --settings "$s" "$@" -p "reply OK" </dev/null >"$D/stdout" 2>"$D/stderr"; RC=$?; }
# runl <設定檔> [額外旗標…]：session list（短命子命令）
runl() { local s=$1; shift
  HOME="$H" timeout 60 "$BIN" --settings "$s" "$@" session list </dev/null >"$D/stdout" 2>"$D/stderr"; RC=$?; }
gone()  { for f in "$@"; do [ -e "$f" ] && return 1; done; return 0; }
there() { for f in "$@"; do [ -e "$f" ] || return 1; done; return 0; }
lsS() { ls "$S" "$P" 2>/dev/null | tr '\n' ' '; }

# ---- 主情境：cleanupPeriodDays=1，以兩種啟動路徑各跑一次（AC-01／02／05／06／13）----
declare -A R   # R[<AC>-<path>]=0/1
UID1=""; main_case() { # main_case <p|l>
  newhome "main-$1"; local set1; set1=$(setf set1 '{"cleanupPeriodDays": 1}')
  A=$(U); B=$(U); C=$(U); E=$(U); F=$(U)
  mkrec exp-0001 $((NOW-40*DAY)); mkrec "$A" $((NOW-40*DAY))                 # AC-01：40 天前
  mkrec "$E" $((NOW-40*DAY)) nomsg                                            # FR-05(c)：無 messages 的超期 record
  mkrec keep-0002 $((NOW-12*3600)); mkrec "$B" $((NOW-12*3600))               # AC-02：12 小時前
  mkrec "$F" $((NOW-12*3600)); touch -d '40 days ago' "$S/$F.json" "$S/$F.messages.jsonl"  # FR-04：mtime 舊但 last_used 新 → 保留
  printf 'o\n' > "$S/orph-0005.messages.jsonl"; printf 'o\n' > "$S/$C.messages.jsonl"         # AC-05：孤兒
  touch -d '40 days ago' "$S/orph-0005.messages.jsonl" "$S/$C.messages.jsonl"
  printf '{broken json\n' > "$S/brk-new.json"                                  # AC-06：損壞新檔
  printf 'not json at all\n' > "$S/brk-old.json"; touch -d '40 days ago' "$S/brk-old.json"  # AC-06：損壞舊檔
  printf 'old\n' > "$P/sess-0013-1.md"; printf 'old\n' > "$P/$A-1.md"; touch -d '40 days ago' "$P/sess-0013-1.md" "$P/$A-1.md"  # AC-13
  printf 'new\n' > "$P/sess-0013-2.md"; printf 'new\n' > "$P/$B-2.md"
  echo "  [main-$1] 預置：$(lsS)"
  if [ "$1" = p ]; then runp "$set1"; else runl "$set1"; fi
  echo "  [main-$1] rc=$RC stdout=$(head -c 120 "$D/stdout" | tr '\n' ' ') stderr=$(head -c 200 "$D/stderr" | tr '\n' ' ')"
  echo "  [main-$1] 啟動後：$(lsS)"
  R[1-$1]=0; gone "$S/exp-0001.json" "$S/exp-0001.messages.jsonl" "$S/$A.json" "$S/$A.messages.jsonl" "$S/$E.json" && [ $RC -eq 0 ] && R[1-$1]=1
  R[2-$1]=0; there "$S/keep-0002.json" "$S/keep-0002.messages.jsonl" "$S/$B.json" "$S/$B.messages.jsonl" "$S/$F.json" "$S/$F.messages.jsonl" && R[2-$1]=1
  R[5-$1]=0; gone "$S/orph-0005.messages.jsonl" "$S/$C.messages.jsonl" && R[5-$1]=1
  R[6-$1]=0; there "$S/brk-new.json" "$S/brk-old.json" && R[6-$1]=1
  R[13-$1]=0; gone "$P/sess-0013-1.md" "$P/$A-1.md" && there "$P/sess-0013-2.md" "$P/$B-2.md" && R[13-$1]=1
}
main_case p; main_case l
verdict() { # verdict <AC> <描述>
  if [ "${R[$1-p]}" = 1 ] && [ "${R[$1-l]}" = 1 ]; then ok "$1" "$2（-p 與 session list 皆符合）"
  else ng "$1" "$2（-p=${R[$1-p]} session list=${R[$1-l]}；1=符合）"; fi; }
verdict 1  "40 天前 session（exp-0001、UUID、無 messages 的 UUID record）全部刪除"
verdict 2  "12 小時前 session（keep-0002、UUID、mtime 40 天但 last_used 12h 的 UUID）兩檔皆保留"

# 3 AC-176-03：cleanupPeriodDays=0 → 啟動失敗，stderr 含鍵名與 0
newhome ac03; s=$(setf s0 '{"cleanupPeriodDays": 0}'); runp "$s"; e=$(cat "$D/stderr")
echo "  [ac03] rc=$RC stderr=$(head -c 200 "$D/stderr" | tr '\n' ' ')"
if [ $RC -ne 0 ] && grep -q 'cleanupPeriodDays' <<<"$e" && grep -qE '實際值為 0([^0-9]|$)' <<<"$e"; then ok 3 "0 → rc=$RC，stderr 含鍵名與實際值 0"
else ng 3 "0 → rc=$RC，stderr 缺鍵名或實際值"; fi

# 4 AC-176-04：cleanupPeriodDays="30" → 啟動失敗，stderr 含鍵名
newhome ac04; s=$(setf sstr '{"cleanupPeriodDays": "30"}'); runp "$s"
echo "  [ac04] rc=$RC stderr=$(head -c 200 "$D/stderr" | tr '\n' ' ')"
if [ $RC -ne 0 ] && grep -q 'cleanupPeriodDays' "$D/stderr"; then ok 4 "字串 \"30\" → rc=$RC，stderr 含鍵名"; else ng 4 "字串 \"30\" → rc=$RC"; fi

verdict 5  "孤兒 messages.jsonl（orph-0005、UUID，mtime 40 天）刪除"
verdict 6  "損壞 json（新／舊 mtime）皆保留"

# 7 AC-176-07：sessions 目錄不存在 → 正常啟動、無額外輸出、exit 0
D="$ROOT/ac07"; H="$D/home"; mkdir -p "$H" "$D/proj"; cd "$D/proj" || exit 2
s=$(setf s1 '{"cleanupPeriodDays": 1}'); runp "$s"
echo "  [ac07] rc=$RC stdout=$(head -c 120 "$D/stdout" | tr '\n' ' ') stderr=$(head -c 200 "$D/stderr" | tr '\n' ' ')"
if [ $RC -eq 0 ] && [ "$(tr -d '\n' < "$D/stdout")" = STUB-OK ] && ! grep -qiE 'sweep|cleanup|panic' "$D/stderr"; then ok 7 "目錄不存在：rc=0，stdout 僅 STUB-OK，stderr 無 sweep／panic"
else ng 7 "目錄不存在：rc=$RC"; fi

# 8 AC-176-08：兩個 ommd 同時啟動（雙 sweep）→ 無 panic、exit 皆 0、檔案最終一致
newhome ac08; s=$(setf s1 '{"cleanupPeriodDays": 1}'); XA=$(U); XB=$(U); KA=$(U)
mkrec exp-0008 $((NOW-40*DAY)); mkrec "$XA" $((NOW-40*DAY)); mkrec "$XB" $((NOW-40*DAY))
mkrec keep-0008 $((NOW-12*3600)); mkrec "$KA" $((NOW-12*3600))
printf 'o\n' > "$S/orph-0008.messages.jsonl"; touch -d '40 days ago' "$S/orph-0008.messages.jsonl"
SUM0=$(cd "$S" && sha256sum keep-0008.json keep-0008.messages.jsonl "$KA.json" "$KA.messages.jsonl")
HOME="$H" timeout 60 "$BIN" --settings "$s" -p "reply OK" </dev/null >"$D/o1" 2>"$D/e1" & P1=$!
HOME="$H" timeout 60 "$BIN" --settings "$s" -p "reply OK" </dev/null >"$D/o2" 2>"$D/e2" & P2=$!
wait $P1; R1=$?; wait $P2; R2=$?
SUM1=$(cd "$S" && sha256sum keep-0008.json keep-0008.messages.jsonl "$KA.json" "$KA.messages.jsonl" 2>&1)
NEWN=$(ls "$S" | grep -vxE "(keep-0008|$KA)\.(json|messages\.jsonl)" | grep -cvE '^[0-9a-f-]{36}\.(json|messages\.jsonl)$')
BADJ=0; for f in "$S"/*.json; do jq -e . "$f" >/dev/null 2>&1 || BADJ=$((BADJ+1)); done
echo "  [ac08] rc1=$R1 rc2=$R2 stdout1=$(tr -d '\n' <"$D/o1") stdout2=$(tr -d '\n' <"$D/o2") panic=$(cat "$D/e1" "$D/e2" | grep -ci panic) 非 UUID 殘檔=$NEWN 無效 json=$BADJ 啟動後：$(ls "$S" | tr '\n' ' ')"
if [ $R1 -eq 0 ] && [ $R2 -eq 0 ] && ! cat "$D/e1" "$D/e2" | grep -qi panic \
   && gone "$S/exp-0008.json" "$S/exp-0008.messages.jsonl" "$S/$XA.json" "$S/$XA.messages.jsonl" "$S/$XB.json" "$S/$XB.messages.jsonl" "$S/orph-0008.messages.jsonl" \
   && [ "$SUM0" = "$SUM1" ] && [ "$NEWN" -eq 0 ] && [ "$BADJ" -eq 0 ]; then
  ok 8 "雙 -p 並行：rc 皆 0、無 panic、過期／孤兒檔刪除、保留檔 sha256 不變、無殘留暫存檔、所有 json 合法"
else ng 8 "雙 -p 並行不符（rc1=$R1 rc2=$R2）"; head -c 400 "$D/e1" "$D/e2"; fi

# 9 AC-176-09：非 debug 零輸出、OMMD_DEBUG=1 一行統計、json 不污染
newhome ac09; s=$(setf s1 '{"cleanupPeriodDays": 1}'); mkrec "$(U)" $((NOW-40*DAY))
runp "$s"; echo "  [ac09a] rc=$RC stdout=$(head -c 120 "$D/stdout" | tr '\n' ' ') stderr=$(head -c 200 "$D/stderr" | tr '\n' ' ')"
if [ $RC -eq 0 ] && [ "$(tr -d '\n' < "$D/stdout")" = STUB-OK ] && ! grep -qi 'sweep' "$D/stderr"; then ok 9a "非 debug：stdout 僅 STUB-OK，stderr 無 sweep 行"; else ng 9a "非 debug 有 sweep 輸出或失敗 rc=$RC"; fi
mkrec "$(U)" $((NOW-40*DAY))
HOME="$H" OMMD_DEBUG=1 timeout 60 "$BIN" --settings "$s" -p "reply OK" </dev/null >"$D/stdout" 2>"$D/stderr"; RC=$?
SL=$(grep -c 'session cleanup sweep:' "$D/stderr"); echo "  [ac09b] rc=$RC sweep 行數=$SL：$(grep 'session cleanup sweep:' "$D/stderr" | head -2)"
if [ $RC -eq 0 ] && [ "$SL" -eq 1 ] && grep -qE 'candidates=[0-9]+ deleted=[1-9][0-9]* skipped=[0-9]+ errors=[0-9]+' "$D/stderr" && ! grep -q 'sweep' "$D/stdout"; then
  ok 9b "OMMD_DEBUG=1：stderr 恰一行統計（含 deleted≥1），stdout 無"; else ng 9b "debug 統計行不符（行數=$SL rc=$RC）"; fi
mkrec "$(U)" $((NOW-40*DAY))
HOME="$H" timeout 60 "$BIN" --settings "$s" -p "reply OK" --output-format json </dev/null >"$D/stdout" 2>"$D/stderr"; RC=$?
echo "  [ac09c] rc=$RC stdout 頭=$(head -c 120 "$D/stdout" | tr '\n' ' ')"
if [ $RC -eq 0 ] && jq -e '.result=="STUB-OK"' "$D/stdout" >/dev/null 2>&1; then ok 9c "--output-format json：stdout 為單一合法 JSON（result=STUB-OK）"; else ng 9c "json stdout 被污染或失敗 rc=$RC"; fi

# 10 AC-176-10：未設鍵 → 預設 30 天
newhome ac10; s=$(setf sdef '{}'); X=$(U); Y=$(U)
mkrec old-0010 $((NOW-35*DAY)); mkrec keep-0010 $((NOW-29*DAY)); mkrec "$X" $((NOW-35*DAY)); mkrec "$Y" $((NOW-29*DAY))
runp "$s"; echo "  [ac10] rc=$RC 啟動後：$(lsS)"
if gone "$S/old-0010.json" "$S/old-0010.messages.jsonl" "$S/$X.json" "$S/$X.messages.jsonl" && there "$S/keep-0010.json" "$S/keep-0010.messages.jsonl" "$S/$Y.json" "$S/$Y.messages.jsonl"; then
  ok 10 "預設 30 天：35 天前刪、29 天前留（非 UUID 與 UUID 各一）"; else ng 10 "預設 30 天行為不符"; fi

# 11 AC-176-11：--no-session-persistence 仍 sweep
newhome ac11; s=$(setf s1 '{"cleanupPeriodDays": 1}'); X=$(U)
mkrec pers-0011 $((NOW-40*DAY)); mkrec "$X" $((NOW-40*DAY))
runp "$s" --no-session-persistence; echo "  [ac11] rc=$RC 啟動後：$(lsS)"
if [ $RC -eq 0 ] && gone "$S/pers-0011.json" "$S/pers-0011.messages.jsonl" "$S/$X.json" "$S/$X.messages.jsonl" && [ -z "$(ls -A "$S")" ]; then
  ok 11 "--no-session-persistence：過期檔刪除，且未新增本次 session 檔"; else ng 11 "--no-session-persistence 行為不符 rc=$RC"; fi

# 12 AC-176-12：/resume picker 不列出已被 sweep 刪除的 session（script -qec 實操互動模式）
# picker 每列：[n] <id 前 8 碼>  <時間>  <name 或首則訊息>；以 name（EXPNAME0012／KEEPNAME0012）與 id 前綴比對。
# 對照組：cleanupPeriodDays=100（不刪）時 picker 必須列出 EXPNAME0012，證明比對字串有效。
rs12() { # rs12 <情境> <cleanupPeriodDays>：預置後實操 /resume，輸出去 ANSI 後存 $D/screen
  newhome "$1"; local s; s=$(setf s "{\"cleanupPeriodDays\": $2}")
  printf '{"id":"aaaa0012-1111-4111-8111-111111111111","created_unix":%s,"last_used_unix":%s,"runs":1,"pr":null,"name":"EXPNAME0012","cwd":"%s","task":null}\n' $((NOW-40*DAY)) $((NOW-40*DAY)) "$D/proj" > "$S/aaaa0012-1111-4111-8111-111111111111.json"
  printf '{"role":"user","content":"expired first msg"}\n' > "$S/aaaa0012-1111-4111-8111-111111111111.messages.jsonl"
  printf '{"id":"bbbb0012-2222-4222-8222-222222222222","created_unix":%s,"last_used_unix":%s,"runs":1,"pr":null,"name":"KEEPNAME0012","cwd":"%s","task":null}\n' $((NOW-3600)) $((NOW-3600)) "$D/proj" > "$S/bbbb0012-2222-4222-8222-222222222222.json"
  printf '{"role":"user","content":"keep first msg"}\n' > "$S/bbbb0012-2222-4222-8222-222222222222.messages.jsonl"
  touch -d "@$((NOW-40*DAY))" "$S"/aaaa0012-*; touch -d "@$((NOW-3600))" "$S"/bbbb0012-*
  { sleep 4; printf '/resume'; sleep 1; printf '\r'; sleep 3; printf '\r'; sleep 1; printf '/exit'; sleep 0.5; printf '\r'; sleep 2; } \
    | HOME="$H" script -qec "timeout 30 $BIN --settings $s" /dev/null 2>&1 | head -c 200000 > "$D/raw"
  sed -e 's/\x1b\[[0-9;?]*[a-zA-Z]//g' -e 's/\x1b[()][0-9A-Za-z]//g' -e 's/\x1b[=>]//g' "$D/raw" | tr '\r' '\n' > "$D/screen"
  echo "  [$1] picker：$(grep -E 'Resume which session|^ *\[[0-9]+\] ' "$D/screen" | tr '\n' '|' | head -c 400)"; }
rs12 ac12ctl 100; CTL_E=$(grep -cE '^ *\[[0-9]+\] aaaa0012 .*EXPNAME0012' "$D/screen")
rs12 ac12 1
HDR=$(grep -c 'Resume which session' "$D/screen")
HAS_K=$(grep -cE '^ *\[[0-9]+\] bbbb0012 .*KEEPNAME0012' "$D/screen"); HAS_E=$(grep -cE 'aaaa0012|EXPNAME0012' "$D/screen")
if [ "$CTL_E" -ge 1 ] && [ "$HDR" -ge 1 ] && [ "$HAS_K" -ge 1 ] && [ "$HAS_E" -eq 0 ] && gone "$S"/aaaa0012-*; then
  ok 12 "/resume picker：保留 session（bbbb0012 KEEPNAME0012）列出、已刪 session（aaaa0012 EXPNAME0012）未列出；對照組（100 天）有列出"
else ng 12 "/resume picker 不符（對照列出=$CTL_E picker=$HDR 保留列出=$HAS_K 已刪出現=$HAS_E）"; tail -30 "$D/screen"; fi

verdict 13 "過期 plan（sess-0013-1、UUID-1）刪除，較新 plan 保留"
# 13 補充：唯讀自訂 plansDirectory 不影響啟動
newhome ac13ro; RO="$D/ro-plans"; mkdir -p "$RO"; X=$(U); printf 'old\n' > "$RO/$X-1.md"; touch -d '40 days ago' "$RO/$X-1.md"; chmod 555 "$RO"
s=$(setf sro "{\"cleanupPeriodDays\": 1, \"permissions\": {\"plansDirectory\": \"$RO\"}}"); runp "$s"
echo "  [ac13ro] rc=$RC stdout=$(head -c 60 "$D/stdout" | tr '\n' ' ') stderr=$(head -c 200 "$D/stderr" | tr '\n' ' ') 唯讀目錄內：$(ls "$RO" | tr '\n' ' ')"
chmod 755 "$RO"
if [ $RC -eq 0 ] && [ "$(tr -d '\n' < "$D/stdout")" = STUB-OK ]; then ok 13ro "唯讀 plansDirectory：rc=0，正常回應"; else ng 13ro "唯讀 plansDirectory 影響啟動 rc=$RC"; fi

echo "  stub 請求：$(wc -l < "$ROOT/stub.log") 筆，key!=K：$(grep -c '!=K' "$ROOT/stub.log")"
exit $fail
