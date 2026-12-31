#!/usr/bin/env bash
# 驗收腳本 D-177（REQ：/home/ubuntu/Workspace/oh-my-moda/oh-my-moda/docs/requirements/sa/REQ-167-allow-managed-hooks-only.md 的 AC-167-01～03、05、07、10～14；REQ-004：/home/ubuntu/Workspace/oh-my-moda/oh-my-moda/docs/requirements/sa/REQ-004-hooks.md 的 AC-004-13；backlog D-177 Notes）。用法：bash <本檔> <沙盒路徑> <執行檔名，例 ommd>
# 模型是 127.0.0.1 stub（tests/acceptance/qa_lib.py）；生效與否以 stub 收到的工具結果、hook 寫入的標記檔、畫面文字判定。
set -u; SB=${1:?沙盒}; BIN=${2:-ommd}; cd "$SB" || exit 2
export HOME="$SB/D-177-home"; mkdir -p "$HOME"
HERE=$(cd "$(dirname "$0")" && pwd)
python3 -I - "$SB" "$BIN" "$HERE" D-177 <<'PY'
import sys, json, collections
sys.dont_write_bytecode = True
sys.path.insert(0, sys.argv[3])
from qa_lib import *

ENV = {"OMMD_TRUST_WORKSPACE": "1"}                       # D-114：視同已信任測試資料夾
TUI_ENV = {"OMMD_TRUST_WORKSPACE": "1", "SHELL": "/bin/bash"}
BYPASS = ["--permission-mode", "bypassPermissions"]
CNT = collections.Counter()


def chk(i, cond, msg):
    CNT["PASS" if cond else "FAIL"] += 1
    check(i, cond, msg)


def skp(i, msg):
    CNT["SKIP"] += 1
    print("SKIP %s %s" % (i, one(msg, 700)), flush=True)


def once():
    return script([("bash", {"command": "echo hi"})])


def cmd(tag, name, extra=""):
    return {"type": "command", "command": "echo %s >> %s/%s/ran.log%s" % (name, ROOT, tag, extra)}


def grp(event, *hooks, matcher="*"):
    return {event: [{"matcher": matcher, "hooks": list(hooks)}]}


def merge(*ds):
    out = {}
    for d in ds:
        for k, v in d.items():
            out.setdefault(k, []).extend(v)
    return out


def ev(tag, name, event="PreToolUse"):
    return grp(event, cmd(tag, name))


def ran(tag):
    p = "%s/%s/ran.log" % (ROOT, tag)
    return sorted(open(p).read().split()) if os.path.exists(p) else []


def P(tag, args=(), answer=None, **layers):
    c = Case(tag, answer or once(), env=ENV, **layers)
    return c.run(*args, "-p", "hi")


def blocked(c):
    return any(b.get("is_error") for b in c.results)


def results(c):
    return json.dumps(c.results, ensure_ascii=False)


# ---------- AC-167-01 / 02 / 03：allowManagedHooksOnly（--debug 部分不在本次範圍） ----------
t = "D-177-01"
P(t, BYPASS, managed={"allowManagedHooksOnly": True, "hooks": ev(t, "mg")}, user={"hooks": ev(t, "us")}, project={"hooks": ev(t, "pj")})
chk("AC-167-01", ran(t) == ["mg"], "managed allowManagedHooksOnly=true；user 與 project 各一個 PreToolUse hook：執行 %s（預期僅 managed 的 ['mg']）" % ran(t))

t = "D-177-02a"
P(t, BYPASS, managed={"allowManagedHooksOnly": False, "hooks": ev(t, "mg")}, user={"hooks": ev(t, "us")}, project={"hooks": ev(t, "pj")})
chk("AC-167-02a", ran(t) == ["mg", "pj", "us"], "managed allowManagedHooksOnly=false：三層 hook 全部執行 %s（預期 ['mg','pj','us']）" % ran(t))

t = "D-177-02b"
P(t, BYPASS, managed={"hooks": ev(t, "mg")}, user={"hooks": ev(t, "us")}, project={"hooks": ev(t, "pj")})
chk("AC-167-02b", ran(t) == ["mg", "pj", "us"], "managed 未設 allowManagedHooksOnly：三層 hook 全部執行 %s（預期 ['mg','pj','us']）" % ran(t))

t = "D-177-03"
P(t, BYPASS, managed={"hooks": ev(t, "mg")},
  user={"allowManagedHooksOnly": True, "hooks": ev(t, "us")},
  project={"allowManagedHooksOnly": True, "hooks": ev(t, "pj")},
  local={"allowManagedHooksOnly": True, "hooks": ev(t, "lc")})
chk("AC-167-03", ran(t) == ["lc", "mg", "pj", "us"], "user／project／local 設 allowManagedHooksOnly=true（該鍵忽略）：四個 hook 全部執行 %s（預期同 AC-167-02）" % ran(t))

# ---------- AC-167-05：disableAllHooks 與 allowManagedHooksOnly 的組合 ----------
t = "D-177-05a"
P(t, BYPASS, managed={"disableAllHooks": True, "allowManagedHooksOnly": True, "hooks": ev(t, "mg")}, user={"hooks": ev(t, "us")})
chk("AC-167-05a", ran(t) == [], "managed disableAllHooks=true＋allowManagedHooksOnly=true：managed 與 user hooks 皆不執行 %s" % ran(t))

t = "D-177-05b"
P(t, BYPASS, managed={"allowManagedHooksOnly": True, "hooks": ev(t, "mg")}, user={"disableAllHooks": True, "hooks": ev(t, "us")})
chk("AC-167-05b", ran(t) == ["mg"], "非 managed disableAllHooks=true＋allowManagedHooksOnly=true：managed hook 仍執行、user hook 不執行 %s（預期 ['mg']）" % ran(t))

# ---------- AC-167-07：非布林 fail-closed／doctor 只警告 ----------
t = "D-177-07a"
c = P(t, BYPASS, managed={"allowManagedHooksOnly": "yes", "hooks": ev(t, "mg")}, user={"hooks": ev(t, "us")})
chk("AC-167-07a", c.rc != 0 and c.d + "/managed.json" in c.err and "allowManagedHooksOnly" in c.err and ran(t) == [],
    "managed allowManagedHooksOnly=\"yes\"：rc=%s；錯誤指名 managed 路徑與鍵名=%s；hook 執行=%s；stderr：%s" % (c.rc, c.d + "/managed.json" in c.err and "allowManagedHooksOnly" in c.err, ran(t), one(c.err, 240)))

t = "D-177-07b"
c = Case(t, once(), env=ENV, managed={"allowManagedHooksOnly": "yes"})
c.run("doctor")
chk("AC-167-07b", c.rc == 0 and "allowManagedHooksOnly" in (c.out + c.err), "ommd doctor 遇 managed allowManagedHooksOnly=\"yes\"：rc=%s（不中止）；輸出含鍵名=%s" % (c.rc, "allowManagedHooksOnly" in (c.out + c.err)))

# AC-167-07b 重驗：不只鍵名，要有警告且「已視為 true」；對照＝只差值為布林 true 時沒有警告
ORG = lambda c: " | ".join(l.strip() for l in (c.out + c.err).splitlines() if re.search("Organization policy|warning|allowManagedHooksOnly", l))
w = ORG(c)
chk("AC-167-07b-warn", "視為 true" in w and re.search("必須是 true 或 false", w) and "OK (managed" not in w, "doctor 警告行：%s" % w)
c = Case("D-177-07bc", once(), env=ENV, managed={"allowManagedHooksOnly": True})
c.run("doctor")
w = ORG(c)
chk("AC-167-07b-對照", c.rc == 0 and "OK (managed" in w and "allowManagedHooksOnly" not in c.out + c.err and "視為 true" not in w, "同鍵為布林 true：rc=%s 相關行：%s" % (c.rc, w))

# ---------- AC-167-11：--settings 不能重新開啟被關閉的 hooks ----------
t = "D-177-11"
P(t, ["--settings", "%s/%s/custom.json" % (ROOT, t)], managed={"allowManagedHooksOnly": True, "hooks": ev(t, "mg")},
  user={"hooks": ev(t, "us")}, custom={"allowManagedHooksOnly": False, "hooks": ev(t, "cs")})
chk("AC-167-11", ran(t) == ["mg"], "managed allowManagedHooksOnly=true；--settings 檔設 allowManagedHooksOnly=false：執行 %s（預期 ['mg']，--settings 不具效力）" % ran(t))

# ---------- AC-167-10：單元測試，黑箱不可見，以原始碼證據 SKIP ----------
skp("AC-167-10", "原始碼證據，未黑箱：rg -n \"fn nine_combinations\" /home/ubuntu/Workspace/oh-my-moda/oh-my-moda/crates/oh-my-moda-config/src/settings/hook_policy/tests.rs（9 組合真值表單元測試）")
skp("AC-167-04", "範圍外（REQ-167 OQ-2 分階段驗收；外掛單元測試，原始碼證據未黑箱：rg -n \"fn \" /home/ubuntu/Workspace/oh-my-moda/oh-my-moda/crates/oh-my-moda-config/src/settings/hook_policy/tests.rs）")

# ---------- AC-167-13：disableAllHooks 生效值（PreToolUse 與 /goal 同一判定，互動模式） ----------
def goal_run(tag, args=(), **layers):
    c = Case(tag, once(), env=TUI_ENV, **layers)
    c.tui(*args)
    c.wait(PROMPT, 30)
    time.sleep(0.5)
    c.key("/goal finish the task")
    time.sleep(3)
    c.key("say hi")
    time.sleep(12)
    s = c.screen()
    return {"ran": ran(tag), "unavail": "/goal is unavailable" in s, "active": "/goal active" in s}


def m13(n, expect, u=None, p=None, l=None, s=None):
    tag = "D-177-13" + n
    user = {"hooks": ev(tag, "us")}
    if u is not None:
        user["disableAllHooks"] = u
    layers = {"user": user, "managed": {"hooks": ev(tag, "mg")}}
    if p is not None:
        layers["project"] = {"disableAllHooks": p}
    if l is not None:
        layers["local"] = {"disableAllHooks": l}
    args = []
    if s is not None:
        layers["custom"] = {"disableAllHooks": s}
        args = ["--settings", "%s/%s/custom.json" % (ROOT, tag)]
    desc = "user=%s project=%s local=%s --settings=%s" % (u, p, l, s)
    return (n, expect, desc, tag, lambda: goal_run(tag, args, **layers))


CASES = [
    m13("a", False, u=True),
    m13("b", False, p=True),
    m13("c", False, l=True),
    m13("d", False, s=True),
    m13("e", False, u=True, p=False),
    m13("f", True, u=True, l=False),
    m13("g", False, u=False, p=True),
    m13("h", True, p=True, l=False),
    m13("i", False, p=False, l=True),
]
RUNS = par([c[4] for c in CASES], n=5)
for (n, expect, desc, tag, _), r in zip(CASES, RUNS):
    ok = ("us" in r["ran"]) == expect and r["active"] == expect and r["unavail"] == (not expect) and ("mg" in r["ran"])
    chk("AC-167-13" + n, ok,
        "%s → 預期 %s：user hook 執行=%s、/goal 可用=%s（unavailable 訊息=%s）、managed hook 執行=%s" %
        (desc, "執行" if expect else "不執行", "us" in r["ran"], r["active"], r["unavail"], "mg" in r["ran"]))

# ---------- AC-167-14：非 managed 的 disableAllHooks 非布林 ----------
def perm_screen():
    t = "D-177-14p"
    c = Case(t, once(), env=TUI_ENV, user={"hooks": ev(t, "us"), "disableAllHooks": "yes", "permissions": {"allow": ["Bash(echo *)"]}})
    c.tui()
    c.wait(PROMPT, 30)
    time.sleep(0.5)
    c.key("/permissions")
    time.sleep(3)
    return c.screen()


def nb_block(tag, val):
    c = P(tag, [], answer=once(), user={"disableAllHooks": val, "permissions": {"allow": ["Bash(echo *)"]}, "hooks": ev(tag, "us")})
    return c

t = "D-177-14a"
c = nb_block(t, "yes")
chk("AC-167-14a", ran(t) == [] and blocked(c) and "fail-closed" in results(c) and "disableAllHooks" in results(c),
    "user disableAllHooks=\"yes\"＋同檔 PreToolUse：該 hook 不執行=%s；工具呼叫被擋且說明設定不合法=%s（結果：%s）" % (ran(t) == [], blocked(c) and "fail-closed" in results(c), one(results(c), 220)))

t = "D-177-14b"
c = nb_block(t, None)
chk("AC-167-14b", ran(t) == [] and blocked(c) and "fail-closed" in results(c),
    "user disableAllHooks=null＋同檔 PreToolUse：該 hook 不執行=%s；工具呼叫被擋=%s（結果：%s）" % (ran(t) == [], blocked(c), one(results(c), 220)))

s = perm_screen()
chk("AC-167-14c", "allow Bash(echo *)" in s, "同檔 permissions.allow 照常採用（/permissions 顯示 allow Bash(echo *)）=%s" % ("allow Bash(echo *)" in s))

t = "D-177-14d"
c = P(t, [], user={"disableAllHooks": "yes", "permissions": {"allow": ["Bash(echo *)"]}, "hooks": {"Stop": [{"hooks": [cmd(t, "us")]}]}})
chk("AC-167-14d", ran(t) == [] and not blocked(c) and "hi" in results(c),
    "同檔沒有 PreToolUse、disableAllHooks=\"yes\"：該檔 hook 不執行=%s；不 fail-closed，allow 規則放行的 echo 執行=%s（rc=%s）" % (ran(t) == [], not blocked(c) and "hi" in results(c), c.rc))

t = "D-177-14e"
c = P(t, [], managed={"disableAllHooks": "yes", "hooks": ev(t, "mg")}, user={"hooks": ev(t, "us")})
chk("AC-167-14e", c.rc != 0 and c.d + "/managed.json" in c.err and "disableAllHooks" in c.err and ran(t) == [],
    "managed disableAllHooks=\"yes\"：依 AC-167-07 啟動失敗 rc=%s；錯誤指名 managed 路徑與鍵名=%s" % (c.rc, c.d + "/managed.json" in c.err and "disableAllHooks" in c.err))

# ---------- 同事件／不同事件、四層各一個 hook，全部執行 ----------
t = "D-177-G1"
P(t, BYPASS, managed={"hooks": ev(t, "g_m")}, user={"hooks": ev(t, "g_u")}, project={"hooks": ev(t, "g_p")}, local={"hooks": ev(t, "g_l")})
chk("LAYER-same", ran(t) == ["g_l", "g_m", "g_p", "g_u"], "managed／user／project／local 各一個 PreToolUse hook（同事件）：全部執行 %s" % ran(t))

t = "D-177-G2"
STOP = lambda name: {"Stop": [{"hooks": [cmd(t, name)]}]}   # ommd 支援的事件：Interrupt、PreToolUse、Stop（ommd hooks）；Stop 不適用 matcher
P(t, BYPASS, managed={"hooks": ev(t, "g_m", "PreToolUse")}, user={"hooks": STOP("g_u")},
  project={"hooks": ev(t, "g_p", "PreToolUse")}, local={"hooks": STOP("g_l")})
chk("LAYER-diff", ran(t) == ["g_l", "g_m", "g_p", "g_u"], "四層分屬 PreToolUse（managed、project）／Stop（user、local）（不同事件）：全部執行 %s" % ran(t))

# ---------- 限制：safe mode 只執行 managed hooks（FR-051-03） ----------
t = "D-177-SM"
P(t, BYPASS + ["--safe-mode"], managed={"hooks": ev(t, "mg")}, user={"hooks": ev(t, "us")}, project={"hooks": ev(t, "pj")}, local={"hooks": ev(t, "lc")})
chk("LIMIT-safe-mode", ran(t) == ["mg"], "--safe-mode：user／project／local hooks 不執行，managed hook 執行 %s（預期 ['mg']）" % ran(t))

# ---------- AC-004-13：內容相同的 hook 只執行一次 ----------
CMD_D = lambda t, extra="": cmd(t, "D", extra)
t = "D-177-4a"
P(t, BYPASS, user={"hooks": ev(t, "D")}, project={"hooks": ev(t, "D")})
chk("AC-004-13a", ran(t) == ["D"], "同一 PreToolUse command hook 內容相同，分別在 user 與 project：執行 %s（預期 ['D']）" % ran(t))

t = "D-177-4b"
P(t, BYPASS, user={"hooks": {"PreToolUse": [{"matcher": "Bash", "hooks": [CMD_D(t)]}, {"matcher": "*", "hooks": [CMD_D(t)]}]}})
chk("AC-004-13b", ran(t) == ["D"], "同檔同事件兩個都命中的 matcher（Bash 與 *）：執行 %s（預期 ['D']）" % ran(t))

t = "D-177-4c"
P(t, BYPASS, user={"hooks": {"PreToolUse": [{"matcher": "*", "hooks": [CMD_D(t), CMD_D(t)]}]}})
chk("AC-004-13c", ran(t) == ["D"], "同一 matcher 內列兩次相同 hook：執行 %s（預期 ['D']）" % ran(t))

t = "D-177-4d"
P(t, BYPASS, user={"hooks": {"PreToolUse": [{"matcher": "*", "hooks": [CMD_D(t), CMD_D(t, "; true")]}]}})
chk("AC-004-13d", ran(t) == ["D", "D"], "內容不同（command 多一段）的兩個 hook：各執行一次 %s（預期 ['D','D']）" % ran(t))

t = "D-177-4e"
P(t, BYPASS, managed={"hooks": merge(ev(t, "D"), ev(t, "M"))}, user={"hooks": ev(t, "D")})
chk("AC-004-13e", ran(t) == ["D", "M"], "user 與 managed 宣告相同內容：只執行一次，且 managed 另一個 hook 照常執行 %s（預期 ['D','M']）" % ran(t))

# ---------- 警告句「Matching actions are blocked」只出現在真的會擋下的 hook ----------
BLOCK_HOOK = {"PreToolUse": [{"matcher": "*", "hooks": [{"type": "prompt", "onFailure": "block"}]}]}
SENT = "Matching actions are blocked"

t = "D-177-W0"
c = P(t, BYPASS, user={"hooks": BLOCK_HOOK})
chk("WARN-pos-1", SENT in c.err and blocked(c), "對照：單獨一層的不支援類型＋onFailure=block（真的擋下）：警告句出現=%s；工具被擋=%s" % (SENT in c.err, blocked(c)))

t = "D-177-W1"
c = P(t, BYPASS, managed={"hooks": ev(t, "mg")}, user={"hooks": BLOCK_HOOK})
chk("WARN-pos-2", SENT in c.err and blocked(c), "對照：managed 另有 hook、未限制：user 的封鎖 hook 仍擋下工具，警告句出現=%s；工具被擋=%s" % (SENT in c.err, blocked(c)))

t = "D-177-W2"
c = P(t, BYPASS, managed={"allowManagedHooksOnly": True, "hooks": ev(t, "mg")}, user={"hooks": BLOCK_HOOK})
chk("WARN-allowManagedHooksOnly", SENT not in c.err and not blocked(c), "allowManagedHooksOnly=true 取代 user 層：警告句不出現=%s；工具未被擋=%s" % (SENT not in c.err, not blocked(c)))

t = "D-177-W3"
c = P(t, BYPASS, managed={"hooks": ev(t, "mg")}, user={"disableAllHooks": True, "hooks": BLOCK_HOOK})
chk("WARN-disableAllHooks", SENT not in c.err and not blocked(c), "非 managed disableAllHooks=true：警告句不出現=%s；工具未被擋=%s" % (SENT not in c.err, not blocked(c)))

t = "D-177-W4"
c = P(t, BYPASS + ["--safe-mode"], managed={"hooks": ev(t, "mg")}, user={"hooks": BLOCK_HOOK})
chk("WARN-safe-mode", SENT not in c.err and not blocked(c), "--safe-mode：警告句不出現=%s；工具未被擋=%s" % (SENT not in c.err, not blocked(c)))

print("合計 PASS=%d FAIL=%d SKIP=%d" % (CNT["PASS"], CNT["FAIL"], CNT["SKIP"]), flush=True)
finish()
PY
exit $?
