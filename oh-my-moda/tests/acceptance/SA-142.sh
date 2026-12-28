#!/usr/bin/env bash
# 驗收腳本 SA-142（REQ：/home/ubuntu/Workspace/oh-my-moda/oh-my-moda/docs/requirements/sa/REQ-133-plugin-validate-bin-warning.md；
# lead 裁決：/home/ubuntu/Workspace/oh-my-moda/handoff/SA-142-swe-20261884.md）。
# 用法：bash <本檔> <沙盒路徑> <執行檔名，例 ommd>
# `plugin validate` 不需模型；仍設 127.0.0.1 記錄 stub＋隨機假金鑰，NFR-133-01 以 stub 請求數＝0 及 strace connect 驗無網路。約 10 秒。
. "$(dirname "${BASH_SOURCE[0]}")/ommd_tmp.bash"   # ommd 的暫存目錄放在本次沙盒，結束時刪除
set -u; SB=${1:?沙盒}; BIN=${2:-ommd}; cd "$SB" || exit 2; fail=0
ok()   { echo "PASS $1 $2"; }
ng()   { echo "FAIL $1 $2"; fail=1; }
skip() { echo "SKIP $1 $2"; }
for v in $(env | sed -n 's/^\(\(OMMD\|MODA\|ANTHROPIC\|CLAUDE_CODE\)_[A-Za-z0-9_]*\)=.*/\1/p'); do unset "$v"; done
export OMMD_MODEL=moda   # 本項不需模型；值＝stub /v1/models 回的 id
# D-187 non-dumpable：strace connect 需 nodump.so LD_PRELOAD
HERE=$(cd "$(dirname "${BASH_SOURCE[0]}")" && pwd)
NODUMP_SO=""
if command -v cc >/dev/null 2>&1; then
  cc -shared -fPIC "$HERE/nodump.c" -o "$HOME/nodump-sa142.so" 2>"$HOME/nodump-compile.err" && NODUMP_SO="$HOME/nodump-sa142.so"
elif command -v gcc >/dev/null 2>&1; then
  gcc -shared -fPIC "$HERE/nodump.c" -o "$HOME/nodump-sa142.so" 2>"$HOME/nodump-compile.err" && NODUMP_SO="$HOME/nodump-sa142.so"
fi
[ -n "$NODUMP_SO" ] && echo "  nodump.so=$NODUMP_SO" || echo "  nodump.so=<編譯失敗：$(cat "$HOME/nodump-compile.err" 2>/dev/null | head -1)，strace connect 將 SKIP>"

ROOT="$SB/acc-sa142-$$"; mkdir -p "$ROOT/out" || exit 2
export HOME="$SB/SA-142-home"; mkdir -p "$HOME"
export OMMD_API_KEY="sa142-$(head -c12 /dev/urandom | od -An -tx1 | tr -d ' \n')"
export ANTHROPIC_API_KEY="$OMMD_API_KEY"

cat > "$ROOT/stub.py" <<'PY'
import json, sys, http.server
PORTF, LOG = sys.argv[1], sys.argv[2]
class H(http.server.BaseHTTPRequestHandler):
    def log_message(self, *a): pass
    def _rec(self):
        with open(LOG, "a") as f: f.write("%s %s\n" % (self.command, self.path))
    def _json(self, obj):
        b = json.dumps(obj).encode()
        self.send_response(200); self.send_header("content-type", "application/json")
        self.send_header("content-length", str(len(b))); self.end_headers(); self.wfile.write(b)
    def do_GET(self):
        self._rec(); self._json({"data": [{"id": "moda", "type": "model", "display_name": "moda"}], "has_more": False})
    def do_POST(self):
        self._rec(); self.rfile.read(int(self.headers.get("content-length") or 0)); self._json({"error": "unexpected"})
s = http.server.ThreadingHTTPServer(("127.0.0.1", 0), H); open(PORTF, "w").write(str(s.server_address[1])); s.serve_forever()
PY
: > "$ROOT/stub.log"
timeout 300 python3 -I "$ROOT/stub.py" "$ROOT/port" "$ROOT/stub.log" & SP=$!
trap 'kill $SP 2>/dev/null' EXIT
for _ in $(seq 1 20); do [ -s "$ROOT/port" ] && break; sleep 0.3; done
export OMMD_BASE_URL="http://127.0.0.1:$(cat "$ROOT/port")"; export ANTHROPIC_BASE_URL="$OMMD_BASE_URL"
cd "$ROOT" || exit 2
echo "  stub=$OMMD_BASE_URL；HOME=$HOME；$(timeout 20 "$BIN" --version </dev/null 2>&1 | head -200 | head -1)"

# 外掛 fixture：.claude-plugin/plugin.json（name=acc-sa142）＋ SKILL.md 於直接子目錄（ommd validate 既有規則要求）
mkplug() { local d=$1; mkdir -p "$d/.claude-plugin" "$d/hello"
  echo '{"name":"acc-sa142","version":"1.0.0","description":"SA-142 fixture"}' > "$d/.claude-plugin/plugin.json"
  printf -- '---\nname: hello\ndescription: say hello\n---\nHello\n' > "$d/hello/SKILL.md"; }
# v <tag> [args…]：分開收 stdout／stderr；RC、OUT、ERR
v() { local tag=$1; shift
  timeout 20 "$BIN" plugin validate "$@" </dev/null 2>"$ROOT/out/$tag.err" | head -200 > "$ROOT/out/$tag.out"
  RC=${PIPESTATUS[0]}; OUT=$(head -c 4000 "$ROOT/out/$tag.out"); ERR=$(head -c 4000 "$ROOT/out/$tag.err"); }
WPAT='bin/ directory contains files'

# 1 AC-133-01：fixture 含 bin/tool → 輸出 bin/ warning；無 --strict 退出碼 0
P1="$ROOT/p-withbin"; mkplug "$P1"; mkdir -p "$P1/bin"; echo 'echo hi' > "$P1/bin/tool"
v a1 "$P1"
echo "  [a1] rc=$RC stdout=$(echo "$OUT" | paste -sd'|') stderr=$(echo "$ERR" | paste -sd'|')"
if [ "$RC" = 0 ] && grep -q "$WPAT" <<<"$ERR" && grep -q 'claude.ai rejects' <<<"$ERR"; then ok 1 "AC-133-01 bin/tool → stderr warning（含 claude.ai 拒絕），rc=0"
else ng 1 "AC-133-01 rc=$RC 或未見 warning"; fi

# 2 AC-133-02：同 fixture 加 --strict → 非零，輸出指明該 warning
v a2 --strict "$P1"
echo "  [a2] rc=$RC stderr=$(echo "$ERR" | paste -sd'|')"
if [ "$RC" != 0 ] && grep -q "$WPAT" <<<"$ERR"; then ok 2 "AC-133-02 --strict → rc=$RC 且輸出 bin/ warning"
else ng 2 "AC-133-02 rc=$RC 或未見 warning"; fi

# 3 AC-133-03：無 bin/ → 無此 warning，行為同現行（rc=0，--strict 亦 0）
P3="$ROOT/p-nobin"; mkplug "$P3"
v a3 "$P3"; R3=$RC; A3="$OUT$ERR"; v a3s --strict "$P3"; R3S=$RC; A3S="$OUT$ERR"
echo "  [a3] rc=$R3 strict_rc=$R3S out=$(echo "$A3" | paste -sd'|')"
if [ "$R3" = 0 ] && [ "$R3S" = 0 ] && ! grep -q 'bin/' <<<"$A3$A3S" && grep -q 'is valid' <<<"$A3"; then ok 3 "AC-133-03 無 bin/ → 無 warning，rc=0（--strict 亦 0）"
else ng 3 "AC-133-03 rc=$R3/$R3S 或出現 bin/ 訊息"; fi

# 4 AC-133-04：bin/ 為空目錄 → 無此 warning
P4="$ROOT/p-emptybin"; mkplug "$P4"; mkdir -p "$P4/bin"
v a4 "$P4"; R4=$RC; A4="$OUT$ERR"; v a4s --strict "$P4"; R4S=$RC; A4S="$OUT$ERR"
echo "  [a4] rc=$R4 strict_rc=$R4S out=$(echo "$A4" | paste -sd'|')"
if [ "$R4" = 0 ] && [ "$R4S" = 0 ] && ! grep -q 'bin/' <<<"$A4$A4S"; then ok 4 "AC-133-04 空 bin/ → 無 warning，rc=0（--strict 亦 0）"
else ng 4 "AC-133-04 rc=$R4/$R4S 或出現 bin/ 訊息"; fi

# 5 AC-133-05：bin/ 內副作用腳本（可執行、含 shebang；另放 bin/hello 搶 PATH 名）不被執行
P5="$ROOT/p-sidefx"; mkplug "$P5"; mkdir -p "$P5/bin"; SFX="$ROOT/SIDE-EFFECT"
for n in tool hello validate; do printf '#!/bin/sh\necho %s >> "%s"\n' "$n" "$SFX" > "$P5/bin/$n"; chmod +x "$P5/bin/$n"; done
PATH="$P5/bin:$PATH" v a5 "$P5"; R5=$RC; v a5s --strict "$P5"
echo "  [a5] rc=$R5 strict_rc=$RC side_effect_exists=$([ -e "$SFX" ] && echo yes || echo no)"
if [ ! -e "$SFX" ] && grep -q "$WPAT" <<<"$ERR"; then ok 5 "AC-133-05 bin/ 內可執行副作用腳本未被執行（無副作用檔），仍出 warning"
else ng 5 "AC-133-05 副作用檔存在或未出 warning：$(cat "$SFX" 2>/dev/null | paste -sd,)"; fi

# 6 NFR-133-01：無網路請求（stub 記錄 0 筆；strace connect 無 AF_INET/AF_INET6）
STRACE=""
if command -v strace >/dev/null; then
  # 同時追 execve：首筆＝ommd 本身（證明 strace 有效），其餘 execve＝子行程（FR-133-05 補強：應為 0）
  if [ -n "$NODUMP_SO" ]; then LD_PRELOAD="$NODUMP_SO" timeout 30 strace -f -qq -e trace=connect,execve -o "$ROOT/out/strace.txt" "$BIN" plugin validate --strict "$P5" </dev/null >/dev/null 2>&1
  else timeout 30 strace -f -qq -e trace=connect,execve -o "$ROOT/out/strace.txt" "$BIN" plugin validate --strict "$P5" </dev/null >/dev/null 2>&1; fi
  NEXEC=$(grep -c 'execve(' "$ROOT/out/strace.txt")
  if [ "$NEXEC" -ge 1 ]; then STRACE=$(grep -cE 'AF_INET6?' "$ROOT/out/strace.txt"); else STRACE="<strace 無效>"; fi
  echo "  [strace] execve=$NEXEC（含 ommd 本身 1 筆）子行程 execve=$((NEXEC>0 ? NEXEC-1 : 0))；$(grep 'execve(' "$ROOT/out/strace.txt" | cut -c1-160 | paste -sd'|')"
fi
NREQ=$(wc -l < "$ROOT/stub.log")
echo "  [nfr1] stub_requests=$NREQ strace_inet_connects=${STRACE:-<無 strace>}"
if [ -z "$NODUMP_SO" ]; then
  skip 6 "nodump.so 未編譯，strace connect 讀不到位址，D-187 non-dumpable 環境下無法驗證無連線，SKIP"
elif [ "$NREQ" = 0 ] && { [ -z "$STRACE" ] || [ "$STRACE" = 0 ]; }; then
  ok 6 "NFR-133-01 stub 0 請求、strace 無 inet connect"
else
  ng 6 "NFR-133-01 stub=$NREQ strace=$STRACE"
fi

# 7 NFR-133-02：warning 含外掛名稱與 bin/ 路徑，格式＝lead 裁決 `warning: <name>: bin/ directory contains files (<path>); claude.ai rejects plugins with bin/ contents`
EXP="warning: acc-sa142: bin/ directory contains files ($P1/bin); claude.ai rejects plugins with bin/ contents"
v a7 "$P1"
echo "  [nfr2] warning=$(grep 'bin/' <<<"$ERR" | head -1)"
if grep -qxF "$EXP" <<<"$ERR" && ! grep -q 'bin/' <<<"$OUT"; then ok 7 "NFR-133-02 warning 含名稱 acc-sa142 與 bin/ 路徑，格式符合裁決，輸出 stderr"
else ng 7 "NFR-133-02 格式不符；預期：$EXP"; fi

# 8 lead 裁決補充：bin/ 只有子目錄內檔案（遞迴）→ 視為有檔；bin/ 只有符號連結 → 視為檔案
P8="$ROOT/p-nested"; mkplug "$P8"; mkdir -p "$P8/bin/sub"; echo x > "$P8/bin/sub/deep"
P9="$ROOT/p-symlink"; mkplug "$P9"; mkdir -p "$P9/bin"; ln -s /nonexistent-sa142 "$P9/bin/link"
v a8 --strict "$P8"; R8=$RC; E8=$ERR; v a9 --strict "$P9"; R9=$RC; E9=$ERR
echo "  [lead] nested_rc=$R8 symlink_rc=$R9"
if [ "$R8" != 0 ] && grep -q "$WPAT" <<<"$E8" && [ "$R9" != 0 ] && grep -q "$WPAT" <<<"$E9"; then ok 8 "lead 裁決：巢狀檔與符號連結皆判為有檔（--strict 非零）"
else ng 8 "lead 裁決：nested rc=$R8 symlink rc=$R9"; fi

exit $fail
