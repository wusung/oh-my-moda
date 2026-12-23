#!/usr/bin/env bash
# 驗收腳本 OMMD-UTF8-ERROR（defect，無 REQ；驗收條件：/home/ubuntu/Workspace/oh-my-moda/handoff/OMMD-UTF8-ERROR-pm.md、/home/ubuntu/Workspace/oh-my-moda/handoff/OMMD-UTF8-ERROR-swe-20261850.md（PR #401）、
#   PM Redo 條件（docs/acceptance/OMMD-UTF8-ERROR.md「PM 判定 2026-12-20 10:05」1～4）、/home/ubuntu/Workspace/oh-my-moda/handoff/RC10-accept-qa.md 項目 3；D-062 為出版載具，結果同步本檔）。
# 用法：bash <本檔> <沙盒路徑> <執行檔名，例 ommd>
# rc.10 起改為 127.0.0.1 stub＋隨機假金鑰（不需 moda_env.py、不讀金鑰檔）：stub 第 1 回合固定呼叫 grep(pattern=NEEDLE, path=<情境>)，第 2 回合回文字；
# grep 的 tool_result 由 stub 記錄（ommd 回送模型的原文），腳本據此判定。約 20 秒。
# 隔離 HOME（INCIDENT-claude-json-purge）：HOME=$SB/OMMD-UTF8-ERROR-home；不碰真實 ~/.claude*、~/.moda、~/.ommd。
. "$(dirname "${BASH_SOURCE[0]}")/ommd_tmp.bash"   # ommd 的暫存目錄放在本次沙盒，結束時刪除
set -u; SB=${1:?沙盒}; BIN=${2:-ommd}; cd "$SB" || exit 2; fail=0
ok()   { echo "PASS $1 $2"; }
ng()   { echo "FAIL $1 $2"; fail=1; }
skip() { echo "SKIP $1 $2"; }
command -v jq >/dev/null || { echo "需要 jq"; exit 2; }
ERR='stream did not contain valid UTF-8'

unset $(env | grep -oE '^(OMMD|MODA|ANTHROPIC)_[A-Z0-9_]*') 2>/dev/null
export OMMD_MODEL=moda   # D-064 起未設模型不送請求；值＝stub /v1/models 回的 id
ROOT="$SB/acc-utf8"; [ -d "$ROOT" ] && chmod -R u+rwx "$ROOT" 2>/dev/null; rm -rf "$ROOT" "$SB/OMMD-UTF8-ERROR-home"; mkdir -p "$ROOT/proj" || exit 2
export HOME="$SB/OMMD-UTF8-ERROR-home"; mkdir -p "$HOME"
TK="utf8-test-$(head -c6 /dev/urandom | od -An -tx1 | tr -d ' \n')"

# 測試資料（cwd＝$ROOT/proj，相對路徑 d/…）
D="$ROOT/proj/d"; mkdir -p "$D"
printf 'hello NEEDLE_OK \xc3\xbcnicode\n' > "$D/a-utf8.txt"                          # (a) UTF-8
printf 'caf\xe9 NEEDLE_LATIN1 na\xefve \xff\xfe end\n' > "$D/b-latin1.txt"            # (b) Latin-1：非 UTF-8 位元組、無 NUL
printf 'NEEDLE_BIN\x00\x01\x02\xff\nNEEDLE_BIN2\n' > "$D/c-binary.bin"                # (c) 含 NUL 二進位
printf 'NEEDLE_LOCKED\n' > "$D/e-locked.txt"; chmod 000 "$D/e-locked.txt"             # 讀取失敗
trap 'chmod u+rw "$D/e-locked.txt" 2>/dev/null; kill ${SP:-0} 2>/dev/null' EXIT
echo "  測試資料："; ls -l "$D" | sed 's/^/    /'; od -c "$D/b-latin1.txt" | head -3 | sed 's/^/    /'

cat > "$ROOT/stub.py" <<'PY'
import json, os, sys, http.server
K = os.environ["STUB_KEY"]; PORTF, LOG, PATHF = sys.argv[1], sys.argv[2], sys.argv[3]
class H(http.server.BaseHTTPRequestHandler):
    def log_message(self, *a): pass
    def do_GET(self):
        b = json.dumps({"data": [{"id": "moda", "type": "model"}]}).encode()
        self.send_response(200); self.send_header("content-length", str(len(b))); self.end_headers(); self.wfile.write(b)
    def do_POST(self):
        req = json.loads(self.rfile.read(int(self.headers.get("content-length") or 0)) or b"{}")
        key_ok = self.headers.get("x-api-key") == K or self.headers.get("authorization") == "Bearer " + K
        n = sum(1 for m in req.get("messages", []) if m.get("role") == "assistant")
        last = req.get("messages", [{}])[-1].get("content")
        tr = [c for c in last if isinstance(c, dict) and c.get("type") == "tool_result"] if isinstance(last, list) else []
        inp = {"pattern": "NEEDLE", "path": open(PATHF).read().strip()}
        with open(LOG, "a") as f:
            f.write(json.dumps({"key": "ok" if key_ok else "bad", "stream": req.get("stream"), "n_assistant": n,
                                "grep_input": inp if n == 0 else None, "tool_results": tr}, ensure_ascii=False) + "\n")
        if not key_ok:
            self.send_response(401); self.send_header("content-length", "0"); self.end_headers(); return
        tool = n == 0
        blk = {"type": "tool_use", "id": "toolu_utf8", "name": "grep", "input": {}} if tool else {"type": "text", "text": ""}
        m = {"id": "msg_%d" % n, "type": "message", "role": "assistant", "model": req.get("model"), "content": [], "stop_reason": None, "stop_sequence": None, "usage": {"input_tokens": 1, "output_tokens": 0}}
        stop = "tool_use" if tool else "end_turn"
        if req.get("stream"):
            delta = {"type": "input_json_delta", "partial_json": json.dumps(inp)} if tool else {"type": "text_delta", "text": "UTF8-DONE"}
            self.send_response(200); self.send_header("content-type", "text/event-stream"); self.end_headers()
            for e, d in [("message_start", {"type": "message_start", "message": m}),
                         ("content_block_start", {"type": "content_block_start", "index": 0, "content_block": blk}),
                         ("content_block_delta", {"type": "content_block_delta", "index": 0, "delta": delta}),
                         ("content_block_stop", {"type": "content_block_stop", "index": 0}),
                         ("message_delta", {"type": "message_delta", "delta": {"stop_reason": stop, "stop_sequence": None}, "usage": {"output_tokens": 1}}),
                         ("message_stop", {"type": "message_stop"})]:
                self.wfile.write(f"event: {e}\ndata: {json.dumps(d)}\n\n".encode()); self.wfile.flush()
            self.close_connection = True
        else:
            if tool: blk["input"] = inp
            else: blk["text"] = "UTF8-DONE"
            m["content"] = [blk]; m["stop_reason"] = stop
            b = json.dumps(m).encode()
            self.send_response(200); self.send_header("content-type", "application/json"); self.send_header("content-length", str(len(b))); self.end_headers(); self.wfile.write(b)
s = http.server.ThreadingHTTPServer(("127.0.0.1", 0), H); open(PORTF, "w").write(str(s.server_address[1])); s.serve_forever()
PY
echo d > "$ROOT/path"
STUB_KEY="$TK" timeout 200 python3 -I "$ROOT/stub.py" "$ROOT/port" "$ROOT/stub.log" "$ROOT/path" & SP=$!
for _ in $(seq 20); do [ -s "$ROOT/port" ] && break; sleep 0.3; done
export OMMD_BASE_URL="http://127.0.0.1:$(cat "$ROOT/port")" OMMD_API_KEY="$TK"
echo "  stub=$OMMD_BASE_URL；HOME=$HOME；$(timeout 20 "$BIN" --version </dev/null 2>&1 | head -1)"

# 情境執行：$1=名稱 $2=grep path（相對 cwd）→ $ROOT/$1.res（grep tool_result 原文）、$1.out（ommd 輸出）、$1.rc
run() {
  echo "$2" > "$ROOT/path"; : > "$ROOT/stub.log"
  ( cd "$ROOT/proj" && timeout 60 "$BIN" -p --permission-mode bypassPermissions --max-turns 3 "Search NEEDLE with grep." </dev/null 2>&1 | head -200 > "$ROOT/$1.out"; echo "${PIPESTATUS[0]}" > "$ROOT/$1.rc" )
  jq -r 'select(.n_assistant==1)|.tool_results[]?|(.content|if type=="string" then . else tostring end)' "$ROOT/stub.log" > "$ROOT/$1.res"
  jq -c 'select(.n_assistant==1)|.tool_results[]?|{is_error}' "$ROOT/stub.log" > "$ROOT/$1.iserr"
  echo "  [$1] path=$2 rc=$(cat "$ROOT/$1.rc") is_error=$(paste -sd, "$ROOT/$1.iserr") ommd輸出=$(tail -c 120 "$ROOT/$1.out" | tr '\n' ' ')"
  echo "  [$1] tool_result："; sed 's/^/      /' "$ROOT/$1.res" | head -20
}
has() { grep -qF -- "$2" "$ROOT/$1.res"; }

run dir d
run latin1 d/b-latin1.txt
run binary d/c-binary.bin
run locked d/e-locked.txt

# 前提：每個情境 ommd 都確實執行 grep 並把 tool_result 回送 stub
pre=1; for s in dir latin1 binary locked; do [ -s "$ROOT/$s.res" ] || { pre=0; echo "  [$s] 無 tool_result"; }; done
[ $pre = 1 ] && ok 0 "四個情境 grep 皆執行，tool_result 回送 stub" || ng 0 "有情境未取得 grep tool_result"

# SWE-3a 目錄（含 a/b/c/鎖檔）搜尋不回 UTF-8 錯誤，且 (a) UTF-8 檔比對成功
if has dir "$ERR"; then ng SWE-3a "目錄搜尋回傳 '$ERR'"
elif has dir NEEDLE_OK; then ok SWE-3a "目錄搜尋無 UTF-8 錯誤，(a) a-utf8.txt NEEDLE_OK 命中"
else ng SWE-3a "目錄搜尋無 UTF-8 錯誤但 (a) NEEDLE_OK 未命中"; fi

# R1 (b) Latin-1 以 lossy 解碼比對，目錄搜尋與單檔搜尋都要命中（不得靜默略過）
r1d=$(has dir NEEDLE_LATIN1 && echo 有 || echo 無); r1f=$(has latin1 NEEDLE_LATIN1 && echo 有 || echo 無)
[ $r1d = 有 ] && [ $r1f = 有 ] && ok R1 "Latin-1 NEEDLE_LATIN1 命中（目錄=$r1d、單檔=$r1f）" || ng R1 "Latin-1 NEEDLE_LATIN1 目錄=$r1d、單檔=$r1f"

# SWE-3b 直接指定非 UTF-8 單檔不回 UTF-8 錯誤
if has latin1 "$ERR"; then ng SWE-3b "單檔搜尋回傳 '$ERR'"; else ok SWE-3b "單檔 b-latin1.txt 無 UTF-8 錯誤"; fi

# R2 (c) 含 NUL 二進位檔略過：目錄搜尋不出現 NEEDLE_BIN 比對行；單檔指定時不回 UTF-8 錯誤
if has dir NEEDLE_BIN; then ng R2 "目錄搜尋出現二進位檔比對（NEEDLE_BIN）"
elif has binary "$ERR"; then ng R2 "單檔指定二進位檔回 '$ERR'"
elif has binary NEEDLE_BIN; then ng R2 "單檔指定二進位檔仍輸出比對行 NEEDLE_BIN"
else ok R2 "二進位檔略過（目錄無 NEEDLE_BIN；單檔結果：$(head -c 140 "$ROOT/binary.res" | tr '\n' ' ')）"; fi

# R3 單檔讀取失敗（chmod 000）不讓整次查詢失敗：目錄搜尋 rc=0 且其他檔仍命中
if [ "$(cat "$ROOT/dir.rc")" = 0 ] && has dir NEEDLE_OK && has dir NEEDLE_LATIN1 && ! has dir NEEDLE_LOCKED; then
  ok R3 "目錄含 chmod 000 檔：rc=0、其他檔仍命中"
else ng R3 "目錄含 chmod 000 檔：rc=$(cat "$ROOT/dir.rc")，OK=$(has dir NEEDLE_OK && echo 有 || echo 無)"; fi

# R3b 讀取失敗不可無任何提示（PM Redo 3）：目錄或單檔結果需提到 e-locked.txt／permission
if grep -qiE 'e-locked|permission denied' "$ROOT/dir.res" "$ROOT/locked.res"; then
  ok R3b "讀取失敗有提示（目錄：$(grep -ioE '[^"]{0,60}(e-locked|permission denied)[^"]{0,40}' "$ROOT/dir.res" | head -1)；單檔：$(head -c 140 "$ROOT/locked.res" | tr '\n' ' ')）"
else ng R3b "讀取失敗無任何提示（目錄與單檔結果皆未提到 e-locked.txt／permission）"; fi

chmod u+rw "$D/e-locked.txt"
exit $fail
