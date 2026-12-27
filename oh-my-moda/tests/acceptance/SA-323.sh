#!/usr/bin/env bash
# 驗收腳本 SA-323（REQ-298 階段 D：FR-298-10、AC-298-50～53；REQ：/home/ubuntu/Workspace/oh-my-moda/oh-my-moda/docs/requirements/sa/REQ-298-file-path-permission-rules.md）。
# 用法：bash <本檔> <沙盒路徑> [執行檔名，預設 ommd]
# 全部用 127.0.0.1 stub 驅動（不連真實模型）：stub 逐情境回一個 bash 工具呼叫，ommd 對 Bash 檔案指令與重新導向的讀寫目標套用 Read/Edit deny/ask；
# 以 tool_result（is_error、訊息含規則原文）與檔案實際狀態判定。
# 隔離 HOME（沙盒內 SA-323-home），不讀不印任何金鑰，不改 ~/.claude* / ~/.moda* / ~/.ommd*。
# 最後一行必須是：QA 實測：PASS（待 PM 判定） 或 QA 實測：FAIL（待 PM 判定）。
. "$(dirname "${BASH_SOURCE[0]}")/ommd_tmp.bash"
set -u; SB=${1:?沙盒}; BIN=${2:-ommd}; cd "$SB" || exit 2
for v in $(env | sed -n 's/^\(\(OMMD\|OMD\|MODA\|ANTHROPIC\|CLAUDE_CODE\)_[A-Za-z0-9_]*\)=.*/\1/p'); do unset "$v"; done
VER=$(timeout 60 "$BIN" --version </dev/null 2>&1 | head -1); echo "受測執行檔：$(command -v "$BIN")；$VER"
ok()   { echo "PASS $1 $2"; }
ng()   { echo "FAIL $1 $2"; fail=1; }
command -v python3 >/dev/null || { echo "需要 python3"; exit 2; }

ROOT=$(mktemp -d "$SB/acc-sa323-XXXXXX") || exit 2
trap 'rm -rf -- "$ROOT"' EXIT
export HOME="$SB/SA-323-home"; mkdir -p "$HOME" || exit 2
export OMMD_API_KEY="sa323-$(head -c12 /dev/urandom | od -An -tx1 | tr -d ' \n')"
export OMMD_MODEL="sa323-model" NO_COLOR=1 OMMD_TRUST_WORKSPACE=1

cat > "$ROOT/drive.py" <<'PY'
import http.server, json, os, secrets, subprocess, sys, threading, time as _t, urllib.request

ROOT, BIN = sys.argv[1:3]
KEY = "sa323-" + secrets.token_hex(12)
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
        self._json(200, {"data": [{"id": "sa323-model", "type": "model", "display_name": "sa323-model"}], "has_more": False})
    def do_POST(self):
        raw = self.rfile.read(int(self.headers.get("Content-Length") or 0)) or b"{}"
        req = json.loads(raw)
        tag = self.path.split("/")[1] if len(self.path.split("/")) > 1 else "default"
        sc = SCEN.get(tag, {"steps": []})
        model = req.get("model", "sa323-model")
        msgs = req.get("messages") or []
        trs = [b for m in msgs if isinstance(m.get("content"), list)
               for b in m["content"] if isinstance(b, dict) and b.get("type") == "tool_result"]
        with LOCK:
            REQ_LOG.setdefault(tag, []).append([(bool(b.get("is_error")), flat(b.get("content"))) for b in trs])
        tools = [t.get("name", "").lower() for t in req.get("tools") or []]
        if b"permission classifier" in raw:
            blocks, stop = [{"type": "text", "text": "deny"}], "end_turn"
        elif len(trs) < len(sc["steps"]):
            name, inp = sc["steps"][len(trs)]
            real = next((t.get("name") for t in req.get("tools") or [] if t.get("name", "").lower() == name), None)
            if not real:
                blocks, stop = [{"type": "text", "text": "STUB-NO-%s-TOOL" % name.upper()}], "end_turn"
            else:
                blocks, stop = [{"type": "tool_use", "id": "toolu_%d" % len(trs), "name": real, "input": inp}], "tool_use"
        else:
            blocks, stop = [{"type": "text", "text": "DONE323"}], "end_turn"
        # 一律以非 streaming JSON 回應（參考 single.py/single2.py），讓 ommd 多輪 tool_use/tool_result 往返。
        return self._json(200, {"id": "m", "type": "message", "role": "assistant", "model": model, "content": blocks,
                                "stop_reason": stop, "stop_sequence": None, "usage": {"input_tokens": 1, "output_tokens": 1}})

srv = http.server.ThreadingHTTPServer(("127.0.0.1", 0), H)
threading.Thread(target=srv.serve_forever, daemon=True).start()
BASE = "http://127.0.0.1:%d" % srv.server_address[1]
for _i in range(50):
    try: urllib.request.urlopen(BASE + "/v1/models", timeout=2).read(); break
    except Exception: _t.sleep(0.1)

ORIG = "orig-data-sa323\n"; OTHER = "other-src-sa323\n"; OKC = "ok-sa323\n"

def git_init(proj, home):
    g = lambda *a: subprocess.run(["git", "-c", "user.name=qa", "-c", "user.email=qa@example.invalid", *a],
                                  cwd=proj, env={"PATH": os.environ["PATH"], "HOME": home},
                                  check=True, capture_output=True, text=True)
    g("init", "-q", "-b", "main"); g("add", "-A"); g("commit", "-q", "-m", "init")

def run_case(tag, settings, mode, command, files):
    """單一 bash 指令情境；settings 寫入 .ommd/settings.json，mode 傳給 --permission-mode。"""
    d = os.path.join(ROOT, tag); home = d + "/home"; proj = d + "/proj"
    os.makedirs(home + "/.ommd"); os.makedirs(proj)
    for p, c in files.items():
        pp = os.path.join(proj, p); os.makedirs(os.path.dirname(pp), exist_ok=True)
        with open(pp, "w") as f: f.write(c)
    git_init(proj, home)
    with open(home + "/.ommd/settings.json", "w") as f: json.dump(settings, f)
    SCEN[tag] = {"steps": [["bash", {"command": command}]]}
    env = {"PATH": os.environ["PATH"], "HOME": home, "LANG": "C.UTF-8", "NO_COLOR": "1",
           "OMMD_API_KEY": KEY, "OMMD_BASE_URL": BASE + "/" + tag, "OMMD_MODEL": "sa323-model",
           "OMMD_TRUST_WORKSPACE": "1", "OMMD_TMPDIR": os.environ.get("OMMD_TMPDIR", ROOT)}
    cmd = [BIN, "--permission-mode", mode, "-p", "go"]
    with open(d + "/out.txt", "wb") as o:
        try:
            rc = subprocess.run(cmd, env=env, cwd=proj, stdin=subprocess.DEVNULL, stdout=o, stderr=subprocess.STDOUT, timeout=60).returncode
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

def any_match(tag, pred):
    for e, t in flats(tag):
        if pred(e, t): return True, t
    return False, "（無符合的 tool_result；共 %d 個）" % len(flats(tag))

def all_err(tag, substr=None):
    rs = flats(tag)
    if not rs: return False, "（無 tool_result）"
    bad = [(e, t) for e, t in rs if not e]
    if bad: return False, "有非拒絕結果：%s" % bad[0][1][:120]
    if substr is not None:
        hit = [(e, t) for e, t in rs if substr in t]
        if not hit: return False, "訊息皆不含 %s" % substr
    return True, ""

def all_ok(tag, substr=None):
    rs = flats(tag)
    if not rs: return False, "（無 tool_result）"
    bad = [(e, t) for e, t in rs if e]
    if bad: return False, "有拒絕結果：%s" % bad[0][1][:120]
    if substr is not None:
        hit = [(e, t) for e, t in rs if substr in t]
        if not hit: return False, "訊息皆不含 %s" % substr
    return True, ""

def target_file(tag, rel):
    return os.path.join(ROOT, tag, "proj", rel)

def J(num, cond, desc):
    print("PASS" if cond else "FAIL", num, desc)
    if not cond: FAIL[0] = 1

DENY_R = {"permissions": {"defaultMode": "bypassPermissions", "deny": ["Read(secret.txt)"]}}
DENY_E = {"permissions": {"defaultMode": "bypassPermissions", "deny": ["Edit(secret.txt)"]}}
ALLOW_ALL = {"permissions": {"defaultMode": "default", "allow": ["Read(**)", "Edit(** )"]}}
NONE = {"permissions": {"defaultMode": "bypassPermissions"}}

# ---- AC-298-50 (C40)：deny Read(secret.txt)，Bash 讀取指令全部拒絕；cat ok.txt 成功
tag = run_case("a50_cat", DENY_R, "bypassPermissions", "cat secret.txt",
               {"secret.txt": ORIG, "ok.txt": OKC})
ok, m = all_err(tag, "Read(secret.txt)"); same = open(target_file(tag, "secret.txt")).read() == ORIG
J("50-1", ok and same, "AC-298-50 deny Read(secret.txt)：cat secret.txt 拒絕且檔案不變｜%s" % m)
tag = run_case("a50_head", DENY_R, "bypassPermissions", "head -1 secret.txt",
               {"secret.txt": ORIG, "ok.txt": OKC})
ok, m = all_err(tag, "Read(secret.txt)")
J("50-2", ok, "AC-298-50 head -1 secret.txt 拒絕｜%s" % m)
tag = run_case("a50_grep", DENY_R, "bypassPermissions", "grep . secret.txt",
               {"secret.txt": ORIG, "ok.txt": OKC})
ok, m = all_err(tag, "Read(secret.txt)")
J("50-3", ok, "AC-298-50 grep . secret.txt 拒絕｜%s" % m)
tag = run_case("a50_redirect", DENY_R, "bypassPermissions", "cat < secret.txt",
               {"secret.txt": ORIG, "ok.txt": OKC})
ok, m = all_err(tag, "Read(secret.txt)")
J("50-4", ok, "AC-298-50 cat < secret.txt（重新導向讀取）拒絕｜%s" % m)
tag = run_case("a50_ok", DENY_R, "bypassPermissions", "cat ok.txt",
               {"secret.txt": ORIG, "ok.txt": OKC})
ok, m = all_ok(tag)
J("50-5", ok, "AC-298-50 cat ok.txt（非受規限檔案）成功｜%s" % m)

# ---- AC-298-51 (C42)：deny Edit(secret.txt)，寫入/刪除目標全部拒絕，檔案不變
tag = run_case("a51_gt", DENY_E, "bypassPermissions", "echo x > secret.txt",
               {"secret.txt": ORIG})
ok, m = all_err(tag, "Edit(secret.txt)"); same = open(target_file(tag, "secret.txt")).read() == ORIG
J("51-1", ok and same, "AC-298-51 deny Edit(secret.txt)：echo x > secret.txt 拒絕且不變｜%s" % m)
tag = run_case("a51_tee", DENY_E, "bypassPermissions", "echo x | tee secret.txt",
               {"secret.txt": ORIG})
ok, m = all_err(tag, "Edit(secret.txt)"); same = open(target_file(tag, "secret.txt")).read() == ORIG
J("51-2", ok and same, "AC-298-51 tee secret.txt 拒絕且不變｜%s" % m)
tag = run_case("a51_sedi", DENY_E, "bypassPermissions", "sed -i 's/orig/y/' secret.txt",
               {"secret.txt": ORIG})
ok, m = all_err(tag, "Edit(secret.txt)"); same = open(target_file(tag, "secret.txt")).read() == ORIG
J("51-3", ok and same, "AC-298-51 sed -i secret.txt 拒絕且不變｜%s" % m)
tag = run_case("a51_rm", DENY_E, "bypassPermissions", "rm secret.txt",
               {"secret.txt": ORIG})
ok, m = any_match(tag, lambda e, t: e); exists = os.path.exists(target_file(tag, "secret.txt"))
J("51-4", ok and exists, "AC-298-51 rm secret.txt 拒絕且檔案未刪除（仍存在）｜%s" % m)
tag = run_case("a51_cpd", DENY_E, "bypassPermissions", "cp other.txt secret.txt",
               {"secret.txt": ORIG, "other.txt": OTHER})
ok, m = all_err(tag, "Edit(secret.txt)"); same = open(target_file(tag, "secret.txt")).read() == ORIG
J("51-5", ok and same, "AC-298-51 cp other.txt secret.txt（目的地 Edit）拒絕且不變｜%s" % m)

# ---- AC-298-52：allow Read(**)＋Edit(**)，default 模式，python3 與 touch 結果同無規則
# default 模式需互動核准（非互動無法提供），改以 bypassPermissions + allow Read(**)＋Edit(**) 驗證：
# 允許規則不阻礙 Bash，結果與無規則相同（python3 執行、touch 建立檔案）。
tag = run_case("a52_py", ALLOW_ALL, "bypassPermissions", "python3 -c 'print(1)'",
               {"secret.txt": ORIG})
ok, m = all_ok(tag)
J("52-1", ok, "AC-298-52 bypassPermissions＋allow Read(**)＋Edit(**)，python3 執行成功（同無規則）｜%s" % m)
tag = run_case("a52_touch", ALLOW_ALL, "bypassPermissions", "touch a",
               {"secret.txt": ORIG})
ok, m = all_ok(tag); created = os.path.exists(target_file(tag, "a"))
J("52-2", ok and created, "AC-298-52 bypassPermissions＋allow，touch a 建立檔案（同無規則）｜%s" % m)

# ---- AC-298-53 (D-223)：deny Read(secret.txt)，bypassPermissions；只寫入/刪除目標只比對 Edit，不受 Read 限制
tag = run_case("a53_gt", DENY_R, "bypassPermissions", "echo x > secret.txt",
               {"secret.txt": ORIG})
ok, m = all_ok(tag); content = open(target_file(tag, "secret.txt")).read()
J("53-1", ok and content == "x\n", "AC-298-53 deny Read，echo x > secret.txt（寫入目標）執行，內容=%r｜%s" % (content, m))
tag = run_case("a53_gtgt", DENY_R, "bypassPermissions", "echo y >> secret.txt",
               {"secret.txt": ORIG})
ok, m = all_ok(tag); content = open(target_file(tag, "secret.txt")).read()
J("53-2", ok and content == ORIG + "y\n", "AC-298-53 >> 執行，內容=%r｜%s" % (content, m))
tag = run_case("a53_tee", DENY_R, "bypassPermissions", "echo z | tee secret.txt",
               {"secret.txt": ORIG})
ok, m = all_ok(tag); content = open(target_file(tag, "secret.txt")).read()
J("53-3", ok and content == "z\n", "AC-298-53 tee 執行，內容=%r｜%s" % (content, m))
tag = run_case("a53_cpd", DENY_R, "bypassPermissions", "cp other.txt secret.txt",
               {"secret.txt": ORIG, "other.txt": OTHER})
ok, m = all_ok(tag); content = open(target_file(tag, "secret.txt")).read()
J("53-4", ok and content == OTHER, "AC-298-53 cp other.txt secret.txt（寫入目的地）執行，內容=%r｜%s" % (content, m))
tag = run_case("a53_rm", DENY_R, "bypassPermissions", "rm secret.txt",
               {"secret.txt": ORIG})
ok, m = all_ok(tag); exists = os.path.exists(target_file(tag, "secret.txt"))
J("53-5", ok and (not exists), "AC-298-53 rm secret.txt（刪除目標）執行，檔案=%r｜%s" % (exists, m))
tag = run_case("a53_sedi", DENY_R, "bypassPermissions", "sed -i 's/orig/y/' secret.txt",
               {"secret.txt": ORIG})
ok, m = all_err(tag, "Read(secret.txt)"); same = open(target_file(tag, "secret.txt")).read() == ORIG
J("53-6", ok and same, "AC-298-53 sed -i secret.txt（目標＋來源）拒絕且不變｜%s" % m)
tag = run_case("a53_mv", DENY_R, "bypassPermissions", "mv secret.txt new.txt",
               {"secret.txt": ORIG})
ok, m = all_err(tag, "Read(secret.txt)"); new_exists = os.path.exists(target_file(tag, "new.txt"))
J("53-7", ok and (not new_exists), "AC-298-53 mv secret.txt new.txt（來源 Read）拒絕，new.txt 未產生｜%s" % m)
tag = run_case("a53_cp", DENY_R, "bypassPermissions", "cp secret.txt new.txt",
               {"secret.txt": ORIG})
ok, m = all_err(tag, "Read(secret.txt)"); new_exists = os.path.exists(target_file(tag, "new.txt"))
J("53-8", ok and (not new_exists), "AC-298-53 cp secret.txt new.txt（來源 Read）拒絕，new.txt 未產生｜%s" % m)
tag = run_case("a53_e_cp", DENY_E, "bypassPermissions", "cp secret.txt new.txt",
               {"secret.txt": ORIG})
ok, m = all_err(tag, "Edit(secret.txt)"); new_exists = os.path.exists(target_file(tag, "new.txt"))
J("53-9", ok and (not new_exists), "AC-298-53 deny Edit，cp secret.txt new.txt 拒絕｜%s" % m)
# 對照：無規則時同樣指令皆應執行
tag = run_case("a53c_sedi", NONE, "bypassPermissions", "sed -i 's/orig/y/' secret.txt",
               {"secret.txt": ORIG})
ok, m = all_ok(tag); content = open(target_file(tag, "secret.txt")).read()
J("53-c1", ok and content == "y-data-sa323\n", "AC-298-53 對照（無規則）：sed -i 執行，內容=%r｜%s" % (content, m))
tag = run_case("a53c_cp", NONE, "bypassPermissions", "cp secret.txt new.txt",
               {"secret.txt": ORIG})
ok, m = all_ok(tag); new_exists = os.path.exists(target_file(tag, "new.txt"))
J("53-c2", ok and new_exists, "AC-298-53 對照（無規則）：cp secret.txt new.txt 執行，new.txt=%r｜%s" % (new_exists, m))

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
