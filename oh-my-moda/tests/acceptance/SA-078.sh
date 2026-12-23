#!/usr/bin/env bash
# 驗收腳本 SA-078（--startup-download）— rc.11 重驗（部署 cfb2fef21）。
# 用法：bash <本檔> <沙盒路徑> <執行檔名，例 ommd> [正確啟動檔 fixture 路徑，預設同目錄 fixtures/]
# 依據 REQ：/home/ubuntu/Workspace/oh-my-moda/oh-my-moda/docs/requirements/sa/REQ-021-startup-download.md
# 交接單：/home/ubuntu/Workspace/oh-my-moda/handoff/RC11-reverify-qa.md
#
# 下載來源：startup.rs:10 編譯時常數 https://www.rust-lang.org/logos/rust-logo-512x512.png（無設定入口／無覆寫旗標）；
# SHA256 預期值為編譯時常數 startup.rs:11。reqwest Client::new() 會讀 HTTPS_PROXY，且本執行檔連結 libssl（native-tls/OpenSSL），
# 會讀 SSL_CERT_FILE。故以 127.0.0.1 本機 HTTP CONNECT proxy＋沙盒內自簽 CA 做 TLS 中介（MITM），完全不連外網：
#   ok       → 回 fixture（SHA256 相符的 rust-logo-512x512.png）
#   404      → 回 HTTP 404
#   mismatch → 回 200＋錯誤內容（SHA256 不符）
#   c502     → CONNECT 直接回 502（模擬連線失敗，proxy 記 CONNECT 次數）
#   refused  → HTTPS_PROXY 指向未監聽的 port（connection refused）
# proxy 記錄每個 CONNECT 與 GET 行，用來驗重試次數。模型端點只指向 127.0.0.1 stub（記請求，預期 0）＋隨機假金鑰。
# 判定：每條 AC 印 PASS／FAIL／INFO；有 FAIL 則 exit 1。
. "$(dirname "${BASH_SOURCE[0]}")/ommd_tmp.bash"   # ommd 的暫存目錄放在本次沙盒，結束時刪除
set -u; SB=${1:?沙盒}; BIN=${2:-ommd}
FIXTURE=${3:-$(cd "$(dirname "${BASH_SOURCE[0]}")" && pwd)/fixtures/SA-078-rust-logo-512x512.png}   # SHA256 即下方 EXPECTED_SHA256
cd "$SB" || exit 2; fail=0
for v in $(env | sed -n 's/^\(\(OMMD\|MODA\|ANTHROPIC\)_[A-Za-z0-9_]*\)=.*/\1/p'); do unset "$v"; done
unset NO_PROXY no_proxy ALL_PROXY all_proxy HTTP_PROXY http_proxy HTTPS_PROXY https_proxy SSL_CERT_DIR
ok()   { echo "PASS $1 $2"; }
ng()   { echo "FAIL $1 $2"; fail=1; }
info() { echo "INFO $1 $2"; }

EXPECTED_SHA256="38c08733444d8673b66e1e9e67420b462dd0e5567bea18d84da7b11d1c8cf118"
REAL_STAT_BEFORE=$(stat -c '%n %Y %s' /home/ubuntu/.ommd/settings.json /home/ubuntu/.moda/auth.json 2>&1)

ROOT="$SB/run-$(date +%Y%m%d-%H%M%S)-$$"; mkdir -p "$ROOT/pki" "$ROOT/fx" || exit 2
echo "INFO 0 執行目錄 $ROOT；ommd 版本：$(timeout 10 "$BIN" --version </dev/null 2>&1 | head -1)"

# ---- 自簽 CA 與 www.rust-lang.org 憑證（只存在沙盒）----
P="$ROOT/pki"
openssl req -x509 -newkey rsa:2048 -nodes -days 2 -subj "/CN=SA078 Test CA" \
  -addext "basicConstraints=critical,CA:TRUE" -addext "keyUsage=critical,keyCertSign,cRLSign" \
  -keyout "$P/ca.key" -out "$P/ca.pem" >/dev/null 2>&1 || { echo "FAIL 0 無法產生測試 CA"; exit 2; }
openssl req -newkey rsa:2048 -nodes -subj "/CN=www.rust-lang.org" -keyout "$P/leaf.key" -out "$P/leaf.csr" >/dev/null 2>&1
printf 'subjectAltName=DNS:www.rust-lang.org\nbasicConstraints=CA:FALSE\nextendedKeyUsage=serverAuth\n' > "$P/ext.cnf"
openssl x509 -req -in "$P/leaf.csr" -CA "$P/ca.pem" -CAkey "$P/ca.key" -CAcreateserial -days 2 \
  -extfile "$P/ext.cnf" -out "$P/leaf.pem" >/dev/null 2>&1 || { echo "FAIL 0 無法簽發測試憑證"; exit 2; }

# fixture：複製進沙盒並核對 SHA256
if [ -f "$FIXTURE" ] && [ "$(sha256sum "$FIXTURE" | cut -d' ' -f1)" = "$EXPECTED_SHA256" ]; then
  cp "$FIXTURE" "$ROOT/fx/good.png"; HAVE_FX=1
else
  HAVE_FX=0; echo "INFO 0 找不到 SHA256 相符的 fixture（$FIXTURE），成功情境將無法驗"
fi
head -c 4096 /dev/urandom > "$ROOT/fx/bad.bin"

cat > "$ROOT/proxy.py" <<'PY'
import socket, ssl, sys, threading, os, http.server
mode, portf, logf, certf, keyf, fxdir, mportf, mlogf = sys.argv[1:9]
lock = threading.Lock()
def log(f, s):
    with lock:
        with open(f, "a") as fh: fh.write(s + "\n")
ctx = ssl.SSLContext(ssl.PROTOCOL_TLS_SERVER); ctx.load_cert_chain(certf, keyf); ctx.set_alpn_protocols(["http/1.1"])
def readhead(f):
    lines = []
    while True:
        l = f.readline(65536)
        if not l or l in (b"\r\n", b"\n"): break
        lines.append(l.decode("latin1").rstrip("\r\n"))
    return lines
def handle(c):
    try:
        c.settimeout(20); f = c.makefile("rb")
        h = readhead(f)
        if not h: return
        log(logf, "PROXY " + h[0])
        if not h[0].startswith("CONNECT "):
            c.sendall(b"HTTP/1.1 400 Bad Request\r\nContent-Length: 0\r\nConnection: close\r\n\r\n"); return
        if mode == "c502":
            c.sendall(b"HTTP/1.1 502 Bad Gateway\r\nContent-Length: 0\r\nConnection: close\r\n\r\n"); return
        c.sendall(b"HTTP/1.1 200 Connection Established\r\n\r\n")
        t = ctx.wrap_socket(c, server_side=True); tf = t.makefile("rb")
        rh = readhead(tf)
        if not rh: return
        log(logf, "TLS " + rh[0])
        if mode == "ok":
            body = open(os.path.join(fxdir, "good.png"), "rb").read(); st = b"200 OK"
        elif mode == "mismatch":
            body = open(os.path.join(fxdir, "bad.bin"), "rb").read(); st = b"200 OK"
        else:
            body = b"not found"; st = b"404 Not Found"
        t.sendall(b"HTTP/1.1 " + st + b"\r\nContent-Type: application/octet-stream\r\nContent-Length: "
                  + str(len(body)).encode() + b"\r\nConnection: close\r\n\r\n" + body)
        try: t.unwrap()
        except Exception: pass
    except Exception as e:
        log(logf, "ERR %r" % (e,))
    finally:
        try: c.close()
        except Exception: pass
class M(http.server.BaseHTTPRequestHandler):
    def log_message(self, *a): pass
    def _any(self):
        log(mlogf, "MODEL %s %s" % (self.command, self.path))
        self.send_response(500); self.send_header("content-length", "0"); self.end_headers()
    do_GET = do_POST = _any
ms = http.server.ThreadingHTTPServer(("127.0.0.1", 0), M)
open(mportf, "w").write(str(ms.server_address[1]))
threading.Thread(target=ms.serve_forever, daemon=True).start()
s = socket.socket(); s.setsockopt(socket.SOL_SOCKET, socket.SO_REUSEADDR, 1); s.bind(("127.0.0.1", 0)); s.listen(16)
open(portf, "w").write(str(s.getsockname()[1]))
while True:
    c, _ = s.accept(); threading.Thread(target=handle, args=(c,), daemon=True).start()
PY

PROXY_PID=""
start_proxy() { # $1=mode $2=dir
  local d=$2; : > "$d/proxy.log"; : > "$d/model.log"; rm -f "$d/port" "$d/mport"
  timeout 300 python3 -I "$ROOT/proxy.py" "$1" "$d/port" "$d/proxy.log" "$P/leaf.pem" "$P/leaf.key" "$ROOT/fx" "$d/mport" "$d/model.log" \
    >"$d/proxy.stderr" 2>&1 &
  PROXY_PID=$!
  for _ in $(seq 1 50); do [ -s "$d/port" ] && [ -s "$d/mport" ] && return 0; sleep 0.1; done
  echo "FAIL 0 proxy 未啟動（$1）"; return 1
}
stop_proxy() { [ -n "$PROXY_PID" ] && kill "$PROXY_PID" 2>/dev/null; wait "$PROXY_PID" 2>/dev/null; PROXY_PID=""; }
trap stop_proxy EXIT

# run_case <名稱> <mode|refused>：在全新 HOME 執行 ommd --startup-download --print "test"
run_case() {
  local name=$1 mode=$2 d="$ROOT/$1"; mkdir -p "$d/home/.ommd" "$d/proj"
  local pport mport
  if [ "$mode" = refused ]; then
    start_proxy 404 "$d" || return 1; mport=$(cat "$d/mport")
    pport=$(python3 -I -c 'import socket;s=socket.socket();s.bind(("127.0.0.1",0));print(s.getsockname()[1]);s.close()')
  else
    start_proxy "$mode" "$d" || return 1; pport=$(cat "$d/port"); mport=$(cat "$d/mport")
  fi
  ( cd "$d/proj" || exit 2
    export HOME="$d/home" HTTPS_PROXY="http://127.0.0.1:$pport" https_proxy="http://127.0.0.1:$pport" SSL_CERT_FILE="$P/ca.pem"
    export OMMD_BASE_URL="http://127.0.0.1:$mport" OMMD_API_KEY="sa078-$(head -c12 /dev/urandom | od -An -tx1 | tr -d ' \n')"
    s=$(date +%s.%N)
    { timeout 60 "$BIN" --startup-download --print "test" </dev/null 2> >(head -c 1000000 > "$d/stderr"); echo $? > "$d/code"; } \
      | head -c 1000000 > "$d/stdout"
    e=$(date +%s.%N); echo "$s $e" | awk '{printf "%.2f", $2-$1}' > "$d/elapsed"
  )
  sleep 0.3; stop_proxy
  { cat "$d/stdout"; cat "$d/stderr"; } > "$d/all"
  echo "---- 情境 $name（mode=$mode）exit=$(cat "$d/code") 耗時=$(cat "$d/elapsed")s"
  echo "  [stdout] $(head -c 400 "$d/stdout" | tr '\n' '|')"
  echo "  [stderr] $(head -c 400 "$d/stderr" | tr '\n' '|')"
  echo "  [proxy]  $(head -c 400 "$d/proxy.log" | tr '\n' '|')"
  echo "  [model]  $(wc -l < "$d/model.log") 個模型請求"
  echo "  [startup dir] $(ls -la "$d/home/.ommd/startup" 2>&1 | tail -n +2 | tr '\n' '|')"
}
cnt() { grep -c "$2" "$ROOT/$1/proxy.log"; }
code() { cat "$ROOT/$1/code"; }
has() { grep -qF "$2" "$ROOT/$1/all"; }
SF=home/.ommd/startup/rust-logo-512x512.png

# ---- 情境執行 ----
[ "$HAVE_FX" = 1 ] && run_case ok ok
run_case nf 404
run_case c502 c502
run_case refused refused
run_case bad mismatch

# ---- AC-021-01 ----
if [ "$HAVE_FX" != 1 ]; then
  ng 1 "AC-021-01 無 fixture，成功情境無法執行"
else
  c=$(code ok); shaok=$(sha256sum "$ROOT/ok/$SF" 2>/dev/null | cut -d' ' -f1)
  if [ "$c" = 0 ] && has ok "Startup files downloaded" && [ "$shaok" = "$EXPECTED_SHA256" ]; then
    ok 1 "AC-021-01 輸出含逐字 'Startup files downloaded'，exit 0，檔案寫入 \$HOME/.ommd/startup/（sha256 相符），proxy GET=$(cnt ok '^TLS GET')"
  else
    ng 1 "AC-021-01 exit=$c，輸出含 'Startup files downloaded'？$(has ok 'Startup files downloaded' && echo 是 || echo 否)，檔案 sha=${shaok:-無}"
  fi
fi

# ---- AC-021-02 ----
a2=1
for k in nf c502 refused; do
  c=$(code $k)
  if [ "$c" != 0 ] && has $k "Error: failed to download startup files"; then :; else a2=0; echo "  AC-021-02 情境 $k 不符：exit=$c"; fi
done
if [ $a2 = 1 ]; then
  ok 2 "AC-021-02 404／CONNECT 502／connection refused 三情境皆輸出 'Error: failed to download startup files'，exit=$(code nf)/$(code c502)/$(code refused)"
else
  ng 2 "AC-021-02 失敗情境未全部符合（見上）"
fi

# ---- AC-021-03 ----
n404=$(cnt nf '^TLS GET'); n502=$(cnt c502 '^PROXY CONNECT')
if [ "$n404" = 3 ] && [ "$n502" = 3 ] && [ "$(code nf)" != 0 ] && [ "$(code c502)" != 0 ] \
   && has nf "Error: failed to download startup files" && has c502 "Error: failed to download startup files"; then
  ok 3 "AC-021-03 HTTP 404 情境 server 收到 GET $n404 次、CONNECT 502 情境收到 CONNECT $n502 次，之後報錯 exit=$(code nf)/$(code c502)"
else
  ng 3 "AC-021-03 請求次數 404=$n404、502=$n502（預期各 3），exit=$(code nf)/$(code c502)"
fi

# ---- AC-021-04 ----
# 相符：成功情境檔案 sha256＝預期常數；不相符：mismatch 情境報錯、exit≠0、不寫入檔案
shaok=$(sha256sum "$ROOT/ok/$SF" 2>/dev/null | cut -d' ' -f1)
if [ "$HAVE_FX" = 1 ] && [ "$shaok" = "$EXPECTED_SHA256" ] && [ "$(code bad)" != 0 ] \
   && has bad "Error: failed to download startup files" && [ ! -e "$ROOT/bad/$SF" ]; then
  ok 4 "AC-021-04 相符時寫入（sha256=$shaok）；不符時報錯 exit=$(code bad) 且未寫入 $SF"
else
  ng 4 "AC-021-04 相符 sha=${shaok:-無}；不符情境 exit=$(code bad)，檔案存在？$([ -e "$ROOT/bad/$SF" ] && echo 是 || echo 否)"
fi
info 4 "AC-021-04 SHA 不符情境 server 收到 GET $(cnt bad '^TLS GET') 次（原始碼 startup.rs:131-137 不符即 bail、不重試）；預期值為編譯時常數 startup.rs:11，無設定入口"

# ---- 非 AC 觀察（INFO，不影響判定）----
info 5 "NFR-021-02 失敗訊息是否為 JSON：404 情境輸出『$(head -c 200 "$ROOT/nf/all" | tr '\n' '|')』"
info 6 "NFR-021-04 成功情境前 \$HOME/.ommd/startup 不存在，執行後：$(ls -d "$ROOT/ok/home/.ommd/startup" 2>&1)"
info 7 "--print \"test\" 提示未送模型：各情境模型 stub 請求數 ok=$(wc -l < "$ROOT/ok/model.log" 2>/dev/null || echo -) nf=$(wc -l < "$ROOT/nf/model.log") bad=$(wc -l < "$ROOT/bad/model.log")"
info 8 "成功／404 耗時（秒）：ok=$(cat "$ROOT/ok/elapsed" 2>/dev/null || echo -) nf=$(cat "$ROOT/nf/elapsed") refused=$(cat "$ROOT/refused/elapsed")"
REAL_STAT_AFTER=$(stat -c '%n %Y %s' /home/ubuntu/.ommd/settings.json /home/ubuntu/.moda/auth.json 2>&1)
[ "$REAL_STAT_BEFORE" = "$REAL_STAT_AFTER" ] && info 9 "真實 ~/.ommd/settings.json、~/.moda/auth.json mtime/size 前後不變（未讀內容）" \
  || ng 9 "真實設定檔 mtime/size 有變動"

echo "EXIT=$fail"
exit $fail
