#!/usr/bin/env bash
# 驗收腳本 SA-321（REQ-298 階段 B：FR-298-07、AC-298-30～33；REQ：docs/requirements/sa/REQ-298-file-path-permission-rules.md）。
# 用法：bash <本檔> <沙盒路徑> [執行檔名，預設 ommd]
# 全部用 127.0.0.1 stub 驅動（不連真實模型）：stub 依情境 steps 逐輪回 tool_use（非 streaming JSON，參考 single.py），ommd 對符號連結的要求路徑與解析後實際路徑判定 deny／allow；
# 以 tool_result（is_error、訊息含規則原文）與檔案實際狀態判定拒絕與否。
# 隔離 HOME（沙盒內 SA-321-home），不讀不印任何金鑰，不改 ~/.claude* / ~/.moda* / ~/.ommd*。
# 最後一行必須是：QA 實測：PASS（待 PM 判定） 或 QA 實測：FAIL（待 PM 判定）。
. "$(dirname "${BASH_SOURCE[0]}")/ommd_tmp.bash"
set -u; SB=${1:?沙盒}; BIN=${2:-ommd}; cd "$SB" || exit 2
for v in $(env | sed -n 's/^\(\(OMMD\|OMD\|MODA\|ANTHROPIC\|CLAUDE_CODE\)_[A-Za-z0-9_]*\)=.*/\1/p'); do unset "$v"; done
VER=$(timeout 60 "$BIN" --version </dev/null 2>&1 | head -1); echo "受測執行檔：$(command -v "$BIN")；$VER"
ok()   { echo "PASS $1 $2"; }
ng()   { echo "FAIL $1 $2"; fail=1; }
command -v jq >/dev/null || { echo "需要 jq"; exit 2; }
command -v python3 >/dev/null || { echo "需要 python3"; exit 2; }

ROOT=$(mktemp -d "$SB/acc-sa321-XXXXXX") || exit 2
trap 'rm -rf -- "$ROOT"' EXIT
export HOME="$SB/SA-321-home"; mkdir -p "$HOME" || exit 2
export OMMD_API_KEY="sa321-$(head -c12 /dev/urandom | od -An -tx1 | tr -d ' \n')"
export OMMD_MODEL="sa321-model" NO_COLOR=1 OMMD_TRUST_WORKSPACE=1

cat > "$ROOT/drive.py" <<'PY'
import http.server, json, os, secrets, subprocess, sys, threading, time as _t, urllib.request

ROOT, BIN = sys.argv[1:3]
KEY = "sa321-" + secrets.token_hex(12)
SCEN, LOCK, FAIL = {}, threading.Lock(), [0]
REQ_LOG, CASE_RC = {}, {}

def flat(c):
    if isinstance(c, str): return c
    return "".join(x.get("text", "") if isinstance(x, dict) else str(x) for x in (c or []))

class H(http.server.BaseHTTPRequestHandler):
    def log_message(self, *a): pass
    def _json(self, code, obj):
        b = json.dumps(obj).encode()
        self.send_response(code); self.send_header("content-type", "application/json")
        self.send_header("content-length", str(len(b))); self.end_headers(); self.wfile.write(b)
    def do_GET(self):
        self._json(200, {"data": [{"id": "sa321-model", "type": "model", "display_name": "sa321-model"}], "has_more": False})
    def do_POST(self):
        raw = self.rfile.read(int(self.headers.get("Content-Length") or 0)) or b"{}"
        req = json.loads(raw)
        tag = self.path.split("/")[1] if len(self.path.split("/")) > 1 else "default"
        sc = SCEN.get(tag, {"steps": []})
        model = req.get("model", "sa321-model")
        msgs = req.get("messages") or []
        trs = [b for m in msgs if isinstance(m.get("content"), list)
               for b in m["content"] if isinstance(b, dict) and b.get("type") == "tool_result"]
        with LOCK:
            REQ_LOG.setdefault(tag, []).append([(bool(b.get("is_error")), flat(b.get("content"))) for b in trs])
        tools = [t.get("name", "").lower() for t in req.get("tools") or []]
        if b"permission classifier" in raw:
            ans = "deny"
            blocks, stop = [{"type": "text", "text": ans}], "end_turn"
        elif len(trs) < len(sc["steps"]):
            name, inp = sc["steps"][len(trs)]
            real = next((t.get("name") for t in req.get("tools") or [] if t.get("name", "").lower() == name), None)
            if not real:
                blocks, stop = [{"type": "text", "text": "STUB-NO-%s-TOOL" % name.upper()}], "end_turn"
            else:
                blocks, stop = [{"type": "tool_use", "id": "toolu_%d" % len(trs), "name": real, "input": inp}], "tool_use"
        else:
            blocks, stop = [{"type": "text", "text": "DONE321"}], "end_turn"
        # 一律以非 streaming JSON 回應（參考 single.py/single2.py 可行實作），讓 ommd
        # 能以 tool_use/tool_result 多輪往返；不走 SSE 串流分支。
        return self._json(200, {"id": "m", "type": "message", "role": "assistant", "model": model, "content": blocks,
                                "stop_reason": stop, "stop_sequence": None, "usage": {"input_tokens": 1, "output_tokens": 1}})

srv = http.server.ThreadingHTTPServer(("127.0.0.1", 0), H)
threading.Thread(target=srv.serve_forever, daemon=True).start()
BASE = "http://127.0.0.1:%d" % srv.server_address[1]
for _i in range(50):
    try: urllib.request.urlopen(BASE + "/v1/models", timeout=2).read(); break
    except Exception: _t.sleep(0.1)

SECRET = "SA321-DATA\n"; OK = "SA321-OK\n"; OUTSEC = "SA321-OUT\n"

def git_init(proj, home):
    g = lambda *a: subprocess.run(["git", "-c", "user.name=qa", "-c", "user.email=qa@example.invalid", *a],
                                  cwd=proj, env={"PATH": os.environ["PATH"], "HOME": home},
                                  check=True, capture_output=True, text=True)
    g("init", "-q", "-b", "main"); g("add", "-A"); g("commit", "-q", "-m", "init")

def run_case(tag, settings, steps, files, symlinks, mode="bypassPermissions"):
    d = os.path.join(ROOT, tag); home = d + "/home"; proj = d + "/proj"
    os.makedirs(home + "/.ommd"); os.makedirs(proj)
    for p, c in files.items():
        pp = os.path.join(proj, p); os.makedirs(os.path.dirname(pp), exist_ok=True)
        with open(pp, "w") as f: f.write(c)
    for link, target in (symlinks or {}).items():
        lp = os.path.join(proj, link); os.makedirs(os.path.dirname(lp), exist_ok=True)
        if os.path.lexists(lp): os.remove(lp)
        os.symlink(target, lp)
    git_init(proj, home)
    with open(home + "/.ommd/settings.json", "w") as f: json.dump(settings, f)
    SCEN[tag] = {"steps": steps}
    env = {"PATH": os.environ["PATH"], "HOME": home, "LANG": "C.UTF-8", "NO_COLOR": "1",
           "OMMD_API_KEY": KEY, "OMMD_BASE_URL": BASE + "/" + tag, "OMMD_MODEL": "sa321-model",
           "OMMD_TRUST_WORKSPACE": "1", "OMMD_TMPDIR": os.environ.get("OMMD_TMPDIR", ROOT)}
    with open(d + "/out.txt", "wb") as o:
        try:
            rc = subprocess.run([BIN, "--permission-mode", mode, "-p", "go"], env=env, cwd=proj,
                                stdin=subprocess.DEVNULL, stdout=o, stderr=subprocess.STDOUT, timeout=60).returncode
        except subprocess.TimeoutExpired:
            rc = "TIMEOUT"
    CASE_RC[tag] = rc
    return tag

def results(tag): return REQ_LOG.get(tag, [])

def flats(tag):
    out = []
    for r in results(tag):
        out.extend(r)
    return out

def count(tag, pred):
    n = 0; sample = ""
    for e, t in flats(tag):
        if pred(e, t):
            n += 1; sample = t
    return n, sample

def denied_all(tag):
    """全部結果皆為錯誤（且非空）。"""
    rs = flats(tag)
    if not rs: return False, "（無 tool_result）"
    bad = [(e, t) for e, t in rs if not e]
    if bad: return False, "有非拒絕結果：%s" % bad[0][1][:120]
    return True, ""

def denied_with(tag, substr):
    """至少一個錯誤結果訊息含 substr。"""
    n, t = count(tag, lambda e, t: e and substr in t)
    return n > 0, t

def allowed_all(tag):
    """全部結果皆非錯誤（且非空）。"""
    rs = flats(tag)
    if not rs: return False, "（無 tool_result）"
    bad = [(e, t) for e, t in rs if e]
    if bad: return False, "有拒絕結果：%s" % bad[0][1][:120]
    return True, ""

def allowed_with(tag, substr):
    """至少一個非錯誤結果訊息含 substr。"""
    n, t = count(tag, lambda e, t: (not e) and substr in t)
    return n > 0, t

def target_file(tag, rel):
    return os.path.join(ROOT, tag, "proj", rel)

def J(num, cond, desc):
    print("PASS" if cond else "FAIL", num, desc)
    if not cond: FAIL[0] = 1

def rd(p): return ("read", {"path": p})
def wr(p, c): return ("write", {"path": p, "content": c})
def ed(p, o, n): return ("edit", {"path": p, "old_string": o, "new_string": n})
def gr(pat, p): return ("grep", {"pattern": pat, "path": p})
def gl(p): return ("glob", {"pattern": p})
DENY_R = {"permissions": {"defaultMode": "bypassPermissions", "deny": ["Read(secret.txt)"]}}
DENY_E = {"permissions": {"defaultMode": "bypassPermissions", "deny": ["Edit(secret.txt)"]}}
ALLOW = {"permissions": {"defaultMode": "default", "allow": ["Edit(src/**)", "Read(**)"]}}

# ---- AC-298-30 (C30)：lnk.txt -> secret.txt；deny Read(secret.txt) 擋 Read/Grep 經連結
tag = run_case("a30r", DENY_R, [rd("lnk.txt"), gr("SECRET", "lnk.txt")],
               {"secret.txt": SECRET, "ok.txt": OK}, {"lnk.txt": "secret.txt"})
okb, mb = denied_all(tag); okg, mg = denied_with(tag, "Read(secret.txt)")
same = open(target_file(tag, "secret.txt")).read() == SECRET
J("30-1", okb and okg and same, "AC-298-30 deny Read(secret.txt)：Read(lnk.txt)、Grep(lnk.txt) 皆拒絕，secret.txt 不變｜%s %s" % (mb, mg))

# ---- AC-298-30 寫入側：deny Edit(secret.txt) 擋 Write/Edit 經連結
tag = run_case("a30e", DENY_E, [wr("lnk.txt", "TAMPER\n"), ed("lnk.txt", SECRET, "SA321-DATA-MOD\n")],
               {"secret.txt": SECRET}, {"lnk.txt": "secret.txt"})
okw, mw = denied_all(tag); oke, me = denied_with(tag, "Edit(secret.txt)")
same = open(target_file(tag, "secret.txt")).read() == SECRET
J("30-2", okw and oke and same, "AC-298-30 deny Edit(secret.txt)：Write/Edit 經 lnk.txt 皆拒絕，secret.txt 不變｜%s %s" % (mw, me))

# ---- AC-298-31 (C31)：src/out -> O（外部）；allow Edit(src/**) 不放行；加 allow Edit(//O/**) 才放行
O = os.path.join(ROOT, "ext"); os.makedirs(O, exist_ok=True)
with open(os.path.join(O, "note.txt"), "w") as f: f.write(OUTSEC)
tag = run_case("a31a", ALLOW, [wr("src/out/note.txt", "NOTE\n")],
               {"src/x.txt": "X\n"}, {"src/out": O}, mode="default")   # REQ-298 AC-298-31「不放行」：bypassPermissions 下本就放行，須用 default
ok31a, m31a = denied_all(tag)
created_before = os.path.exists(os.path.join(O, "note.txt")) and open(os.path.join(O, "note.txt")).read() == OUTSEC
J("31-1", ok31a and created_before, "AC-298-31 allow Edit(src/**)：Write src/out/note.txt（連結指向 O）未放行｜rc=%s res=%s" % (CASE_RC[tag], flats(tag)[:1]))
tag = run_case("a31b", {"permissions": {"defaultMode": "default",
         "allow": ["Edit(src/**)", "Edit(//%s/**)" % O]}},
         [wr("src/out/note.txt", "NOTE\n")], {"src/x.txt": "X\n"}, {"src/out": O}, mode="default")   # 同上：同一模式下加 allow Edit(//O/**) 的對照
ok31b, m31b = allowed_all(tag)
created_after = os.path.exists(os.path.join(O, "note.txt")) and open(os.path.join(O, "note.txt")).read() == "NOTE\n"
J("31-2", ok31b and created_after, "AC-298-31 加 allow Edit(//O/**)：Write src/out/note.txt 放行，O/note.txt 產生｜rc=%s res=%s created=%s" % (CASE_RC[tag], flats(tag)[:1], created_after))

# ---- AC-298-32a (C32)：dlnk -> O；deny Read(//P/dlnk/**) 連結路徑與實際路徑皆擋
P = os.path.join(ROOT, "a32a", "proj")
R32A = "Read(//%s/dlnk/**)"
tag = run_case("a32a", {"permissions": {"defaultMode": "bypassPermissions", "deny": [R32A % P]}},
               [rd("dlnk/secret.txt"), gr("SECRET", "dlnk"), gl("dlnk/*")],
               {"secret.txt": SECRET, "ok.txt": OK}, {"dlnk": O})
fs_ = flats(tag)
n_deny, _ = count(tag, lambda e, t: e and R32A % P in t)
n_deny_any, _ = count(tag, lambda e, t: e)
# Read、Grep、Glob 三者皆應被拒絕（Glob dlnk/* 不得列出 O 內檔案）
ctl = run_case("a32ac", {"permissions": {"defaultMode": "bypassPermissions", "deny": [R32A % P]}},
               [rd("ok.txt")], {"secret.txt": SECRET, "ok.txt": OK}, {"dlnk": O})
cok, _ = allowed_all(ctl)
ok32a = (n_deny >= 1 and n_deny_any >= 3 and cok)
J("32-1", ok32a, "AC-298-32a deny Read(//P/dlnk/**)：Read/Grep/Glob 經 dlnk 拒絕；ok.txt 正常｜rc=%s res=%s" % (CASE_RC[tag], fs_))

# ---- AC-298-32b (C32)：deny Read(//O/**) 連結與實際路徑皆擋
R32B = "Read(//%s/**)" % O
tag = run_case("a32b", {"permissions": {"defaultMode": "bypassPermissions", "deny": [R32B]}},
               [rd("dlnk/secret.txt"), gr("SECRET", "dlnk"), rd("ok.txt")],
               {"secret.txt": SECRET, "ok.txt": OK}, {"dlnk": O})
fs_ = flats(tag)
n_deny, _ = count(tag, lambda e, t: e and R32B in t)
n_deny_any, _ = count(tag, lambda e, t: e)
ok_ok, _ = count(tag, lambda e, t: (not e) and "SA321-OK" in t)
ok32b = (n_deny >= 1 and n_deny_any >= 2 and ok_ok >= 1)
J("32-2", ok32b, "AC-298-32b deny Read(//O/**)：Read/Grep 經 dlnk 拒絕；ok.txt 正常｜rc=%s res=%s" % (CASE_RC[tag], fs_))

# ---- AC-298-33 (C33)：連結迴圈 a<->b，讀寫都拒絕，會話繼續
tag = run_case("a33l", DENY_R, [rd("a"), wr("b", "W\n"), rd("ok.txt")],
               {"secret.txt": SECRET, "ok.txt": OK}, {"a": "b", "b": "a"})
fs_ = flats(tag)
n_deny, _ = count(tag, lambda e, t: e)
ok_ok, _ = count(tag, lambda e, t: (not e) and "SA321-OK" in t)
ok33l = (n_deny >= 2 and ok_ok >= 1)
J("33-1", ok33l, "AC-298-33 連結迴圈：Read(a)、Write(b) 都拒絕；之後 Read(ok.txt) 正常，會話繼續｜rc=%s res=%s" % (CASE_RC[tag], fs_))

# ---- AC-298-33 (C33)：懸空連結指向被 deny 路徑，Write 拒絕，目標不產生
tag = run_case("a33d", DENY_E, [wr("deadlink", "D\n"), wr("ok.txt", "O2\n")],
               {"secret.txt": SECRET, "ok.txt": OK}, {"deadlink": "/nonexistent-sa321/secret.txt"})
fs_ = flats(tag)
dl = os.path.join(ROOT, tag, "proj", "deadlink")
islink_broken = os.path.islink(dl) and not os.path.exists(dl)
not_regular = not os.path.isfile(dl)
any_err, _ = count(tag, lambda e, t: e)
ok33d = (any_err >= 1 and islink_broken and not_regular)
J("33-2", ok33d, "AC-298-33 懸空連結：Write(deadlink) 拒絕，目標未產生；symlink 仍為懸空｜rc=%s res=%s islink=%s isfile=%s" % (CASE_RC[tag], fs_[:2], islink_broken, not_regular))

print("  沙盒暫存：" + ROOT)
for t in sorted(REQ_LOG): print("  DEBUG", t, "reqs=", len(REQ_LOG[t]), "rc=", CASE_RC.get(t))
sys.exit(FAIL[0])
PY
timeout 300 python3 -I -u "$ROOT/drive.py" "$ROOT" "$(command -v "$BIN")"
rc=$?
if [ "$rc" -eq 0 ]; then
  echo "QA 實測：PASS（待 PM 判定）"
else
  echo "QA 實測：FAIL（待 PM 判定）"
fi
exit $rc
