#!/usr/bin/env bash
# 驗收腳本 SA-073（--max-tokens）。用法：bash <本檔> <沙盒路徑> <執行檔名，例 ommd>
# REQ：/home/ubuntu/Workspace/oh-my-moda/oh-my-moda/docs/requirements/sa/REQ-015-max-tokens.md
# rc.11 重驗（handoff/RC11-reverify-qa.md；部署 cfb2fef21）：舊版只看「旗標是否為未知選項」的判法不再沿用，改以行為驗證——
#   127.0.0.1 stub（Anthropic Messages API，JSON／SSE 皆支援，隨機假金鑰）存每個 POST 請求 body，
#   核對 body.max_tokens 等於旗標值；stub 回應 usage.output_tokens＝min(請求 max_tokens, 12)，並核對 ommd 回報的 usage。
#   假 HOME 在沙盒內（settings：$HOME/.ommd/settings.json）；每個 ommd 呼叫以 timeout 包住、輸出經 head 截斷。
# rc.14／v0.9.0-rc.2 重驗（handoff RC14-accept-qa.md、RC2-v0.9.0-accept-qa.md 第 2 項）：條件改為交接單 a～c——
#   a `--max-tokens 50 -p`：exit 0、body.max_tokens=50；b `--max-tokens -5 -p`（空白分隔）：逐字 invalid、非 0、不得為 clap `unexpected argument`；
#   c `--max-tokens=-5`／`0`／`abc`：逐字 invalid、非 0、stub 收到 0 個請求。
# 輸出：每條 AC 印 PASS／FAIL／INFO；exit＝有 FAIL 則 1。
. "$(dirname "${BASH_SOURCE[0]}")/ommd_tmp.bash"   # ommd 的暫存目錄放在本次沙盒，結束時刪除
set -u; SB=${1:?沙盒}; BIN=${2:-ommd}; cd "$SB" || exit 2; fail=0
ok()   { echo "PASS $1 $2"; }
ng()   { echo "FAIL $1 $2"; fail=1; }
info() { echo "INFO $1 $2"; }
command -v jq >/dev/null || { echo "需要 jq"; exit 2; }
for v in $(env | sed -n 's/^\(\(OMMD\|MODA\|ANTHROPIC\|CLAUDE_CODE\)_[A-Za-z0-9_]*\)=.*/\1/p'); do unset "$v"; done
export OMMD_MODEL=moda   # D-064 後未設模型不送請求；stub /v1/models 回 moda

ROOT="$SB/acc-sa073-$(date +%Y%m%d-%H%M%S)"; mkdir -p "$ROOT/home/.ommd" "$ROOT/proj" "$ROOT/out" "$ROOT/req" "$ROOT/tools" || exit 2
export HOME="$ROOT/home"; cd "$ROOT/proj" || exit 2
echo '{}' > "$HOME/.ommd/settings.json"
export OMMD_API_KEY="sa073-$(head -c12 /dev/urandom | od -An -tx1 | tr -d ' \n')"
OUT="$ROOT/out"; REQD="$ROOT/req"

cat > "$ROOT/tools/stub.py" <<'PY'
import json, os, sys, http.server, itertools
PORTF, REQD = sys.argv[1], sys.argv[2]
cnt = itertools.count(1)
REPLY = "STUB-REPLY-SA073 short answer"
class H(http.server.BaseHTTPRequestHandler):
    def log_message(self, *a): pass
    def _json(self, code, obj):
        b = json.dumps(obj).encode()
        self.send_response(code); self.send_header("content-type", "application/json")
        self.send_header("content-length", str(len(b))); self.end_headers(); self.wfile.write(b)
    def do_GET(self):
        self._json(200, {"data": [{"id": "moda", "type": "model", "display_name": "moda"}], "has_more": False})
    def do_POST(self):
        body = self.rfile.read(int(self.headers.get("content-length") or 0))
        n = next(cnt)
        with open(os.path.join(REQD, "%03d.json" % n), "wb") as f: f.write(body)
        try: req = json.loads(body or b"{}")
        except Exception: req = {}
        model = req.get("model", "moda")
        mt = req.get("max_tokens")
        otok = min(mt, 12) if isinstance(mt, int) and mt > 0 else 12
        usage = {"input_tokens": 3, "output_tokens": otok}
        if not req.get("stream"):
            return self._json(200, {"id": "msg_stub", "type": "message", "role": "assistant", "model": model,
                                    "content": [{"type": "text", "text": REPLY}], "stop_reason": "end_turn",
                                    "stop_sequence": None, "usage": usage})
        self.send_response(200); self.send_header("content-type", "text/event-stream"); self.end_headers()
        ev = [("message_start", {"type": "message_start", "message": {"id": "msg_stub", "type": "message", "role": "assistant", "model": model, "content": [], "stop_reason": None, "stop_sequence": None, "usage": {"input_tokens": 3, "output_tokens": 0}}}),
              ("content_block_start", {"type": "content_block_start", "index": 0, "content_block": {"type": "text", "text": ""}}),
              ("content_block_delta", {"type": "content_block_delta", "index": 0, "delta": {"type": "text_delta", "text": REPLY}}),
              ("content_block_stop", {"type": "content_block_stop", "index": 0}),
              ("message_delta", {"type": "message_delta", "delta": {"stop_reason": "end_turn", "stop_sequence": None}, "usage": {"output_tokens": otok}}),
              ("message_stop", {"type": "message_stop"})]
        for e, d in ev:
            self.wfile.write(("event: %s\ndata: %s\n\n" % (e, json.dumps(d))).encode()); self.wfile.flush()
        self.close_connection = True
s = http.server.ThreadingHTTPServer(("127.0.0.1", 0), H)
open(PORTF, "w").write(str(s.server_address[1])); s.serve_forever()
PY
timeout 600 python3 -I "$ROOT/tools/stub.py" "$ROOT/port" "$REQD" & SP=$!
trap 'kill $SP 2>/dev/null' EXIT
for _ in $(seq 1 30); do [ -s "$ROOT/port" ] && break; sleep 0.2; done
[ -s "$ROOT/port" ] || { echo "stub 啟動失敗"; exit 2; }
export OMMD_BASE_URL="http://127.0.0.1:$(cat "$ROOT/port")"
echo "  stub=$OMMD_BASE_URL；假 HOME=$HOME；cwd=$PWD；$(timeout 60 "$BIN" --version </dev/null 2>&1 | head -200 | head -1)"

# run <tag> <ommd 參數…>：RC、OUTTXT（前 300 字元，換行轉空白）、NREQ（POST 數）、MTS（每個 POST 的 body.max_tokens，以逗號串接）
run() { local tag=$1; shift
  rm -f "$REQD"/*.json
  timeout 60 "$BIN" "$@" </dev/null 2>&1 | head -200 > "$OUT/$tag.txt"
  RC=${PIPESTATUS[0]}
  OUTTXT=$(head -c 300 "$OUT/$tag.txt" | tr '\n' ' ')
  NREQ=$(ls "$REQD"/*.json 2>/dev/null | wc -l)
  MTS=$(for f in "$REQD"/*.json; do [ -e "$f" ] && jq -r '.max_tokens // "absent"' "$f"; done | paste -sd, -)
  echo "    [$tag] 指令：$BIN $* ；rc=$RC POST 數=$NREQ body.max_tokens=[${MTS}]"
  echo "    [$tag] 輸出：「$OUTTXT」"
}
allmt() { [ "$NREQ" -ge 1 ] && [ -z "$(tr ',' '\n' <<<"$MTS" | grep -vx "$1")" ]; }

# 1 AC-015-01：ommd --max-tokens 50 -p "test" → 回應 token ≤ 50、exit 0（佐證：請求 body.max_tokens=50、stub usage.output_tokens≤50）
run 1-text --max-tokens 50 -p "test"
R1=$RC; N1=$NREQ; M1=$MTS; T1=$OUTTXT
run 1-json --max-tokens 50 -p --output-format json "test"
R1J=$RC; M1J=$MTS
UOT=$(grep '^{' "$OUT/1-json.txt" | tail -1 | jq -r '.usage.output_tokens // "none"' 2>/dev/null)
echo "    [1-json] ommd 回報 usage.output_tokens=$UOT"
NREQ=$N1; MTS=$M1
if [ "$R1" -eq 0 ] && allmt 50 && grep -q 'STUB-REPLY-SA073' "$OUT/1-text.txt" && [ "$R1J" -eq 0 ]; then
  if [[ "$UOT" =~ ^[0-9]+$ ]] && [ "$UOT" -le 50 ]; then
    ok 1 "AC-015-01 exit 0；每個 POST body.max_tokens=50（[$M1]；json 模式 [$M1J]）；ommd 回報 usage.output_tokens=$UOT（＝stub 依請求 max_tokens 回的 min(50,12)）≤ 50；輸出「$T1」"
  else
    ok 1 "AC-015-01 exit 0；每個 POST body.max_tokens=50（[$M1]）；ommd json 未回報 usage.output_tokens（$UOT），以 stub 端 output_tokens=min(50,12)=12 佐證"
  fi
else
  ng 1 "AC-015-01 rc=$R1（json rc=$R1J）POST 數=$N1 body.max_tokens=[$M1]；輸出「$T1」"
fi

# 2 AC-015-02：ommd --max-tokens -5 -p "test" → 逐字 `Error: invalid max-tokens value`、exit 非 0（另核對未送出請求）
run 2-neg5 --max-tokens -5 -p "test"
if [ "$RC" -ne 0 ] && grep -qF 'Error: invalid max-tokens value' "$OUT/2-neg5.txt" && ! grep -qi 'unexpected argument' "$OUT/2-neg5.txt"; then
  ok 2 "AC-015-02 exit $RC；輸出含逐字 \`Error: invalid max-tokens value\`、無 clap \`unexpected argument\`；POST 數=$NREQ；輸出「$OUTTXT」"
else
  ng 2 "AC-015-02 exit $RC；逐字 invalid=$(grep -cF 'Error: invalid max-tokens value' "$OUT/2-neg5.txt")、unexpected argument=$(grep -ci 'unexpected argument' "$OUT/2-neg5.txt")；輸出「$OUTTXT」"
fi

# 3 FR-015-03（交接單 c）：=-5、0、abc → 逐字 invalid、非 0、stub 0 請求；1.5 僅記錄
for c in "0:--max-tokens 0" "abc:--max-tokens abc" "1.5:--max-tokens 1.5" "eq-5:--max-tokens=-5"; do
  tag=${c%%:*}; read -r -a args <<<"${c#*:}"
  run "3-$tag" "${args[@]}" -p "test"
  if [ "$RC" -ne 0 ] && grep -qF 'Error: invalid max-tokens value' "$OUT/3-$tag.txt"; then hit="含逐字訊息"; else hit="未含逐字訊息"; fi
  if [ "$tag" = "1.5" ]; then info 3 "對照 ${c#*:}：exit $RC，$hit，POST 數=$NREQ；輸出「$OUTTXT」"
  elif [ "$RC" -ne 0 ] && [ "$hit" = "含逐字訊息" ] && [ "$NREQ" -eq 0 ]; then ok "3-$tag" "${c#*:}：exit $RC，$hit，POST 數=0；輸出「$OUTTXT」"
  else ng "3-$tag" "${c#*:}：exit $RC，$hit，POST 數=$NREQ；輸出「$OUTTXT」"; fi
done

# 4 對照（FR-015-02，記錄）：未給 --max-tokens 時請求 body.max_tokens（模型預設）
run 4-default -p "test"
info 4 "對照 未給 --max-tokens：exit $RC，POST body.max_tokens=[$MTS]"

exit $fail
