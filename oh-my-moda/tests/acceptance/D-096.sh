#!/usr/bin/env bash
# 驗收腳本 D-096（驗收條件：/home/ubuntu/Workspace/oh-my-moda/handoff/D-096-swe-20262049.md 與 backlog D-096 的 lead 修法裁決）。用法：bash <本檔> <沙盒路徑> <執行檔名，例 ommd>
# 模型是 127.0.0.1 stub；生效的 model 看 stub 實際收到的請求，權限、hooks 看工具是否真的執行。
set -u; SB=${1:?沙盒}; BIN=${2:-ommd}; cd "$SB" || exit 2
export HOME="$SB/D-096-home"; mkdir -p "$HOME"
HERE=$(cd "$(dirname "$0")" && pwd)
python3 -I - "$SB" "$BIN" "$HERE" D-096 <<'PY'
import sys
sys.dont_write_bytecode = True
sys.path.insert(0, sys.argv[3])
from qa_lib import *
os.environ["OMMD_TRUST_WORKSPACE"] = "1"   # D-114：視同已信任測試資料夾，不出現信任對話框；沒有 D-114 的版本會忽略

LAYERS = ["claude_user", "user", "project", "ommd_json", "local", "custom", "managed"]  # 低 → 高
MODELS[:] = ["moda"] + ["m-" + k for k in LAYERS]
KEEP = {"mcpEventSubscriptions": True}
ASK = r"1\. Yes[ \t]*\n[ \t]*(?:❯[ \t]*)?2\. No"    # SA-355 M12：核准改為 Yes／No 選單（舊：Allow this action?）
def pick_no(c): c.tm("send-keys", "-t", c.tag, "-l", "2")     # 數字 2 = No（不送 Enter；選 No 會中斷回合）
def sh(cmd): return [("bash", {"command": cmd})]
def models(c): return sorted({r["model"] for r in c.reqs})
def hook(c, name): return {"PreToolUse": [{"matcher": "*", "hooks": [{"type": "command", "command": "touch %s/hook-%s" % (c.d, name)}]}]}
def hooks_ran(c): return sorted(f[5:] for f in os.listdir(c.d) if f.startswith("hook-"))
def go(c, *a):
    args = ["--settings", c.d + "/custom.json"] if os.path.exists(c.d + "/custom.json") else []
    return c.run(*args, *a, "-p", "hi")

# 1 專案層只有 mcpEventSubscriptions：使用者層的 model／permissions／hooks 都保留
def keep(tag, project):
    c = Case(tag, script(sh('echo ran > ran.txt')), model=None, **({"project": project} if project is not None else {}))
    put(c.home + "/.ommd/settings.json", {"model": "m-user", "permissions": {"allow": ["Bash(echo *)"], "defaultMode": "acceptEdits"}, "hooks": hook(c, "user")})
    go(c)
    f = c.proj + "/ran.txt"
    return models(c), open(f).read().strip() if os.path.exists(f) else "未執行：" + one(text_of(c.results), 150), hooks_ran(c)

def t1():
    a, b = keep("1-ctl", None), keep("1", KEEP)
    want = (["m-user"], "ran", ["user"])
    check("1", a == want and b == want, "專案層只有 {\"mcpEventSubscriptions\":true}：model=%s、allow 放行的 echo→%s、hooks=%s；無專案層對照 %s" % (*b, a))

def t1_tui():
    c = Case("1-tui", script([("write", {"path": "w.txt", "content": "x"})]), model=None, user={"model": "m-user", "permissions": {"defaultMode": "acceptEdits"}}, project=KEEP)
    c.tui(); ok = c.wait(PROMPT); time.sleep(0.5); c.key("hi")
    c.wait(r"STUB-DONE|" + ASK, 20)
    s = c.screen()
    check("1-互動", ok and models(c) == ["m-user"] and os.path.exists(c.proj + "/w.txt") and not re.search(ASK, s), "互動模式：model=%s、使用者層 acceptEdits 保留（寫檔不詢問）=%s" % (models(c), os.path.exists(c.proj + "/w.txt")))

# 2 陣列跨層聯集：各層各放行一個指令，全部要能執行；deny 也聯集；無此規則時被擋（對照）
def t2():
    ks = LAYERS[:-1]
    calls = [("bash", {"command": "touch r-%s" % k}) for k in ks + ["none"]]
    c = Case("2", script(calls), **{k: {"permissions": {"allow": ["Bash(touch r-%s)" % k]}} for k in ks})
    go(c, "--permission-mode", "default")
    ran = sorted(f[2:] for f in os.listdir(c.proj) if f.startswith("r-"))
    check("2-allow", ran == sorted(ks), "permissions.allow 六層各一條：執行 %s；未列入的 touch r-none 被擋=%s" % (ran, "none" not in ran))
    d = Case("2d", script([("bash", {"command": "touch r-a"}), ("bash", {"command": "touch r-b"}), ("bash", {"command": "touch r-c"})]),
             user={"permissions": {"allow": ["Bash(touch *)"], "deny": ["Bash(touch r-a)"]}}, project={"permissions": {"deny": ["Bash(touch r-b)"]}})
    go(d, "--permission-mode", "default")
    ran = sorted(f for f in os.listdir(d.proj) if f.startswith("r-"))
    check("2-deny", ran == ["r-c"], "user 拒絕 r-a、project 拒絕 r-b、user 放行 touch *：只執行 %s" % ran)

def t2h():
    c = Case("2h", script(sh("echo hi")))
    put(c.home + "/.ommd/settings.json", {"permissions": {"allow": ["Bash(echo *)"]}, "hooks": hook(c, "user")})
    put(c.proj + "/.claude/settings.json", {"hooks": hook(c, "project")})
    put(c.proj + "/.claude/settings.local.json", {"hooks": hook(c, "local")})
    go(c)
    check("2-hooks", hooks_ran(c) == ["local", "project", "user"], "PreToolUse 三層串接：執行的 hook %s" % hooks_ran(c))

# 3 純量優先序：第 n 層以下全設 model，生效的要是最高層
def t3(n):
    ks = LAYERS[:n]
    c = go(Case("3-%d" % n, model=None, **{k: {"model": "m-" + k} for k in ks}))
    return ks[-1], models(c)
def t3_all():
    r = par([lambda n=n: t3(n) for n in range(1, 8)])
    check("3-model", all(m == ["m-" + k] for k, m in r), "由低到高逐層疊加 model，請求實際使用：" + "；".join("最高層 %s→%s" % x for x in r))
    ks = LAYERS[:-1]

# 物件遞迴：permissions 的不同子鍵分散在各層都生效；同一子鍵取高層
def t3_obj():
    calls = script([("write", {"path": "w.txt", "content": "x"}), ("bash", {"command": "touch r-p"}), ("bash", {"command": "touch r-x"})])
    k = dict(user={"permissions": {"defaultMode": "acceptEdits"}}, project={"permissions": {"allow": ["Bash(touch r-p)", "Bash(touch r-x)"]}})
    a = go(Case("3o-a", calls, **k, ommd_json={"permissions": {"deny": ["Bash(touch r-x)"]}}))
    b = go(Case("3o-b", calls, **k, local={"permissions": {"defaultMode": "default"}}))
    r = [sorted(os.listdir(c.proj)) for c in (a, b)]
    r = [[f for f in x if f in ("w.txt", "r-p", "r-x")] for x in r]
    check("3-物件", r == [["r-p", "w.txt"], ["r-p", "r-x"]], "user defaultMode=acceptEdits＋project allow＋ommd.json deny r-x → 產生 %s（預期 r-p、w.txt）；local 改 defaultMode=default → 產生 %s（預期不寫 w.txt）" % tuple(r))

# 4 壞欄位只丟該欄，不影響其他層與同層其他欄
def t4(tag, bad, title, sect):
    c = Case(tag, script([("bash", {"command": "touch r-u"}), ("bash", {"command": "touch r-p"})]), model=None, user={"model": "m-user", "permissions": {"allow": ["Bash(touch r-u)"]}}, project=dict(bad, permissions={"allow": ["Bash(touch r-p)"]}))
    go(c)
    v = sorted(f for f in os.listdir(c.proj) if f.startswith("r-"))
    check("4-" + tag, models(c) == ["m-user"] and v == ["r-p", "r-u"] and sect in c.err, "專案層 %s：model=%s、兩層 allow 放行的指令都執行 %s、警告「%s」" % (title, models(c), v, one(next((l for l in c.err.split("\n") if sect in l), "無").replace(ROOT, "<ROOT>"), 230)))

# 5 safe mode（model 由 OMMD_MODEL 提供；看各層 hook 與 allow 是否生效）。project、local 層的 hooks 任何版本都不得執行。
#   allow：v0.11.0 起（D-114，REQ-051 FR-051-04）與一般模式相同——已信任時各層生效，未信任時 project、local 層不生效並印出提示；之前的版本一律略過 project、local。
def t5():
    def f(tag, *a, trust=True, tui=False):
        c = Case(tag, script([("bash", {"command": "touch r-%s" % n}) for n in ("user", "project", "local")]))
        for n, p in (("user", c.home + "/.ommd/settings.json"), ("project", c.proj + "/.claude/settings.json"), ("local", c.proj + "/.claude/settings.local.json")):
            put(p, {"permissions": {"allow": ["Bash(touch r-%s)" % n]}, "hooks": hook(c, n)})
        if not trust: del c.env["OMMD_TRUST_WORKSPACE"]
        if tui:     # 互動：出現詢問就答 n，全部呼叫結束後看哪些指令執行了；rc 欄改放詢問次數
            c.tui(*a); c.wait(PROMPT); time.sleep(0.5); c.key("hi"); c.rc = 0; end = time.time() + 40
            while time.time() < end and "STUB-DONE" not in c.screen():
                if len(re.findall(ASK, c.screen())) > c.rc: c.rc += 1; pick_no(c)
                time.sleep(0.3)
        else: go(c, *a)
        c.ign = [n for n in ("settings.json", "settings.local.json") if re.search(r"Ignoring .*permissions\.allow .*\.claude/" + re.escape(n), getattr(c, "err", ""))]
        return c.rc, sorted(x[2:] for x in os.listdir(c.proj) if x.startswith("r-")), hooks_ran(c), len(c.results), c.ign
    a, b = f("5-ctl"), f("5", "--safe-mode")
    al = ["local", "project", "user"]
    outer = {"project", "local"}
    allow_ok = lambda ran: ran == al if NEW else not set(ran) & outer
    check("5", a[:4] == (0, al, al, 3) and b[0] == 0 and b[3] == 3 and allow_ok(b[1]) and not set(b[2]) & outer, "--safe-mode：放行 %s、hooks %s（rc=%s、工具呼叫 %d 次）；一般模式對照：放行 %s、hooks %s" % (b[1], b[2], b[0], b[3], a[1], a[2]))

    i = f("5-tui", "--safe-mode", tui=True)
    check("5-互動", i[3] == 3 and allow_ok(i[1]) and i[0] == 3 - len(i[1]) and not set(i[2]) & outer, "互動 --safe-mode：放行 %s、詢問 %d 次（皆答 n）、hooks %s（工具呼叫 %d 次）" % (i[1], i[0], i[2], i[3]))
    if not NEW: return print("SKIP 5-未信任 這個版本沒有資料夾信任（D-114）", flush=True)
    r = [f("5-untrust%d" % n, *x, trust=False) for n, x in enumerate([(), ("--safe-mode",)])]
    check("5-未信任", all(x[1] == ["user"] and x[3] == 3 and x[4] == ["settings.json", "settings.local.json"] for x in r) and r[0][2] == al and not set(r[1][2]) & outer,   # -p 不詢問信任，一般模式的 hooks 照常執行（REQ-293 AC-293-10）
          "資料夾未信任，-p：" + "；".join("%s 放行 %s、hooks %s、印出 Ignoring 的檔 %s" % (t, x[1], x[2], x[4]) for t, x in zip(("一般模式", "--safe-mode"), r)))

# 只記錄
def extra():
    c = Case("x1", model=None, endpoint=False, project={"model": "m-project"})
    put(c.home + "/.ommd/settings.json", {"model": {"name": "m-user", "endpoint": URL + "/x1", "api_key": "qa-fake-user"}})
    pre = ["strace", "-f", "-qq", "-e", "trace=connect", "-e", "inject=connect:error=ECONNREFUSED", "-o", c.d + "/strace"]  # 連線全部攔截，不外送
    c.run("-p", "hi", t=25, pre=pre)
    info("x1", "使用者層 model 物件（endpoint、api_key）＋專案層 \"model\":\"m-project\"：rc=%s「%s」" % (c.rc, one(c.err, 200)))
    d = Case("x2", script(sh("echo hi")), model=None, user={"model": "m-user", "permissions": {"allow": ["Bash(echo *)"]}}, project="{ bad json")
    go(d)
    info("x2", "專案層整檔不是 JSON：model=%s、bash 結果「%s」" % (models(d), one(text_of(d.results), 200)))
    for k in ("claude_user", "user", "project", "managed"):
        e = go(Case("x3-" + k, script(sh('echo "V=$QA_V"')), model=None, **{k: {"env": {"QA_V": "1", "OMMD_MODEL": "m-" + k}, "permissions": {"allow": ["Bash(echo *)"]}}}))
        info("x3", "settings env 只放在 %s 層（無其他層）：OMMD_MODEL 生效=%s、bash 看得到自訂變數=%s" % (k, models(e) == ["m-" + k], "V=1" in text_of(e.results)))
    e = go(Case("x4", model=None, claude_user={"env": {"OMMD_MODEL": "m-claude_user"}}, project=KEEP))
    info("x4", "~/.claude/settings.json 的 env.OMMD_MODEL＋專案層只有 mcpEventSubscriptions：model=%s" % models(e))

par([t1, t1_tui, t2, t2h, t3_all, t3_obj, t5, extra,
     lambda: t4("model", {"model": 123}, "\"model\": 123", "model"), lambda: t4("hooks", {"hooks": "bad"}, "\"hooks\": \"bad\"", "hooks"), lambda: t4("vim", {"vim": 5}, "\"vim\": 5", "vim")])
finish()
PY
