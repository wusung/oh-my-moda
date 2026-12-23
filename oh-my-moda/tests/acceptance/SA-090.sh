#!/usr/bin/env bash
# 驗收腳本 SA-090（REQ：/home/ubuntu/Workspace/oh-my-moda/oh-my-moda/docs/requirements/sa/REQ-079-setup-token-command.md，SA 修訂 e553e1fe9）。
# 用法：bash <本檔> <沙盒路徑> <執行檔名，例 ommd>（需經 moda_env.py 執行以注入 OMMD_AUTH_TOKEN／OMMD_BASE_URL；本腳本不印金鑰）
# 2026-12-20 Redo 改版：setup-token 改為由 stdin 提供 moda 簽發憑證、端點驗證後才存（不再有本地亂數與 OMMD_CLAUDE_SUBSCRIPTION_ACTIVE）。
# #1／#4 用本機假端點回 401／403，#2 用假端點回 200，#3 以 stdin 提供 moda 金鑰並移除 OMMD_AUTH_TOKEN／OMMD_API_KEY／MODA_API_KEY 打真端點。
# HOME 隔離到沙盒內 .sa090-home；憑證值一律以 <CRED>／<KEY> 遮蔽，只經 stdin 傳入（不進 argv）。
. "$(dirname "${BASH_SOURCE[0]}")/ommd_tmp.bash"   # ommd 的暫存目錄放在本次沙盒，結束時刪除
set -u; SB=${1:?沙盒}; BIN=${2:-ommd}; cd "$SB" || exit 2; fail=0

ok()   { echo "PASS $1 $2"; }
ng()   { echo "FAIL $1 $2"; fail=1; }

H="$SB/.sa090-home"; TOKF="$H/.ommd/token.json"
KEY="${OMMD_AUTH_TOKEN:-}"; REAL_URL="${OMMD_BASE_URL:-}"
FAKE_CRED="sa090-fake-credential-$$"
mask() { local s; s=$(cat); [ -n "$KEY" ] && s=${s//"$KEY"/<KEY>}; printf '%s\n' "${s//"$FAKE_CRED"/<CRED>}"; }
reset_home() { rm -rf "$H"; mkdir -p "$H"; }
# 不帶任何其他認證來源執行 ommd（HOME 隔離）。
ommd_clean() { env -u OMMD_AUTH_TOKEN -u OMMD_API_KEY -u MODA_API_KEY -u ANTHROPIC_AUTH_TOKEN -u ANTHROPIC_API_KEY HOME="$H" "$@"; }

# 本機假端點：GET /v1/models 回 $1，POST /v1/messages 回 $2；port 寫入 $SB/.sa090-port。
FAKE_PID=""
start_fake() {
  stop_fake; rm -f "$SB/.sa090-port"
  python3 -I -c '
import http.server, json, sys
ms, gs, pf = int(sys.argv[1]), int(sys.argv[2]), sys.argv[3]
class H(http.server.BaseHTTPRequestHandler):
    def log_message(self, *a): pass
    def _send(self, code, body):
        b = json.dumps(body).encode(); self.send_response(code)
        self.send_header("content-type", "application/json"); self.send_header("content-length", str(len(b)))
        self.end_headers(); self.wfile.write(b)
    def do_GET(self):
        self._send(ms, {"data": [{"id": "moda"}]} if ms == 200 else {"error": {"message": "invalid key"}})
    def do_POST(self):
        self.rfile.read(int(self.headers.get("content-length") or 0))
        ok = {"id": "m", "type": "message", "role": "assistant", "model": "moda", "content": [{"type": "text", "text": "fake-ok"}],
              "stop_reason": "end_turn", "usage": {"input_tokens": 1, "output_tokens": 1}}
        self._send(gs, ok if gs == 200 else {"error": {"message": "invalid key"}})
s = http.server.HTTPServer(("127.0.0.1", 0), H)
open(pf, "w").write(str(s.server_address[1])); s.serve_forever()
' "$1" "$2" "$SB/.sa090-port" & FAKE_PID=$!
  for _ in $(seq 50); do [ -s "$SB/.sa090-port" ] && break; sleep 0.1; done
  FAKE_URL="http://127.0.0.1:$(cat "$SB/.sa090-port")"
}
stop_fake() { [ -n "$FAKE_PID" ] && kill "$FAKE_PID" 2>/dev/null; FAKE_PID=""; }
trap stop_fake EXIT

# 1 AC-079-01：以無效憑證（假端點回 401／403）執行 setup-token（stdin 提供），明確錯誤、非零退出、隔離 HOME 不產生憑證檔。
r1=""
for st in 401 403; do
  reset_home; start_fake "$st" 200
  out=$(printf '%s\n' "$FAKE_CRED" | ommd_clean OMMD_BASE_URL="$FAKE_URL" timeout 20 "$BIN" setup-token 2>&1); code=$?
  nfiles=$(find "$H" -type f | wc -l); echo "[$st] exit=$code files=$nfiles: $(mask <<<"$out" | tail -2)"
  if [ "$code" -ne 0 ] && grep -q '憑證無效' <<<"$out" && [ "$nfiles" -eq 0 ] && ! grep -qF "$FAKE_CRED" <<<"$out"; then r1="$r1 $st:ok"; else r1="$r1 $st:ng"; fi
done
if [[ "$r1" != *ng* ]]; then ok 1 "假端點 401/403：明確報錯、非零退出、HOME 內無檔案（$r1）"; else ng 1 "假端點 401/403 未全符合（$r1）"; fi

# 2 AC-079-02：以有效憑證（假端點 200）執行 setup-token，exit 0；0600；檔內憑證與輸入一致；輸出不含憑證。
reset_home; start_fake 200 200
out=$(printf '%s\n' "$FAKE_CRED" | ommd_clean OMMD_BASE_URL="$FAKE_URL" timeout 20 "$BIN" setup-token 2>&1); code=$?
perms=$(stat -c %a "$TOKF" 2>/dev/null || echo none); ftok=$(jq -r '.token // empty' "$TOKF" 2>/dev/null)
leak=$(grep -qF "$FAKE_CRED" <<<"$out" && echo y || echo n)
echo "exit=$code perms=$perms 檔內一致=$([ "$ftok" = "$FAKE_CRED" ] && echo y || echo n) 輸出含憑證=$leak: $(mask <<<"$out" | tail -2)"
if [ "$code" -eq 0 ] && [ "$perms" = 600 ] && [ "$ftok" = "$FAKE_CRED" ] && [ "$leak" = n ]; then
  ok 2 "假端點 200：exit 0，~/.ommd/token.json 0600，內容與輸入一致，輸出不含憑證"
else
  ng 2 "exit $code、權限 $perms、內容一致=$([ "$ftok" = "$FAKE_CRED" ] && echo y || echo n)、輸出含憑證=$leak"
fi
stop_fake

# 3 AC-079-03：stdin 提供 moda 金鑰設定後，移除其他認證來源，只帶此憑證執行 `ommd -p "hi"`，認證成功並取得回覆。
reset_home
if [ -z "$KEY" ]; then
  ng 3 "未注入 OMMD_AUTH_TOKEN（需經 moda_env.py 執行），無 moda 金鑰可提供"
else
  out=$(printf '%s\n' "$KEY" | ommd_clean timeout 30 "$BIN" setup-token 2>&1); code=$?
  echo "setup-token exit=$code: $(mask <<<"$out" | tail -2)"
  out=$(ommd_clean timeout 90 "$BIN" -p "hi" </dev/null 2>/dev/null); code2=$?
  echo "-p exit=$code2 stdout: $(mask <<<"$out" | head -3)"
  if [ "$code" -eq 0 ] && [ -f "$TOKF" ] && [ "$code2" -eq 0 ] && [ -n "$(tr -d '[:space:]' <<<"$out")" ]; then
    ok 3 "只帶 setup-token 憑證（無 OMMD_AUTH_TOKEN／OMMD_API_KEY／MODA_API_KEY、無 auth login）-p 取得模型回覆"
  else
    ng 3 "setup-token exit $code、token 檔=$([ -f "$TOKF" ] && echo y || echo n)、-p exit $code2"
  fi
fi

# 4 AC-079-04：假端點對該憑證回 401（模擬伺服器端撤銷），`ommd -p "hi"` 顯示憑證已失效並非零退出。
reset_home; start_fake 200 401
printf '%s\n' "$FAKE_CRED" | ommd_clean OMMD_BASE_URL="$FAKE_URL" timeout 20 "$BIN" setup-token >/dev/null 2>&1
out=$(ommd_clean OMMD_BASE_URL="$FAKE_URL" timeout 30 "$BIN" -p "hi" </dev/null 2>&1); code=$?
echo "-p exit=$code: $(mask <<<"$out" | tail -2)"
if [ -f "$TOKF" ] && [ "$code" -ne 0 ] && grep -q '憑證已失效' <<<"$out" && grep -q 'setup-token' <<<"$out" && ! grep -qF "$FAKE_CRED" <<<"$out"; then
  ok 4 "假端點回 401：顯示「憑證已失效，請重新執行 setup-token」、非零退出（exit $code）"
else
  ng 4 "token 檔=$([ -f "$TOKF" ] && echo y || echo n)、exit $code、輸出：$(mask <<<"$out" | tail -1)"
fi
# 參考（FR-079-05，非 AC）：auth logout 刪除本地憑證檔。
ommd_clean OMMD_BASE_URL="$FAKE_URL" timeout 20 "$BIN" auth logout </dev/null >/dev/null 2>&1
echo "INFO auth logout 後 token 檔存在=$([ -f "$TOKF" ] && echo y || echo n)"
stop_fake; rm -rf "$H" "$SB/.sa090-port"

exit $fail
