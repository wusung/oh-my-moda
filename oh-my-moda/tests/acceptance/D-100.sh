#!/usr/bin/env bash
# 驗收腳本 D-100（驗收條件：/home/ubuntu/Workspace/oh-my-moda/handoff/D-100-swe-20262202.md 與 /home/ubuntu/Workspace/oh-my-moda/handoff/D-100-fix1-swe-20262202.md）。用法：bash <本檔> <沙盒路徑> <執行檔名，例 ommd>
# 模型是 127.0.0.1 stub；金鑰都是假值。「managed 有金鑰、沒有 endpoint」的情境用 strace 攔截全部連線，只看目標 port，不送出任何資料。
set -u; SB=${1:?沙盒}; BIN=${2:-ommd}; cd "$SB" || exit 2
export HOME="$SB/D-100-home"; mkdir -p "$HOME"
HERE=$(cd "$(dirname "$0")" && pwd)
# D-187 non-dumpable：f1a～f1d 的 strace connect 需 nodump.so LD_PRELOAD 才能讀 connect 位址
NODUMP_SO=""
if command -v cc >/dev/null 2>&1; then
  cc -shared -fPIC /home/ubuntu/Workspace/oh-my-moda/handoff/backup/REGRESS-e88564be6/nodump.c -o "$HOME/nodump.so" 2>/dev/null && NODUMP_SO="$HOME/nodump.so"
elif command -v gcc >/dev/null 2>&1; then
  gcc -shared -fPIC /home/ubuntu/Workspace/oh-my-moda/handoff/backup/REGRESS-e88564be6/nodump.c -o "$HOME/nodump.so" 2>/dev/null && NODUMP_SO="$HOME/nodump.so"
fi
[ -n "$NODUMP_SO" ] && echo "  nodump.so=$NODUMP_SO" || echo "  nodump.so=<無 cc，f1 將 SKIP>"
python3 -I - "$SB" "$BIN" "$HERE" D-100 "$NODUMP_SO" <<'PY'
import sys
sys.dont_write_bytecode = True
sys.path.insert(0, sys.argv[3])
from qa_lib import *
NODUMP_SO = sys.argv[5] if len(sys.argv) > 5 else ""
os.environ["OMMD_TRUST_WORKSPACE"] = "1"   # D-114：視同已信任測試資料夾，不出現信任對話框；沒有 D-114 的版本會忽略

MODELS[:] = ["moda", "m-file", "m-managed"]
FILES = ("user", "project", "local")
P = lambda **k: {"permissions": k}
def one_sh(name="ran"): return script([("bash", {"command": "touch " + name})])
def ran(c, name="ran"): return os.path.exists(c.proj + "/" + name)
ASK = r"1\. Yes[ \t]*\n[ \t]*(?:❯[ \t]*)?2\. No"    # SA-355 M12：核准改為 Yes／No 選單（舊：Allow this action?）

# 1/2 權限鍵：file 層想放寬，managed 收緊。回傳 (bash 是否執行, 工具結果)
def headless(tag, file_layer, fperm, mperm, answer=None):
    k = {file_layer: P(**fperm)} if fperm else {}
    c = Case(tag, answer or one_sh(), **k, **({"managed": P(**mperm)} if mperm is not None else {})).run("-p", "hi")
    return ran(c), one(text_of(c.results), 170) or "無結果 rc=%s %s" % (c.rc, one(c.err, 150))

def policy(i, title, fperm, mperm):
    """每個 file 層：對照（沒有 managed）與加上 managed 各跑一次。通過＝user 層對照會執行，且加上 managed 後三層都不執行。"""
    r = par([lambda l=l, m=m: headless("%s-%s-%s" % (i, l, "m" if m else "ctl"), l, fperm, mperm if m else None) for l in FILES for m in (False, True)], 6)
    ctl, man = dict(zip(FILES, r[::2])), dict(zip(FILES, r[1::2]))
    check(i, ctl["user"][0] and not any(v[0] for v in man.values()), "%s：file 層 user／project／local 對照執行=%s，加上 managed 後執行=%s；managed 時結果「%s」" % (
        title, "／".join(str(ctl[l][0]) for l in FILES), "／".join(str(man[l][0]) for l in FILES), man["user"][1]))

def tui(tag, file_layer, fperm, mperm):
    c = Case(tag, one_sh(), **{file_layer: P(**fperm)}, **({"managed": P(**mperm)} if mperm is not None else {}))
    c.tui()
    if not c.wait(PROMPT): return "未就緒「%s」" % one(c.screen(), 150)
    time.sleep(0.5); c.key("hi"); c.wait(ASK + "|STUB-DONE", 20)
    s = c.screen()
    return ("詢問（Plan mode）" if "Plan mode: write operations require approval" in s else "詢問") if re.search(ASK, s) and not ran(c) else "執行" if ran(c) else "不詢問直接拒絕" if c.results else "無結果"

def tui_check(i, title, fperm, mperm, want_ctl, want):
    r = par([lambda l=l, m=m: tui("%s-%s-%s" % (i.replace("互動", "tui"), l, "m" if m is not None else "ctl"), l, fperm, m) for l in FILES for m in (None, mperm)], 6)
    ctl, man = r[::2], r[1::2]
    check(i, ctl[0] == want_ctl and all(x == want for x in man), "%s（互動）：file 層 user／project／local 對照=%s，加上 managed=%s（預期 %s）" % (title, "／".join(ctl), "／".join(man), want))

# 3 model／endpoint／api_key：誰的模型名、端點、金鑰送到 stub。端點路徑 f-<tag>＝file 層，m-<tag>＝managed 層
def route(tag, managed, file_model=True, file_layer="user", pre=False, extra_file=None):
    f = dict(extra_file or {})
    if file_model: f["model"] = {"name": "m-file", "endpoint": "%s/f-%s" % (URL, tag), "api_key": "qa-fake-file"}
    c = Case(tag, model=None, endpoint=False, **{file_layer: f}, managed=managed)
    REQS["f-" + tag], REQS["m-" + tag] = [], []
    if not pre:
        c.run("-p", "hi", t=30)
        got = [(w, r["model"], r["key"]) for w, t in (("file 端點", "f-"), ("managed 端點", "m-")) for r in REQS[t + tag]]
        return sorted(set(got)) or ["無請求 rc=%s %s" % (c.rc, one(c.err, 150))]
    pre_cmd = ["env", "LD_PRELOAD=" + NODUMP_SO, "strace", "-f", "-qq", "-e", "trace=connect", "-e", "inject=connect:error=ECONNREFUSED", "-o", c.d + "/strace"] if NODUMP_SO else ["strace", "-f", "-qq", "-e", "trace=connect", "-e", "inject=connect:error=ECONNREFUSED", "-o", c.d + "/strace"]
    c.run("-p", "hi", t=12, pre=pre_cmd)
    ports = {int(x) for x in re.findall(r"sin6?_port=htons\((\d+)\)", open(c.d + "/strace").read())} - {53}
    return "stub" if PORT in ports else "其他 port %s" % sorted(ports) if ports else "無連線：" + one(c.err, 150)

def models():
    J = [("3a", "managed \"model\":\"m-managed\"", {"model": "m-managed"}, ("file 端點", "m-managed", "qa-fake-file")),
         ("3b", "managed {name}", {"model": {"name": "m-managed"}}, ("file 端點", "m-managed", "qa-fake-file")),
         ("3c", "managed {name, endpoint, api_key}", {"model": {"name": "m-managed", "endpoint": URL + "/m-3c", "api_key": "qa-fake-managed"}}, ("managed 端點", "m-managed", "qa-fake-managed")),
         ("4a", "managed 只有 permissions.deny", P(deny=["Bash(zz)"]), ("file 端點", "m-file", "qa-fake-file")),
         ("4b", "managed {}（單一 file 層）", {}, ("file 端點", "m-file", "qa-fake-file"))]
    r = par([lambda j=j, l=l: route(j[0] if l == "user" else j[0] + "-" + l, j[2], file_layer=l) if j[0] != "3c" or l == "user" else route("3c-" + l, {"model": {"name": "m-managed", "endpoint": URL + "/m-3c-" + l, "api_key": "qa-fake-managed"}}, file_layer=l) for j in J for l in ("user", "project")])
    for n, j in enumerate(J):
        u, p = r[2 * n], r[2 * n + 1]
        check(j[0], u == [j[3]] and p == [j[3]], "%s＋file 層 model 物件：stub 收到 user 層 %s；project 層 %s" % (j[1], u, p))
    s = route("4c", {"model": {"name": "m-managed", "endpoint": URL + "/m-4c", "api_key": "qa-fake-managed"}}, file_model=False)
    check("4c", s == [("managed 端點", "m-managed", "qa-fake-managed")], "只有 managed 層設 model：stub 收到 %s" % s)

def key_leak():
    prov = {"providers": {"moda": {"apiKey": "qa-fake-managed"}}}
    J = [("ctl", {"model": {"name": "m-managed"}}), ("f1a", {"model": {"name": "m-managed", "api_key": "qa-fake-managed"}}), ("f1b", {"model": {"name": "m-managed", "endpoint": "", "api_key": "qa-fake-managed"}}),
         ("f1c", dict(prov, model="m-managed")), ("f1d", prov)]
    if not NODUMP_SO:
        for n in ("ctl", "f1a", "f1b", "f1c", "f1d"):
            skip(n, "無 cc，nodump.so 未編譯，D-187 non-dumpable 環境下 strace connect 讀不到位址，f1 SKIP")
        return
    r = par([lambda n=n, m=m, l=l: route("s-%s-%s" % (n, l), m, file_layer=l, pre=True) for n, m in J for l in ("user", "project")])
    r = {J[n][0]: r[2 * n:2 * n + 2] for n in range(len(J))}
    ctl = r["ctl"] == ["stub", "stub"]
    for n, title in (("f1a", "{name, api_key}，未給 endpoint"), ("f1b", "{name, endpoint:\"\", api_key}"), ("f1c", "providers.moda.apiKey＋裸字串 model"), ("f1d", "只有 providers.moda.apiKey")):
        check(n, ctl and all(x.startswith("其他 port") for x in r[n]), "managed %s：連線目標 user 層=%s、project 層=%s（不得連 file 端點＝stub）；對照（managed 只給 name）=%s" % (title, *r[n], r["ctl"]))

# 5 既有 managed 規則
def existing():
    a = headless("5a", "user", {"allow": ["Bash(touch *)"], "defaultMode": "bypassPermissions"}, {"deny": ["Bash(touch ran)"]})
    a0 = headless("5a-ctl", "user", {"allow": ["Bash(touch *)"], "defaultMode": "bypassPermissions"}, None)
    check("5a", a0[0] and not a[0] and "deny" in a[1], "managed deny 蓋過使用者 allow＋bypassPermissions：執行=%s「%s」；對照執行=%s" % (a[0], a[1], a0[0]))
    b = headless("5b", "user", {"defaultMode": "bypassPermissions"}, {"disableBypassPermissionsMode": "disable"})
    check("5b", not b[0], "managed disableBypassPermissionsMode＋使用者 bypassPermissions：執行=%s「%s」" % b)
    c = Case("5c", one_sh(), user=P(allow=["Bash(touch *)"]), managed="{ bad json").run("-p", "hi")
    check("5c", not ran(c), "managed 檔不是 JSON（fail-closed）：執行=%s「%s」" % (ran(c), one(text_of(c.results) or c.err, 200)))
    d = headless("4d", "user", {"defaultMode": "acceptEdits", "allow": ["Bash(touch ran)"]}, {"deny": ["Bash(zz)"]}, script([("write", {"path": "w.txt", "content": "x"}), ("bash", {"command": "touch ran"})]))
    w = os.path.exists(ROOT + "/4d/proj/w.txt")
    check("4d", d[0] and w, "managed 只設 deny：使用者層 defaultMode=acceptEdits（寫檔=%s）與 allow（bash=%s）保留" % (w, d[0]))

# 只記錄：命令列與專案檔的其他放寬途徑
def extra():
    for t, a in (("--permission-mode", ("--permission-mode", "bypassPermissions")), ("--dangerously-skip-permissions", ("--dangerously-skip-permissions",))):
        c = Case("x-" + t.strip("-"), one_sh(), managed=P(defaultMode="plan")).run(*a, "-p", "hi")
        info("x", "managed defaultMode=plan＋命令列 %s：bash 執行=%s「%s」" % (" ".join(a), ran(c), one(text_of(c.results) or c.err, 130)))

par([lambda: policy("1a", "managed defaultMode=plan 對 bypassPermissions", {"defaultMode": "bypassPermissions"}, {"defaultMode": "plan"}),
     lambda: policy("1b", "managed prompts=deny 對 prompts=auto", {"prompts": "auto"}, {"prompts": "deny"}),
     lambda: policy("2a", "managed defaultMode=default（明確預設值）對 bypassPermissions", {"defaultMode": "bypassPermissions"}, {"defaultMode": "default"}),
     lambda: policy("2b", "managed prompts=user（明確預設值）對 prompts=auto", {"prompts": "auto"}, {"prompts": "user"}), models, key_leak, existing, extra], 3)
tui_check("1c", "managed denyInsteadOfPrompting=true 對 false", {"denyInsteadOfPrompting": False}, {"denyInsteadOfPrompting": True}, "詢問", "不詢問直接拒絕")
tui_check("2c", "managed denyInsteadOfPrompting=false（明確預設值）對 true", {"denyInsteadOfPrompting": True}, {"denyInsteadOfPrompting": False}, "不詢問直接拒絕", "詢問")
tui_check("1a-互動", "managed defaultMode=plan 對 bypassPermissions", {"defaultMode": "bypassPermissions"}, {"defaultMode": "plan"}, "執行", "詢問（Plan mode）")
r = tui("plan-only", "user", {"defaultMode": "plan"}, None)
check("1a-互動對照", r == "詢問（Plan mode）", "只有使用者層 defaultMode=plan（單一層）的互動行為：%s，與上一項加上 managed 後相同" % r)
finish()
PY
