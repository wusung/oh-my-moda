#!/usr/bin/env bash
# 驗收腳本 D-091（REQ：/home/ubuntu/Workspace/oh-my-moda/oh-my-moda/docs/requirements/sa/REQ-122-mcp-server-message.md，FR-122-06、AC-122-04；
#   實作併入 D-181 的 PR #687，main a89239f4c）。用法：bash <本檔> <沙盒路徑> <執行檔名，例 ommd>
# 黑箱：沙盒內 127.0.0.1 假 HTTP MCP 伺服器，initialize 回 JSON-RPC error，其 message 含 C0／DEL／C1 控制字元；
#   以 `ommd mcp add --transport http` 新增後用 `ommd mcp get <name>` 觀察「Server message」列與整段輸出的位元組。
#   C1 範圍 U+0080..U+009F 全數測試（含 U+009B 8-bit CSI）。HOME 隔離於沙盒。約 15 秒。
. "$(dirname "${BASH_SOURCE[0]}")/ommd_tmp.bash"   # ommd 的暫存目錄放在本次沙盒，結束時刪除
set -u; SB=${1:?沙盒}; BIN=${2:-ommd}; cd "$SB" || exit 2; fail=0
ok()   { echo "PASS $1 $2"; }
ng()   { echo "FAIL $1 $2"; fail=1; }
skip() { echo "SKIP $1 $2"; }
info() { echo "INFO $1 $2"; }
command -v python3 >/dev/null || { echo "需要 python3"; exit 2; }
for v in $(env | sed -n 's/^\(\(OMMD\|MODA\|ANTHROPIC\|CLAUDE_CODE\)_[A-Za-z0-9_]*\)=.*/\1/p'); do unset "$v"; done

ROOT="$SB/acc-d091-$$"; mkdir -p "$ROOT/proj" || exit 2
export HOME="$SB/D-091-home-$$"; mkdir -p "$HOME"
cd "$ROOT/proj" || exit 2

# ---- 假 HTTP MCP 伺服器：POST /mcp/<name> 依 $ROOT/mode-<name> 回應 initialize ----
cat > "$ROOT/srv.py" <<'PY'
import json, sys, os, http.server
PORTF, ROOT = sys.argv[1], sys.argv[2]
# ctl：ESC、CR、BEL、8-bit CSI（U+009B）、C1 NEL（U+0085）、DEL（U+007F）與可讀文字
CTL = "forbidden:\x1b[2J\x1b[31mRED\x1b]0;PWNED\x07 evil\rOVERWRITE\x9b31mC1\x85NEL\x7fDEL KEEP-CTL"
# c1：U+0080..U+009F 全部 32 個，前後夾可讀文字
C1 = "pre-" + "".join(chr(c) for c in range(0x80, 0xA0)) + "-KEEP-C1"
class H(http.server.BaseHTTPRequestHandler):
    def log_message(self, *a): pass
    def _send(self, code, body, ctype="application/json"):
        b = body.encode() if isinstance(body, str) else body
        self.send_response(code); self.send_header("content-type", ctype); self.send_header("content-length", str(len(b)))
        self.end_headers(); self.wfile.write(b)
    def do_GET(self):
        self._send(405, "no")
    def do_POST(self):
        raw = self.rfile.read(int(self.headers.get("content-length") or 0)) or b"{}"
        try: req = json.loads(raw)
        except Exception: req = {}
        name = self.path[5:] if self.path.startswith("/mcp/") else ""
        try: mode = open(os.path.join(ROOT, "mode-" + name)).read().strip()
        except Exception: mode = "ok"
        mid = req.get("id", 1)
        if mode == "ctl":
            return self._send(200, json.dumps({"jsonrpc": "2.0", "id": mid, "error": {"code": -32002, "message": CTL}}))
        if mode == "c1":
            return self._send(200, json.dumps({"jsonrpc": "2.0", "id": mid, "error": {"code": -32003, "message": C1}}))
        return self._send(200, json.dumps({"jsonrpc": "2.0", "id": mid, "result": {"protocolVersion": "2025-06-18", "capabilities": {}, "serverInfo": {"name": "fake", "version": "0"}}}))
s = http.server.ThreadingHTTPServer(("127.0.0.1", 0), H); open(PORTF, "w").write(str(s.server_address[1])); s.serve_forever()
PY
timeout 300 python3 -I "$ROOT/srv.py" "$ROOT/port" "$ROOT" & SP=$!
trap 'kill $SP 2>/dev/null' EXIT
for _ in $(seq 1 30); do [ -s "$ROOT/port" ] && break; sleep 0.3; done
PORT=$(cat "$ROOT/port"); U="http://127.0.0.1:$PORT/mcp"

setmode() { echo "$2" > "$ROOT/mode-$1"; }
mget() { timeout 30 "$BIN" mcp get "$1" </dev/null > "$ROOT/get-$1.raw" 2>&1; RC=$?; OUT=$(cat "$ROOT/get-$1.raw"); }

for n in ctl c1; do
  timeout 30 "$BIN" mcp add --transport http "$n" "$U/$n" </dev/null >/dev/null 2>&1
done
setmode ctl ctl; setmode c1 c1

# 以 Python 逐項統計（位元組與碼點），避免 shell 對 UTF-8 與控制字元的處理差異
stat_py() {
  python3 -I - "$1" <<'PY'
import sys, re
raw = open(sys.argv[1], "rb").read()
t = raw.decode("utf-8", "replace")
c1 = sorted({hex(ord(ch)) for ch in t if 0x80 <= ord(ch) <= 0x9F})
c0 = sorted({hex(ord(ch)) for ch in t if (ord(ch) <= 0x1F and ch not in "\n\t") or ord(ch) == 0x7F})
lines = [l for l in t.splitlines() if "Server message" in l]
print("C1=%s" % ",".join(c1) if c1 else "C1=無")
print("C0=%s" % ",".join(c0) if c0 else "C0=無")
print("SM=%s" % (lines[0].strip() if lines else "無"))
print("KEEP_CTL=%s KEEP_C1=%s FORBID=%s" % ("KEEP-CTL" in t, "KEEP-C1" in t, "forbidden" in t))
PY
}

# 1 FR-122-06：U+009B（8-bit CSI）不得出現在 `ommd mcp get` 的輸出
mget ctl; S1=$(stat_py "$ROOT/get-ctl.raw")
if grep -q '0x9b' <<<"$S1"; then
  ng 1 "rc=$RC；U+009B 仍出現：$(echo "$S1" | head -1)"
else
  ok 1 "rc=$RC；ctl 訊息輸出不含 U+009B；$(echo "$S1" | head -1)"
fi

# 2 FR-122-06：U+0080..U+009F 全 32 個都不得出現（c1 模式），且前後的可讀文字保留
mget c1; S2=$(stat_py "$ROOT/get-c1.raw")
if grep -q 'C1=無' <<<"$S2" && grep -q 'KEEP_C1=True' <<<"$S2"; then
  ok 2 "rc=$RC；U+0080..U+009F 全數不出現；可讀文字 KEEP-C1 保留"
else
  ng 2 "rc=$RC；$(echo "$S2" | head -2 | tr '\n' ' ')"
fi

# 3 AC-122-04（回歸）：ESC、CR、BEL 與 DEL 不出現在輸出（ctl 模式）
mget ctl; S3=$(stat_py "$ROOT/get-ctl.raw")
if grep -q 'C0=無' <<<"$S3"; then
  ok 3 "rc=$RC；ctl 訊息輸出不含 C0 控制字元（ESC、CR、BEL）與 DEL"
else
  ng 3 "rc=$RC；$(echo "$S3" | sed -n 2p)"
fi

# 4 AC-122-01（回歸）：去除控制字元後，可讀文字仍顯示（Server message 列存在，含 forbidden 與 KEEP-CTL）
if grep -q 'SM=.*forbidden' <<<"$S3" && grep -q 'KEEP_CTL=True' <<<"$S3" && grep -q 'FORBID=True' <<<"$S3"; then
  ok 4 "Server message 列保留可讀文字：$(grep '^SM=' <<<"$S3" | cut -c1-160)"
else
  ng 4 "$(grep '^SM=' <<<"$S3" | cut -c1-160)；$(grep '^KEEP' <<<"$S3")"
fi

# 5 整段輸出位元組檢查（ctl）：無 ESC（0x1B）、無 0xC2 0x9B（U+009B 的 UTF-8）
NESC=$(tr -cd '\033' < "$ROOT/get-ctl.raw" | wc -c); N9B=$(python3 -I -c 'import sys; print(open(sys.argv[1],"rb").read().count(b"\xc2\x9b"))' "$ROOT/get-ctl.raw")
if [ "$NESC" = 0 ] && [ "$N9B" = 0 ]; then ok 5 "整段輸出 ESC=0、UTF-8 U+009B=0"; else ng 5 "ESC=$NESC、C2 9B=$N9B"; fi

info 6 "D-091 的 sanitize 修正在 server_message.rs；本腳本只做黑箱輸出判定，未讀原始碼。"
exit $fail
