#!/usr/bin/env bash
# 驗收腳本 D-245（代理網址格式錯誤時不得改為直接連線；Claude Code 行為對齊）。
# REQ：/home/ubuntu/Workspace/oh-my-moda/oh-my-moda/docs/requirements/sa/REQ-327-network-config.md（AC-327-09：P5、P6、K5、K5b、K5c；backlog D-245 列加測 ommd --version）
# 用法：python3 -I /home/ubuntu/Workspace/oh-my-moda/scripts/py/moda_env.py bash <本檔> <沙盒路徑> <執行檔名，例 ommd>
# 限制（harness）：moda_env.py 強制 OMMD_BASE_URL=http://127.0.0.1:4000（真實 moda 代理），因此端點一律是 http；
#   https 端點的 K5 半邊無法在此執行，列 SKIP。代理為本腳本內的正向代理（記錄 absolute-form 與 CONNECT），只記數、不偽造回覆。
# 帳號密碼以假值 u245／pw245 置於代理網址；任何輸出都不得出現 pw245。
. "$(dirname "${BASH_SOURCE[0]}")/ommd_tmp.bash"   # ommd 的暫存目錄放在本次沙盒，結束時刪除
set -u; SB=${1:?沙盒}; BIN=${2:-ommd}; cd "$SB" || exit 2; fail=0
MOE=/home/ubuntu/Workspace/oh-my-moda/scripts/py/moda_env.py
REAL_HOME=$HOME                                    # moda_env 以真 HOME 讀金鑰；子行程換成假 HOME（INCIDENT-claude-json-purge）
ROOT=$(mktemp -d "$SB/acc-D-245-XXXXXX") || exit 2
FH="$ROOT/home"; mkdir -p "$FH/.ommd" "$ROOT/proj" || exit 2
cd "$ROOT/proj" || exit 2
ok()   { echo "PASS $1 $2"; }
ng()   { echo "FAIL $1 $2"; fail=1; }
skip() { echo "SKIP $1 $2"; }

cat > "$ROOT/proxy.py" <<'PY'
import http.server, http.client, socket, sys, select, urllib.parse
PORTF, LOGF = sys.argv[1], sys.argv[2]
def log(s):
    with open(LOGF, "a") as f: f.write(s + "\n")
class PX(http.server.BaseHTTPRequestHandler):
    protocol_version = "HTTP/1.1"
    def log_message(self, *a): pass
    def do_CONNECT(self):
        log("CONNECT " + self.path)
        host, _, port = self.path.rpartition(":")
        try: up = socket.create_connection((host, int(port)), timeout=10)
        except OSError: return self.send_error(502)
        self.send_response(200, "Connection established"); self.end_headers()
        conns = [self.connection, up]
        while True:
            r, _, _ = select.select(conns, [], [], 60)
            if not r: break
            done = False
            for s in r:
                d = s.recv(65536)
                if not d: done = True; break
                (up if s is self.connection else self.connection).sendall(d)
            if done: break
        up.close()
    def _fwd(self):
        log(self.command + " " + self.path)
        u = urllib.parse.urlsplit(self.path)
        n = int(self.headers.get("content-length") or 0)
        body = self.rfile.read(n) if n else None
        hd = {k: v for k, v in self.headers.items() if k.lower() not in ("proxy-authorization", "proxy-connection", "connection")}
        c = http.client.HTTPConnection(u.hostname, u.port or 80, timeout=60)
        c.request(self.command, (u.path or "/") + ("?" + u.query if u.query else ""), body=body, headers=hd)
        r = c.getresponse(); data = r.read()
        self.send_response(r.status)
        for k, v in r.getheaders():
            if k.lower() not in ("transfer-encoding", "connection", "content-length"): self.send_header(k, v)
        self.send_header("content-length", str(len(data))); self.end_headers(); self.wfile.write(data)
    do_GET = do_POST = _fwd
srv = http.server.ThreadingHTTPServer(("127.0.0.1", 0), PX)
open(PORTF, "w").write(str(srv.server_address[1])); srv.serve_forever()
PY
PLOG="$ROOT/proxy.log"; : > "$PLOG"
python3 -I "$ROOT/proxy.py" "$ROOT/px.port" "$PLOG" & PXP=$!
trap 'kill $PXP 2>/dev/null' EXIT
for _ in $(seq 1 50); do [ -s "$ROOT/px.port" ] && break; sleep 0.2; done
PX="127.0.0.1:$(cat "$ROOT/px.port")"

pxn() { [ -s "$PLOG" ] && wc -l < "$PLOG" | tr -d ' ' || echo 0; }
# run <tag> "<VAR=VAL 空白分隔，可空>" <ommd 參數…>；設定 RC、OUT（輸出檔）、PXD（本次經代理的紀錄行數）
run() { local tag=$1 envs=$2; shift 2; local before; before=$(pxn)
  # shellcheck disable=SC2086
  env -u HTTP_PROXY -u HTTPS_PROXY -u ALL_PROXY -u NO_PROXY -u http_proxy -u https_proxy -u all_proxy -u no_proxy \
      $envs HOME="$REAL_HOME" MODA_ENV_CHILD_HOME="$FH" timeout 420 python3 -I "$MOE" "$BIN" "$@" </dev/null >"$ROOT/$tag.out" 2>&1
  RC=$?; OUT="$ROOT/$tag.out"; PXD=$(( $(pxn) - before ))
  echo "  [$tag] rc=$RC 經代理紀錄=$PXD 輸出尾端：$(tail -c 400 "$OUT" | tr '\n' ' ' | cut -c1-400)"
}
leak() { grep -q 'pw245' "$1" && echo 1 || echo 0; }

# P5：代理沒有寫 http://（HTTP_PROXY，http 端點）→ 經代理，成功
run P5 "HTTP_PROXY=$PX" -p hi
if [ "$RC" = 0 ] && [ "$PXD" -ge 1 ] && grep -q 'POST http://127.0.0.1:4000/v1/messages' "$PLOG"; then
  ok P5 "代理無 scheme 仍經代理：rc=0，代理收到 $PXD 筆（含 POST http://127.0.0.1:4000/v1/messages）"
else ng P5 "rc=$RC 代理紀錄=$PXD 筆（期望 rc=0 且經代理）"; fi

# P6：代理網址無法解析（格式錯誤，含假帳號密碼）→ 啟動時報錯 exit 1，沒有送出請求、不改為直接連線
run P6 "HTTPS_PROXY=http://u245:pw245@[::1" -p hi
if [ "$RC" = 1 ] && grep -q 'HTTPS_PROXY' "$OUT" && [ "$PXD" = 0 ] && [ "$(leak "$OUT")" = 0 ]; then
  ok P6 "HTTPS_PROXY 格式錯誤：exit 1、訊息含變數名稱與正確格式、代理 0 筆、輸出不含 pw245"
else ng P6 "rc=$RC 代理=$PXD 筆 含變數名=$(grep -c HTTPS_PROXY "$OUT") 洩漏=$(leak "$OUT")"; fi

# P6 加 NO_PROXY 涵蓋端點 → 仍 exit 1（PM 測項）
run P6n "HTTPS_PROXY=http://u245:pw245@[::1 NO_PROXY=127.0.0.1" -p hi
if [ "$RC" = 1 ] && grep -q 'HTTPS_PROXY' "$OUT" && [ "$PXD" = 0 ] && [ "$(leak "$OUT")" = 0 ]; then
  ok P6n "格式錯誤加 NO_PROXY 涵蓋端點：exit 1、代理 0 筆、不含 pw245"
else ng P6n "rc=$RC 代理=$PXD 筆 洩漏=$(leak "$OUT")"; fi

# V：不送出請求的命令（ommd --version）不受格式錯誤代理影響（backlog D-245 範圍註記）
run V "HTTPS_PROXY=http://u245:pw245@[::1" --version
if [ "$RC" = 0 ] && grep -q 'oh my jet' "$OUT"; then ok V "--version 在 HTTPS_PROXY 格式錯誤下正常：rc=0、輸出版本"
else ng V "rc=$RC 輸出=$(head -c 200 "$OUT")"; fi

# K5：ALL_PROXY 無法解析（DNS 失敗，含假帳號密碼，http 端點）→ 不改為直接連線；exit 1、訊息含 ALL_PROXY 與正確格式、代理 0 筆
run K5 "ALL_PROXY=http://u245:pw245@nohost-d245.invalid:3128" -p hi
if [ "$RC" = 1 ] && grep -q 'ALL_PROXY' "$OUT" && [ "$PXD" = 0 ] && [ "$(leak "$OUT")" = 0 ]; then
  ok K5 "ALL_PROXY 無法解析：exit 1、訊息含 ALL_PROXY、代理 0 筆、不含 pw245、沒有直接連線"
else ng K5 "rc=$RC 代理=$PXD 筆 含 ALL_PROXY=$(grep -c ALL_PROXY "$OUT") 洩漏=$(leak "$OUT")（完整輸出見 $OUT）"; fi
skip K5-https "https 端點半邊：moda_env.py 強制 OMMD_BASE_URL=http://127.0.0.1:4000，harness 無法設 https 端點；原始碼證據，未黑箱：rg -n ALL_PROXY /home/ubuntu/Workspace/oh-my-moda/oh-my-moda/crates"

# K5b：K5 加 NO_PROXY 涵蓋端點 → 直接連線，成功，代理 0 筆
run K5b "ALL_PROXY=http://u245:pw245@nohost-d245.invalid:3128 NO_PROXY=127.0.0.1" -p hi
if [ "$RC" = 0 ] && [ "$PXD" = 0 ] && [ -n "$(grep -v '^$' "$OUT")" ] && [ "$(leak "$OUT")" = 0 ]; then
  ok K5b "ALL_PROXY 無法解析＋NO_PROXY 涵蓋端點：rc=0、直接連線（代理 0 筆）"
else ng K5b "rc=$RC 代理=$PXD 筆"; fi

# K5c：K5 另設可用的 HTTP_PROXY → 使用 HTTP_PROXY，成功
run K5c "ALL_PROXY=http://u245:pw245@nohost-d245.invalid:3128 HTTP_PROXY=$PX" -p hi
if [ "$RC" = 0 ] && [ "$PXD" -ge 1 ] && [ "$(leak "$OUT")" = 0 ]; then
  ok K5c "ALL_PROXY 無法解析＋可用 HTTP_PROXY：rc=0、經 HTTP_PROXY（代理 $PXD 筆）"
else ng K5c "rc=$RC 代理=$PXD 筆 洩漏=$(leak "$OUT")"; fi

exit $fail
