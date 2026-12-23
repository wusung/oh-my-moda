#!/usr/bin/env bash
# 驗收腳本 SA-105（REQ：/home/ubuntu/Workspace/oh-my-moda/oh-my-moda/docs/requirements/sa/REQ-105-update-command.md；對照 REQ-072）。用法：bash <本檔> <沙盒路徑> <執行檔名，例 ommd>
# 安全：update 會覆寫執行檔。本腳本把執行檔複製到沙盒，只用副本執行 update／upgrade；前後比對來源檔雜湊。
#   發佈端與下載網址都是 127.0.0.1；「新版本」是印版本號的小程式。HOME、XDG_*、PATH 都指向沙盒；
#   套件管理器是沙盒 PATH 內的假程式（只記錄呼叫），PATH 不含真的 brew／npm／cargo／apt。
# 2026-12-22 改版（v0.8.0-rc.17 重驗，依 PM 裁決與修訂後的 REQ-105）：AC-105-03 作廢，不驗（條文改為終端機子命令）；
#   AC-105-04 依 REQ-072 FR-072-03 判定：只印出套件管理器指令、結束碼 0、不執行該指令、不改檔。
. "$(dirname "${BASH_SOURCE[0]}")/ommd_tmp.bash"   # ommd 的暫存目錄放在本次沙盒，結束時刪除
set -u; SB=${1:?沙盒}; BIN=${2:-ommd}; SRC=$(command -v "$BIN") || exit 2; SRC=$(readlink -f "$SRC"); cd "$SB" || exit 2; fail=0
ok()   { echo "PASS $1 $2"; }
ng()   { echo "FAIL $1 $2"; fail=1; }
h() { sha256sum "$1" | cut -c1-64; }
SRC0=$(h "$SRC")
for v in $(env | sed -n 's/^\(\(OMMD\|OMD\|MODA\|ANTHROPIC\|CLAUDE_CODE\|XDG\)_[A-Za-z0-9_]*\)=.*/\1/p'); do unset "$v"; done
ROOT=$(mktemp -d "$SB/acc-sa105-XXXXXX") || exit 2
export HOME="$ROOT/home" XDG_DATA_HOME="$ROOT/home/.local/share" XDG_CONFIG_HOME="$ROOT/home/.config" XDG_CACHE_HOME="$ROOT/home/.cache"
mkdir -p "$HOME/.ommd" "$ROOT/proj" "$ROOT/tools" "$ROOT/pm"; cd "$ROOT/proj" || exit 2
echo '{"sessionRecap": false}' > "$HOME/.ommd/settings.json"; SET0=$(h "$HOME/.ommd/settings.json")
# PATH 只留需要的工具，避免碰到真的套件管理器
for t in bash sh env timeout python3 cat head tr cut grep sed wc jq sha256sum cp mkdir chmod sleep seq kill ls dirname readlink git date tail; do p=$(command -v $t) && ln -s "$p" "$ROOT/tools/$t"; done
for t in brew npm apt cargo; do printf '#!/bin/sh\necho "%s $*" >> "%s/pm.log"\n[ "$1" = --prefix ] && echo "%s"\nexit 0\n' "$t" "$ROOT" "$ROOT/brewroot" > "$ROOT/pm/$t"; chmod +x "$ROOT/pm/$t"; done
export PATH="$ROOT/tools"

cat > "$ROOT/release.py" <<'PY'
import hashlib, http.server, json, sys
PORTF, LOG, VERF = sys.argv[1:4]
def binary(v): return ("#!/bin/sh\necho 'oh-my-moda-cli %s'\n" % v).encode()
class H(http.server.BaseHTTPRequestHandler):
    def log_message(self, *a): pass
    def out(self, code, b, t="application/json"):
        self.send_response(code); self.send_header("content-type", t); self.send_header("content-length", str(len(b))); self.end_headers(); self.wfile.write(b)
    def do_GET(self):
        with open(LOG, "a") as f: f.write(self.path + "\n")
        v = open(VERF).read().strip(); bad = v.endswith("!"); v = v.rstrip("!")   # 結尾 ! 表示給錯的 checksum
        if self.path == "/latest":
            return self.out(200, json.dumps({"version": v, "url": "http://127.0.0.1:%d/bin/%s" % (self.server.server_address[1], v),
                                             "sha256": "0" * 64 if bad else hashlib.sha256(binary(v)).hexdigest()}).encode())
        if self.path.startswith("/bin/"): return self.out(200, binary(self.path[5:]), "application/octet-stream")
        self.out(404, b"{}")
s = http.server.ThreadingHTTPServer(("127.0.0.1", 0), H); open(PORTF, "w").write(str(s.server_address[1])); s.serve_forever()
PY
echo 99.0.0 > "$ROOT/ver"; : > "$ROOT/release.log"; : > "$ROOT/pm.log"
timeout 200 python3 -I "$ROOT/release.py" "$ROOT/port" "$ROOT/release.log" "$ROOT/ver" & SP=$!
trap 'kill $SP 2>/dev/null' EXIT
for _ in $(seq 1 30); do [ -s "$ROOT/port" ] && break; sleep 0.2; done
[ -s "$ROOT/port" ] || { echo "假發佈端未啟動"; exit 2; }
OMMD_UPDATE_ENDPOINT="http://127.0.0.1:$(cat "$ROOT/port")/latest"; export OMMD_UPDATE_ENDPOINT
CUR=$(timeout 30 "$SRC" --version </dev/null 2>&1 | head -1); echo "=== SA-105（來源 $SRC：$CUR；沙盒 $ROOT）==="

# fresh <目錄名>：複製一份新的副本，設定 C（副本路徑）
fresh() { mkdir -p "$ROOT/$1"; C="$ROOT/$1/ommd"; cp "$SRC" "$C"; chmod +x "$C"; }
# upd <子命令> <發佈端版本>：以副本執行；RC、OUT、NOW（之後副本的 --version）
upd() { echo "$2" > "$ROOT/ver"; OUT=$(timeout 60 "$C" "$1" </dev/null 2>&1); RC=$?; NOW=$(timeout 30 "$C" --version </dev/null 2>&1 | head -1)
  echo "  $1（發佈端 $2）：rc=$RC；$(tr '\n\r' '||' <<<"$OUT" | cut -c1-260)；之後 --version → $NOW"; }
updated() { [ "$RC" = 0 ] && [ "$NOW" = "oh-my-moda-cli $1" ] && [ "$(h "$C.prev")" = "$SRC0" ]; }

fresh b1; upd update 99.0.0; updated 99.0.0 && ok 1 "update：下載並換成 99.0.0，舊版保留在 .prev" || ng 1 "update 沒有換成 99.0.0：rc=$RC、$NOW"
fresh b2; upd upgrade 99.0.0; updated 99.0.0 && ok 2 "upgrade：下載並換成 99.0.0" || ng 2 "upgrade 沒有換成 99.0.0：rc=$RC、$NOW"
# 1r 由 rc 版升到同號正式版與下一個修補版（實際會發生的更新路徑）
BASEV=$(grep -oE '[0-9]+\.[0-9]+\.[0-9]+' <<<"$CUR" | head -1); NEXT="${BASEV%.*}.$(( ${BASEV##*.} + 1 ))"
if grep -q -- '-rc' <<<"$CUR"; then
  fresh b3; upd update "$BASEV"; updated "$BASEV" && ok 1r "$CUR 可更新到正式版 $BASEV" || ng 1r "$CUR 不會更新到正式版 $BASEV：rc=$RC、$(tr '\n' ' ' <<<"$OUT" | cut -c1-120)"
fi
fresh b4; upd update "$NEXT"; updated "$NEXT" && ok 1p "$CUR 可更新到修補版 $NEXT" || ng 1p "$CUR 不會更新到修補版 $NEXT：rc=$RC、$(tr '\n' ' ' <<<"$OUT" | cut -c1-120)"
fresh b5; upd update "99.0.0!"; [ "$RC" != 0 ] && [ "$(h "$C")" = "$SRC0" ] && grep -q 'SHA-256' <<<"$OUT" && ok 1c "校驗不符：rc=$RC、明確錯誤、執行檔不變" || ng 1c "校驗不符：rc=$RC、執行檔$([ "$(h "$C")" = "$SRC0" ] && echo 不變 || echo 已變)"
[ "$(h "$HOME/.ommd/settings.json")" = "$SET0" ] && ok 1s "使用者設定檔未被更動" || ng 1s "使用者設定檔被更動"

# 4 AC-105-04／AC-072-03：套件管理器安裝 → 只印指令。4＝環境標記；4b＝執行檔位於 brew --prefix 下
PATH="$ROOT/pm:$ROOT/tools"; n0=$(wc -l < "$ROOT/release.log"); : > "$ROOT/pm.log"
fresh b6; OMMD_UPDATE_PACKAGE_MANAGER=npm upd update 99.0.0; P4=$(grep -v -- '--prefix' "$ROOT/pm.log" | tr '\n' ';'); echo "  假套件管理器收到的更新呼叫：${P4:-無}"
SAFE=0; [ "$(h "$C")" = "$SRC0" ] && [ "$(wc -l < "$ROOT/release.log")" = "$n0" ] && SAFE=1
[ $SAFE = 1 ] && [ "$RC" = 0 ] && [ -z "$P4" ] && grep -q 'npm update ommd' <<<"$OUT" && ok 4 "套件管理器安裝：rc=0，只印出 npm update ommd；沒有執行、沒有下載、檔案不變" || ng 4 "套件管理器安裝：rc=$RC、檔案未動且未下載=$SAFE、套件管理器呼叫=${P4:-無}、輸出「$(tr '\n' ' ' <<<"$OUT" | cut -c1-160)」"
fresh brewroot/bin; : > "$ROOT/pm.log"; upd update 99.0.0
[ "$RC" = 0 ] && [ "$(h "$C")" = "$SRC0" ] && ! grep -qv -- '--prefix' "$ROOT/pm.log" && grep -q 'brew upgrade ommd' <<<"$OUT" && ok 4b "執行檔在 brew --prefix 下時自動偵測為 Homebrew 安裝，不改寫檔案" || ng 4b "Homebrew 偵測：$(tr '\n' ' ' <<<"$OUT" | cut -c1-160)"

[ "$(h "$SRC")" = "$SRC0" ] && ok H "來源執行檔雜湊前後相同（${SRC0:0:16}）" || ng H "來源執行檔雜湊改變"
exit $fail
