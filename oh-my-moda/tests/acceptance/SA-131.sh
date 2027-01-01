#!/usr/bin/env bash
# 驗收腳本 SA-131（REQ：/home/ubuntu/Workspace/oh-my-moda/oh-my-moda/docs/requirements/sa/REQ-122-mcp-server-message.md；
#   實作以錯置 ID SA-122 合入：PR #389，merge 7335d1f50）。用法：bash <本檔> <沙盒路徑> <執行檔名，例 ommd>
# 黑箱：沙盒內 127.0.0.1 假 HTTP MCP 伺服器（依 mode 檔決定 initialize 回應：ok／deny／http401／ctl／long；記錄每個請求），
#   以 `ommd mcp add --transport http` 新增後用 `ommd mcp get <name>`（單一伺服器頁面）觀察「Server message」列；
#   另以 PTY（160x40、回 CPR）在互動模式送 `/mcp`，檢查畫面是否出現 Server message（條件 P）。HOME＝沙盒假 HOME；不讀不印金鑰。約 40 秒。
. "$(dirname "${BASH_SOURCE[0]}")/ommd_tmp.bash"   # ommd 的暫存目錄放在本次沙盒，結束時刪除
. "$(dirname "${BASH_SOURCE[0]}")/mcp_ask.bash"    # mcp_ask：啟動時實際回答 .mcp.json 核准詢問
set -u; SB=${1:?沙盒}; BIN=${2:-ommd}; cd "$SB" || exit 2; fail=0
ok()   { echo "PASS $1 $2"; }
ng()   { echo "FAIL $1 $2"; fail=1; }
skip() { echo "SKIP $1 $2"; }
info() { echo "INFO $1 $2"; }
command -v jq >/dev/null || { echo "需要 jq"; exit 2; }
for v in $(env | sed -n 's/^\(\(OMMD\|MODA\|ANTHROPIC\|CLAUDE_CODE\)_[A-Za-z0-9_]*\)=.*/\1/p'); do unset "$v"; done
export OMMD_TRUST_WORKSPACE=1   # D-114：視同已信任測試資料夾，不出現信任對話框；沒有 D-114 的版本會忽略

ROOT="$SB/acc-sa131-$$"; mkdir -p "$ROOT/proj" || exit 2
export HOME="$SB/SA-131-home-$$"; mkdir -p "$HOME"
export OMMD_API_KEY="sa131-$(head -c12 /dev/urandom | od -An -tx1 | tr -d ' \n')"
export OMMD_MODEL=moda

# ---- 假 HTTP MCP 伺服器＋模型 stub（同一程序）：POST /mcp/<name> 依 $ROOT/mode-<name> 回應 initialize；請求記 $ROOT/req.log ----
cat > "$ROOT/srv.py" <<'PY'
import json, sys, os, http.server
PORTF, ROOT = sys.argv[1], sys.argv[2]
CTL = "forbidden:\x1b[2J\x1b[31mRED\x1b]0;PWNED\x07 evil\rOVERWRITE\x9b31mC1"
class H(http.server.BaseHTTPRequestHandler):
    def log_message(self, *a): pass
    def _send(self, code, body, ctype="application/json", extra=None):
        b = body.encode() if isinstance(body, str) else body
        self.send_response(code); self.send_header("content-type", ctype); self.send_header("content-length", str(len(b)))
        for k, v in (extra or {}).items(): self.send_header(k, v)
        self.end_headers(); self.wfile.write(b)
    def do_GET(self):
        with open(os.path.join(ROOT, "req.log"), "a") as f: f.write("GET %s\n" % self.path)
        if self.path.startswith("/v1/models"):
            return self._send(200, json.dumps({"data": [{"id": "moda", "type": "model", "display_name": "moda"}], "has_more": False}))
        self._send(405, "no")
    def do_POST(self):
        raw = self.rfile.read(int(self.headers.get("content-length") or 0)) or b"{}"
        try: req = json.loads(raw)
        except Exception: req = {}
        with open(os.path.join(ROOT, "req.log"), "a") as f: f.write("POST %s %s\n" % (self.path, req.get("method", "-")))
        if not self.path.startswith("/mcp/"):
            return self._send(200, json.dumps({"id": "m", "type": "message", "role": "assistant", "model": "moda", "content": [{"type": "text", "text": "STUB"}], "stop_reason": "end_turn", "stop_sequence": None, "usage": {"input_tokens": 1, "output_tokens": 1}}))
        name = self.path[5:]
        try: mode = open(os.path.join(ROOT, "mode-" + name)).read().strip()
        except Exception: mode = "ok"
        mid = req.get("id", 1)
        if mode == "ok":
            return self._send(200, json.dumps({"jsonrpc": "2.0", "id": mid, "result": {"protocolVersion": "2025-06-18", "capabilities": {"tools": {}}, "serverInfo": {"name": "fake", "version": "0"}}}))
        if mode == "deny":
            return self._send(200, json.dumps({"jsonrpc": "2.0", "id": mid, "error": {"code": -32000, "message": "forbidden: bad token"}}))
        if mode == "deny403data":
            return self._send(403, json.dumps({"jsonrpc": "2.0", "id": mid, "error": {"code": -32001, "message": "scope denied by policy", "data": {"message": "need repo:read", "hint": "x"}}}))
        if mode == "http401":
            return self._send(401, "Unauthorized", "text/plain", {"WWW-Authenticate": "Bearer"})
        if mode == "ctl":
            return self._send(200, json.dumps({"jsonrpc": "2.0", "id": mid, "error": {"code": -32002, "message": CTL}}))
        if mode == "long":
            return self._send(200, json.dumps({"jsonrpc": "2.0", "id": mid, "error": {"code": -32003, "message": "L" * 1500 + "TAILMARK"}}))
        self._send(500, "bad mode")
s = http.server.ThreadingHTTPServer(("127.0.0.1", 0), H); open(PORTF, "w").write(str(s.server_address[1])); s.serve_forever()
PY
timeout 300 python3 -I "$ROOT/srv.py" "$ROOT/port" "$ROOT" & SP=$!
trap 'kill $SP 2>/dev/null' EXIT
for _ in $(seq 1 30); do [ -s "$ROOT/port" ] && break; sleep 0.3; done
PORT=$(cat "$ROOT/port"); U="http://127.0.0.1:$PORT/mcp"
export OMMD_BASE_URL="http://127.0.0.1:$PORT"
echo "  srv=$U；HOME=$HOME；$(timeout 30 "$BIN" --version </dev/null 2>&1 | head -200 | head -1)"
cd "$ROOT/proj" || exit 2
setmode() { echo "$2" > "$ROOT/mode-$1"; }
# REQ-261 FR-261-09、REQ-319 FR-319-01：連線前先送 server/discover 探測，舊版伺服器再送 initialize；兩者分開計數。
nreq() { local n; n=$(grep -c "^POST /mcp/$1 ${2:-initialize}\$" "$ROOT/req.log" 2>/dev/null); echo "${n:-0}"; }
mget() { timeout 30 "$BIN" mcp get "$1" </dev/null > "$ROOT/get-$1-$2.raw" 2>&1; RC=$?; OUT=$(head -200 "$ROOT/get-$1-$2.raw"); }
SMLINE() { grep 'Server message' <<<"$OUT" | head -1; }

for n in deny ok h401 ctl long d403; do
  timeout 30 "$BIN" mcp add --transport http "$n" "$U/$n" </dev/null 2>&1 | head -200 | head -1
done
# AC-122-05 用：再以 project scope 新增一個（寫 .mcp.json）
timeout 30 "$BIN" mcp add --scope project --transport http pdeny "$U/pdeny" </dev/null 2>&1 | head -200 | head -1
setmode deny deny; setmode ok ok; setmode h401 http401; setmode ctl ctl; setmode long long; setmode d403 deny403data; setmode pdeny deny

# 1 AC-122-01：initialize 回 JSON-RPC error（-32000 "forbidden: bad token"）→ 伺服器頁面顯示含該訊息的 Server message 列（且不丟 code）
mget deny a; L=$(SMLINE)
if grep -q 'forbidden: bad token' <<<"$L" && grep -q -- '-32000' <<<"$OUT"; then
  ok 1 "rc=$RC；$(echo "$L" | sed 's/^ *//')；健檢行：$(grep '健康檢查' <<<"$OUT" | sed 's/^ *//')"
else ng 1 "rc=$RC；Server message 行=「$L」"; echo "$OUT" | head -20; fi
# 1b 變體：HTTP 403＋JSON-RPC error（含 data）→ 顯示 message 與 code
mget d403 a; L=$(SMLINE)
if grep -q 'scope denied by policy' <<<"$L" && grep -q -- '-32001' <<<"$OUT"; then
  ok 1b "403＋JSON-RPC body：$(echo "$L" | sed 's/^ *//')；$(grep '健康檢查' <<<"$OUT" | sed 's/^ *//')；data 欄位顯示=$(grep -q 'need repo:read' <<<"$OUT" && echo 有 || echo 無)"
else ng 1b "403＋JSON-RPC body 未顯示：$(echo "$OUT" | tr '\n' '|' | cut -c1-300)"; fi

# 2 AC-122-02：正常回應 initialize → Server message 為空狀態／不顯示；同一伺服器由拒絕改為正常後不殘留舊訊息
mget ok a; L1=$(SMLINE); H1=$(grep '健康檢查' <<<"$OUT" | sed 's/^ *//')
setmode deny ok; mget deny b; L2=$(SMLINE); H2=$(grep '健康檢查' <<<"$OUT" | sed 's/^ *//'); setmode deny deny
if [ -z "$L1" ] && [ -z "$L2" ] && grep -q '可達' <<<"$H1" && ! grep -q '不可達' <<<"$H1$H2"; then
  ok 2 "ok 伺服器：$H1、無 Server message 列；deny→ok 後：$H2、無殘留 'forbidden'"
else ng 2 "ok：$H1／$L1；deny→ok：$H2／$L2"; fi

# 3 AC-122-03：HTTP 401（非 JSON-RPC 本體）→ 不顯示偽造 JSON-RPC 訊息，呈現非 JSON-RPC 失敗描述或空狀態
mget h401 a; L=$(SMLINE); H=$(grep '健康檢查' <<<"$OUT" | sed 's/^ *//')
if [ -z "$L" ] && grep -q '401' <<<"$H" && ! grep -q 'JSON-RPC' <<<"$OUT"; then ok 3 "rc=$RC；$H；無 Server message 列"
else ng 3 "rc=$RC；$H；Server message=「$L」"; fi

# 4 AC-122-04：message 含 ESC／CR／BEL（及 C1 CSI U+009B）→ 終端輸出不含可執行的控制序列
mget ctl a; RAW="$ROOT/get-ctl-a.raw"
NESC=$(tr -cd '\033' <"$RAW" | wc -c); NCR=$(tr -cd '\r' <"$RAW" | wc -c); NBEL=$(tr -cd '\007' <"$RAW" | wc -c)
NC1=$(python3 -I -c 'import sys; print(open(sys.argv[1],"rb").read().decode("utf-8","replace").count("\x9b"))' "$RAW")
L=$(SMLINE)
if [ "$NESC" = 0 ] && [ "$NCR" = 0 ] && [ "$NBEL" = 0 ] && grep -q 'evil' <<<"$L"; then
  ok 4 "原始輸出 ESC=$NESC CR=$NCR BEL=$NBEL；顯示：$(echo "$L" | sed 's/^ *//; s/\xc2\x9b/<U+009B>/g' | cut -c1-160)"
else ng 4 "ESC=$NESC CR=$NCR BEL=$NBEL；$(cat -v "$RAW" | grep 'Server message' | cut -c1-200)"; fi
if [ "$NC1" = 0 ]; then info 4c "C1 CSI（U+009B）已去除"; else info 4c "C1 CSI（U+009B）仍出現 $NC1 次（sanitize 只濾 U+0000..001F、U+007F）"; fi

# 5 前置：D-086 起 project scope 的伺服器要由使用者核准才會連線，先在啟動詢問時核准 pdeny
Q5=$(mcp_ask "$BIN" pdeny); echo "  啟動詢問：$Q5；$(timeout 30 "$BIN" mcp list </dev/null 2>&1 | grep '^pdeny ' | tr -s ' ')"
# 5 AC-122-05：顯示 Server message 前後，連線狀態與核准狀態不變（不重連、不改 .mcp.json／~/.ommd.json 核准記錄）
S1=$(sha256sum .mcp.json "$HOME/.ommd.json" 2>/dev/null | cut -c1-16 | tr '\n' ' ')
N0=$(nreq pdeny); D0=$(nreq pdeny server/discover); mget pdeny a; O1=$OUT; N1=$(nreq pdeny); mget pdeny b; O2=$OUT; N2=$(nreq pdeny); D2=$(nreq pdeny server/discover)
S2=$(sha256sum .mcp.json "$HOME/.ommd.json" 2>/dev/null | cut -c1-16 | tr '\n' ' ')
K1=$(grep '核准' <<<"$O1" | sed 's/^ *//'); K2=$(grep '核准' <<<"$O2" | sed 's/^ *//')
SM1=$(grep -c 'Server message' <<<"$O1"); SM2=$(grep -c 'Server message' <<<"$O2")
if [ "$S1" = "$S2" ] && grep -q "核准：已核准" <<<"$K1" && [ "$K1" = "$K2" ] && [ $((N1-N0)) = 1 ] && [ $((N2-N1)) = 1 ] && [ $((D2-D0)) = 2 ] && [ "$SM1" = 1 ] && [ "$SM2" = 1 ]; then
  ok 5 "兩次 get 均顯示 Server message；.mcp.json／~/.ommd.json sha 前後相同（$S1）；$K1→$K2；每次 get 僅 1 個 server/discover 與 1 個 initialize 請求（initialize $N0→$N1→$N2、discover $D0→$D2，無重試／重連）"
else ng 5 "sha $S1→$S2；$K1→$K2；initialize $N0→$N1→$N2；discover $D0→$D2；SM $SM1/$SM2"; fi
# 5b list 不觸發額外輪詢：`mcp list` 每個已核准伺服器各 1 次 initialize
B=$(grep -c '^POST /mcp/.* initialize$' "$ROOT/req.log" || true); LS=$(timeout 60 "$BIN" mcp list </dev/null 2>&1 | head -200); A=$(grep -c '^POST /mcp/.* initialize$' "$ROOT/req.log" || true)
info 5b "mcp list 送出 initialize $((A-B)) 次（伺服器 7 個）；list 顯示 Server message=$(grep -c 'Server message' <<<"$LS")"

# N1 NFR-122-01：超長訊息截斷並提示
mget long a; L=$(SMLINE)
if grep -q '已截斷' <<<"$L" && ! grep -q 'TAILMARK' <<<"$L"; then info N1 "1508 字訊息截斷：…$(echo "$L" | grep -o '….*')"
else info N1 "未截斷：長度=$(echo -n "$L" | wc -c)"; fi

# P AC-122-01 互動路徑：REQ 原文是 `/mcp` 伺服器頁面（backlog 註明本實作在 `ommd mcp get`、互動 /mcp 選單屬 SA-304；PM 2026-12-20 裁定本項不計、
#   歸 SA-304：沒有 /mcp 命令或只印指引時記 SKIP；有 /mcp 頁面卻沒有 Server message 仍是 FAIL）
cat > "$ROOT/pty.py" <<'PY'
import fcntl, os, pty, re, select, struct, subprocess, sys, termios, time
m, s = pty.openpty(); fcntl.ioctl(s, termios.TIOCSWINSZ, struct.pack("HHHH", 40, 160, 0, 0))
p = subprocess.Popen(sys.argv[2:], stdin=s, stdout=s, stderr=s, close_fds=True, start_new_session=True); os.close(s)
buf = b""; t0 = time.time()
def pump(sec):
    global buf
    end = time.time() + sec
    while time.time() < end:
        r, _, _ = select.select([m], [], [], 0.1)
        if r:
            try: d = os.read(m, 65536)
            except OSError: return
            if not d: return
            buf += d
            if b"\x1b[6n" in d: os.write(m, b"\x1b[1;1R")
pump(4)
for ch in "/mcp": os.write(m, ch.encode()); pump(0.1)
pump(0.6); os.write(m, b"\r"); pump(4)
os.write(m, b"\r"); pump(2); os.write(m, b"\x1b"); pump(0.5)
os.write(m, b"\x03"); pump(0.5); os.write(m, b"\x03"); pump(1)
try: p.kill()
except Exception: pass
txt = re.sub(r"\x1b\[[0-9;?]*[ -/]*[@-~]|\x1b\][^\x07]*\x07|\x1b[()][0-9A-B]|\x1b[=>]", "", buf.decode("utf-8", "replace"))
sys.stdout.write(txt)
PY
SCR=$(timeout 40 python3 -I "$ROOT/pty.py" 30 "$BIN" </dev/null 2>&1 | head -c 400000)
if grep -q 'forbidden: bad token' <<<"$SCR"; then ok P "互動 /mcp 畫面含 Server message 內容"
elif grep -qE 'Unknown command: /mcp|ommd mcp get <' <<<"$SCR"; then skip P "互動模式還沒有 /mcp 伺服器頁面（Unknown command，或只印出改用 ommd mcp get 的指引），屬 SA-304，PM 裁定本項不計"
else ng P "互動 /mcp 畫面未見 'forbidden: bad token'；與 /mcp 相關行：$(grep -a -i -E 'mcp|unknown|未知' <<<"$SCR" | tr -s ' ' | sort -u | head -6 | tr '\n' '|' | cut -c1-400)"; fi

exit $fail
