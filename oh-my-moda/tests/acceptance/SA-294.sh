#!/usr/bin/env bash
# 驗收腳本 SA-294（REQ：/home/ubuntu/Workspace/oh-my-moda/oh-my-moda/docs/requirements/sa/REQ-276-code-review-command.md）。用法：bash <本檔> <沙盒路徑> <執行檔名，例 ommd>
# 做法：127.0.0.1 stub（隨機假金鑰）扮演審查 subagent——只依 prompt 內 <diff> 的實際內容回 findings：
#   新增行含 QA_BUG_<名> → 無標籤 finding；新增行含 QA_NIT_<名> → Nit；context 行含 QA_PRE_<名> → Pre-existing；
#   findings 全在 src/a/ 時另加一筆 src/b/decoy.rs 的 QA_DECOY（測路徑過濾）；驗證輪回全部編號。
#   因此輸出中出現哪些 QA_* 標記＝ommd 實際把哪些變更送審（AC-276-02／03／05）。
#   假 gh 放 PATH 前面，記錄每次呼叫參數（AC-276-04／08）。互動以 python PTY（160x40、回 CPR）驅動，ommd 一律包 timeout。
. "$(dirname "${BASH_SOURCE[0]}")/ommd_tmp.bash"   # ommd 的暫存目錄放在本次沙盒，結束時刪除
set -u; SB=${1:?沙盒}; BIN=${2:-ommd}; cd "$SB" || exit 2; fail=0
ok()   { echo "PASS $1 $2"; }
ng()   { echo "FAIL $1 $2"; fail=1; }
skip() { echo "SKIP $1 $2"; }
info() { echo "INFO $1 $2"; }
command -v jq >/dev/null && command -v git >/dev/null || { echo "需要 jq、git"; exit 2; }
for v in $(env | sed -n 's/^\(\(OMMD\|MODA\|ANTHROPIC\|CLAUDE_CODE\)_[A-Za-z0-9_]*\)=.*/\1/p'); do unset "$v"; done
export OMMD_TRUST_WORKSPACE=1   # D-114：視同已信任測試資料夾，不出現信任對話框；沒有 D-114 的版本會忽略
export HOME="$SB/SA-294-home"; mkdir -p "$HOME"
ROOT="$SB/acc-sa294-$(date +%H%M%S)-$$"; mkdir -p "$ROOT/tools" "$ROOT/bin" || exit 2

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
def diff_findings(diff):
    res, cur, ln = [], None, 0
    for l in diff.split("\n"):
        if l.startswith("+++ "): cur = l[4:].strip(); cur = cur[2:] if cur.startswith("b/") else cur; continue
        if l.startswith("--- ") or l.startswith("diff --git"): continue
        m = re.match(r"@@ -\d+(?:,\d+)? \+(\d+)(?:,\d+)? @@", l)
        if m: ln = int(m.group(1)); continue
        if cur is None or not l: continue
        if l[0] == "+":
            for mk in re.findall(r"QA_(?:BUG|NIT)_\w+", l):
                res.append({"file": cur, "line": ln, "summary": mk + " defect", "suggestion": "remove " + mk, "tags": ["Nit"] if mk.startswith("QA_NIT") else []})
            ln += 1
        elif l[0] == " ":
            for mk in re.findall(r"QA_PRE_\w+", l):
                res.append({"file": cur, "line": ln, "summary": mk + " defect", "suggestion": "remove " + mk, "tags": ["Pre-existing"]})
            ln += 1
    return res
def answer(t):
    if "You are verifying code review findings" in t:
        body = t.split("<findings>", 1)[-1].split("</findings>", 1)[0]
        nums = [int(x) for x in re.findall(r"(?m)^(\d+)\. ", body)]
        return "verify", "", json.dumps(nums), len(nums)
    if "You are a code review subagent" in t:
        if "correctness bugs introduced" in t: who = "correctness"
        elif "security bugs" in t: who = "security"
        elif "repository conventions" in t: who = "conventions"
        elif "missing tests" in t: who = "regression"
        else: who = "claude-md"
        diff = t.split("<diff>", 1)[-1].rsplit("</diff>", 1)[0]
        f = diff_findings(diff) if who == "correctness" else []
        if f and all(x["file"].startswith("src/a/") for x in f):
            f.append({"file": "src/b/decoy.rs", "line": 1, "summary": "QA_DECOY outside path", "suggestion": "n/a", "tags": []})
        return "review", who, json.dumps(f), len(f)
    if "permission classifier" in t: return "classifier", "", "allow", 0
    return "other", "", "STUB-CHAT", 0
class H(http.server.BaseHTTPRequestHandler):
    def log_message(self, *a): pass
    def _json(self, obj):
        b = json.dumps(obj).encode()
        self.send_response(200); self.send_header("content-type", "application/json")
        self.send_header("content-length", str(len(b))); self.end_headers(); self.wfile.write(b)
    def do_GET(self): self._json({"data": [{"id": "qa-stub-model", "object": "model", "type": "model", "display_name": "qa-stub-model"}], "has_more": False, "object": "list"})
    def do_POST(self):
        req = json.loads(self.rfile.read(int(self.headers.get("content-length") or 0)) or b"{}")
        t = texts(req); kind, who, text, n = answer(t)
        with open(LOG, "a") as fh:
            fh.write(json.dumps({"path": self.path, "stream": bool(req.get("stream")), "kind": kind, "reviewer": who, "n": n,
                                 "diff_files": re.findall(r"(?m)^\+\+\+ b/(\S+)", t)}) + "\n")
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

# ---- PTY 驅動（同 SA-203.sh）：STEPS JSON（send／wait regex／sleep／mark），160x40，回應 CPR
cat > "$ROOT/tools/pty.py" <<'PY'
import fcntl, json, os, pty, re, select, struct, subprocess, sys, termios, time
tmo, argv = sys.argv[1], sys.argv[2:]
m, s = pty.openpty()
fcntl.ioctl(s, termios.TIOCSWINSZ, struct.pack("HHHH", 40, 160, 0, 0))
env = dict(os.environ, TERM="xterm-256color", COLUMNS="160", LINES="40")
p = subprocess.Popen(["timeout", tmo] + argv, stdin=s, stdout=s, stderr=s, close_fds=True, env=env, start_new_session=True)
os.close(s); fcntl.fcntl(m, fcntl.F_SETFL, os.O_NONBLOCK)
out = bytearray(); CAP = 1 << 20
def pump(dt):
    end = time.time() + dt
    while time.time() < end and len(out) < CAP:
        r, _, _ = select.select([m], [], [], 0.1)
        if r:
            try: d = os.read(m, 65536)
            except OSError: return False
            if not d: return False
            out.extend(d)
            if b"\x1b[6n" in d: os.write(m, b"\x1b[1;1R")
        if p.poll() is not None: return False
    return True
def clean(b): return re.sub(r"\x1b\[[0-9;?]*[A-Za-z]|\x1b\][^\x07]*\x07|\x1b[()][A-Z0-9]|\x1b[=>78]", "", b.decode("utf-8", "replace"))
for st in json.loads(os.environ["STEPS"]):
    if "send" in st: os.write(m, st["send"].encode()); out.extend(("\n<<SEND %r>>\n" % st["send"]).encode())
    elif "sleep" in st: pump(st["sleep"])
    elif "mark" in st: out.extend(("\n<<MARK %s>>\n" % st["mark"]).encode())
    elif "wait" in st:
        start = len(out); end = time.time() + st.get("t", 10); hit = False
        while time.time() < end:
            if not pump(0.3): break
            if re.search(st["wait"], clean(bytes(out[start:]))): hit = True; break
        out.extend(("\n<<WAIT %r %s>>\n" % (st["wait"], "HIT" if hit else "MISS")).encode())
pump(1)
try: os.killpg(p.pid, 15); p.wait(timeout=5)
except Exception:
    try: os.killpg(p.pid, 9)
    except Exception: pass
sys.stdout.write(clean(bytes(out[:CAP]))); print("\n<<RC %s>>" % p.returncode)
PY

# ---- 假 gh：記錄參數；pr diff 9999 失敗、pr diff 42 回固定 diff、pr view 回 head sha、api 回 {}
GHLOG="$ROOT/gh.log"; : > "$GHLOG"
cat > "$ROOT/prdiff.txt" <<'EOF'
diff --git a/src/p/pr.rs b/src/p/pr.rs
new file mode 100644
index 0000000..1111111
--- /dev/null
+++ b/src/p/pr.rs
@@ -0,0 +1,4 @@
+fn pr() {
+    let a = 1 / 0; // QA_BUG_PRA
+    let v: Vec<i32> = vec![]; let _ = v[3]; // QA_BUG_PRB
+}
EOF
cat > "$ROOT/bin/gh" <<EOF
#!/usr/bin/env bash
{ printf 'GH'; for a in "\$@"; do printf ' %q' "\$a"; done; printf '\n'; } >> "$GHLOG"
case "\$1 \$2 \$3" in
  "pr diff 9999") echo "GraphQL: Could not resolve to a PullRequest with the number of 9999. (repository.pullRequest)" >&2; exit 1 ;;
  "pr diff 42") cat "$ROOT/prdiff.txt" ;;
  "pr view 42") echo "0123456789abcdef0123456789abcdef01234567" ;;
  api*) echo '{}' ;;
  *) echo "fake gh: unsupported: \$*" >&2; exit 1 ;;
esac
EOF
chmod +x "$ROOT/bin/gh"
cp "$ROOT/bin/gh" "$ROOT/bin/glab"; sed -i 's/^{ printf .GH./{ printf "GLAB"/' "$ROOT/bin/glab"

# ---- 測試 repo：main（含 QA_PRE_OLD）→ feat（commit1 src/a 一個 bug、commit2 src/b 一個 bug）＋未提交 bug；minor、clean 兩分支
R="$ROOT/repo"; mkdir -p "$R"
G() { git -C "$R" -c user.name=qa -c user.email=qa@sandbox.invalid "$@" >/dev/null 2>&1; }
G init -q -b main; mkdir -p "$R/src/c"
printf '# qa\n' > "$R/README.md"
printf 'fn pre() {\n    let x = 1; // QA_PRE_OLD\n    let y = 2;\n    let _ = x + y;\n}\n' > "$R/src/c/pre.rs"
G add -A; G commit -qm base; G update-ref refs/remotes/origin/main main
G checkout -qb minor
printf 'fn pre() {\n    let x = 1; // QA_PRE_OLD\n    let y = 2; // QA_NIT_STYLE\n    let _ = x + y;\n    let _z = y / 0; // QA_BUG_MINOR\n}\n' > "$R/src/c/pre.rs"
G commit -qam 'minor: nit + bug next to pre-existing'
G checkout -q main; G checkout -qb clean; mkdir -p "$R/docs"; printf 'hello\n' > "$R/docs/notes.txt"; G add -A; G commit -qm 'clean change'
G checkout -q main; G checkout -qb feat; mkdir -p "$R/src/a" "$R/src/b"
printf 'fn one() -> i32 {\n    let d = 0;\n    10 / d // QA_BUG_ONE\n}\n' > "$R/src/a/one.rs"; G add -A; G commit -qm 'c1: one'
printf 'fn two() {\n    unsafe { *(0 as *mut i32) = 1; } // QA_BUG_TWO\n}\n' > "$R/src/b/two.rs"; G add -A; G commit -qm 'c2: two'
printf 'fn unc() { panic!("x") } // QA_BUG_UNC\n' >> "$R/src/a/one.rs"
info 0 "repo: $(git -C "$R" log --oneline --all | wc -l) commits；分支 $(git -C "$R" branch --format='%(refname:short)' | paste -sd,)；未提交：$(git -C "$R" status --porcelain | paste -sd,)"

# ---- 起 stub
LOG="$ROOT/stub.log"; : > "$LOG"
timeout 280 python3 -I "$ROOT/tools/stub.py" "$ROOT/port" "$LOG" & SP=$!; trap 'kill $SP 2>/dev/null' EXIT
for _ in $(seq 1 30); do [ -s "$ROOT/port" ] && break; sleep 0.2; done
export OMMD_BASE_URL="http://127.0.0.1:$(cat "$ROOT/port")" OMMD_API_KEY="sa294-$(head -c12 /dev/urandom | od -An -tx1 | tr -d ' \n')" OMMD_MODEL=qa-stub-model
export PATH="$ROOT/bin:$PATH"
info 0 "$(timeout 20 "$BIN" --version </dev/null 2>&1 | head -200 | head -1)；gh→$(command -v gh)"

# STEPS 組裝：cmd <mark> <指令> <等待 regex>
STEPS='[{"wait":"[>❯] ","t":25},{"sleep":2}'
cmd() { STEPS+=",$(jq -nc --arg m "$1" '{mark:$m}'),$(jq -nc --arg s "$2" '{send:$s}'),{\"sleep\":0.6},{\"send\":\"\\r\"},$(jq -nc --arg w "$3" '{wait:$w,t:40}'),{\"sleep\":1.5}"; }
endsteps() { STEPS+=',{"mark":"END"},{"send":"/exit"},{"sleep":0.5},{"send":"\r"},{"sleep":2}]'; }
pty() { (cd "$R" && STEPS="$STEPS" timeout 200 python3 -I "$ROOT/tools/pty.py" 180 "$BIN" | head -c 1000000 > "$1"); }
seg() { sed -n "/<<MARK $2>>/,/<<MARK /p" "$1"; }   # 某 mark 到下一個 mark
DONE='Code review|found no issues|Ultrareview|Unknown|rror|cannot read|posted'

# ---- 會話 S1（同一個 ommd 行程，依序）
cmd A01a "/code-review" "$DONE"                                   # 首次、無 level、無 target
cmd A01b "/review" "$DONE"
cmd A03  "/code-review origin/main...HEAD plus uncommitted changes" "$DONE"
cmd A05  "/code-review src/a/" "$DONE"
cmd A06c "/code-review clean" "$DONE"
cmd A07a "/code-review medium minor" "$DONE"
cmd A07b "/code-review medium minor --include-nits" "$DONE"
cmd A12  "/code-review max minor" "$DONE"
cmd A08  "/code-review medium --comment 42" "$DONE"
cmd A09  "/code-review --fixx" "$DONE"
cmd A10a "/code-review high" "$DONE"
cmd A10b "/code-review" "$DONE"
cmd A11  "/code-review ultra" "$DONE"
endsteps
S1="$ROOT/s1.txt"; pty "$S1"
L1=$(wc -l < "$LOG")
info 0 "S1 畫面 $(wc -c < "$S1") bytes；WAIT MISS $(grep -c 'MISS>>' "$S1") 次；stub 請求 $L1 筆（$(jq -r '.kind+":"+.reviewer' "$LOG" | sort | uniq -c | tr -s ' ' | paste -sd,)）"
show() { echo "  ---- $1"; seg "$S1" "$1" | grep -vE '^\s*$|<<(SEND|WAIT|MARK)' | grep -E 'Code review|QA_|Suggested|hidden|Unknown|rror|cannot|posted|Ultrareview|Valid|\[' | sed 's/^ *//' | head -14; }

# AC-276-01：/code-review 與 /review 都不出現 Unknown command，並開始審查
for k in A01a A01b; do show $k; done
S=$(seg "$S1" A01a; seg "$S1" A01b)
RV=$(jq -r 'select(.kind=="review")' "$LOG" | jq -s 'length')
if ! grep -q 'Unknown command' <<<"$S" && [ "$(seg "$S1" A01a | grep -c 'Code review (medium effort)')" -ge 1 ] && [ "$(seg "$S1" A01b | grep -c 'Code review (')" -ge 1 ]; then
  ok 1 "/code-review 與 /review 皆無 Unknown command，皆輸出審查標頭（stub 共收 $RV 筆審查 subagent 請求）"
else ng 1 "/code-review 或 /review 未開始審查（Unknown command=$(grep -c 'Unknown command' <<<"$S")）"; fi

# AC-276-02：無 target → 2 個已提交 bug，不含未提交者
S=$(seg "$S1" A01a)
if grep -q 'QA_BUG_ONE' <<<"$S" && grep -q 'QA_BUG_TWO' <<<"$S" && ! grep -q 'QA_BUG_UNC' <<<"$S"; then
  ok 2 "無 target：含 QA_BUG_ONE（c1）、QA_BUG_TWO（c2），不含未提交 QA_BUG_UNC；標頭：$(grep -m1 -o 'Code review (.*' <<<"$S" | cut -c1-110)"
else ng 2 "無 target：ONE=$(grep -c QA_BUG_ONE <<<"$S") TWO=$(grep -c QA_BUG_TWO <<<"$S") UNC=$(grep -c QA_BUG_UNC <<<"$S")"; fi

# AC-276-03：origin/main...HEAD plus uncommitted changes → 3 個 bug
show A03; S=$(seg "$S1" A03)
if grep -q 'QA_BUG_ONE' <<<"$S" && grep -q 'QA_BUG_TWO' <<<"$S" && grep -q 'QA_BUG_UNC' <<<"$S"; then ok 3 "plus uncommitted changes：ONE、TWO、UNC 三個都回報"
else ng 3 "plus uncommitted：ONE=$(grep -c QA_BUG_ONE <<<"$S") TWO=$(grep -c QA_BUG_TWO <<<"$S") UNC=$(grep -c QA_BUG_UNC <<<"$S")"; fi

# AC-276-05：路徑 src/a/ → 只回報 src/a/ 內（stub 另塞 src/b/decoy.rs 一筆，須被濾掉）
show A05; S=$(seg "$S1" A05)
if grep -q 'src/a/one.rs:3' <<<"$S" && ! grep -qE 'QA_DECOY|QA_BUG_TWO|src/b/' <<<"$S"; then ok 5 "src/a/：只列 src/a/one.rs:3 QA_BUG_ONE；stub 塞入的 src/b/decoy.rs 被濾除、未含 src/b/two.rs"
else ng 5 "src/a/：one=$(grep -c 'src/a/one.rs' <<<"$S") decoy=$(grep -c QA_DECOY <<<"$S") src/b=$(grep -c 'src/b/' <<<"$S")"; fi

# AC-276-06：無問題 → Code review found no issues.；有問題 → 編號清單、檔案:行號、建議修法
show A06c; S=$(seg "$S1" A06c); SA=$(seg "$S1" A01a)
CL=$(jq -r 'select(.kind=="review" and (.diff_files|index("docs/notes.txt")))|.n' "$LOG" | head -1)
if grep -q 'Code review found no issues\.' <<<"$S" && grep -qE '^ *1\. src/a/one\.rs:3 — QA_BUG_ONE' <<<"$SA" && grep -qE '^ *2\. src/b/two\.rs:2 — QA_BUG_TWO' <<<"$SA" && grep -q 'Suggested fix: remove QA_BUG_ONE' <<<"$SA"; then
  ok 6 "clean 分支（stub 確有收到 docs/notes.txt 的 diff，回 ${CL:-?} 筆）→ Code review found no issues.；有問題時「1. src/a/one.rs:3 — …」「2. src/b/two.rs:2 — …」各附 Suggested fix"
else ng 6 "no-issues=$(grep -c 'found no issues' <<<"$S")；編號清單/行號/建議修法不符"; fi

# AC-276-07：medium 預設隱藏 Nit；--include-nits 顯示並帶 Nit 標籤
show A07a; show A07b; S=$(seg "$S1" A07a); S2=$(seg "$S1" A07b)
if grep -q 'QA_BUG_MINOR' <<<"$S" && ! grep -q 'QA_NIT_STYLE' <<<"$S" && grep -q 'QA_NIT_STYLE.*\[Nit\]' <<<"$S2"; then
  ok 7 "medium：QA_NIT_STYLE 預設隱藏（$(grep -o '([0-9]* minor finding(s) hidden' <<<"$S" | head -1)…）；--include-nits 後顯示「$(grep -m1 -o 'src/c/pre.rs:[0-9]* — QA_NIT_STYLE[^S]*' <<<"$S2" | sed 's/ *$//')」"
else ng 7 "medium 預設 NIT=$(grep -c QA_NIT_STYLE <<<"$S")；--include-nits NIT+[Nit]=$(grep -c 'QA_NIT_STYLE.*\[Nit\]' <<<"$S2")"; fi

# AC-276-12：max 不加旗標 → Nit 與 Pre-existing 都顯示並帶標籤
show A12; S=$(seg "$S1" A12)
if grep -q 'QA_NIT_STYLE.*\[Nit\]' <<<"$S" && grep -q 'QA_PRE_OLD.*\[Pre-existing\]' <<<"$S" && grep -q 'Code review (max effort)' <<<"$S"; then ok 12 "max：QA_NIT_STYLE [Nit]、QA_PRE_OLD [Pre-existing] 皆顯示（medium 時兩者皆隱藏：PRE=$(seg "$S1" A07a | grep -c QA_PRE_OLD)）"
else ng 12 "max：Nit=$(grep -c 'QA_NIT_STYLE.*\[Nit\]' <<<"$S") Pre=$(grep -c 'QA_PRE_OLD.*\[Pre-existing\]' <<<"$S")"; fi

# AC-276-08：--comment 42 → 每個 finding 一則 inline comment，檔案與行號正確
show A08; S=$(seg "$S1" A08)
API=$(grep '^GH api' "$GHLOG"); NAPI=$(grep -c '^GH api' "$GHLOG")
echo "  gh 呼叫：$(cut -c1-60 "$GHLOG" | paste -sd'｜')"
if [ "$NAPI" = 2 ] && grep -q 'path=src/p/pr.rs.*line=2' <<<"$API" && grep -q 'path=src/p/pr.rs.*line=3' <<<"$API" && grep -q 'pulls/42/comments' <<<"$API" && grep -q 'commit_id=0123456789abcdef' <<<"$API" && grep -q 'posted 2 comment(s) to 42' <<<"$S"; then
  ok 8 "--comment 42：2 個 finding 各一則 gh api POST …/pulls/42/comments（path=src/p/pr.rs line=2、line=3，commit_id=PR head），輸出 posted 2 comment(s) to 42"
else ng 8 "--comment：gh api 次數=$NAPI；$(grep -o 'path=[^ ]* .*line=[0-9]*' <<<"$API" | cut -c1-80 | paste -sd'｜')"; fi

# AC-276-09：--fixx → 點名 --fixx 並列出有效旗標
show A09; S=$(seg "$S1" A09)
if grep -q 'Unknown flag `--fixx`' <<<"$S" && grep -q 'Valid flags: --comment, --fix, --include-nits, --include-pre-existing, --max-findings' <<<"$S"; then ok 9 "$(grep -m1 -o 'Unknown flag `--fixx`.*' <<<"$S" | cut -c1-150)"
else ng 9 "--fixx 未點名或未列有效旗標"; fi

# AC-276-10：/code-review high 後 /code-review 沿用 high
show A10a; show A10b
if grep -q 'Code review (high effort)' <<<"$(seg "$S1" A10a)" && grep -q 'Code review (high effort)' <<<"$(seg "$S1" A10b)"; then ok 10 "第二次 /code-review 標頭為 Code review (high effort)（前一次 max→high 明給，第二次未給 level）"
else ng 10 "第二次未沿用 high：$(seg "$S1" A10b | grep -o 'Code review ([a-z]* effort)' | head -1)"; fi

# AC-276-11：/code-review ultra → REQ-060 已實作（ommd ultrareview）→ 啟動本機多代理審查（非一般審查、非雲端）
show A11; S=$(seg "$S1" A11)
UR=$(jq -r 'select(.kind=="review")|.reviewer' "$LOG" | sort -u | paste -sd,)
if grep -q 'Ultrareview (4 review agents + 1 verification agent)' <<<"$S" && grep -q 'conventions' <<<"$UR" && grep -q 'regression' <<<"$UR"; then
  ok 11 "ultra → 「$(grep -m1 -o 'Ultrareview ([^)]*)' <<<"$S")」，stub 收到 conventions／tests-regression 代理請求（審查代理種類：$UR）"
elif grep -q 'ultrareview 尚未支援' <<<"$S"; then ok 11 "ultra → 「ultrareview 尚未支援」"
else ng 11 "ultra 輸出：$(grep -vE '^\s*$|<<' <<<"$S" | tail -3 | paste -sd'｜' | cut -c1-200)"; fi

# ---- 會話 S2（新行程）：AC-276-04 PR 9999 讀取失敗 → 明確錯誤、不審查 checked-out 分支（stub 零審查請求）
STEPS='[{"wait":"[>❯] ","t":25},{"sleep":2}'; cmd A04 "/code-review 9999" "$DONE"; endsteps
S2F="$ROOT/s2.txt"; pty "$S2F"
show() { echo "  ---- $1"; seg "$S2F" "$1" | grep -vE '^\s*$|<<(SEND|WAIT|MARK)' | grep -E 'Code review|QA_|rror|cannot|9999' | sed 's/^ *//' | head -6; }
show A04; S=$(seg "$S2F" A04); NEW=$(tail -n +$((L1 + 1)) "$LOG")
# 只計審查相關請求（審查代理、驗證輪）；背景完成通知等一般對話（kind=other）不是審查，另外列出
D=$(jq -s 'map(select(.kind == "review" or .kind == "verify")) | length' <<<"$NEW"); KINDS=$(jq -r .kind <<<"$NEW" | sort | uniq -c | tr -s ' ' | paste -sd,)
if grep -q 'cannot read 9999' <<<"$S" && grep -q 'the checked-out branch was not reviewed' <<<"$S" && [ "$D" = 0 ] && ! grep -q 'QA_BUG' <<<"$S"; then
  ok 4 "假 gh 回 exit 1 → 明確錯誤（cannot read 9999 … the checked-out branch was not reviewed），stub 新增審查請求 $D 筆（全部新增請求：${KINDS:-無}）、無 findings"
else ng 4 "PR 9999：錯誤訊息=$(grep -c 'cannot read 9999' <<<"$S")、stub 新增審查請求=$D（全部新增請求：${KINDS:-無}）、QA_BUG=$(grep -c QA_BUG <<<"$S")"; fi

info x "stub 請求端點：$(jq -r '.path+" stream="+(.stream|tostring)' "$LOG" | sort | uniq -c | tr -s ' ' | paste -sd,)"
exit $fail
