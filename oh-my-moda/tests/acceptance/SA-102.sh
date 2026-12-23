#!/usr/bin/env bash
# 驗收腳本 SA-102（REQ：/home/ubuntu/Workspace/oh-my-moda/oh-my-moda/docs/requirements/sa/REQ-102-install-command.md）。用法：bash <本檔> <沙盒路徑> <執行檔名，例 ommd>
# 2026-12-22 改版（v0.8.0-rc.16 重驗）：安裝來源改為 127.0.0.1 假發行端（OMMD_INSTALL_ENDPOINT），不對外下載；
#   假發行端的路徑與 manifest 版面同官方（/stable、/latest、/<版本>/manifest.json、/<版本>/<平台>/claude），內容是印版本號的小程式。
#   HOME 與 XDG_* 都在沙盒內；前後比對真實 claude 的路徑與雜湊。AC-102-03 的 1.2.3 是示意版號，改用假發行端有的 2.0.7。
#   AC-102-04 以 PTY 實測（turn_queue_probe.py）。
. "$(dirname "${BASH_SOURCE[0]}")/ommd_tmp.bash"   # ommd 的暫存目錄放在本次沙盒，結束時刪除
set -u; SB=${1:?沙盒}; BIN=${2:-ommd}; BIN=$(command -v "$BIN") || exit 2; cd "$SB" || exit 2; fail=0
ok() { echo "PASS $1 $2"; }
ng() { echo "FAIL $1 $2"; fail=1; }
HERE=$(cd "$(dirname "${BASH_SOURCE[0]}")" && pwd) || exit 2
real() { local c; c=$(command -v claude) || { echo 無; return; }; echo "$c $(sha256sum "$(readlink -f "$c")" | cut -c1-64)"; }
REAL0=$(real)
for v in $(env | sed -n 's/^\(\(OMMD\|OMD\|MODA\|ANTHROPIC\|CLAUDE_CODE\|XDG\)_[A-Za-z0-9_]*\)=.*/\1/p'); do unset "$v"; done
export OMMD_TRUST_WORKSPACE=1   # D-114：視同已信任測試資料夾，不出現信任對話框；沒有 D-114 的版本會忽略
ROOT=$(mktemp -d "$SB/acc-sa102-XXXXXX") || exit 2
export HOME="$ROOT/home" XDG_DATA_HOME="$ROOT/home/.local/share" XDG_CONFIG_HOME="$ROOT/home/.config" XDG_CACHE_HOME="$ROOT/home/.cache"
mkdir -p "$HOME" "$ROOT/proj"; cd "$ROOT/proj" || exit 2
L="$HOME/.local/bin/claude"   # 安裝後的啟動檔

cat > "$ROOT/release.py" <<'PY'
import hashlib, http.server, json, os, sys
PORTF, LOG = sys.argv[1:3]
CH = {"stable": "2.0.10", "latest": "2.0.12"}; VERS = ["2.0.7", "2.0.9", "2.0.10", "2.0.12"]   # 2.0.9 的 checksum 故意不符
def binary(v): return ("#!/bin/sh\necho '%s (Fake Claude Code)'\n" % v).encode() + b"#" * 200000
class H(http.server.BaseHTTPRequestHandler):
    def log_message(self, *a): pass
    def out(self, code, b):
        self.send_response(code); self.send_header("content-length", str(len(b))); self.end_headers(); self.wfile.write(b)
    def do_GET(self):
        with open(LOG, "a") as f: f.write(self.path + "\n")
        p = self.path.strip("/").split("/")
        if len(p) == 1 and p[0] in CH: return self.out(200, (CH[p[0]] + "\n").encode())
        if len(p) == 2 and p[0] in VERS and p[1] == "manifest.json":
            h = "0" * 64 if p[0] == "2.0.9" else hashlib.sha256(binary(p[0])).hexdigest()
            e = {"binary": "claude", "checksum": h, "size": len(binary(p[0]))}
            return self.out(200, json.dumps({"version": p[0], "platforms": {k: e for k in ("linux-x64", "linux-arm64", "linux-x64-musl", "darwin-arm64", "darwin-x64")}}).encode())
        if len(p) == 3 and p[0] in VERS and p[2] == "claude": return self.out(200, binary(p[0]))
        self.out(404, b"not found")
s = http.server.ThreadingHTTPServer(("127.0.0.1", 0), H); open(PORTF, "w").write(str(s.server_address[1])); s.serve_forever()
PY
timeout 200 python3 -I "$ROOT/release.py" "$ROOT/port" "$ROOT/release.log" & SP=$!
trap 'kill $SP 2>/dev/null' EXIT
for _ in $(seq 1 30); do [ -s "$ROOT/port" ] && break; sleep 0.2; done
[ -s "$ROOT/port" ] || { echo "假發行端未啟動"; exit 2; }
OMMD_INSTALL_ENDPOINT="http://127.0.0.1:$(cat "$ROOT/port")"; export OMMD_INSTALL_ENDPOINT
echo "=== SA-102（$(timeout 30 "$BIN" --version </dev/null 2>&1 | head -1)；假發行端 $OMMD_INSTALL_ENDPOINT；HOME=$HOME）==="
echo "  真實 claude（前）：$REAL0"

# inst <target>：RC、OUT；INST＝安裝後啟動檔印出的版本
inst() { OUT=$(timeout 60 "$BIN" install "$1" </dev/null 2>&1); RC=$?; INST=$([ -x "$L" ] && "$L" 2>&1 | head -1 || echo 無)
  echo "  install $1：rc=$RC；$(tr '\n' '|' <<<"$OUT" | cut -c1-420)；啟動檔 → $INST"; }
good() { [ "$RC" = 0 ] && grep -q "已安裝 Claude Code $1" <<<"$OUT" && [ "$INST" = "$1 (Fake Claude Code)" ] && grep -q '下載進度' <<<"$OUT"; }
inst latest; good 2.0.12 && ok 1 "install latest → 安裝 2.0.12，可執行，有進度" || ng 1 "install latest：rc=$RC、啟動檔 $INST"
inst stable; good 2.0.10 && ok 2 "install stable → 安裝 2.0.10，可執行，有進度" || ng 2 "install stable：rc=$RC、啟動檔 $INST"
inst 2.0.7;  good 2.0.7 && ok 3 "install 2.0.7（特定版本）→ 安裝成功" || ng 3 "install 2.0.7：rc=$RC、啟動檔 $INST"
inst 9.9.9
[ "$RC" != 0 ] && grep -q '9.9.9 不存在' <<<"$OUT" && [ "$INST" = "2.0.7 (Fake Claude Code)" ] && ok 3n "不存在的版本：rc=$RC、明確錯誤，現行安裝不變" || ng 3n "不存在的版本：rc=$RC、啟動檔 $INST"
inst 2.0.9
[ "$RC" != 0 ] && grep -q 'SHA-256' <<<"$OUT" && [ "$INST" = "2.0.7 (Fake Claude Code)" ] && ok 3c "校驗不符：rc=$RC、明確錯誤，現行安裝不變" || ng 3c "校驗不符：rc=$RC、啟動檔 $INST"

# 4 AC-102-04：回合進行中輸入 install → 回合結束後執行。純文字與斜線兩種寫法都試
G4=0; D4=""
for line in "install latest" "/install latest"; do
  n0=$(wc -l < "$ROOT/release.log"); J=$(timeout 90 python3 -I "$HERE/turn_queue_probe.py" "$BIN" "$line" 6); n1=$(wc -l < "$ROOT/release.log")
  A=$(jq -r .after <<<"$J" | grep -vE '^\s*$|─|esc to|Thinking' | tr '\n' '|' | cut -c1-260)
  echo "  輸入「$line」：送出時回合進行中=$(jq .during <<<"$J")、被送給模型=$(jq .sent_to_model <<<"$J")、發行端請求 $((n1-n0)) 次；回合後畫面：$A"
  D4="$D4「$line」送給模型=$(jq .sent_to_model <<<"$J")、發行端請求 $((n1-n0)) 次、畫面「$(cut -c1-120 <<<"$A")」；"
  [ "$(jq .during <<<"$J")" = true ] && [ $((n1-n0)) -ge 1 ] && G4=1
done
[ $G4 = 1 ] && ok 4 "回合結束後開始安裝" || ng 4 "回合結束後沒有開始安裝：$D4"

REAL1=$(PATH="$PATH" real); echo "  真實 claude（後）：$REAL1"
[ "$REAL0" = "$REAL1" ] && ok H "真實 claude 的路徑與雜湊前後相同" || ng H "真實 claude 變動"
exit $fail
