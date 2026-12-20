#!/usr/bin/env bash
# 驗收腳本 SA-221（REQ：/home/ubuntu/Workspace/oh-my-moda/oh-my-moda/docs/requirements/sa/REQ-221-auth-methods.md，第一階段 M0/M1/M2）。用法：bash <本檔> <沙盒路徑> <執行檔名，例 ommd>
# 2026-12-20 stub 版（lead 裁決 1）：K＝每次執行隨機產生的測試金鑰；127.0.0.1 stub 端點只接受 K（x-api-key 或 Bearer），
# 記錄每個請求的標頭比對結果（==K／!=K／none，不記值）；OMMD_BASE_URL 指向 stub。不需要也不讀取任何真實憑證。
# 所有指令在沙盒假 HOME 下執行（INCIDENT-claude-json-purge）。AC-221-09（互動斜線命令）以 herdr pane 實操，見驗收檔，本腳本 SKIP。
set -u; SB=${1:?沙盒}; BIN=${2:-ommd}; cd "$SB" || exit 2; fail=0
ok()   { echo "PASS $1 $2"; }
ng()   { echo "FAIL $1 $2"; fail=1; }
skip() { echo "SKIP $1 $2"; }

ROOT="$SB/acc-sa221"; rm -rf "$ROOT"; mkdir -p "$ROOT/home" "$ROOT/proj" "$ROOT/out" || exit 2
export HOME="$ROOT/home"; cd "$ROOT/proj" || exit 2
unset OMMD_AUTH_TOKEN OMMD_API_KEY MODA_API_KEY OMMD_BASE_URL OMMD_SETTINGS_FILE ANTHROPIC_API_KEY ANTHROPIC_AUTH_TOKEN ANTHROPIC_BASE_URL
K="sa221-$(head -c12 /dev/urandom | od -An -tx1 | tr -d ' \n')"
BAD="sa221-invalid-$(head -c6 /dev/urandom | od -An -tx1 | tr -d ' \n')"
STORE="$HOME/.moda/auth.json"          # rc.6 實際憑證庫位置（REQ 建議 ~/.ommd/.credentials.json）
REQ_STORE="$HOME/.ommd/.credentials.json"
OUT="$ROOT/out"; n=0
mask() { sed -e "s/$K/<K>/g" -e "s/$BAD/<BAD>/g"; }

# ---- stub 端點 ----
cat > "$ROOT/stub.py" <<'PY'
import json, os, sys, http.server
K = os.environ["STUB_VALID_KEY"]; PORTF, LOG = sys.argv[1], sys.argv[2]
def cls(v):
    if v is None: return "none"
    if v.lower().startswith("bearer "): v = v[7:]
    return "==K" if v == K else "!=K"
class H(http.server.BaseHTTPRequestHandler):
    def log_message(self, *a): pass
    def _rec(self):
        xa, au = self.headers.get("x-api-key"), self.headers.get("authorization")
        ok = "==K" in (cls(xa), cls(au))
        with open(LOG, "a") as f:
            f.write(f"{self.command} {self.path} x-api-key={cls(xa)} authorization={cls(au)} -> {'200' if ok else '401'}\n")
        return ok
    def _send(self, code, obj):
        b = json.dumps(obj).encode()
        self.send_response(code); self.send_header("content-type", "application/json")
        self.send_header("content-length", str(len(b))); self.end_headers(); self.wfile.write(b)
    def _deny(self):
        self._send(401, {"type": "error", "error": {"type": "authentication_error", "message": "stub: invalid x-api-key"}})
    def do_GET(self):
        if not self._rec(): return self._deny()
        self._send(200, {"data": [{"id": "moda", "type": "model", "display_name": "moda"}], "has_more": False})
    def do_POST(self):
        body = self.rfile.read(int(self.headers.get("content-length") or 0))
        if not self._rec(): return self._deny()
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
STUB_VALID_KEY="$K" timeout 280 python3 -I "$ROOT/stub.py" "$ROOT/port" "$ROOT/stub.log" & SP=$!
trap 'kill $SP 2>/dev/null' EXIT
for _ in 1 2 3 4 5 6 7 8 9 10; do [ -s "$ROOT/port" ] && break; sleep 0.3; done
export OMMD_BASE_URL="http://127.0.0.1:$(cat "$ROOT/port")"
echo "  stub=$OMMD_BASE_URL；假 HOME=$HOME；$(timeout 20 "$BIN" --version </dev/null 2>&1 | head -1)"

# 送一句話：輸出存檔（供 AC-07 掃描），回傳 rc；STUBLINE＝本次 stub 記錄
send() { n=$((n+1)); : > "$ROOT/stub.log"
  timeout 60 "$BIN" -p "reply OK" </dev/null >"$OUT/p$n.txt" 2>&1; local rc=$?
  STUBLINE=$(tr '\n' ';' < "$ROOT/stub.log"); SENDOUT=$(grep -v 'note: --print' "$OUT/p$n.txt" | head -3 | mask | tr '\n' ' ')
  echo "    [-p #$n] rc=$rc stub:{${STUBLINE:-無請求}} 輸出：$SENDOUT"; return $rc; }
st() { n=$((n+1)); timeout 30 "$BIN" auth status "$@" </dev/null >"$OUT/s$n.txt" 2>&1; local rc=$?
  STATUS=$(head -c 600 "$OUT/s$n.txt"); echo "    [status #$n] rc=$rc $(mask <<<"$STATUS")"; return $rc; }
jv() { jq -r "$1" <<<"$STATUS" 2>/dev/null; }
login() { n=$((n+1)); printf '%s\n' "$1" | timeout 30 "$BIN" auth login --provider moda >"$OUT/l$n.txt" 2>&1; local rc=$?
  echo "    [login #$n] rc=$rc $(mask <"$OUT/l$n.txt" | head -2 | tr '\n' ' ')"; return $rc; }

# 1 AC-221-01（不退化）：只設 OMMD_API_KEY、無憑證庫 → -p 取得回應；status loggedIn:true/moda/api-key/env:OMMD_API_KEY，exit 0
echo "# AC-221-01"
export OMMD_API_KEY="$K"; st; R1=$?; send; P1=$?; S1=$STUBLINE; unset OMMD_API_KEY
if [ $R1 -eq 0 ] && [ "$(jv .loggedIn)" = true ] && [ "$(jv .activeProvider)" = moda ] && [ "$(jv .method)" = api-key ] \
   && [ "$(jv .source)" = env:OMMD_API_KEY ] && [ $P1 -eq 0 ] && grep -q 'x-api-key===K' <<<"$S1" && [ ! -e "$STORE" ]; then
  ok 1 "env K：-p 成功（stub x-api-key==K），status 四欄位相符"; else ng 1 "env K 不退化條件不符"; fi

# 2 AC-221-02（未登入）：無金鑰 → status loggedIn:false/source:none exit 0；-p 報錯並提示 ommd auth login，exit≠0
echo "# AC-221-02"
st; R2=$?; send; P2=$?
HINT=no; grep -q 'ommd auth login' "$OUT/p$n.txt" && HINT=yes; echo "    -p 錯誤訊息含 'ommd auth login'：$HINT"
if [ $R2 -eq 0 ] && [ "$(jv .loggedIn)" = false ] && [ "$(jv .source)" = none ] && [ $P2 -ne 0 ] && [ $HINT = yes ]; then
  ok 2 "未登入：status 正確，-p 失敗並提示 ommd auth login"; else ng 2 "未登入：status rc=$R2 loggedIn=$(jv .loggedIn) source=$(jv .source)；-p rc=$P2；提示 auth login=$HINT"; fi

# 3 AC-221-03（登入生效）：stdin 登入 K → exit 0；憑證檔 600／目錄 700；source credential-store；-p 取得回應
echo "# AC-221-03"
login "$K"; L3=$?
echo "    REQ 路徑 $REQ_STORE：$([ -e "$REQ_STORE" ] && echo 存在 || echo 不存在)；實際 $STORE：$(stat -c '%a' "$STORE" 2>/dev/null || echo 無)，目錄 $(stat -c '%a' "$(dirname "$STORE")" 2>/dev/null || echo 無)"
st; send; P3=$?; S3=$STUBLINE
if [ $L3 -eq 0 ] && [ "$(stat -c %a "$STORE" 2>/dev/null)" = 600 ] && [ "$(stat -c %a "$(dirname "$STORE")" 2>/dev/null)" = 700 ] \
   && [ "$(jv .source)" = credential-store ] && [ $P3 -eq 0 ] && grep -q '==K' <<<"$S3"; then
  ok 3 "登入後憑證庫生效，-p 以 K 成功"; else ng 3 "登入 rc=$L3、source=$(jv .source)、-p rc=$P3（stub:${S3:-無請求}）"; fi

# 4 AC-221-04（優先順序）：(a) 憑證庫 K＋OMMD_API_KEY=invalid → 成功；(b) settings providers.moda apiKey=invalid＋憑證庫 K → 失敗且 source 以 config: 開頭
echo "# AC-221-04"
export OMMD_API_KEY="$BAD"; st; SRC4A=$(jv .source); send; P4A=$?; S4A=$STUBLINE; unset OMMD_API_KEY
A4=no; [ $P4A -eq 0 ] && grep -q '==K' <<<"$S4A" && A4=yes
mkdir -p .claude; printf '{"providers":{"moda":{"apiKey":"%s"}}}\n' "$BAD" > .claude/settings.json
st; SRC4B=$(jv .source); send; P4B=$?; S4B=$STUBLINE
B4=no; [ $P4B -ne 0 ] && [[ "$SRC4B" == config:* ]] && B4=yes
# 輔助（不計分）：相容鍵 model.api_key=invalid
printf '{"model":{"name":"moda","endpoint":"%s","api_key":"%s"}}\n' "$OMMD_BASE_URL" "$BAD" > .claude/settings.json
echo "    輔助：settings model.api_key=invalid"; st; send; rm -rf .claude
echo "    (a) source=$SRC4A、-p rc=$P4A stub:{$S4A} → 憑證庫優先=$A4；(b) source=$SRC4B、-p rc=$P4B → 設定檔優先=$B4"
if [ $A4 = yes ] && [ $B4 = yes ]; then ok 4 "憑證庫 > env、設定檔 > 憑證庫"; else ng 4 "(a)=$A4 (b)=$B4"; fi

# 5 AC-221-05（更新）：以無效金鑰再登入 → -p 失敗；再以 K 登入 → 成功
echo "# AC-221-05"
login "$BAD"; send; P5A=$?
login "$K"; send; P5B=$?; S5B=$STUBLINE
if [ $P5A -ne 0 ] && [ $P5B -eq 0 ] && grep -q '==K' <<<"$S5B"; then ok 5 "覆寫生效"; else ng 5 "無效金鑰後 -p rc=$P5A（應≠0）；K 再登入後 -p rc=$P5B（應=0，stub:${S5B:-無請求}）"; fi

# 6 AC-221-06（登出失效）：logout → exit 0、憑證檔無 moda、loggedIn:false、-p 失敗；再 logout 仍 exit 0
echo "# AC-221-06"
n=$((n+1)); timeout 30 "$BIN" auth logout </dev/null >"$OUT/o$n.txt" 2>&1; O1=$?; echo "    [logout] rc=$O1 $(mask <"$OUT/o$n.txt" | head -2)"
HASMODA=$(jq '[.credentials[]?|select(.provider=="moda")]|length' "$STORE" 2>/dev/null || echo 0); echo "    憑證檔 moda 筆數=$HASMODA"
st; send; P6=$?
n=$((n+1)); timeout 30 "$BIN" auth logout </dev/null >"$OUT/o$n.txt" 2>&1; O2=$?; echo "    [logout 再次] rc=$O2 $(mask <"$OUT/o$n.txt" | head -2)"
if [ $O1 -eq 0 ] && [ "$HASMODA" = 0 ] && [ "$(jv .loggedIn)" = false ] && [ $P6 -ne 0 ] && [ $O2 -eq 0 ]; then
  ok 6 "登出後失效且冪等"; else ng 6 "logout rc=$O1、moda 筆數=$HASMODA、loggedIn=$(jv .loggedIn)、-p rc=$P6、再 logout rc=$O2"; fi

# 7 AC-221-07（不洩漏）：沙盒 HOME（除憑證檔）、全部 stdout/stderr、auth status --text、登入期間 ps → 不含 K
echo "# AC-221-07"
mkfifo "$ROOT/fifo"
( timeout 30 "$BIN" auth login --provider moda <"$ROOT/fifo" >"$OUT/l-ps.txt" 2>&1 ) & LP=$!
exec 7>"$ROOT/fifo"; sleep 1.5; ps -eo args > "$ROOT/ps.txt"; printf '%s\n' "$K" >&7; exec 7>&-; wait $LP
PSN=$(grep -c 'auth login' "$ROOT/ps.txt"); PSK=$(grep -cF -- "$K" "$ROOT/ps.txt")
export OMMD_API_KEY="$K"; timeout 30 "$BIN" auth status --text </dev/null >"$OUT/status-text.txt" 2>&1; unset OMMD_API_KEY
timeout 30 "$BIN" auth status --text </dev/null >>"$OUT/status-text.txt" 2>&1
HK=$(rg -l -uuu -F -- "$K" "$HOME" 2>/dev/null | grep -vxF "$STORE" | wc -l)
OK7=$(rg -l -uuu -F -- "$K" "$OUT" 2>/dev/null | wc -l)
SK=$(grep -cF -- "$K" "$ROOT/stub.log")
echo "    ps 擷取含 'auth login' 行數=$PSN、含 K=$PSK；HOME（除憑證檔）含 K 檔數=$HK；輸出擷取檔含 K 檔數=$OK7（共 $(ls "$OUT" | wc -l) 檔，含 status --text）；stub log 含 K=$SK"
if [ "$PSN" -ge 1 ] && [ "$PSK" -eq 0 ] && [ "$HK" -eq 0 ] && [ "$OK7" -eq 0 ]; then ok 7 "K 未出現在 ps、HOME（除憑證檔）、輸出、status --text"; else ng 7 "K 洩漏或 ps 未擷取到登入行程"; fi

# 8 AC-221-08（取消不殘留）：TTY 下 auth login 提示時送 Ctrl-C → exit≠0，憑證檔不存在或不變
echo "# AC-221-08"
H8A=$(sha256sum "$STORE" 2>/dev/null | cut -c1-16)
T8=$({ sleep 3; printf '\003'; sleep 4; } | timeout 20 script -qec "timeout --foreground 15 $BIN auth login --provider moda; echo EXIT=\$?" /dev/null 2>&1 | head -20 | tr -d '\r')
H8B=$(sha256sum "$STORE" 2>/dev/null | cut -c1-16); RC8=$(grep -o 'EXIT=[0-9]*' <<<"$T8" | head -1)
echo "    TTY 輸出：$(mask <<<"$T8" | tr '\n' ' ')；$RC8；憑證檔雜湊 前=$H8A 後=$H8B"
if [ -n "$RC8" ] && [ "$RC8" != EXIT=0 ] && [ "$H8A" = "$H8B" ]; then ok 8 "Ctrl-C 取消：$RC8、憑證檔不變"; else ng 8 "Ctrl-C 取消：${RC8:-未取得 exit}、雜湊 $H8A→$H8B"; fi

# 9 AC-221-09：互動 /login、/logout（需真實 TTY 操作）
skip 9 "以 herdr pane 實操，證據見 docs/acceptance/SA-221.md"

rm -f "$STORE"
exit $fail
