#!/usr/bin/env bash
# 驗收腳本 SA-119（REQ：/home/ubuntu/Workspace/oh-my-moda/oh-my-moda/docs/requirements/sa/REQ-110-code-review-review-md.md）。用法：bash <本檔> <沙盒路徑> <執行檔名，例 ommd>
# 做法：127.0.0.1 stub（隨機假金鑰）扮演 Anthropic API 的審查 subagent。stub 只依 prompt 內 <review_md> 規則段與 <diff> 的實際內容回 findings：
#   規則段含 RULE_NO_TODO 且新增行含 TODO → finding；規則段含 RULE_DOC 且新增行以 "func " 開頭 → finding；
#   規則段的 applies-to 範圍由 stub 依 "Contents of <path> (<source>; applies to <scope>)" 行判定。
#   因此輸出中出現的 "RULE_* violated" ＝ ommd 實際把該規則檔送進審查 prompt，且範圍正確。
#   假 gh／curl／wget 放 PATH 前面，記錄任何呼叫（NFR-110-01）。REVIEW.md、分支與變更全部由本腳本在沙盒內建立；不碰 ~/.claude*。
. "$(dirname "${BASH_SOURCE[0]}")/ommd_tmp.bash"   # ommd 的暫存目錄放在本次沙盒，結束時刪除
set -u; SB=${1:?沙盒}; BIN=${2:-ommd}; cd "$SB" || exit 2; fail=0
ok()   { echo "PASS $1 $2"; }
ng()   { echo "FAIL $1 $2"; fail=1; }
skip() { echo "SKIP $1 $2"; }
command -v git >/dev/null && command -v python3 >/dev/null || { echo "需要 git、python3"; exit 2; }
for v in $(env | sed -n 's/^\(\(OMMD\|MODA\|ANTHROPIC\|CLAUDE_CODE\)_[A-Za-z0-9_]*\)=.*/\1/p'); do unset "$v"; done
export OMMD_TRUST_WORKSPACE=1   # D-114：視同已信任測試資料夾，不出現信任對話框；沒有 D-114 的版本會忽略
export HOME="$SB/SA-119-home"; mkdir -p "$HOME"
ROOT="$SB/acc-sa119-$(date +%H%M%S)-$$"; mkdir -p "$ROOT/tools" "$ROOT/bin" || exit 2
WS="$SB/SA-119-ws"; rm -rf "$WS"; mkdir -p "$WS"

# ---- stub：Anthropic /v1/messages（stream 與非 stream）＋ /chat/completions；每請求記一行 JSON 到 LOG
cat > "$ROOT/tools/stub.py" <<'PY'
import json, re, sys, http.server
PORTF, LOG = sys.argv[1], sys.argv[2]
def texts(req):
    out = []
    def walk(c):
        if isinstance(c, str): out.append(c)
        elif isinstance(c, list):
            for x in c: walk(x)
        elif isinstance(c, dict):
            if c.get("type") in (None, "text") and isinstance(c.get("text"), str): out.append(c["text"])
            if "content" in c: walk(c["content"])
    walk(req.get("system")); walk(req.get("messages") or []); walk(req.get("prompt"))
    return "\n".join(out)
def added(diff):
    res, cur, ln = [], None, 0
    for l in diff.split("\n"):
        if l.startswith("+++ "):
            cur = l[4:].strip(); cur = cur[2:] if cur.startswith("b/") else cur; continue
        m = re.match(r"@@ -\d+(?:,\d+)? \+(\d+)(?:,\d+)? @@", l)
        if m: ln = int(m.group(1)); continue
        if l.startswith("+") and cur and cur != "/dev/null": res.append((cur, ln, l[1:])); ln += 1
        elif l[:1] == " ": ln += 1
    return res
def blocks(t):
    m = re.search(r"<review_md>\n(.*?)\n</review_md>", t, re.S)
    if not m: return []
    out = []
    for part in re.split(r"(?m)^Contents of ", m.group(1))[1:]:
        head, _, body = part.partition("\n")
        mm = re.match(r"(\S+) \((.*?); applies to (.*)\):$", head)
        if mm: out.append((mm.group(1), mm.group(2), mm.group(3), body))
    return out
def in_scope(file, scope):
    if scope == "all changed files": return True
    return file.startswith(scope[len("only files under "):])
def rule_findings(t, diff):
    res = []
    for path, src, scope, body in blocks(t):
        for file, ln, line in added(diff):
            if not in_scope(file, scope): continue
            if "RULE_NO_TODO" in body and "TODO" in line:
                res.append({"file": file, "line": ln, "summary": "RULE_NO_TODO violated: %s adds TODO (rule %s)" % (file, path), "suggestion": "remove TODO", "tags": ["REVIEW.md"]})
            if "RULE_DOC" in body and line.startswith("func "):
                res.append({"file": file, "line": ln, "summary": "RULE_DOC violated: %s adds func without doc comment (rule %s)" % (file, path), "suggestion": "add doc comment", "tags": ["REVIEW.md"]})
    return res
def answer(t):
    if "You are verifying code review findings" in t:
        body = t.split("<findings>", 1)[-1].split("</findings>", 1)[0]
        nums = [int(x) for x in re.findall(r"(?m)^(\d+)\. ", body)]
        return "verify", json.dumps(nums), len(nums)
    if "You are a code review subagent" in t:
        diff = t.split("<diff>", 1)[-1].rsplit("</diff>", 1)[0]
        f = rule_findings(t, diff)
        return "review", json.dumps(f), len(f)
    if "permission classifier" in t: return "classifier", "allow", 0
    return "other", "STUB-CHAT", 0
class H(http.server.BaseHTTPRequestHandler):
    def log_message(self, *a): pass
    def _json(self, obj):
        b = json.dumps(obj).encode()
        self.send_response(200); self.send_header("content-type", "application/json")
        self.send_header("content-length", str(len(b))); self.end_headers(); self.wfile.write(b)
    def do_GET(self): self._json({"data": [{"id": "qa-stub-model", "object": "model", "type": "model", "display_name": "qa-stub-model"}], "has_more": False, "object": "list"})
    def do_POST(self):
        req = json.loads(self.rfile.read(int(self.headers.get("content-length") or 0)) or b"{}")
        t = texts(req); kind, text, n = answer(t)
        with open(LOG, "a") as fh:
            fh.write(json.dumps({"path": self.path, "kind": kind, "n": n, "has_review_md": "<review_md>" in t}) + "\n")
        model = req.get("model", "qa-stub-model")
        if self.path.endswith("/chat/completions"):
            return self._json({"id": "c1", "object": "chat.completion", "model": model, "choices": [{"index": 0, "message": {"role": "assistant", "content": text}, "finish_reason": "stop"}], "usage": {"prompt_tokens": 1, "completion_tokens": 1, "total_tokens": 2}})
        blk = {"type": "text", "text": text}
        if not req.get("stream"):
            return self._json({"id": "msg_1", "type": "message", "role": "assistant", "model": model, "content": [blk], "stop_reason": "end_turn", "stop_sequence": None, "usage": {"input_tokens": 1, "output_tokens": 1}})
        self.send_response(200); self.send_header("content-type", "text/event-stream"); self.end_headers()
        for e, d in [("message_start", {"type": "message_start", "message": {"id": "msg_1", "type": "message", "role": "assistant", "model": model, "content": [], "stop_reason": None, "stop_sequence": None, "usage": {"input_tokens": 1, "output_tokens": 0}}}),
                     ("content_block_start", {"type": "content_block_start", "index": 0, "content_block": {"type": "text", "text": ""}}),
                     ("content_block_delta", {"type": "content_block_delta", "index": 0, "delta": {"type": "text_delta", "text": text}}),
                     ("content_block_stop", {"type": "content_block_stop", "index": 0}),
                     ("message_delta", {"type": "message_delta", "delta": {"stop_reason": "end_turn", "stop_sequence": None}, "usage": {"output_tokens": 1}}),
                     ("message_stop", {"type": "message_stop"})]:
            self.wfile.write(("event: %s\ndata: %s\n\n" % (e, json.dumps(d))).encode()); self.wfile.flush()
        self.close_connection = True
s = http.server.ThreadingHTTPServer(("127.0.0.1", 0), H); open(PORTF, "w").write(str(s.server_address[1])); s.serve_forever()
PY
LOG="$ROOT/stub.log"; : > "$LOG"
timeout 900 python3 -I "$ROOT/tools/stub.py" "$ROOT/port" "$LOG" & SP=$!; trap 'kill $SP 2>/dev/null' EXIT
for _ in $(seq 1 50); do [ -s "$ROOT/port" ] && break; sleep 0.2; done
export OMMD_BASE_URL="http://127.0.0.1:$(cat "$ROOT/port")" OMMD_API_KEY="sa119-$(head -c12 /dev/urandom | od -An -tx1 | tr -d ' \n')" OMMD_MODEL=qa-stub-model

# ---- 假網路工具：任何呼叫都記錄（NFR-110-01）
NETLOG="$ROOT/netcall.log"; : > "$NETLOG"
for c in gh curl wget; do
  printf '#!/usr/bin/env bash\necho "%s $*" >> "%s"\nexit 1\n' "$c" "$NETLOG" > "$ROOT/bin/$c"; chmod +x "$ROOT/bin/$c"
done
export PATH="$ROOT/bin:$PATH"

# ---- git 輔助（身分固定為沙盒測試身分，不讀使用者設定）
gc()  { git -C "$1" -c user.name=qa -c user.email=qa@sandbox.invalid "${@:2}"; }
mkrepo() { # $1 名稱：建立 main 分支與 base 提交
  local d="$WS/$1"; mkdir -p "$d"; git -C "$d" init -q -b main
  printf 'base\n' > "$d/README.md"; printf 'package src\n' > "$d/src.go" 2>/dev/null || true
  gc "$d" add -A >/dev/null 2>&1; gc "$d" commit -qm base >/dev/null 2>&1; echo "$d"
}
put()  { local d=$1 f=$2; shift 2; mkdir -p "$d/$(dirname "$f")"; printf '%b' "$*" > "$d/$f"; }  # 寫檔（支援 \n 等跳脫）
commit() { gc "$1" add -A >/dev/null 2>&1; gc "$1" commit -qm "$2" >/dev/null 2>&1; }
runrev() { # $1 目錄、$2 輸出檔、$3 debug 檔（可空）
  local d=$1 o=$2 dl=${3:-} dbg=()
  [ -n "$dl" ] && dbg=(--debug-file "$dl")
  (cd "$d" && timeout 170 "$BIN" "${dbg[@]}" -p "/code-review" </dev/null >"$o" 2>&1); echo "$?" > "$o.rc"
}
chk()   { local n=$1 desc=$2; shift 2; if "$@"; then ok "$n" "$desc"; else ng "$n" "$desc"; fi; }
nogrep() { ! grep -qiF -- "$1" "$2"; }
showfail() { echo "  ↳ 輸出摘要（$1，前 20 行）："; head -20 "$1" | sed 's/^/    /'; }

# ============ 情境 A：根目錄 REVIEW.md（FR-110-01、AC-110-01、FR-110-08 無 target、FR-110-07 來源標示）
A=$(mkrepo ra)
put "$A" REVIEW.md 'RULE_NO_TODO 禁止新增 TODO\n'; commit "$A" "root rule on default branch"
git -C "$A" checkout -qb feat
put "$A" src/main.go 'package main\n// TODO fix later\n'
put "$A" REVIEW.md 'RULE_GONE 工作樹版本不得生效\n'   # 變更本身改寫根目錄規則檔：預設分支版本仍須生效（FR-110-01）
commit "$A" "feat: add TODO and alter root rule in worktree"
: > "$NETLOG"
runrev "$A" "$ROOT/outA.txt" "$ROOT/dbgA.txt"; OA="$ROOT/outA.txt"
chk 1 "根目錄 REVIEW.md（預設分支版本）套用於無 target 審查，findings 指出 TODO 違規" grep -qF "RULE_NO_TODO violated: src/main.go" "$OA"
chk 2 "變更改寫根目錄 REVIEW.md 後，工作樹版本（RULE_GONE）不生效，預設分支版本仍生效（FR-110-01）" bash -c "! grep -qF 'RULE_GONE' '$OA' && grep -qF 'RULE_NO_TODO violated' '$OA'"
chk 3 "無 target 時依同規則解析並列出來源（root, default branch main）（FR-110-07、FR-110-08）" grep -qF "REVIEW.md (root, default branch main) — applied" "$OA"
chk 4 "exit 0，審查正常完成" bash -c "[ \"\$(cat '$OA.rc')\" = 0 ]"
[ "$(cat "$OA.rc")" = 0 ] || showfail "$OA"

# ============ 情境 B：子資料夾 REVIEW.md 只套用於其下變更（FR-110-02、AC-110-02、FR-110-07、AC-110-06 debug log）
B=$(mkrepo rb)
put "$B" pkg/a/REVIEW.md 'RULE_DOC 函式需有 doc comment\n'; commit "$B" "folder rule"
git -C "$B" checkout -qb feat
put "$B" pkg/a/x.go 'package a\nfunc X() {}\n'
put "$B" pkg/b/y.go 'package b\nfunc Y() {}\n'
commit "$B" "feat: funcs in a and b"
runrev "$B" "$ROOT/outB.txt" "$ROOT/dbgB.txt"; OB="$ROOT/outB.txt"
chk 5 "pkg/a/x.go 觸發 pkg/a/REVIEW.md 規則（RULE_DOC）" grep -qF "RULE_DOC violated: pkg/a/x.go" "$OB"
chk 6 "pkg/b/y.go 不觸發 pkg/a/REVIEW.md 規則（AC-110-02）" nogrep "RULE_DOC violated: pkg/b/y.go" "$OB"
chk 7 "資料夾規則來源標示含路徑與 folder（FR-110-07）" grep -qF "pkg/a/REVIEW.md (folder) — applied" "$OB"
NB=$(wc -c < "$B/pkg/a/REVIEW.md")
chk 8 "debug log 記錄路徑、大小($NB bytes)、適用檔案數 1 與套用狀態（AC-110-06、NFR-110-03）" grep -qF "pkg/a/REVIEW.md source=folder bytes=$NB files=1 status=Applied" "$ROOT/dbgB.txt"

# ============ 情境 C：路徑含括號與方括號（FR-110-03、AC-110-03）
C=$(mkrepo rc)
put "$C" 'pkg/(legacy)/[v1]/REVIEW.md' 'RULE_DOC 函式需有 doc comment\n'; commit "$C" "bracket folder rule"
git -C "$C" checkout -qb feat
put "$C" 'pkg/(legacy)/[v1]/z.go' 'package v1\nfunc Z() {}\n'
commit "$C" "feat: func in bracket folder"
runrev "$C" "$ROOT/outC.txt" ""; OC="$ROOT/outC.txt"
chk 9 "括號／方括號資料夾內的 REVIEW.md 被發現並套用於 z.go（AC-110-03）" grep -qF 'RULE_DOC violated: pkg/(legacy)/[v1]/z.go' "$OC"
chk 10 "括號資料夾規則列為 applied（FR-110-03）" grep -qF 'pkg/(legacy)/[v1]/REVIEW.md (folder) — applied' "$OC"

# ============ 情境 D：REVIEW.md 超過 150,000 bytes（FR-110-04、AC-110-04）
D=$(mkrepo rd)
{ printf 'RULE_NO_TODO 禁止新增 TODO\n'; head -c 160000 /dev/zero | tr '\0' 'x'; printf '\n'; } > "$D/REVIEW.md"; commit "$D" "oversized root rule"
git -C "$D" checkout -qb feat
put "$D" src/main.go 'package main\n// TODO big\n'
commit "$D" "feat: todo under oversized rule"
runrev "$D" "$ROOT/outD.txt" ""; OD="$ROOT/outD.txt"
chk 11 "超限時輸出明確標示 partially applied 與 truncated after 150000 bytes（AC-110-04）" grep -qF "partially applied" "$OD"
chk 12 "超限規則不宣稱完整套用（無 'applied' 無修飾的根目錄列）（AC-110-04）" nogrep "REVIEW.md (root, default branch main) — applied" "$OD"

# ============ 情境 E：REVIEW.md 只在未被變更的資料夾（FR-110-06、AC-110-05、FR-110-08）
E=$(mkrepo re)
put "$E" pkg/a/REVIEW.md 'RULE_DOC 函式需有 doc comment\n'; commit "$E" "untouched folder rule"
git -C "$E" checkout -qb feat
put "$E" docs/notes.txt 'hello\n'
commit "$E" "feat: docs only"
runrev "$E" "$ROOT/outE.txt" "$ROOT/dbgE.txt"; OE="$ROOT/outE.txt"
chk 13 "未觸及含 REVIEW.md 的資料夾時，輸出不出現「REVIEW.md wasn't followed」（AC-110-05、FR-110-06）" nogrep "wasn't followed" "$OE"
chk 14 "列出不適用的規則檔（pkg/a/REVIEW.md）並明確說明不適用（AC-110-05、FR-110-08）" grep -qF "Not applicable to this change: pkg/a/REVIEW.md" "$OE"
chk 15 "不適用規則不被套用（無 RULE_DOC 違規）" nogrep "RULE_DOC violated" "$OE"
chk 16 "debug log 記錄不適用規則檔 files=0 status=NotApplicable（AC-110-06）" grep -qF "pkg/a/REVIEW.md files=0 status=NotApplicable" "$ROOT/dbgE.txt"

# ============ 情境 F：大型 repo 合計超過上限（FR-110-05）
F=$(mkrepo rf)
for d in pkg/a1 pkg/a2 pkg/a3; do
  mkdir -p "$F/$d"; { printf 'RULE_DOC 函式需有 doc comment\n'; head -c 140000 /dev/zero | tr '\0' 'x'; printf '\n'; } > "$F/$d/REVIEW.md"
done
commit "$F" "three large folder rules"
git -C "$F" checkout -qb feat
for d in pkg/a1 pkg/a2 pkg/a3; do put "$F" "$d/f.go" 'package p\nfunc F() {}\n'; done
commit "$F" "feat: funcs in three large folders"
runrev "$F" "$ROOT/outF.txt" ""; OF="$ROOT/outF.txt"
chk 17 "超過合計上限的資料夾規則逐項列為未套用並附原因（FR-110-05）" grep -qF "pkg/a3/REVIEW.md (folder) — not applied: REVIEW.md files exceed" "$OF"
chk 18 "未超限的資料夾規則仍套用（pkg/a1 違規可見，不整體略過）（FR-110-05）" grep -qF "RULE_DOC violated: pkg/a1/f.go" "$OF"

# ============ 情境 G：單一 REVIEW.md 讀取失敗不中止審查（NFR-110-02）
G=$(mkrepo rg)
mkdir -p "$G/pkg/a"; printf '\xff\xfe RULE_DOC bad\n' > "$G/pkg/a/REVIEW.md"; commit "$G" "invalid utf8 rule"
git -C "$G" checkout -qb feat
put "$G" pkg/a/x.go 'package a\nfunc X() {}\n'
commit "$G" "feat: func"
runrev "$G" "$ROOT/outG.txt" "$ROOT/dbgG.txt"; OG="$ROOT/outG.txt"
chk 19 "讀取失敗的 REVIEW.md 明確列為未套用並附原因，審查仍完成（NFR-110-02）" grep -qF "not applied: cannot read: not valid UTF-8" "$OG"
chk 20 "讀取失敗原因寫入 debug log（NFR-110-02、NFR-110-03）" grep -qF "cannot read: not valid UTF-8" "$ROOT/dbgG.txt"
chk 21 "讀取失敗不中止審查：exit 0 且輸出含審查標題" bash -c "[ \"\$(cat '$OG.rc')\" = 0 ] && grep -qF 'Code review' '$OG'"

# ============ 情境 H：無 REVIEW.md 的 repo 行為不變（NFR-110-04）
H=$(mkrepo rh)
git -C "$H" checkout -qb feat
put "$H" src/x.go 'package src\nfunc X() {}\n'
commit "$H" "feat: plain change"
runrev "$H" "$ROOT/outH.txt" ""; OH="$ROOT/outH.txt"
chk 22 "無 REVIEW.md 的 repo 輸出不含 REVIEW.md 字樣（大小寫敏感；'Code review' 標題不算），exit 0（NFR-110-04）" bash -c "! grep -qF 'REVIEW' '$OH' && [ \"\$(cat '$OH.rc')\" = 0 ]"
# PM 裁決（2026-12-25）：情境 H（倉庫完全無任何 REVIEW.md）以 NFR-110-04 為準，輸出保持沉默，不印「無適用規則檔」。
# FR-110-08 範圍限縮為「存在 REVIEW.md 但本次變更均不適用」時的回報（由 FR-110-06／AC-110-05 規定）。
chk 23 "無 target 且 repo 無任何 REVIEW.md 時保持沉默，不印「無適用規則檔」，exit 0、有審查結果（NFR-110-04，PM 裁決）" bash -c "! grep -qiE 'No applicable REVIEW.md|無適用規則檔' '$OH' && [ \"\$(cat '$OH.rc')\" = 0 ] && grep -qF 'Code review found no issues' '$OH'"

# ============ 網路：NFR-110-01（情境 A、B 期間未呼叫 gh／curl／wget）
chk 24 "REVIEW.md 探索期間（全部情境）未呼叫 gh／curl／wget（NFR-110-01）" bash -c "[ ! -s '$NETLOG' ]"
[ -s "$NETLOG" ] && { echo "  ↳ 網路工具呼叫："; sed 's/^/    /' "$NETLOG" | head -10; }

[ "$fail" = 0 ] || { echo "--- 失敗：摘要（stub 請求數 $(wc -l < "$LOG")）"; }
exit $fail
