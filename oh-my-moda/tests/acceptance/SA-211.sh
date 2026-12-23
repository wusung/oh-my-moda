#!/usr/bin/env bash
# 驗收腳本 SA-211（REQ：/home/ubuntu/Workspace/oh-my-moda/oh-my-moda/docs/requirements/sa/REQ-211-project.md）。用法：bash <本檔> <沙盒路徑> <執行檔名，例 ommd>
# 2026-12-20 改版：舊版直接寫真實 ~/.claude/projects/（未隔離 HOME），改為沙盒假 HOME；
# AC-211-01 的 `--print` 改打 127.0.0.1 stub 端點（假測試金鑰，不需真實憑證），stub 記錄請求 body 是否含 memory 標記。
. "$(dirname "${BASH_SOURCE[0]}")/ommd_tmp.bash"   # ommd 的暫存目錄放在本次沙盒，結束時刪除
set -u; SB=${1:?沙盒}; BIN=${2:-ommd}; cd "$SB" || exit 2; fail=0
ok()   { echo "PASS $1 $2"; }
ng()   { echo "FAIL $1 $2"; fail=1; }
skip() { echo "SKIP $1 $2"; }

ROOT="$SB/acc-sa211"; rm -rf "$ROOT"; mkdir -p "$ROOT/home" "$ROOT/oh-my-moda" || exit 2
# 隔離 HOME（INCIDENT-claude-json-purge）：memory 寫入只落在假 HOME
export HOME="$ROOT/home"; cd "$ROOT/oh-my-moda" || exit 2
unset OMMD_AUTH_TOKEN OMMD_API_KEY MODA_API_KEY OMMD_BASE_URL OMMD_PROJECT ANTHROPIC_API_KEY ANTHROPIC_AUTH_TOKEN ANTHROPIC_BASE_URL
export OMMD_MODEL=moda   # D-064 後未設模型不送請求；stub 不檢查 model，用 moda
P="$HOME/.claude/projects"
MARK="SA211-MARK-$(head -c4 /dev/urandom | od -An -tx1 | tr -d ' \n')"
TK="sa211-test-$(head -c6 /dev/urandom | od -An -tx1 | tr -d ' \n')"   # stub 專用假金鑰
run() { timeout 60 "$BIN" "$@" </dev/null 2>&1 | head -40; return "${PIPESTATUS[0]}"; }
tree() { (cd "$P" 2>/dev/null && find . -type f | sort | sed 's|^\./|      |') ; }

cat > "$ROOT/stub.py" <<'PY'
import json, os, sys, http.server
K, MARK = os.environ["STUB_KEY"], os.environ["STUB_MARK"]; PORTF, LOG = sys.argv[1], sys.argv[2]
class H(http.server.BaseHTTPRequestHandler):
    def log_message(self, *a): pass
    def do_POST(self):
        body = self.rfile.read(int(self.headers.get("content-length") or 0))
        ok = self.headers.get("x-api-key") == K
        with open(LOG, "a") as f: f.write(f"POST {self.path} key={'ok' if ok else 'bad'} body含memory標記={'yes' if MARK.encode() in body else 'no'}\n")
        try: req = json.loads(body or b"{}")
        except Exception: req = {}
        if not ok:
            b = b'{"type":"error","error":{"type":"authentication_error","message":"stub"}}'
            self.send_response(401); self.send_header("content-length", str(len(b))); self.end_headers(); self.wfile.write(b); return
        if req.get("stream"):
            self.send_response(200); self.send_header("content-type", "text/event-stream"); self.end_headers()
            for e, d in [("message_start", {"type": "message_start", "message": {"id": "m", "type": "message", "role": "assistant", "model": req.get("model", "moda"), "content": [], "stop_reason": None, "stop_sequence": None, "usage": {"input_tokens": 1, "output_tokens": 0}}}),
                         ("content_block_start", {"type": "content_block_start", "index": 0, "content_block": {"type": "text", "text": ""}}),
                         ("content_block_delta", {"type": "content_block_delta", "index": 0, "delta": {"type": "text_delta", "text": "STUB-OK"}}),
                         ("content_block_stop", {"type": "content_block_stop", "index": 0}),
                         ("message_delta", {"type": "message_delta", "delta": {"stop_reason": "end_turn", "stop_sequence": None}, "usage": {"output_tokens": 1}}),
                         ("message_stop", {"type": "message_stop"})]:
                self.wfile.write(f"event: {e}\ndata: {json.dumps(d)}\n\n".encode()); self.wfile.flush()
            self.close_connection = True
        else:
            b = json.dumps({"id": "m", "type": "message", "role": "assistant", "model": req.get("model", "moda"), "content": [{"type": "text", "text": "STUB-OK"}], "stop_reason": "end_turn", "stop_sequence": None, "usage": {"input_tokens": 1, "output_tokens": 1}}).encode()
            self.send_response(200); self.send_header("content-type", "application/json"); self.send_header("content-length", str(len(b))); self.end_headers(); self.wfile.write(b)
s = http.server.ThreadingHTTPServer(("127.0.0.1", 0), H); open(PORTF, "w").write(str(s.server_address[1])); s.serve_forever()
PY
STUB_KEY="$TK" STUB_MARK="$MARK" timeout 200 python3 -I "$ROOT/stub.py" "$ROOT/port" "$ROOT/stub.log" & SP=$!
trap 'kill $SP 2>/dev/null' EXIT
for _ in 1 2 3 4 5 6 7 8 9 10; do [ -s "$ROOT/port" ] && break; sleep 0.3; done
export OMMD_BASE_URL="http://127.0.0.1:$(cat "$ROOT/port")" OMMD_API_KEY="$TK"   # 只供 --print 打 stub
echo "  假 HOME=$HOME；cwd=$PWD；stub=127.0.0.1:$(cat "$ROOT/port")；$(timeout 20 "$BIN" --version </dev/null 2>&1 | head -1)"

# 1 AC-211-01：`ommd --project my-project --print "test"` → 建立或使用 ~/.claude/projects/my-project/memory/（可透過 `ommd memory list` 驗證）
echo "# AC-211-01"
O=$(run --project my-project --print "test"); R=$?
echo "    [--print] rc=$R：$(grep -v 'note:\|warning:' <<<"$O" | head -2 | tr '\n' ' ')"
D1=no; [ -d "$P/my-project/memory" ] && D1=yes; echo "    --print 後 $P/my-project/memory 存在=$D1"
W=$(run --project my-project memory write --content "$MARK note" marker); echo "    [memory write] $W"
F1=no; [ -f "$P/my-project/memory/marker.md" ] && grep -q "$MARK" "$P/my-project/memory/marker.md" && F1=yes
L=$(run --project my-project memory list); RL=$?
echo "    [memory list --project my-project] rc=$RL，輸出 $(wc -c <<<"$L" | tr -d ' ') bytes：$(head -5 <<<"$L" | tr '\n' ' ')"
LI=no; grep -q 'marker' <<<"$L" && LI=yes
echo "    MEMORY.md 大小=$(stat -c %s "$P/my-project/memory/MEMORY.md" 2>/dev/null || echo 無)；檔案寫入 my-project/memory=$F1；memory list 列出 marker=$LI"
: > "$ROOT/stub.log"; run --project my-project --print "test" >/dev/null
echo "    [寫入 memory 後再 --print] stub：$(tr '\n' ' ' < "$ROOT/stub.log")"
echo "    目錄樹："; tree
if [ $R -eq 0 ] && [ $F1 = yes ] && [ $LI = yes ]; then ok 1 "--project my-project 使用 my-project/memory，memory list 可驗證"
else ng 1 "--print rc=$R、--print 後目錄存在=$D1、memory 落在 my-project/memory=$F1、memory list 可見=$LI"; fi

# 2 AC-211-02：未指定 --project → memory 目錄依當前目錄編碼產生（例 oh-my-moda → oh-my-moda）
echo "# AC-211-02"
run memory write --content "default content" default-name >/dev/null
ENC=$(pwd | sed 's/[^A-Za-z0-9]/-/g'); echo "    cwd=$PWD → Claude Code 編碼（全路徑）=$ENC"
DD=$(cd "$P" && find . -path '*/memory/default-name.md' | sed 's|^\./||; s|/memory/default-name.md$||')
echo "    default-name.md 實際所在 slug=$DD"
RD=$(run memory read default-name)
if [ "$DD" = "$ENC" ] && grep -q 'default content' <<<"$RD"; then ok 2 "未指定 --project 時 slug=cwd 全路徑 Claude Code 編碼（結尾為 oh-my-moda），可讀回"
else ng 2 "預設 slug=$DD（預期 $ENC）"; fi

# 3 AC-211-03：--project 'my project@test' → slug=my-project-test，memory 路徑正確
echo "# AC-211-03"
run --project 'my project@test' memory write --content "special content" special-name | sed 's/^/    /'
RS=$(run --project 'my project@test' memory read special-name)
echo "    my-project-test/memory/special-name.md 存在=$([ -f "$P/my-project-test/memory/special-name.md" ] && echo yes || echo no)；含空格/@ 目錄存在=$([ -e "$P/my project@test" ] && echo yes || echo no)"
if [ -f "$P/my-project-test/memory/special-name.md" ] && [ ! -e "$P/my project@test" ] && grep -q 'special content' <<<"$RS"; then ok 3 "slug=my-project-test，路徑正確且可讀回"
else ng 3 "slug 清理不符"; fi
# 3 附加（NFR-211-02，不計入 AC）：路徑遍歷名稱
run --project '../../evil/x' memory write --content "trav" trav-name >/dev/null
echo "    附加：--project '../../evil/x' → $(cd "$P" && find . -maxdepth 1 -name '*evil*' | sed 's|^\./||')；HOME 外是否出現 evil=$([ -e "$ROOT/evil" ] || [ -e "$HOME/evil" ] || [ -e "$HOME/.claude/evil" ] && echo yes || echo no)"

# 4 AC-211-04：變更 --project 後，後續 memory 操作作用於新指定的專案目錄
echo "# AC-211-04"
run --project other memory write --content "other content" o1 >/dev/null
R4A=$(run --project other memory read o1); R4B=$(run --project my-project memory read o1); RC4B=$?
R4C=$(run --project my-project memory read marker)
echo "    other read o1：$(tail -1 <<<"$R4A")｜my-project read o1：$R4B（rc=$RC4B）｜my-project read marker：$(tail -1 <<<"$R4C" | sed "s/$MARK/<MARK>/")"
if grep -q 'other content' <<<"$R4A" && [ -f "$P/other/memory/o1.md" ] && [ ! -f "$P/my-project/memory/o1.md" ] && ! grep -q 'other content' <<<"$R4B" && grep -q "$MARK" <<<"$R4C"; then
  ok 4 "切換 --project 後 memory 寫讀只作用於新專案目錄"; else ng 4 "專案切換隔離不符"; fi

echo "  最終目錄樹（$P）："; tree
exit $fail
