#!/usr/bin/env bash
# 驗收腳本 SA-261（REQ：/home/ubuntu/Workspace/oh-my-moda/oh-my-moda/docs/requirements/sa/REQ-255-tls-certificate-refusal.md）。
# 用法：bash <本檔> <沙盒路徑> <執行檔名，例 ommd>
# 黑箱做法：openssl 在沙盒產生 root→中繼→leaf（IP:127.0.0.1）憑證鏈，本機 127.0.0.1 HTTPS stub（Python ssl，
#   送 leaf＋中繼）模擬 Anthropic API；SSL_CERT_FILE 只放該情境的 root（rustls-native-certs 讀它作信任錨），
#   OMMD_BASE_URL=https://127.0.0.1:<port>，ommd -p 一次。對照組（root／中繼皆合格 CA）應收到 stub 回覆；
#   AC-255-01～03 各情境應 TLS 拒絕：stub 無任何 HTTP 請求、輸出含 certificate is not a CA／not valid for this usage。
# 金鑰隨機；HOME＝沙盒假 HOME；OMMD_MODEL＝stub 清單內的 id。
. "$(dirname "${BASH_SOURCE[0]}")/ommd_tmp.bash"   # ommd 的暫存目錄放在本次沙盒，結束時刪除
set -u; SB=${1:?沙盒}; BIN=${2:-ommd}; cd "$SB" || exit 2; fail=0
REAL_HOME=$HOME
for v in $(env | sed -n 's/^\(\(OMMD\|MODA\|ANTHROPIC\|CLAUDE_CODE\)_[A-Za-z0-9_]*\)=.*/\1/p'); do unset "$v"; done
unset SSL_CERT_DIR HTTPS_PROXY https_proxy HTTP_PROXY http_proxy ALL_PROXY all_proxy
export NO_PROXY=127.0.0.1,localhost no_proxy=127.0.0.1,localhost
ok()   { echo "PASS $1 $2"; }
ng()   { echo "FAIL $1 $2"; fail=1; }
info() { echo "INFO $1 $2"; }
rsha() { for f in "$REAL_HOME/.ommd/settings.json" "$REAL_HOME/.moda/auth.json"; do
           [ -e "$f" ] && sha256sum "$f" | cut -c1-16 || echo 不存在; done | paste -sd' ' -; }
SHA0=$(rsha)
command -v openssl >/dev/null || { echo "需要 openssl"; exit 2; }

ROOT="$SB/acc-sa261"; mkdir -p "$ROOT" || exit 2
ROOT=$(mktemp -d "$ROOT/run-XXXXXX") || exit 2
export HOME="$SB/SA-261-home"; mkdir -p "$HOME/.ommd" "$ROOT/proj" "$ROOT/out" "$ROOT/pki" "$ROOT/tools" || exit 2
cd "$ROOT/proj" || exit 2
export OMMD_API_KEY="sa261-$(head -c12 /dev/urandom | od -An -tx1 | tr -d ' \n')"
export OMMD_MODEL="qa-sa261-model"
PKI="$ROOT/pki"

# ---------- 憑證 ----------
cat > "$PKI/ext.cnf" <<'EOF'
[root_ok]
basicConstraints=critical,CA:TRUE
keyUsage=critical,keyCertSign,cRLSign
subjectKeyIdentifier=hash
[root_noca]
basicConstraints=critical,CA:FALSE
keyUsage=critical,keyCertSign,cRLSign
subjectKeyIdentifier=hash
[root_nobc]
keyUsage=critical,keyCertSign,cRLSign
subjectKeyIdentifier=hash
[root_noku]
basicConstraints=critical,CA:TRUE
keyUsage=critical,digitalSignature
subjectKeyIdentifier=hash
[root_eku_client]
basicConstraints=critical,CA:TRUE
keyUsage=critical,keyCertSign,cRLSign
extendedKeyUsage=clientAuth
subjectKeyIdentifier=hash
[root_eku_server]
basicConstraints=critical,CA:TRUE
keyUsage=critical,keyCertSign,cRLSign
extendedKeyUsage=serverAuth
subjectKeyIdentifier=hash
[int_ok]
basicConstraints=critical,CA:TRUE
keyUsage=critical,keyCertSign,cRLSign
subjectKeyIdentifier=hash
authorityKeyIdentifier=keyid
[int_noca]
basicConstraints=critical,CA:FALSE
keyUsage=critical,keyCertSign,cRLSign
subjectKeyIdentifier=hash
authorityKeyIdentifier=keyid
[int_noku]
basicConstraints=critical,CA:TRUE
keyUsage=critical,digitalSignature
subjectKeyIdentifier=hash
authorityKeyIdentifier=keyid
[int_eku_client]
basicConstraints=critical,CA:TRUE
keyUsage=critical,keyCertSign,cRLSign
extendedKeyUsage=clientAuth
subjectKeyIdentifier=hash
authorityKeyIdentifier=keyid
[leaf]
basicConstraints=CA:FALSE
keyUsage=critical,digitalSignature
extendedKeyUsage=serverAuth
subjectAltName=IP:127.0.0.1,DNS:localhost
subjectKeyIdentifier=hash
authorityKeyIdentifier=keyid
EOF
key() { openssl genpkey -algorithm EC -pkeyopt ec_paramgen_curve:P-256 -out "$1" 2>/dev/null; }
# self <name> <section>：自簽 root
self() { key "$PKI/$1.key"; openssl req -new -key "$PKI/$1.key" -subj "/CN=SA261 $1" -out "$PKI/$1.csr" 2>/dev/null
  openssl x509 -req -in "$PKI/$1.csr" -signkey "$PKI/$1.key" -days 30 -extfile "$PKI/ext.cnf" -extensions "$2" -out "$PKI/$1.crt" 2>/dev/null; }
# sign <name> <section> <issuer>
sign() { key "$PKI/$1.key"; openssl req -new -key "$PKI/$1.key" -subj "/CN=SA261 $1" -out "$PKI/$1.csr" 2>/dev/null
  openssl x509 -req -in "$PKI/$1.csr" -CA "$PKI/$3.crt" -CAkey "$PKI/$3.key" -set_serial "0x$(head -c8 /dev/urandom | od -An -tx1 | tr -d ' \n')" \
    -days 30 -extfile "$PKI/ext.cnf" -extensions "$2" -out "$PKI/$1.crt" 2>/dev/null; }
# chain <scenario> <root section> <int section>：產生 $PKI/<scen>-{root.pem,chain.pem,leaf.key}
chain() { local s=$1
  self "$s-root" "$2"; sign "$s-int" "$3" "$s-root"; sign "$s-leaf" leaf "$s-int"
  cp "$PKI/$s-root.crt" "$PKI/$s-root.pem"; cat "$PKI/$s-leaf.crt" "$PKI/$s-int.crt" > "$PKI/$s-chain.pem"; }
# 情境：名稱｜root 段｜中繼段
SCENS="ctl:root_ok:int_ok ctl2:root_eku_server:int_ok ac1:root_noca:int_ok ac1b:root_nobc:int_ok ac2:root_ok:int_noca ac3a:root_noku:int_ok ac3b:root_ok:int_noku ac3c:root_eku_client:int_ok ac3d:root_ok:int_eku_client"
for sc in $SCENS; do IFS=: read -r n r i <<<"$sc"; chain "$n" "$r" "$i"; done
# 自我檢查：openssl 視角下各憑證擴充欄位（證明情境設定正確）
for sc in $SCENS; do IFS=: read -r n r i <<<"$sc"
  rx=$(openssl x509 -in "$PKI/$n-root.crt" -noout -ext basicConstraints,keyUsage,extendedKeyUsage 2>/dev/null | grep -v ':$' | tr -s ' \n' ' ')
  ix=$(openssl x509 -in "$PKI/$n-int.crt" -noout -ext basicConstraints,keyUsage,extendedKeyUsage 2>/dev/null | grep -v ':$' | tr -s ' \n' ' ')
  echo "  憑證 $n：root[$rx] 中繼[$ix]"
done

# ---------- HTTPS stub ----------
cat > "$ROOT/tools/stub.py" <<'PY'
import json, os, ssl, sys, http.server
PORTF, CHAIN, KEY, LOGF = sys.argv[1:5]
def log(rec):
    with open(LOGF, "a") as f: f.write(json.dumps(rec) + "\n")
class H(http.server.BaseHTTPRequestHandler):
    def log_message(self, *a): pass
    def _json(self, code, obj):
        b = json.dumps(obj).encode()
        self.send_response(code); self.send_header("content-type", "application/json")
        self.send_header("content-length", str(len(b))); self.end_headers(); self.wfile.write(b)
    def do_GET(self):
        log({"kind": "http", "method": "GET", "path": self.path})
        self._json(200, {"data": [{"id": "qa-sa261-model", "type": "model", "display_name": "qa-sa261-model"}], "has_more": False})
    def do_POST(self):
        raw = self.rfile.read(int(self.headers.get("content-length") or 0))
        req = json.loads(raw or b"{}"); model = req.get("model", "")
        log({"kind": "http", "method": "POST", "path": self.path, "model": model})
        text = "allow" if b"permission classifier" in raw else "SA261-TLS-OK"
        if not req.get("stream"):
            return self._json(200, {"id": "msg_stub", "type": "message", "role": "assistant", "model": model,
                                    "content": [{"type": "text", "text": text}], "stop_reason": "end_turn",
                                    "stop_sequence": None, "usage": {"input_tokens": 1, "output_tokens": 1}})
        body = b""
        for e, d in [("message_start", {"type": "message_start", "message": {"id": "msg_stub", "type": "message", "role": "assistant", "model": model, "content": [], "stop_reason": None, "stop_sequence": None, "usage": {"input_tokens": 1, "output_tokens": 0}}}),
                     ("content_block_start", {"type": "content_block_start", "index": 0, "content_block": {"type": "text", "text": ""}}),
                     ("content_block_delta", {"type": "content_block_delta", "index": 0, "delta": {"type": "text_delta", "text": text}}),
                     ("content_block_stop", {"type": "content_block_stop", "index": 0}),
                     ("message_delta", {"type": "message_delta", "delta": {"stop_reason": "end_turn", "stop_sequence": None}, "usage": {"output_tokens": 1}}),
                     ("message_stop", {"type": "message_stop"})]:
            body += ("event: %s\ndata: %s\n\n" % (e, json.dumps(d))).encode()
        # TLS 下以 content-length 結束本體（不靠關連線；Python ssl 關閉時不送 close_notify 會被 rustls 視為截斷）
        self.send_response(200); self.send_header("content-type", "text/event-stream")
        self.send_header("content-length", str(len(body))); self.end_headers(); self.wfile.write(body); self.wfile.flush()
class S(http.server.ThreadingHTTPServer):
    def get_request(self):
        sock, addr = self.socket.accept()
        try:
            return CTX.wrap_socket(sock, server_side=True), addr
        except (ssl.SSLError, OSError) as e:
            log({"kind": "tls_fail", "err": str(e)[:200]}); sock.close(); raise
CTX = ssl.SSLContext(ssl.PROTOCOL_TLS_SERVER); CTX.load_cert_chain(CHAIN, KEY)
s = S(("127.0.0.1", 0), H); open(PORTF, "w").write(str(s.server_address[1])); s.serve_forever()
PY

echo "  假 HOME=$HOME；OMMD_MODEL=$OMMD_MODEL；$(timeout 60 "$BIN" --version </dev/null 2>&1 | head -200 | head -1)"
echo "  真實 HOME sha256 前：$SHA0"

# run <scenario>：起該情境的 HTTPS stub，SSL_CERT_FILE＝該情境 root，ommd -p 一次
run() { local s=$1 log="$ROOT/out/$1.log"; : > "$log"; rm -f "$ROOT/port"
  timeout 120 python3 -I "$ROOT/tools/stub.py" "$ROOT/port" "$PKI/$s-chain.pem" "$PKI/$s-leaf.key" "$log" & local sp=$!
  for _ in $(seq 1 30); do [ -s "$ROOT/port" ] && break; sleep 0.2; done
  local t0=$SECONDS
  SSL_CERT_FILE="$PKI/$s-root.pem" OMMD_BASE_URL="https://127.0.0.1:$(cat "$ROOT/port")" \
    timeout 60 "$BIN" --debug-file "$ROOT/out/$s.debug" -p "say hi" </dev/null 2>&1 | head -200 > "$ROOT/out/$s.out"; RC=${PIPESTATUS[0]}
  kill $sp 2>/dev/null; wait $sp 2>/dev/null
  NHTTP=$(grep -c '"kind": "http"' "$log"); NTLS=$(grep -c '"kind": "tls_fail"' "$log")
  OUTS=$(grep -vE '^\s*$' "$ROOT/out/$s.out" | grep -v 'tool calls denied' | head -3 | tr '\n' ' ' | cut -c1-400)
  TLSERR=$(grep -m1 '"kind": "tls_fail"' "$log" | sed 's/.*"err": "//; s/"}$//' | cut -c1-120)
  echo "    [$s] rc=$RC 用時=$((SECONDS-t0))s stub HTTP 請求=$NHTTP TLS 握手失敗=$NTLS（server 端：${TLSERR:-無}）"
  echo "      | $OUTS"
  REASON=$(cat "$ROOT/out/$s.out" "$ROOT/out/$s.debug" 2>/dev/null | grep -oE '(certificate is not a CA|certificate not valid for this usage)[^;]*' | head -1 | cut -c1-200)
  [ -n "$REASON" ] && echo "      | 原因字串（輸出或 --debug-file）：$REASON" || echo "      | 原因字串：輸出與 --debug-file 皆無 certificate is not a CA／not valid for this usage"
}
# refused <AC#> <scenario> <期望錯誤片段> <說明>
refused() { run "$2"
  if [ "$NHTTP" = 0 ] && [ "$NTLS" -ge 1 ] && [ "$RC" != 0 ] && ! grep -q 'SA261-TLS-OK' "$ROOT/out/$2.out"; then
    ok "$1" "$4：TLS 拒絕（stub 0 個 HTTP 請求、server 端握手被 client alert 中止，rc=$RC）"
  else ng "$1" "$4：stub HTTP 請求=$NHTTP 握手失敗=$NTLS rc=$RC、輸出「$OUTS」（期望握手被拒、0 個 HTTP 請求）"; fi
  grep -q "$3" <<<"$REASON" && info "$1m" "拒絕原因可辨識：$REASON" || info "$1m" "拒絕原因不可辨識（期望含「$3」；實得「${REASON:-無}」）"
}

echo "== 對照組：root、中繼皆為合格 CA → 連線成功"
run ctl
{ [ "$NHTTP" -ge 1 ] && grep -q 'SA261-TLS-OK' "$ROOT/out/ctl.out"; } && ok 0a "對照：合格 CA 鏈連線成功，ommd 印出 stub 回覆 SA261-TLS-OK（stub HTTP 請求=$NHTTP）" \
  || ng 0a "對照組失敗：stub HTTP 請求=$NHTTP rc=$RC 輸出「$OUTS」（測試環境無效，後續拒絕不足為證）"
run ctl2
{ [ "$NHTTP" -ge 1 ] && grep -q 'SA261-TLS-OK' "$ROOT/out/ctl2.out"; } && ok 0b "對照：root 帶 EKU=serverAuth（CA:TRUE）仍放行（EKU 檢查非一律拒絕）" \
  || ng 0b "root EKU serverAuth 被拒：stub HTTP 請求=$NHTTP 輸出「$OUTS」"

echo "== AC-255-01 未標示為 CA 的根憑證應被拒絕"
refused 1  ac1  'certificate is not a CA' "root basicConstraints CA:FALSE"
refused 1b ac1b 'certificate is not a CA' "root 無 basicConstraints 擴充"
echo "== AC-255-02 未標示為 CA 的中繼憑證應被拒絕"
refused 2  ac2  'certificate is not a CA' "中繼 basicConstraints CA:FALSE"
echo "== AC-255-03 限定為非 CA 用途的憑證應被拒絕"
refused 3a ac3a 'not valid for this usage' "root keyUsage 只有 digitalSignature（無 keyCertSign）"
refused 3b ac3b 'not valid for this usage' "中繼 keyUsage 只有 digitalSignature（無 keyCertSign）"
refused 3c ac3c 'not valid for this usage' "root EKU 限定 clientAuth"
refused 3d ac3d 'not valid for this usage' "中繼 EKU 限定 clientAuth"

echo "== OpenSSL 已移除（部署執行檔不再連結 libssl）"
BINP=$(command -v "$BIN"); LDD=$(ldd "$BINP" 2>&1 | grep -Ei 'libssl|libcrypto' | tr -s ' \n' ' ')
[ -z "$LDD" ] && info ldd "$BINP 未連結 libssl／libcrypto" || info ldd "$BINP 連結：$LDD"

SHA1=$(rsha)
[ "$SHA0" = "$SHA1" ] && info sha "真實 ~/.ommd/settings.json、~/.moda/auth.json sha256 前後相同（$SHA1）" || ng sha "真實檔 sha256 改變：前 $SHA0 後 $SHA1"
echo "  產物：$ROOT"
exit $fail
