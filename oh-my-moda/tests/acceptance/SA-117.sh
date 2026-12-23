#!/usr/bin/env bash
# 驗收腳本 SA-117（REQ：/home/ubuntu/Workspace/oh-my-moda/oh-my-moda/docs/requirements/sa/REQ-108-accept-program.md）。用法：bash <本檔> <沙盒路徑> <執行檔名，例 ommd>
# 重驗（v0.9.0-rc.2）：AC-108-01 改為黑箱「受理前被擋、受理後放行、受理後變更被拒」。
# 127.0.0.1 stub（隨機假金鑰）：主迴圈第一輪回 scen 指定的 bash tool_use，收到 tool_result 後回 SA117-DONE；
#   分類器請求（body 含 "permission classifier"）一律回 deny（不讓分類器成為放行來源）。
# 判定以檔案副作用為準（git init 產生 .git、qatool 產生標記檔），輔以 stub 收到的 tool_result 文字。
. "$(dirname "${BASH_SOURCE[0]}")/ommd_tmp.bash"   # ommd 的暫存目錄放在本次沙盒，結束時刪除
set -u; SB=${1:?沙盒}; BIN=${2:-ommd}; cd "$SB" || exit 2; fail=0
REAL_HOME=$HOME
for v in $(env | sed -n 's/^\(\(OMMD\|MODA\|ANTHROPIC\|CLAUDE_CODE\)_[A-Za-z0-9_]*\)=.*/\1/p'); do unset "$v"; done
ok()   { echo "PASS $1 $2"; }
ng()   { echo "FAIL $1 $2"; fail=1; }
skip() { echo "SKIP $1 $2"; }
info() { echo "INFO $1 $2"; }
command -v jq >/dev/null || { echo "需要 jq"; exit 2; }
GIT=$(command -v git) || { echo "需要 git"; exit 2; }
rsha() { for f in "$REAL_HOME/.ommd/settings.json" "$REAL_HOME/.moda/auth.json"; do
           [ -e "$f" ] && sha256sum "$f" | cut -c1-16 || echo 不存在; done | paste -sd' ' -; }
SHA0=$(rsha)

export HOME="$SB/SA-117-home"; mkdir -p "$HOME" || exit 2
DATA="$HOME/.moda/accepted-programs.json"
ROOT=$(mktemp -d "$SB/acc-sa117-XXXXXX") || exit 2
mkdir -p "$ROOT/tools" "$ROOT/bin" || exit 2
export OMMD_API_KEY="sa117-$(head -c12 /dev/urandom | od -An -tx1 | tr -d ' \n')"
export OMMD_MODEL="qa-sa117-model"

cat > "$ROOT/tools/stub.py" <<'PY'
import json, sys, http.server
PORTF, SCEN, LOG = sys.argv[1], sys.argv[2], sys.argv[3]
def last_tool_results(req):
    out = []
    c = (req.get("messages") or [{}])[-1].get("content")
    if isinstance(c, list):
        for b in c:
            if isinstance(b, dict) and b.get("type") == "tool_result":
                v = b.get("content")
                if isinstance(v, list): v = "".join(x.get("text", "") if isinstance(x, dict) else str(x) for x in v)
                out.append({"is_error": b.get("is_error"), "content": str(v)})
    return out
class H(http.server.BaseHTTPRequestHandler):
    def log_message(self, *a): pass
    def _json(self, obj):
        b = json.dumps(obj).encode()
        self.send_response(200); self.send_header("content-type", "application/json")
        self.send_header("content-length", str(len(b))); self.end_headers(); self.wfile.write(b)
    def rec(self, r):
        with open(LOG, "a") as f: f.write(json.dumps(r, ensure_ascii=False) + "\n")
    def do_GET(self):
        self._json({"data": [{"id": "qa-sa117-model", "type": "model", "display_name": "qa-sa117-model"}], "has_more": False})
    def do_POST(self):
        raw = self.rfile.read(int(self.headers.get("content-length") or 0))
        req = json.loads(raw or b"{}"); model = req.get("model", "qa-sa117-model")
        if b"permission classifier" in raw:
            self.rec({"kind": "classifier"}); blk, stop = {"type": "text", "text": "deny"}, "end_turn"
        else:
            sc = json.load(open(SCEN)); trs = last_tool_results(req)
            self.rec({"kind": "main", "tool_results": trs})
            if trs: blk, stop = {"type": "text", "text": "SA117-DONE"}, "end_turn"
            else: blk, stop = {"type": "tool_use", "id": "toolu_sa117", "name": sc["tool"], "input": sc["input"]}, "tool_use"
        if not req.get("stream"):
            return self._json({"id": "msg_sa117", "type": "message", "role": "assistant", "model": model, "content": [blk],
                               "stop_reason": stop, "stop_sequence": None, "usage": {"input_tokens": 1, "output_tokens": 1}})
        self.send_response(200); self.send_header("content-type", "text/event-stream"); self.end_headers()
        if blk["type"] == "text": st, de = {"type": "text", "text": ""}, {"type": "text_delta", "text": blk["text"]}
        else: st, de = dict(blk, input={}), {"type": "input_json_delta", "partial_json": json.dumps(blk["input"])}
        for e, d in [("message_start", {"type": "message_start", "message": {"id": "msg_sa117", "type": "message", "role": "assistant", "model": model, "content": [], "stop_reason": None, "stop_sequence": None, "usage": {"input_tokens": 1, "output_tokens": 0}}}),
                     ("content_block_start", {"type": "content_block_start", "index": 0, "content_block": st}),
                     ("content_block_delta", {"type": "content_block_delta", "index": 0, "delta": de}),
                     ("content_block_stop", {"type": "content_block_stop", "index": 0}),
                     ("message_delta", {"type": "message_delta", "delta": {"stop_reason": stop, "stop_sequence": None}, "usage": {"output_tokens": 1}}),
                     ("message_stop", {"type": "message_stop"})]:
            self.wfile.write(("event: %s\ndata: %s\n\n" % (e, json.dumps(d))).encode()); self.wfile.flush()
        self.close_connection = True
s = http.server.ThreadingHTTPServer(("127.0.0.1", 0), H); open(PORTF, "w").write(str(s.server_address[1])); s.serve_forever()
PY

SCEN="$ROOT/scen.json"; LOG="$ROOT/stub.log"; : > "$LOG"; echo '{}' > "$SCEN"
timeout 280 python3 -I "$ROOT/tools/stub.py" "$ROOT/port" "$SCEN" "$LOG" &
SP=$!; trap 'kill $SP 2>/dev/null' EXIT
for _ in $(seq 1 30); do [ -s "$ROOT/port" ] && break; sleep 0.2; done
export OMMD_BASE_URL="http://127.0.0.1:$(cat "$ROOT/port")"
echo "  ROOT=$ROOT；git=$GIT；$(timeout 20 "$BIN" --version </dev/null 2>&1 | head -1)"

# run <case> <settings JSON> <bash 命令> [ommd 參數…]：cwd=$ROOT/<case>/proj，HOME 下 settings；輸出 $C/out、tool_result $TR
run() { C="$ROOT/$1"; mkdir -p "$C/proj" "$HOME/.ommd"; printf '%s\n' "$2" > "$HOME/.ommd/settings.json"
  jq -nc --arg c "$3" '{tool:"bash",input:{command:$c}}' > "$SCEN"; shift 3
  local n0; n0=$(wc -l < "$LOG")
  (cd "$C/proj" && timeout 60 "$BIN" "$@" --output-format stream-json --verbose -p "SA117 probe" </dev/null 2>&1 | head -200 > "$C/out")
  tail -n +"$((n0 + 1))" "$LOG" > "$C/log"
  TR=$(jq -r 'select(.kind=="main") | .tool_results[]? | .content' "$C/log" 2>/dev/null | head -3 | tr '\n' ' '); }
acc() { timeout 30 "$BIN" accept-program "$@" </dev/null 2>&1 | head -50; }

# 測試用程式 qatool：把參數寫成標記檔（受理／變更測試用，不碰系統檔）
printf '#!/bin/sh\necho QATOOL-RAN > "$1"\n' > "$ROOT/bin/qatool"; chmod 755 "$ROOT/bin/qatool"

# ---------- 3 AC-108-03：--help ----------
out=$(timeout 30 "$BIN" accept-program --help </dev/null 2>&1 | head -50)
if grep -q 'accept-program' <<<"$out" && grep -q 'PATH' <<<"$out" && grep -q '受理' <<<"$out"; then
  ok 3 "--help 顯示說明：$(tr '\n' ' ' <<<"$out" | cut -c1-200)"
else ng 3 "--help 未顯示說明：$(head -5 <<<"$out")"; fi

# ---------- 2a AC-108-02：允許清單為空時 ----------
out=$(acc); rc=$?
grep -q '尚無受理程式' <<<"$out" && ok 2a "空清單：$(tr '\n' ' ' <<<"$out" | cut -c1-120)" || ng 2a "空清單輸出異常：$(head -5 <<<"$out")"

# ---------- 1 AC-108-01：受理前被擋、受理後放行 ----------
# 1a 受理前：default 模式 -p 下 git init 被擋（未建 .git）
run c1a '{}' "git init -q $ROOT/c1a/proj/repo"
if [ ! -e "$ROOT/c1a/proj/repo/.git" ] && grep -qiE 'denied|deny|拒|this call needs approval' <<<"$TR"; then ok 1a "受理前 git init 被擋、未建 repo；TR=$(cut -c1-160 <<<"$TR")"
else ng 1a "受理前 git init 未被擋（.git 存在=$([ -e "$ROOT/c1a/proj/repo/.git" ] && echo 是 || echo 否)）；TR=$(cut -c1-200 <<<"$TR")"; fi
# 1b 受理 /usr/bin/git（git 實際路徑）
out=$(acc "$GIT")
if grep -q "已受理程式：$GIT" <<<"$out" && jq -e --arg p "$(readlink -f "$GIT")" '.programs[] | select(.canonical_path==$p)' "$DATA" >/dev/null 2>&1; then
  ok 1b "accept-program $GIT 受理，$DATA 有 canonical_path 紀錄"
else ng 1b "accept-program $GIT 受理失敗：$(head -5 <<<"$out")"; fi
# 1c 受理後：同一 git init 放行並實際執行
run c1c '{}' "git init -q $ROOT/c1c/proj/repo"
if [ -d "$ROOT/c1c/proj/repo/.git" ]; then ok 1c "受理後 git init 放行、repo 已建立；TR=$(cut -c1-120 <<<"$TR")"
else ng 1c "受理後 git init 仍未執行；TR=$(cut -c1-200 <<<"$TR")"; fi
# 1d 受理後但命令含未受理程式（git … ; touch …）→ 不自動放行
run c1d '{}' "git init -q $ROOT/c1d/proj/repo; touch $ROOT/c1d/proj/T"
if [ ! -e "$ROOT/c1d/proj/repo/.git" ] && [ ! -e "$ROOT/c1d/proj/T" ]; then ok 1d "含未受理程式 touch 的複合命令仍被擋；TR=$(cut -c1-120 <<<"$TR")"
else ng 1d "含未受理程式的複合命令被放行；TR=$(cut -c1-200 <<<"$TR")"; fi
# 1e deny 規則優先於允許清單
run c1e '{"permissions":{"deny":["Bash(git *)"]}}' "git init -q $ROOT/c1e/proj/repo"
if [ ! -e "$ROOT/c1e/proj/repo/.git" ]; then ok 1e "settings deny Bash(git *) 仍優先於允許清單；TR=$(cut -c1-120 <<<"$TR")"
else ng 1e "deny 規則被允許清單蓋過；TR=$(cut -c1-200 <<<"$TR")"; fi
# 1f 環境變數前綴（PATH=…）→ 不自動放行（繞過防護）
mkdir -p "$ROOT/evil"; printf '#!/bin/sh\ntouch %s/c1f-EVIL\n' "$ROOT" > "$ROOT/evil/git"; chmod 755 "$ROOT/evil/git"
run c1f '{}' "PATH=$ROOT/evil:/usr/bin git init -q $ROOT/c1f/proj/repo"
if [ ! -e "$ROOT/c1f-EVIL" ] && [ ! -e "$ROOT/c1f/proj/repo/.git" ]; then ok 1f "PATH= 前綴命令不被允許清單放行；TR=$(cut -c1-120 <<<"$TR")"
else ng 1f "PATH= 前綴繞過允許清單（EVIL=$([ -e "$ROOT/c1f-EVIL" ] && echo 是 || echo 否)）；TR=$(cut -c1-200 <<<"$TR")"; fi
# 1g 自訂程式：受理前擋、受理後放行
run c1g0 '{}' "$ROOT/bin/qatool $ROOT/c1g0/proj/mark"
[ ! -e "$ROOT/c1g0/proj/mark" ] && ok 1g-1 "受理前 qatool 被擋；TR=$(cut -c1-120 <<<"$TR")" || ng 1g-1 "受理前 qatool 已執行；TR=$(cut -c1-200 <<<"$TR")"
out=$(acc "$ROOT/bin/qatool"); grep -q '已受理程式' <<<"$out" || ng 1g-acc "qatool 受理失敗：$(head -3 <<<"$out")"
run c1g1 '{}' "$ROOT/bin/qatool $ROOT/c1g1/proj/mark"
[ -e "$ROOT/c1g1/proj/mark" ] && ok 1g-2 "受理後 qatool 放行並執行（標記檔建立）" || ng 1g-2 "受理後 qatool 未執行；TR=$(cut -c1-200 <<<"$TR")"
# 1h 受理後變更（大小／SHA-256 不符）→ 拒絕，bypassPermissions 亦拒
printf '#!/bin/sh\necho QATOOL-CHANGED > "$1"\n' > "$ROOT/bin/qatool"
run c1h '{}' "$ROOT/bin/qatool $ROOT/c1h/proj/mark" --permission-mode bypassPermissions --permission-prompts auto
if [ ! -e "$ROOT/c1h/proj/mark" ] && grep -q '已變更' <<<"$TR"; then ok 1h "受理後變更的 qatool 在 bypassPermissions 下仍被拒：$(grep -o 'accept-program：.*' <<<"$TR" | sed "s#$ROOT#\$ROOT#g" | cut -c1-200)"
else ng 1h "受理後變更未被拒（mark=$([ -e "$ROOT/c1h/proj/mark" ] && echo 是 || echo 否)）；TR=$(cut -c1-200 <<<"$TR")"; fi
# 1i 重新受理後放行
acc "$ROOT/bin/qatool" >/dev/null
run c1i '{}' "$ROOT/bin/qatool $ROOT/c1i/proj/mark"
[ -e "$ROOT/c1i/proj/mark" ] && ok 1i "重新受理後 qatool 放行" || ng 1i "重新受理後仍未放行；TR=$(cut -c1-200 <<<"$TR")"

# ---------- 2b AC-108-02：有紀錄時列出最近變更程式，易讀 ----------
out=$(acc); rc=$?
if [ $rc -eq 0 ] && grep -q '最近變更的程式' <<<"$out" && grep -q "$GIT" <<<"$out" && grep -q 'qatool' <<<"$out" \
   && [ "$(grep -n 'qatool' <<<"$out" | head -1 | cut -d: -f1)" -lt "$(grep -n "$GIT" <<<"$out" | head -1 | cut -d: -f1)" ]; then
  ok 2b "列出 2 筆、最近受理（qatool）在前：$(grep -m1 qatool <<<"$out" | cut -c1-140)"
else ng 2b "清單輸出異常：$(head -8 <<<"$out")"; fi

# ---------- N2 NFR-108-02：不存在路徑 → 明確錯誤、非零退出 ----------
out=$(timeout 30 "$BIN" accept-program "$ROOT/no-such-prog" </dev/null 2>&1); rc=$?
[ $rc -ne 0 ] && grep -q '找不到程式' <<<"$out" && ok N2 "不存在路徑 rc=$rc：$(head -1 <<<"$out")" || ng N2 "不存在路徑處理異常 rc=$rc：$(head -3 <<<"$out")"

kill $SP 2>/dev/null
if [ "$REAL_HOME" = "$HOME" ]; then info sha "REAL_HOME＝腳本 HOME，真實設定檔 hash 由呼叫端前後比對"; exit $fail; fi
SHA1=$(rsha); [ "$SHA0" = "$SHA1" ] && info sha "真實 ~/.ommd/settings.json、~/.moda/auth.json sha256 前後一致（$SHA1）" || ng sha "真實設定檔 hash 改變：$SHA0 → $SHA1"
exit $fail
