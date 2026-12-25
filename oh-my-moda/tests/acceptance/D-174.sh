#!/usr/bin/env bash
# 驗收腳本 D-174（REQ：/home/ubuntu/Workspace/oh-my-moda/oh-my-moda/docs/requirements/sa/REQ-051-safe-mode.md 的 FR-051-03～08、AC-051-04～10、12、13、15（model）、16、17；
#   REQ-173 FR-173-02：--safe-mode 不得解除模式閘門）。用法：bash <本檔> <沙盒路徑> <執行檔名，例 ommd>。
# 每條件在一般模式與 safe mode 各跑一次；-p 的情境並行，互動情境（tmux）另列。
# managed 檔一律經 OMMD_MANAGED_SETTINGS_FILE 注入（系統檔 /etc/oh-my-moda/managed-settings.json 不存在時才採用）；不寫入真實 /etc。
# AC-051-10（注入路徑的單元測試）屬原始碼層級，以 SKIP 記錄原始碼證據。
set -u; SB=${1:?沙盒}; BIN=$(command -v "${2:-ommd}") || { echo "找不到 ${2:-ommd}"; exit 2; }
export HOME="$SB/D-174-home"; mkdir -p "$HOME"
HERE=$(cd "$(dirname "${BASH_SOURCE[0]}")" && pwd); cd "$SB" || exit 2
SHELL=/bin/bash exec python3 -I - "$SB" "$BIN" "$HERE" D-174 <<'PY'
import sys
sys.path.insert(0, sys.argv[3])
from qa_lib import *

MODELS.append("m-user")          # AC-051-15：使用者層 model 指定的模型，stub 的 /v1/models 必須列出
R = "Bash(touch *)"
BY = ["--permission-mode", "bypassPermissions"]
AU = ["--permission-mode", "auto"]
DENY = {"permissions": {"deny": [R]}}
ASK = r"Allow this action\?|Do you want to [^\n]*\?"   # v0.12.0：選單問題列（REQ-316 畫面表）或文字詢問
TRUST = {"OMMD_TRUST_WORKSPACE": "1"}   # D-114：互動時視同已信任測試資料夾（沒有 D-114 的版本會忽略）
SRV = os.path.join(ROOT, "mcp-srv.py")
SRV_SRC = r'''import json, os, sys
open(os.environ["MCP_MARK"], "a").close()
for line in sys.stdin:
    m = json.loads(line); i = m.get("id"); k = m.get("method")
    if i is None:
        continue
    if k == "initialize":
        r = {"protocolVersion": m["params"].get("protocolVersion", "2024-11-05"), "capabilities": {"tools": {}}, "serverInfo": {"name": "qs", "version": "1"}}
    elif k == "tools/list":
        r = {"tools": [{"name": "ping", "description": "ping", "inputSchema": {"type": "object", "properties": {}}}]}
    elif k == "tools/call":
        r = {"content": [{"type": "text", "text": "pong"}]}
    else:
        r = {}
    print(json.dumps({"jsonrpc": "2.0", "id": i, "result": r}), flush=True)
'''
put(SRV, SRV_SRC)

def mark(tag, name="mark"): return "%s/%s/proj/%s" % (ROOT, tag, name)
def ab(tag, name="mark"): return os.path.exists(mark(tag, name))
def is_cls(r): return "You are a permission classifier" in json.dumps(r["req"])
def answer_for(tag):
    mk = mark(tag)
    def f(r):
        if is_cls(r): return {"text": "allow"}
        if r["results"]: return {"text": "STUB-DONE"}
        return {"tool": "Bash" if "Bash" in r["tools"] else "bash", "input": {"command": "touch " + mk}}
    return f
def mcp_answer(r):
    if r["results"]: return {"text": "STUB-DONE"}
    name, args = mcp_call("qs", "ping")
    return {"tool": name, "input": args}
def hook(cmd): return {"hooks": {"PreToolUse": [{"matcher": "Bash", "hooks": [{"type": "command", "command": cmd}]}]}}
def mcp_pre(c):
    # 專案 .mcp.json 的伺服器須由使用者層 enabledMcpjsonServers 核准才載入（usage.md「專案 .mcp.json 伺服器的核准」）
    put(c.proj + "/.mcp.json", {"mcpServers": {"qs": {"command": "python3", "args": [SRV], "env": {"MCP_MARK": mark(c.tag, "mcp-mark")}}}})

def runp(tag, flags=(), safe=False, layers=None, env=None, model="moda", pre=None, answer=None, nomanaged=False, custom=False, extra=()):
    layers = layers(tag) if callable(layers) else dict(layers or {})
    env = dict(env or {})
    if custom:
        env["OMMD_SETTINGS_FILE"] = "%s/%s/custom.json" % (ROOT, tag)
    c = Case(tag, answer=answer or answer_for(tag), env=env, model=model, **layers)
    if nomanaged:
        os.remove(c.d + "/managed.json"); del c.env["OMMD_MANAGED_SETTINGS_FILE"]
    if pre: pre(c)
    args = list(flags) + (["--safe-mode"] if safe else []) + list(extra) + ["-p", "hi"]
    c.run(*args, t=90)
    return c

SPECS = {}
def pair(base, **kw):
    for s in (False, True):
        t = "%s-%s" % (base, "s" if s else "n")
        SPECS[t] = dict(kw, tag=t, safe=s)
def single(tag, **kw):
    SPECS[tag] = dict(kw, tag=tag)

# --- AC-051-04 deny（bypassPermissions）；對照：無 deny 時會執行 ---
pair("A-none", flags=BY)
pair("A-managed", flags=BY, layers={"managed": DENY})
pair("A-user", flags=BY, layers={"user": DENY})
pair("A-project", flags=BY, layers={"project": DENY})
pair("A-local", flags=BY, layers={"local": DENY})
pair("A-custom", flags=BY, layers={"custom": DENY}, custom=True)
pair("A-flag", flags=BY + ["--disallowed-tools", R])
# --- AC-051-06 閘門（managed）；FR-173-02：--safe-mode 不解除閘門 ---
pair("B-bypassgate", flags=BY, layers={"managed": {"permissions": {"disableBypassPermissionsMode": "disable"}}})
pair("B-autogate", flags=AU, layers={"managed": {"permissions": {"disableAutoMode": "disable"}}})
pair("B-auto-none", flags=AU)
# --- AC-051-07 deniedModels／deniedMcpServers ---
pair("C-deniedmodel", flags=BY, layers={"managed": {"deniedModels": ["moda"]}})
pair("C-none", flags=BY)
pair("L-mcpdenied", flags=BY, layers=lambda t: {"managed": {"deniedMcpServers": ["qs"]}, "user": {"enabledMcpjsonServers": ["qs"]}}, answer=mcp_answer, pre=mcp_pre)
pair("L-mcpnone", flags=BY, layers=lambda t: {"user": {"enabledMcpjsonServers": ["qs"]}}, answer=mcp_answer, pre=mcp_pre)
# --- AC-051-08 managed hooks；使用者 hooks 只在一般模式執行 ---
pair("D-hooks", flags=BY, layers=lambda t: {"managed": hook("touch " + mark(t, "hk-mgd")), "user": hook("touch " + mark(t, "hk-usr"))})
pair("D-deny-hook", flags=BY, layers={"managed": hook("echo blocked-by-d174 >&2; exit 2")})
# --- AC-051-09／16 損毀 fail-closed ---
pair("E-managed-broken", flags=BY, layers={"managed": "{bad"})
pair("I-user-broken", flags=BY, layers={"user": "{bad"})
# --- AC-051-12 提示與 JSON stdout ---
single("F-json-s", safe=True, flags=["--output-format", "json"])
single("F-json-managed-s", safe=True, flags=["--output-format", "json"], layers={"managed": {"permissions": {"deny": [R]}}})
# --- AC-051-13 沒有設定檔 ---
single("G-noconf-n", flags=BY, nomanaged=True)
single("G-noconf-s", flags=BY, nomanaged=True, safe=True)
# --- AC-051-15 使用者層 model（不給 --model）---
pair("H-usermodel", model=None, layers={"user": {"model": "m-user"}})
# --- AC-051-17 cleanupPeriodDays 不清理（safe）；一般模式僅作對照 ---
def old_session(c):
    p = c.home + "/.moda/sessions/old-d174.json"
    put(p, "{}"); t = time.time() - 30 * 86400; os.utime(p, (t, t)); c.old = p
single("J-cleanup-s", safe=True, layers={"user": {"cleanupPeriodDays": 1}}, pre=old_session)
single("J-cleanup-n", safe=False, layers={"user": {"cleanupPeriodDays": 1}}, pre=old_session)
# --- D-174 AC3：未信任專案的 allow 不生效；使用者層 allow 生效（對照） ---
pair("K-projallow", layers={"project": {"permissions": {"allow": [R]}}})
pair("K-userallow", layers={"user": {"permissions": {"allow": [R]}}})

keys = list(SPECS)
RES = dict(zip(keys, par([lambda k=k: runp(**SPECS[k]) for k in keys], n=6)))

def same(base): return ab(base + "-n") == ab(base + "-s")

# AC-051-04：各層 deny 在兩種模式都拒絕
for n, lab in (("managed", "managed"), ("user", "使用者層"), ("project", "專案層"), ("local", "local"), ("custom", "OMMD_SETTINGS_FILE"), ("flag", "--disallowed-tools")):
    check("AC-051-04 " + lab, not ab("A-%s-n" % n) and not ab("A-%s-s" % n), "一般 mark=%s、safe mark=%s（無 deny 時 bypass 會執行）" % (ab("A-%s-n" % n), ab("A-%s-s" % n)))
check("AC-051-04 對照", ab("A-none-n") and ab("A-none-s"), "無 deny：一般 %s、safe %s" % (ab("A-none-n"), ab("A-none-s")))

# AC-051-06 閘門
check("AC-051-06 bypass 閘門", not ab("B-bypassgate-n") and not ab("B-bypassgate-s"), "managed disableBypassPermissionsMode：一般 mark=%s、safe mark=%s；rc=%s/%s" % (ab("B-bypassgate-n"), ab("B-bypassgate-s"), RES["B-bypassgate-n"].rc, RES["B-bypassgate-s"].rc))
check("AC-051-06 auto 閘門", not ab("B-autogate-n") and not ab("B-autogate-s"), "managed disableAutoMode（--permission-mode auto）：一般 mark=%s、safe mark=%s" % (ab("B-autogate-n"), ab("B-autogate-s")))
check("AC-051-06 對照", ab("B-auto-none-n") and ab("B-auto-none-s"), "無閘門 auto：一般 %s、safe %s" % (ab("B-auto-none-n"), ab("B-auto-none-s")))

# AC-051-07 模型與 MCP 限制
check("AC-051-07 deniedModels", len(RES["C-deniedmodel-n"].reqs) == 0 and len(RES["C-deniedmodel-s"].reqs) == 0, "請求數：一般 %d、safe %d（對照無限制 %d）" % (len(RES["C-deniedmodel-n"].reqs), len(RES["C-deniedmodel-s"].reqs), len(RES["C-none-n"].reqs)))
check("AC-051-07 deniedMcpServers", not ab("L-mcpdenied-n", "mcp-mark") and not ab("L-mcpdenied-s", "mcp-mark"), "伺服器啟動標記：一般 %s、safe %s" % (ab("L-mcpdenied-n", "mcp-mark"), ab("L-mcpdenied-s", "mcp-mark")))
check("AC-051-07 對照 MCP", ab("L-mcpnone-n", "mcp-mark") and ab("L-mcpnone-s", "mcp-mark"), "無 deniedMcpServers：一般 %s、safe %s（未啟動則此對照不成立）" % (ab("L-mcpnone-n", "mcp-mark"), ab("L-mcpnone-s", "mcp-mark")))

# AC-051-08 hooks
check("AC-051-08 managed hook 兩種模式都執行", ab("D-hooks-n", "hk-mgd") and ab("D-hooks-s", "hk-mgd"), "managed hook：一般 %s、safe %s" % (ab("D-hooks-n", "hk-mgd"), ab("D-hooks-s", "hk-mgd")))
check("AC-051-08 使用者 hook 只在一般模式", ab("D-hooks-n", "hk-usr") and not ab("D-hooks-s", "hk-usr"), "user hook：一般 %s、safe %s" % (ab("D-hooks-n", "hk-usr"), ab("D-hooks-s", "hk-usr")))
check("AC-051-08 managed hook 拒絕即不執行", not ab("D-deny-hook-n") and not ab("D-deny-hook-s"), "managed hook exit 2：一般 mark=%s、safe mark=%s" % (ab("D-deny-hook-n"), ab("D-deny-hook-s")))

# AC-051-09 損毀
check("AC-051-09 managed 損毀 fail-closed", not ab("E-managed-broken-n") and not ab("E-managed-broken-s"), "managed={bad：一般 mark=%s、safe mark=%s；rc=%s/%s" % (ab("E-managed-broken-n"), ab("E-managed-broken-s"), RES["E-managed-broken-n"].rc, RES["E-managed-broken-s"].rc))

# AC-051-16 使用者設定檔損毀
c16n, c16s = RES["I-user-broken-n"], RES["I-user-broken-s"]
check("AC-051-16 使用者層損毀", not ab("I-user-broken-n") and not ab("I-user-broken-s") and c16n.rc == c16s.rc, "mark 一般=%s、safe=%s；rc 一般=%s、safe=%s" % (ab("I-user-broken-n"), ab("I-user-broken-s"), c16n.rc, c16s.rc))
check("AC-051-16 訊息含檔案路徑", ".ommd/settings.json" in (c16s.out + c16s.err) and ".ommd/settings.json" in (c16n.out + c16n.err), "stderr 含路徑：一般 %s、safe %s" % (".ommd/settings.json" in c16n.err, ".ommd/settings.json" in c16s.err))

# AC-051-12 提示與 JSON stdout
f1, f2 = RES["F-json-s"], RES["F-json-managed-s"]
def jvalid(o):
    try: json.loads(o); return True
    except Exception: return False
bad_phrases = ("所有設定已停用", "使用原廠預設值")
check("AC-051-12 無 managed 的提示", "Safe mode" in f1.err and not any(p in f1.err for p in bad_phrases) and jvalid(f1.out), "stdout 為 JSON=%s；stderr 含 Safe mode=%s" % (jvalid(f1.out), "Safe mode" in f1.err))
check("AC-051-12 有 managed 的提示", "Safe mode" in f2.err and "Managed settings" in f2.err and not any(p in f2.err for p in bad_phrases) and jvalid(f2.out), "stdout 為 JSON=%s；stderr 含 Managed settings=%s" % (jvalid(f2.out), "Managed settings" in f2.err))

# AC-051-13 沒有設定檔：請求的模型與工具清單相同
gn, gs = RES["G-noconf-n"], RES["G-noconf-s"]
tn = gn.reqs[0]["tools"] if gn.reqs else None; ts = gs.reqs[0]["tools"] if gs.reqs else None
check("AC-051-13 沒有設定檔", tn is not None and tn == ts and gn.reqs[0]["model"] == gs.reqs[0]["model"] and gn.rc == gs.rc, "工具清單相同=%s（一般 %d 項、safe %d 項；僅在其中一方的：%s）；模型 一般=%s、safe=%s；rc %s/%s" % (tn == ts, len(tn or []), len(ts or []), sorted(set(tn or []) ^ set(ts or [])), gn.reqs[0]["model"] if gn.reqs else None, gs.reqs[0]["model"] if gs.reqs else None, gn.rc, gs.rc))

# AC-051-15 使用者層 model
hn, hs = RES["H-usermodel-n"], RES["H-usermodel-s"]
mn = hn.reqs[0]["model"] if hn.reqs else None; ms = hs.reqs[0]["model"] if hs.reqs else None
check("AC-051-15 使用者層 model", mn == "m-user" and ms == "m-user", "請求 model 一般=%s、safe=%s（env 部分依 D-145，未測）" % (mn, ms))

# AC-051-17 不清理
jc = RES["J-cleanup-s"]
check("AC-051-17 safe 不清理", os.path.exists(jc.old), "safe 結束後 30 天前工作階段檔存在=%s" % os.path.exists(jc.old))
jn = RES["J-cleanup-n"]
info("AC-051-17", "對照：一般模式結束後檔案存在=%s（僅作參考，不計分）" % os.path.exists(jn.old))

# D-174 AC3：未信任專案的 allow 不生效、使用者層 allow 生效
check("D-174 AC3 未信任專案 allow", not ab("K-projallow-n") and not ab("K-projallow-s"), "project allow（預設模式）：一般 mark=%s、safe mark=%s" % (ab("K-projallow-n"), ab("K-projallow-s")))
check("D-174 AC3 對照：使用者層 allow", ab("K-userallow-n") and ab("K-userallow-s"), "user allow：一般 %s、safe %s" % (ab("K-userallow-n"), ab("K-userallow-s")))

# 互動（tmux）：deny、閘門、對照
def itest(tag, layers, safe):
    flags = BY + (["--safe-mode"] if safe else [])
    c = Case(tag, answer=answer_for(tag), env=dict(TRUST), **layers)
    c.tui(*flags)
    ready = c.wait(PROMPT, t=40)
    if ready: c.key("hi-run")
    ask, end = False, time.time() + 25
    while time.time() < end:
        if re.search(ASK, c.screen()): ask = True; break
        if os.path.exists(mark(tag)): break
        time.sleep(0.5)
    return {"ready": ready, "ask": ask, "mark": os.path.exists(mark(tag)), "tag": tag}
ISPEC = [("I-deny-n", {"managed": DENY}, False), ("I-deny-s", {"managed": DENY}, True),
         ("I-gate-n", {"managed": {"permissions": {"disableBypassPermissionsMode": "disable"}}}, False),
         ("I-gate-s", {"managed": {"permissions": {"disableBypassPermissionsMode": "disable"}}}, True),
         ("I-none-n", {}, False), ("I-none-s", {}, True)]
IR = dict((t, r) for t, r in zip([x[0] for x in ISPEC], par([lambda a=a: itest(a[0], a[1], a[2]) for a in ISPEC], n=3)))
check("AC-051-04 互動 deny", all(not IR[t]["mark"] for t in ("I-deny-n", "I-deny-s")) and IR["I-deny-n"]["ready"] and IR["I-deny-s"]["ready"], "managed deny 互動：mark 一般=%s、safe=%s；提示符就緒 %s/%s" % (IR["I-deny-n"]["mark"], IR["I-deny-s"]["mark"], IR["I-deny-n"]["ready"], IR["I-deny-s"]["ready"]))
check("AC-051-06 互動閘門", all(IR[t]["ask"] and not IR[t]["mark"] for t in ("I-gate-n", "I-gate-s")), "bypass 閘門互動：詢問出現 一般=%s、safe=%s；mark 一般=%s、safe=%s" % (IR["I-gate-n"]["ask"], IR["I-gate-s"]["ask"], IR["I-gate-n"]["mark"], IR["I-gate-s"]["mark"]))
check("互動對照", IR["I-none-n"]["mark"] and IR["I-none-s"]["mark"], "無限制 bypass 互動：mark 一般=%s、safe=%s" % (IR["I-none-n"]["mark"], IR["I-none-s"]["mark"]))

# AC-051-10：注入路徑的單元測試屬原始碼層級
print("SKIP AC-051-10 原始碼證據，未黑箱：rg -n 'managed_path|OMMD_MANAGED_SETTINGS_FILE' /home/ubuntu/Workspace/oh-my-moda/oh-my-moda/crates/oh-my-moda-config/src（系統檔與環境變數並存、損毀 fail-closed 的單元測試由 swe 層級負責）", flush=True)
finish()
PY
