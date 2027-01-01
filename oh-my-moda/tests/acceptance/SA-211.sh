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

# 2 AC-211-02：未指定 --project 時的預設記憶目錄。
# REQ-178 FR-178-04（PR #1102）：git repo 內以 repo 根導出（AC-178-03）；非 git 目錄以 cwd 導出（AC-178-12）。
# REQ-211 AC-211-02 原文仍寫「依當前目錄」，待 sa 修訂。兩種情境都自建，不依賴沙盒本身是否在 git repo。
echo "# AC-211-02"
enc() { printf '%s' "$1" | sed 's/[^A-Za-z0-9]/-/g'; }
slug_of() { (cd "$P" && find . -path "*/memory/$1.md" | sed "s|^\./||; s|/memory/$1.md\$||"); }
# 2a git repo 的子目錄：cwd 與 repo 根的編碼不同，可分辨採用哪一個
G="$ROOT/gitcase/oh-my-moda"; mkdir -p "$G/sub" && git init -q "$G" || exit 2
G=$(cd "$G" && pwd -P); cd "$G/sub" || exit 2
run memory write --content "git content" git-name >/dev/null
GE=$(enc "$G"); GD=$(slug_of git-name); GR=$(run memory read git-name)
echo "    [git] cwd=$PWD；repo 根=$G → 預期 slug=$GE；實際=$GD（cwd 編碼=$(enc "$PWD")）"
A=no; [ "$GD" = "$GE" ] && grep -q 'git content' <<<"$GR" && A=yes
# 2b 非 git 目錄（對照）：放在 /tmp 的新目錄，並確認所有上層都沒有 .git
NG=$(mktemp -d /tmp/sa211-nogit.XXXXXX) || exit 2
trap 'kill $SP 2>/dev/null; rm -rf -- "${NG:?}"' EXIT
mkdir -p "$NG/oh-my-moda/sub" && cd "$NG/oh-my-moda/sub" || exit 2
W=$(pwd -P); UP=$W; HASGIT=no
while [ "$UP" != / ]; do [ -e "$UP/.git" ] && HASGIT=yes; UP=$(dirname "$UP"); done
run memory write --content "plain content" plain-name >/dev/null
PE=$(enc "$W"); PD=$(slug_of plain-name); PR=$(run memory read plain-name)
echo "    [非 git] cwd=$W；上層有 .git=$HASGIT → 預期 slug=$PE；實際=$PD"
B=no; [ $HASGIT = no ] && [ "$PD" = "$PE" ] && grep -q 'plain content' <<<"$PR" && B=yes
cd "$ROOT/oh-my-moda" || exit 2
if [ $A = yes ] && [ $B = yes ]; then ok 2 "未指定 --project：git repo 內 slug=repo 根編碼、非 git 目錄 slug=cwd 編碼，皆可讀回"
else ng 2 "git 情境=$A（slug=$GD，預期 $GE）；非 git 情境=$B（slug=$PD，預期 $PE）"; fi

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
