#!/usr/bin/env bash
# 驗收腳本 D-242（REQ-184 FR-184-08／FR-184-09，AC-184-09～26）。用法：bash <本檔> <沙盒路徑> <執行檔名>
# 127.0.0.1 stub 模型（qa_lib.py）；每個情境獨立 HOME。金鑰為假值，只以請求計數判定，不印出金鑰值。
# AC-184-15（單元測試）與 AC-184-18（原始碼）在本腳本只記 SKIP；AC-184-19 的 127.0.0.1:4000 子項因埠已被常駐 proxy 佔用，記 SKIP。
set -u; SB=${1:?沙盒}; BIN=$(command -v "${2:-ommd}") || { echo "找不到 ${2:-ommd}"; exit 2; }; HERE=$(cd "$(dirname "$0")" && pwd); cd "$SB" || exit 2
SHELL=/bin/bash exec python3 -I - "$SB" "$BIN" "$HERE" D-242 <<'PY'
import sys
sys.path.insert(0, sys.argv[3])
from qa_lib import *
import qa_lib
import socket, subprocess, types

A = "sk-ant-QA-A-" + os.urandom(4).hex()      # ANTHROPIC_* 金鑰
M = "sk-moda-QA-M-" + os.urandom(4).hex()     # MODA_API_KEY／moda 專用來源
O = "sk-ommd-QA-O-" + os.urandom(4).hex()     # OMMD_API_KEY
HINT = re.compile(r"ANTHROPIC_(API_KEY|AUTH_TOKEN)")
TIN = b"qa-fake-setup-token-d242\n"
BYPASS = ["--permission-mode", "bypassPermissions"]


def b(t):
    return URL + "/" + t


def cred(v):
    return {"version": 1, "credentials": [{"provider": "moda", "method": "ApiKey", "created_at": "2026-12-25T00:00:00Z", "value": v}]}


def nk(tags, k):
    return sum(1 for t in tags for r in REQS[t] if r["key"] == k)


def ntot(tags):
    return sum(len(REQS[t]) for t in tags)


def hl(c):
    return [l for l in c.err.splitlines() if HINT.search(l)]


def leak(c, *vals):
    return any(v in c.out or v in c.err for v in vals)


def mk(t, env=None, answer=None, **layers):
    return Case(t, answer=answer, env=dict(env or {}), endpoint=False, **layers)


def d(c, tags, **ks):
    cnt = " ".join("%s請求=%d" % (k, nk(tags, v)) for k, v in ks.items())
    return "rc=%s 請求總數=%d %s 提示行=%d「%s」 stdout「%s」" % (c.rc, ntot(tags), cnt, len(hl(c)), one(" / ".join(hl(c)), 200), one(c.out, 120))


def snap(c):
    return types.SimpleNamespace(rc=c.rc, out=c.out, err=c.err)


def skip(i, msg):
    print("SKIP %s %s" % (i, msg), flush=True)


def tool_text(c):
    return "\n".join(text_of(x.get("content")) for x in c.results)


def bash_probe(cmd):
    def f(r):
        if r["results"]:
            return {"text": "STUB-DONE"}
        name = pick_tool(r["tools"], "bash")
        return {"tool": name, "input": {"command": cmd, "description": "env probe"}} if name else {"text": "NO-BASH"}
    return f


def sub_answer(r):
    if "SUBPROBE" in r["last"]:
        return {"text": "SUB-DONE"}
    if r["results"]:
        return {"text": "STUB-DONE"}
    name = pick_tool(r["tools"], "agent")
    return {"tool": name, "input": {"description": "probe", "prompt": "SUBPROBE list"}} if name else {"text": "NO-AGENT"}


def pick_tool(names, want):
    for n in names:
        if n and n.lower() == want:
            return n
    return None


# ---- AC-184-09：只設 ANTHROPIC_API_KEY（或 AUTH_TOKEN）＋ OMMD_BASE_URL → 不送出，報一行提示 ----
c = mk("a09a", {"ANTHROPIC_API_KEY": A, "OMMD_BASE_URL": b("a09a")}).run("-p", "hi")
h = hl(c)
check("AC-184-09a", c.rc == 1 and nk(["a09a"], A) == 0 and not leak(c, A) and len(h) == 1 and "127.0.0.1" in h[0] and "ANTHROPIC_API_KEY" in h[0],
      "ANTHROPIC_API_KEY＋OMMD_BASE_URL：" + d(c, ["a09a"], A=A))
c = mk("a09b", {"ANTHROPIC_AUTH_TOKEN": A, "OMMD_BASE_URL": b("a09b")}).run("-p", "hi")
h = hl(c)
check("AC-184-09b", c.rc == 1 and nk(["a09b"], A) == 0 and not leak(c, A) and len(h) == 1 and "127.0.0.1" in h[0] and "ANTHROPIC_AUTH_TOKEN" in h[0],
      "ANTHROPIC_AUTH_TOKEN＋OMMD_BASE_URL：" + d(c, ["a09b"], A=A))
c = mk("a09c", {"ANTHROPIC_API_KEY": A, "ANTHROPIC_AUTH_TOKEN": A, "OMMD_BASE_URL": b("a09c")}).run("-p", "hi")
h = hl(c)
check("AC-184-09c", c.rc == 1 and nk(["a09c"], A) == 0 and not leak(c, A) and len(h) == 1,
      "兩者同設：" + d(c, ["a09c"], A=A))
c = mk("a09d", {"ANTHROPIC_API_KEY": A}, user={"model": {"name": "moda", "endpoint": b("a09d"), "api_key": ""}}).run("-p", "hi")
h = hl(c)
check("AC-184-09d", c.rc == 1 and nk(["a09d"], A) == 0 and not leak(c, A) and len(h) == 1 and "127.0.0.1" in h[0],
      "端點改由設定檔 model.endpoint：" + d(c, ["a09d"], A=A))

# ---- AC-184-10：同上，另設 MODA_API_KEY=M → 送 M，不送 A，提示一次；互動與子代理各一次 ----
c = mk("a10a", {"ANTHROPIC_API_KEY": A, "MODA_API_KEY": M, "OMMD_BASE_URL": b("a10a")}).run("-p", "hi")
check("AC-184-10a", nk(["a10a"], M) >= 1 and nk(["a10a"], A) == 0 and not leak(c, A) and len(hl(c)) == 1,
      "非互動 ANTHROPIC_API_KEY＋MODA_API_KEY：" + d(c, ["a10a"], M=M, A=A))
c = mk("a10b", {"ANTHROPIC_AUTH_TOKEN": A, "MODA_API_KEY": M, "OMMD_BASE_URL": b("a10b")}).run("-p", "hi")
check("AC-184-10b", nk(["a10b"], M) >= 1 and nk(["a10b"], A) == 0 and not leak(c, A) and len(hl(c)) == 1,
      "非互動 ANTHROPIC_AUTH_TOKEN＋MODA_API_KEY：" + d(c, ["a10b"], M=M, A=A))
c = mk("a10c", {"ANTHROPIC_API_KEY": A, "MODA_API_KEY": M, "OMMD_BASE_URL": b("a10c"), "OMMD_TRUST_WORKSPACE": "1"}).tui()
c.wait(r"^\s*[>❯]", 25)
c.key("hi")
c.wait("STUB-DONE", 30)
scr = c.screen()
n_hint_scr = sum(1 for l in scr.splitlines() if "ANTHROPIC_API_KEY" in l)
check("AC-184-10c", nk(["a10c"], M) >= 1 and nk(["a10c"], A) == 0 and n_hint_scr == 1,
      "互動模式：M 請求=%d；A 請求=%d；畫面提示行=%d" % (nk(["a10c"], M), nk(["a10c"], A), n_hint_scr))
c = mk("a10d", {"ANTHROPIC_API_KEY": A, "MODA_API_KEY": M, "OMMD_BASE_URL": b("a10d")}, answer=sub_answer).run("-p", "hi")
sub_n = sum(1 for r in REQS["a10d"] if "SUBPROBE" in r["last"])
check("AC-184-10d", sub_n >= 1 and nk(["a10d"], M) >= 1 and nk(["a10d"], A) == 0 and len(hl(c)) == 1,
      "子代理：子代理請求=%d；" % sub_n + d(c, ["a10d"], M=M, A=A))

# ---- AC-184-11：AUTH_TOKEN＋OMMD_API_KEY 同設 → 送 O，無提示；端點改由 ANTHROPIC_BASE_URL 仍送 O ----
c = mk("a11a", {"ANTHROPIC_AUTH_TOKEN": A, "OMMD_API_KEY": O, "OMMD_BASE_URL": b("a11a")}).run("-p", "hi")
check("AC-184-11a", nk(["a11a"], O) >= 1 and nk(["a11a"], A) == 0 and len(hl(c)) == 0 and c.rc == 0,
      "OMMD_BASE_URL：" + d(c, ["a11a"], O=O, A=A))
c = mk("a11b", {"ANTHROPIC_AUTH_TOKEN": A, "OMMD_API_KEY": O, "ANTHROPIC_BASE_URL": b("a11b")}).run("-p", "hi")
check("AC-184-11b", nk(["a11b"], O) >= 1 and nk(["a11b"], A) == 0 and len(hl(c)) == 0 and c.rc == 0,
      "ANTHROPIC_BASE_URL：" + d(c, ["a11b"], O=O, A=A))

# ---- AC-184-12：ANTHROPIC_BASE_URL＋ANTHROPIC_API_KEY → 送 A，auth status source 為 env:ANTHROPIC_API_KEY ----
c = mk("a12", {"ANTHROPIC_BASE_URL": b("a12"), "ANTHROPIC_API_KEY": A}).run("-p", "hi")
sent = nk(["a12"], A)
st = c.run("auth", "status")
src_ok = "env:ANTHROPIC_API_KEY" in st.out
check("AC-184-12", sent >= 1 and src_ok and st.rc == 0, "送出 A 請求=%d；auth status rc=%s；source 含 env:ANTHROPIC_API_KEY=%s；stdout「%s」" % (sent, st.rc, src_ok, one(st.out, 200)))

# ---- AC-184-13：ANTHROPIC_BASE_URL 與 OMMD_BASE_URL 指向兩個 stub → 兩者都不收到 A ----
REQS.setdefault("a13b", [])
c = mk("a13a", {"ANTHROPIC_BASE_URL": b("a13a"), "OMMD_BASE_URL": b("a13b"), "ANTHROPIC_API_KEY": A}).run("-p", "hi")
check("AC-184-13", nk(["a13a", "a13b"], A) == 0 and not leak(c, A), "兩個 stub 收到 A 的請求=%d；" % nk(["a13a", "a13b"], A) + d(c, ["a13a", "a13b"], A=A))

# ---- AC-184-14：~/.claude/settings.json 的 env 設 A，端點為 OMMD_BASE_URL → 不送；同一 env 改 ANTHROPIC_BASE_URL → 送 ----
c = mk("a14a", {"OMMD_BASE_URL": b("a14a")}, claude_user={"env": {"ANTHROPIC_API_KEY": A}}).run("-p", "hi")
part1 = nk(["a14a"], A) == 0 and not leak(c, A)
c = mk("a14b", {}, claude_user={"env": {"ANTHROPIC_API_KEY": A, "ANTHROPIC_BASE_URL": b("a14b")}}).run("-p", "hi")
part2 = nk(["a14b"], A) >= 1
check("AC-184-14", part1 and part2, "設定檔 env＋OMMD_BASE_URL：A 請求=%d；設定檔 env＋ANTHROPIC_BASE_URL：A 請求=%d（對照）" % (nk(["a14a"], A), nk(["a14b"], A)))

# ---- AC-184-15：單元測試，本機不得 cargo test（cargo-gate），見驗收檔 ----
skip("AC-184-15", "環境限制：cargo-gate 禁止本機 cargo test（使用者 2026-12-10；cargo_gate.py）；單元測試 d242_key_endpoint 需 CI 結果")

# ---- AC-184-16：AC-09 環境下 auth status 為合法 JSON 且 loggedIn=false；doctor 不顯示金鑰 ----
c = mk("a16", {"ANTHROPIC_API_KEY": A, "OMMD_BASE_URL": b("a16")})
st = snap(c.run("auth", "status"))
try:
    js = json.loads(st.out)
    logged = js.get("loggedIn")
    jok = logged is False
except Exception:
    jok, logged = False, "非 JSON"
dr = snap(c.run("doctor"))
check("AC-184-16", st.rc == 0 and jok and not leak(st, A) and not leak(dr, A),
      "auth status rc=%s loggedIn=%s；doctor rc=%s；輸出不含金鑰=%s" % (st.rc, logged, dr.rc, not leak(dr, A)))

# ---- AC-184-17：AC-10 與 AC-12 環境下，Bash 工具內 env -0 不含兩個變數 ----
PROBE = "env -0 | tr '\\0' '\\n' | grep -E 'ANTHROPIC_(API_KEY|AUTH_TOKEN)' ; echo ENVDONE"
c1 = mk("a17a", {"ANTHROPIC_API_KEY": A, "MODA_API_KEY": M, "OMMD_BASE_URL": b("a17a")}, answer=bash_probe(PROBE)).run(*BYPASS, "-p", "hi")
t1 = tool_text(c1)
c2 = mk("a17b", {"ANTHROPIC_BASE_URL": b("a17b"), "ANTHROPIC_API_KEY": A}, answer=bash_probe(PROBE)).run(*BYPASS, "-p", "hi")
t2 = tool_text(c2)
ok17 = ("ENVDONE" in t1 and not re.search(r"ANTHROPIC_(API_KEY|AUTH_TOKEN)=", t1) and A not in t1
        and "ENVDONE" in t2 and not re.search(r"ANTHROPIC_(API_KEY|AUTH_TOKEN)=", t2) and A not in t2)
check("AC-184-17", ok17, "AC-10 環境工具輸出「%s」；AC-12 環境工具輸出「%s」" % (one(t1, 120), one(t2, 120)))

# ---- AC-184-18：原始碼與 changelog／usage.md（rg 證據，不計入 PASS）----
rg_out = subprocess.run(["rg", "-n", "ANTHROPIC_API_KEY|ANTHROPIC_AUTH_TOKEN", "/home/ubuntu/Workspace/oh-my-moda/oh-my-moda/crates", "-g", "!**/tests/**", "-g", "!**/tests.rs"],
                        stdout=subprocess.PIPE, stderr=subprocess.DEVNULL).stdout.decode("utf-8", "replace")
skip("AC-184-18", "原始碼證據，未黑箱：rg 非測試碼命中 " + str(len(rg_out.splitlines())) + " 行（完整結果見驗收檔）")

# ---- AC-184-19：ANTHROPIC_BASE_URL 指向 stub，金鑰只來自四種 moda 專用來源 → 結束碼 1、stdout 空、0 請求 ----
def src_case(tag, mode, src):
    env, layers = {}, {}
    if mode == "proc":
        env["ANTHROPIC_BASE_URL"] = b(tag)
    else:
        layers["claude_user"] = {"env": {"ANTHROPIC_BASE_URL": b(tag)}}
    c = mk(tag, env, **layers)
    if src == "MODA_API_KEY":
        c.env["MODA_API_KEY"] = M
    elif src == "providers":
        put(c.home + "/.ommd/settings.json", {"providers": {"moda": {"apiKey": M}}})
    elif src == "auth login":
        put(c.home + "/.ommd/.credentials.json", cred(M))
    elif src == "setup-token":
        put(c.home + "/.ommd/token.json", {"token": M})
    return c


SRC_RX = {"MODA_API_KEY": r"MODA_API_KEY", "providers": r"providers|apiKey", "auth login": r"憑證|credential|auth login|login", "setup-token": r"setup-token|token"}
for mode, tagp, num in (("proc", "a19", "AC-184-19"), ("settings", "a20", "AC-184-20")):
    res = []
    for i, src in enumerate(SRC_RX):
        tag = "%s%s" % (tagp, i)
        c = src_case(tag, mode, src).run("-p", "hi")
        ok = c.rc == 1 and c.out.strip() == "" and ntot([tag]) == 0 and M not in c.err and "127.0.0.1" in c.err \
            and "OMMD_BASE_URL" in c.err and re.search(SRC_RX[src], c.err, re.I) is not None
        res.append((src, ok, c.rc, ntot([tag]), one(c.err, 160)))
        check("%s-%s" % (num, src), ok, "%s：rc=%s stdout空=%s 請求=%d；stderr「%s」" % (src, c.rc, c.out.strip() == "", ntot([tag]), one(c.err, 260)))

# AC-184-19 的 4000 埠子項：在沒有常駐 proxy 的網路命名空間內自行監聽；埠被佔用時 SKIP
s4 = socket.socket()
busy = s4.connect_ex(("127.0.0.1", 4000)) == 0
s4.close()
if busy:
    skip("AC-184-19-4000", "環境限制：127.0.0.1:4000 已被佔用，無法放置 stub")
else:
    hits4000 = []
    class H4(http.server.BaseHTTPRequestHandler):
        def log_message(self, *a): pass
        def do_GET(self):
            hits4000.append(self.path); self.send_response(500); self.send_header("content-length", "0"); self.end_headers()
        do_POST = do_GET
    s4k = http.server.ThreadingHTTPServer(("127.0.0.1", 4000), H4); s4k.daemon_threads = True
    threading.Thread(target=s4k.serve_forever, daemon=True).start()
    for i, src in enumerate(SRC_RX):
        src_case("a19p%d" % i, "proc", src).run("-p", "hi")
    real = len(hits4000)
    ctl = mk("a19ctl", {"MODA_API_KEY": M}).run("-p", "hi")   # 對照：沒設任何端點時走內建預設 127.0.0.1:4000
    check("AC-184-19-4000", real == 0 and len(hits4000) > real, "四種來源對 127.0.0.1:4000 的請求=%d；對照（未設端點）新增=%d" % (real, len(hits4000) - real))
    s4k.shutdown()

# ---- AC-184-21：OMMD_BASE_URL＝ANTHROPIC_BASE_URL 同一 stub，MODA_API_KEY → 送 M；model.endpoint 同 stub 亦同 ----
c = mk("a21a", {"OMMD_BASE_URL": b("a21a"), "ANTHROPIC_BASE_URL": b("a21a"), "MODA_API_KEY": M}).run("-p", "hi")
ok_a = nk(["a21a"], M) >= 1 and c.rc == 0
c = mk("a21b", {"MODA_API_KEY": M}, user={"model": {"name": "moda", "endpoint": b("a21b"), "api_key": ""}}).run("-p", "hi")
ok_b = nk(["a21b"], M) >= 1
check("AC-184-21", ok_a and ok_b, "兩個 base URL 同一 stub：M 請求=%d；model.endpoint：M 請求=%d" % (nk(["a21a"], M), nk(["a21b"], M)))

# ---- AC-184-22：ANTHROPIC_BASE_URL＋OMMD_API_KEY 或 model.api_key → 送；同設 MODA＋ANTHROPIC_API_KEY → 送 A，不報錯 ----
c = mk("a22a", {"ANTHROPIC_BASE_URL": b("a22a"), "OMMD_API_KEY": O}).run("-p", "hi")
ok_a = nk(["a22a"], O) >= 1
c = mk("a22b", {"ANTHROPIC_BASE_URL": b("a22b")}, user={"model": {"name": "moda", "endpoint": "", "api_key": O}}).run("-p", "hi")
ok_b = nk(["a22b"], O) >= 1
c = mk("a22c", {"ANTHROPIC_BASE_URL": b("a22c"), "MODA_API_KEY": M, "ANTHROPIC_API_KEY": A}).run("-p", "hi")
ok_c = nk(["a22c"], A) >= 1 and nk(["a22c"], M) == 0 and c.rc == 0 and not leak(c, M)
check("AC-184-22", ok_a and ok_b and ok_c, "OMMD_API_KEY 送出=%s；model.api_key 送出=%s；MODA＋ANTHROPIC 送 A=%s（A=%d、M=%d、rc=%s）" % (ok_a, ok_b, ok_c, nk(["a22c"], A), nk(["a22c"], M), c.rc))

# ---- AC-184-23：憑證庫有 M，另設 ANTHROPIC_BASE_URL＋ANTHROPIC_API_KEY=A → 報錯、0 請求、不改用 A ----
c = mk("a23", {"ANTHROPIC_BASE_URL": b("a23"), "ANTHROPIC_API_KEY": A})
put(c.home + "/.ommd/.credentials.json", cred(M))
c.run("-p", "hi")
check("AC-184-23", c.rc == 1 and ntot(["a23"]) == 0 and nk(["a23"], A) == 0 and not leak(c, A, M), d(c, ["a23"], A=A))

# ---- AC-184-24：AC-19 環境＋憑證庫 M：--list-models／setup-token 報錯、憑證逐位元不變；auth status rc 0；doctor 標示；互動模式同訊息結束 ----
def e24(tag):
    c = mk(tag, {"ANTHROPIC_BASE_URL": b(tag), "ANTHROPIC_API_KEY": A, "OMMD_TRUST_WORKSPACE": "1"})
    put(c.home + "/.ommd/.credentials.json", cred(M))
    return c


c = e24("a24")
cred_path = c.home + "/.ommd/.credentials.json"
before = open(cred_path, "rb").read()
lm = snap(c.run("--list-models"))
p = subprocess.run([BIN, "setup-token"], cwd=c.proj, env=c.env, input=TIN, stdout=subprocess.PIPE, stderr=subprocess.PIPE, timeout=60)
st_rc, st_err = p.returncode, p.stderr.decode("utf-8", "replace")
after = open(cred_path, "rb").read()
same = before == after
ast = snap(c.run("auth", "status"))
dr = snap(c.run("doctor"))
doc_flag = bool(re.search(r"ANTHROPIC", dr.out + dr.err))
check("AC-184-24a", lm.rc != 0 and ntot(["a24"]) == 0 and st_rc != 0 and same and ast.rc == 0 and doc_flag,
      "--list-models rc=%s 請求=%d stdout「%s」stderr「%s」；setup-token rc=%s 憑證逐位元不變=%s stderr「%s」；auth status rc=%s；doctor 標示=%s" % (lm.rc, ntot(["a24"]), one(lm.out, 120), one(lm.err, 220), st_rc, same, one(st_err, 220), ast.rc, doc_flag))
ci = e24("a24i").tui()
ok_i = ci.wait(r"ANTHROPIC_|OMMD_BASE_URL", 25)
pane_dead = ci.tm("display-message", "-p", "-t", "a24i", "#{pane_dead}").strip()
check("AC-184-24b", ok_i and pane_dead == "1" and ntot(["a24i"]) == 0,
      "互動模式啟動：畫面含提示=%s；pane 已結束=%s；請求=%d" % (ok_i, pane_dead == "1", ntot(["a24i"])))

# ---- AC-184-25：互動模式以 ANTHROPIC_BASE_URL＋A 完成一輪，再 /login 存 M → 下一次送出報錯，會話仍在，stub 無 M ----
c = mk("a25", {"ANTHROPIC_BASE_URL": b("a25"), "ANTHROPIC_API_KEY": A, "OMMD_TRUST_WORKSPACE": "1"}).tui()
c.wait(r"^\s*[>❯]", 25)
c.key("first")
done1 = c.wait("STUB-DONE", 40)
c.key("/login")
sel = c.wait("選擇提供者", 10)
c.key("1")
keyp = c.wait(r"(?i)金鑰|api.?key|輸入", 10)
scr_login = c.screen()
c.key(M)
time.sleep(3)
c.key("second")
err2 = c.wait(r"not sending your moda API key", 30)
alive = c.tm("display-message", "-p", "-t", "a25", "#{pane_dead}").strip() == "0"
check("AC-184-25", done1 and sel and keyp and nk(["a25"], M) == 0 and alive and err2,
      "第一輪完成=%s；/login 選單=%s；金鑰提示=%s；A 請求=%d；M 請求=%d；會話仍在=%s；第二次出現報錯=%s；/login 後畫面末段「%s」" % (done1, sel, keyp, nk(["a25"], A), nk(["a25"], M), alive, err2, one(scr_login[-200:], 160)))

# ---- AC-184-26：changelog 與 usage.md 有 FR-184-09 的行為變更與改法（repo 根的 docs/changelog.md、docs/usage.md 為 main 正本）----
ROOT_GIT = "/home/ubuntu/Workspace/oh-my-moda"
def has_all(path, keys):
    try:
        txt = open(path, encoding="utf-8").read()
    except OSError:
        return False, "讀不到 " + path
    return all(k in txt for k in keys), "%s 缺：%s" % (path, [k for k in keys if k not in txt])
cl_ok, cl_msg = has_all(ROOT_GIT + "/docs/changelog.md", ["ANTHROPIC_BASE_URL", "OMMD_BASE_URL", "MODA_API_KEY"])
us_ok, us_msg = has_all(ROOT_GIT + "/docs/usage.md", ["ANTHROPIC_BASE_URL", "OMMD_BASE_URL", "ANTHROPIC_API_KEY"])
nest_ok, nest_msg = has_all(ROOT_GIT + "/oh-my-moda/docs/usage.md", ["ANTHROPIC_BASE_URL", "OMMD_BASE_URL", "ANTHROPIC_API_KEY"])
check("AC-184-26", cl_ok and us_ok, "changelog 含改法=%s（%s）；usage.md（根 docs）含改法=%s（%s）；附註 oh-my-moda/docs/usage.md=%s（%s）" % (cl_ok, cl_msg, us_ok, us_msg, nest_ok, nest_msg))

# ---- FR-184-08 共同要求：所有情境的請求內容、日誌、會話檔搜尋 <A> ----
bodies = [t for t, rs in REQS.items() if any(A in json.dumps(r["req"]) for r in rs)]
files, scanned = [], 0
for base, _, fs_ in os.walk(ROOT):
    for f in fs_:
        path = os.path.join(base, f)
        if f in ("settings.json", "custom.json") or "/.ommd-tmp" in path: continue   # 情境自己寫入的輸入檔
        try:
            data = open(path, "rb").read(); scanned += 1
        except OSError: continue
        if A.encode() in data: files.append(os.path.relpath(path, ROOT))
sess = sum(1 for base, _, fs_ in os.walk(ROOT) for f in fs_ if f.endswith(".messages.jsonl"))
check("AC-184-09～18-scan", not bodies and not files and sess > 0, "請求內容含 <A> 的情境=%s；檔案含 <A>=%s（掃描 %d 檔，其中會話檔 %d）" % (bodies, files[:5], scanned, sess))
finish()
PY
