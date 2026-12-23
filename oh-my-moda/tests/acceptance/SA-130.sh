#!/usr/bin/env bash
# 驗收腳本 SA-130（REQ：/home/ubuntu/Workspace/oh-my-moda/oh-my-moda/docs/requirements/sa/REQ-121-plugin-install-json-status.md）。
# 用法：bash <本檔> <沙盒路徑> <執行檔名，例 ommd>
# 實作以 SA-121 的 Task ID 合入（PR #388，merge f104681ce）；依 REQ-121 AC-121-01～06 驗收。
# install 命令宣告位置：外掛 SKILL.md frontmatter `install` 欄位（commit 53f557b49）；逾時固定 30 秒（install.rs INSTALL_COMMAND_TIMEOUT_SECS）。
# stdout 與 stderr 分開收：jq 只解析 stdout（--json 消費者實際讀到的內容）。約 45 秒。
. "$(dirname "${BASH_SOURCE[0]}")/ommd_tmp.bash"   # ommd 的暫存目錄放在本次沙盒，結束時刪除
set -u; SB=${1:?沙盒}; BIN=${2:-ommd}; cd "$SB" || exit 2; fail=0
ok()   { echo "PASS $1 $2"; }
ng()   { echo "FAIL $1 $2"; fail=1; }
skip() { echo "SKIP $1 $2"; }
command -v jq >/dev/null || { echo "需要 jq"; exit 2; }
for v in $(env | sed -n 's/^\(\(OMMD\|MODA\|ANTHROPIC\|CLAUDE_CODE\)_[A-Za-z0-9_]*\)=.*/\1/p'); do unset "$v"; done

ROOT="$SB/acc-sa130-$$"; mkdir -p "$ROOT/plugins" "$ROOT/proj" "$ROOT/out" || exit 2
export HOME="$SB/SA-130-home"; mkdir -p "$HOME"
export OMMD_API_KEY="sa130-$(head -c12 /dev/urandom | od -An -tx1 | tr -d ' \n')"
export OMMD_MODEL=moda

# 127.0.0.1 stub：記錄所有請求（plugin install 不應送任何模型請求）
cat > "$ROOT/stub.py" <<'PY'
import json, sys, http.server
PORTF, LOG = sys.argv[1], sys.argv[2]
class H(http.server.BaseHTTPRequestHandler):
    def log_message(self, *a): pass
    def _log(self): open(LOG, "a").write("%s %s\n" % (self.command, self.path))
    def _json(self, obj):
        b = json.dumps(obj).encode()
        self.send_response(200); self.send_header("content-type", "application/json")
        self.send_header("content-length", str(len(b))); self.end_headers(); self.wfile.write(b)
    def do_GET(self): self._log(); self._json({"data": [{"id": "moda", "type": "model", "display_name": "moda"}], "has_more": False})
    def do_POST(self):
        self._log(); self.rfile.read(int(self.headers.get("content-length") or 0))
        self._json({"id": "msg_stub", "type": "message", "role": "assistant", "model": "moda", "content": [{"type": "text", "text": "x"}],
                    "stop_reason": "end_turn", "stop_sequence": None, "usage": {"input_tokens": 1, "output_tokens": 1}})
s = http.server.ThreadingHTTPServer(("127.0.0.1", 0), H); open(PORTF, "w").write(str(s.server_address[1])); s.serve_forever()
PY
: > "$ROOT/req.log"
timeout 300 python3 -I "$ROOT/stub.py" "$ROOT/port" "$ROOT/req.log" & SP=$!
trap 'kill $SP 2>/dev/null' EXIT
for _ in $(seq 1 20); do [ -s "$ROOT/port" ] && break; sleep 0.3; done
export OMMD_BASE_URL="http://127.0.0.1:$(cat "$ROOT/port")"
cd "$ROOT/proj" || exit 2
echo "  stub=$OMMD_BASE_URL；HOME=$HOME；$(timeout 30 "$BIN" --version </dev/null 2>&1 | head -200 | head -1)"

NOISE="SA130NOISE$(head -c6 /dev/urandom | od -An -tx1 | tr -d ' \n')"
make_plugin() {  # $1 名稱  $2 install 命令（空＝不宣告）
    local dir="$ROOT/plugins/$1"; mkdir -p "$dir"
    if [ -n "$2" ]; then
        printf -- '---\nname: %s\ndescription: sa130 test plugin\ninstall: "%s"\n---\nbody\n' "$1" "$2" > "$dir/SKILL.md"
    else
        printf -- '---\nname: %s\ndescription: sa130 test plugin\n---\nbody\n' "$1" > "$dir/SKILL.md"
    fi
}
# inst <標籤> <外掛規格> <逾時秒> [額外旗標]：OUT=stdout、ERR=stderr、RC、SECS
inst() {
    local t0=$(date +%s)
    OUT=$(timeout "$3" "$BIN" plugin install "$2" ${4:-} --json </dev/null 2>"$ROOT/out/$1.err" | head -200); RC=${PIPESTATUS[0]}
    SECS=$(( $(date +%s) - t0 )); ERR=$(head -c 2000 "$ROOT/out/$1.err")
    printf '  [%s] rc=%s %ss stdout=%s stderr=%s\n' "$1" "$RC" "$SECS" "$OUT" "$(echo "$ERR" | head -3 | tr '\n' ' ')"
}
# fields <預期 commandPrinted> <預期 commandFailed>：stdout 整體必須是單一合法 JSON
fields() { jq -e --argjson p "$1" --argjson f "$2" '.commandPrinted == $p and .commandFailed == $f' <<<"$OUT" >/dev/null 2>&1; }

# 1 AC-121-01：install 命令寫 stderr → commandPrinted == true；NFR-121-03 stderr 內容不得被轉寫
make_plugin stderr-plugin "echo $NOISE >&2"
inst p1 "$ROOT/plugins/stderr-plugin" 60
if [ "$RC" -eq 0 ] && fields true false && ! grep -q "$NOISE" <<<"$OUT$ERR"; then ok 1 "stderr 有寫入：commandPrinted=true、commandFailed=false，stderr 內容未轉寫"
else ng 1 "預期 rc=0、commandPrinted=true、commandFailed=false、不含 $NOISE"; fi

# 2 AC-121-02：install 命令不寫 stderr（只寫 stdout）→ commandPrinted == false
make_plugin silent-plugin "echo only-stdout"
inst p2 "$ROOT/plugins/silent-plugin" 60
if [ "$RC" -eq 0 ] && fields false false; then ok 2 "stderr 無輸出：commandPrinted=false"
else ng 2 "預期 commandPrinted=false、commandFailed=false"; fi

# 3 AC-121-03：exit 1 → commandFailed == true；正常結束 → false；（FR-121-03 補測）被訊號終止 → true
make_plugin fail-plugin "exit 1"
inst p3a "$ROOT/plugins/fail-plugin" 60; r3a=0; [ "$RC" -eq 0 ] && fields false true && r3a=1
make_plugin ok-plugin "true"
inst p3b "$ROOT/plugins/ok-plugin" 60; r3b=0; [ "$RC" -eq 0 ] && fields false false && r3b=1
make_plugin sig-plugin 'kill -9 $$'
inst p3c "$ROOT/plugins/sig-plugin" 60; r3c=0; [ "$RC" -eq 0 ] && fields false true && r3c=1
if [ $r3a = 1 ] && [ $r3b = 1 ] && [ $r3c = 1 ]; then ok 3 "exit 1→commandFailed=true；exit 0→false；SIGKILL→true"
else ng 3 "exit1=$r3a ok=$r3b signal=$r3c（1=符合）"; fi

# 4 AC-121-04：install 命令 sleep 超過逾時（30s）被終止 → commandFailed == true
make_plugin slow-plugin "sleep 90"
inst p4 "$ROOT/plugins/slow-plugin" 120
if [ "$RC" -eq 0 ] && fields false true && [ "$SECS" -ge 25 ] && [ "$SECS" -le 60 ]; then ok 4 "sleep 90 於 ${SECS}s 被逾時終止：commandFailed=true"
else ng 4 "預期約 30s 逾時、commandFailed=true（實際 ${SECS}s rc=$RC）"; fi

# 5 AC-121-05：無 install 命令的外掛安裝成功 → 兩欄皆 false，不報錯
make_plugin plain-plugin ""
inst p5 "$ROOT/plugins/plain-plugin" 60
if [ "$RC" -eq 0 ] && fields false false && ! grep -qi 'error' <<<"$ERR"; then ok 5 "無 install 命令：rc=0、兩欄皆 false、stderr 無 Error"
else ng 5 "預期 rc=0、兩欄 false、無錯誤"; fi

# 6 AC-121-06：jq 解析 --json 的 stdout 取兩欄，型別為 boolean（FR-121-05 不因外掛類型缺省；FR-121-06 不破壞解析）
t6() { jq -e '(.commandPrinted|type)=="boolean" and (.commandFailed|type)=="boolean"' <<<"$OUT" >/dev/null 2>&1; }
inst p6a "$ROOT/plugins/stderr-plugin" 60; r6a=0; t6 && r6a=1
inst p6b "$ROOT/plugins/plain-plugin" 60; r6b=0; t6 && r6b=1
inst p6c "sa130-mkt-plugin@sa130-market" 60; r6c=0; t6 && r6c=1
# Redo 範圍（backlog SA-130，PR #541）：--force 重新安裝也不得在 stdout 混入人類可讀文字（市場名稱與本地路徑各一次）
inst p6d "sa130-mkt-plugin@sa130-market" 60 --force; r6d=0; t6 && r6d=1
inst p6e "$ROOT/plugins/stderr-plugin" 60 --force; r6e=0; t6 && r6e=1
if [ "$r6a$r6b$r6c$r6d$r6e" = 11111 ]; then ok 6 "本地（有/無 install）、市場名稱、--force（市場名稱／本地）的 stdout 皆可 jq 解析，兩欄為 boolean"
else ng 6 "jq 解析 stdout：本地有install=$r6a 本地無install=$r6b 市場名稱 name@marketplace=$r6c --force 市場名稱=$r6d --force 本地=$r6e（1=可解析且為 boolean）"; fi

nreq=$(grep -c . "$ROOT/req.log"); echo "  stub 收到請求數：$nreq"
exit $fail
