#!/usr/bin/env bash
# 驗收腳本 D-117（REQ：/home/ubuntu/Workspace/oh-my-moda/oh-my-moda/docs/requirements/sa/REQ-293-workspace-trust.md 的 FR-293-13／AC-293-12；/home/ubuntu/Workspace/oh-my-moda/oh-my-moda/docs/requirements/sa/REQ-289-permission-mode-values.md 的 FR-289-03／AC-289-04；backlog D-117 列的「permissions.prompts auto＋使用者 none」條件）。
# 用法：bash <本檔> <沙盒路徑> <執行檔名，例 ommd>
# 模型是 127.0.0.1 stub，金鑰為假值。權限模式以可觀察行為判定：
#   default＝工具結果含「Manual mode」；bypassPermissions＝bash 命令執行（標記檔 ran 存在）；
#   acceptEdits＝write 執行（w.txt 存在）而 python3 命令不執行；auto＝送出分類器請求（system prompt 含 permission classifier）。
set -u; SB=${1:?沙盒}; BIN=${2:-ommd}; cd "$SB" || exit 2
export HOME="$SB/D-117-home"; mkdir -p "$HOME" || exit 2
HERE=$(cd "$(dirname "$0")" && pwd)
python3 -I - "$SB" "$BIN" "$HERE" D-117 <<'PY'
import sys
sys.dont_write_bytecode = True
sys.path.insert(0, sys.argv[3])
from qa_lib import *
os.environ["OMMD_TRUST_WORKSPACE"] = "1"   # D-114：已信任的測試資料夾；未信任情境於 Case.env 移除此變數

CMD = "python3 -c \"open('ran','w').write('x')\""   # bypass 與 auto（經分類器拒絕前）會執行；default 與 acceptEdits 不執行
def answer(r):
    if "permission classifier" in json.dumps(r["req"]):
        return {"text": "deny"}
    return script([("bash", {"command": CMD}), ("write", {"path": "w.txt", "content": "x"})])(r)

class R: pass
def go(tag, layers, trust=True, args=("-p", "hi"), env=None, pre=None):
    c = Case(tag, answer, **layers)
    if trust: c.env["OMMD_TRUST_WORKSPACE"] = "1"
    else: c.env.pop("OMMD_TRUST_WORKSPACE", None)
    c.env.update(env or {})
    if pre: pre(c)
    c.run(*args, t=60)
    r = R(); r.c = c; r.rc = c.rc
    r.ran = os.path.exists(c.proj + "/ran"); r.w = os.path.exists(c.proj + "/w.txt")
    r.cls = sum(1 for q in c.reqs if "permission classifier" in json.dumps(q["req"]))
    r.tr = " | ".join(one(text_of(b.get("content")), 2000) for b in c.results)   # 不截斷，判定用
    r.warn = [l for l in c.err.splitlines() if l.startswith("warning:") and "專案層設定不得放寬權限模式" in l]
    r.manual = "Manual mode" in r.tr; r.none = "no approval surface" in r.tr
    return r

def shown(r):
    return "rc=%s 執行=%s 寫檔=%s 分類器=%d 警告=%d 工具結果「%s」" % (r.rc, r.ran, r.w, r.cls, len(r.warn), one(r.tr, 160))

P = lambda **k: {"permissions": k}
BYP, AUTO, PRM = P(defaultMode="bypassPermissions"), P(defaultMode="auto"), P(prompts="auto")
K = {}   # 結果快取：key → R

def job(key, *a, **kw):
    return lambda: (key, go(key, *a, **kw))

# ---- 第一批：所有情境平行執行 ----
jobs = []
for name, lay in (("pbyp", {"project": BYP}), ("pauto", {"project": AUTO}), ("pprm", {"project": PRM})):
    for t in (True, False):
        jobs.append(job("%s-%s" % (name, "T" if t else "U"), lay, trust=t))
for name, lay in (("ubyp", {"user": BYP}), ("uauto", {"user": AUTO}), ("uprm", {"user": PRM})):
    for t in (True, False):
        jobs.append(job("%s-%s" % (name, "T" if t else "U"), lay, trust=t))
jobs += [job("lbyp", {"local": BYP}), job("lauto", {"local": AUTO}), job("ojbyp", {"ommd_json": BYP}), job("ojauto", {"ommd_json": AUTO})]
jobs += [job("ae-byp", {"project": BYP, "user": P(defaultMode="acceptEdits")}), job("ae-auto", {"project": AUTO, "user": P(defaultMode="acceptEdits")})]
jobs += [job("none-mix", {"project": PRM, "user": P(prompts="none")}), job("none-user", {"user": P(prompts="none")})]
jobs += [job("oldkey", {"project": {"permissions": {"mode": "bypassPermissions"}}}), job("pascal-proj", {"project": P(defaultMode="BypassPermissions")}), job("pascal-user", {"user": P(defaultMode="BypassPermissions")})]
jobs += [job("oldkey-user", {"user": {"permissions": {"mode": "bypassPermissions"}}})]
jobs += [job("cli", {"project": BYP}, args=("--permission-mode", "bypassPermissions", "-p", "hi"))]
jobs += [job("managed", {"managed": BYP})]
def custom_file(c):
    put(c.proj + "/s-ext.json", P(defaultMode="bypassPermissions"))   # 位於 repo 內的自訂設定檔
jobs += [job("settings-flag", {}, args=("--settings", "s-ext.json", "-p", "hi"), pre=custom_file)]
def env_file(c):
    custom_file(c); c.env["OMMD_SETTINGS_FILE"] = c.proj + "/s-ext.json"   # 位於 repo 內，仍算使用者層
jobs += [job("settings-env", {}, pre=env_file)]

for k, r in par([j for j in jobs], 6):
    K[k] = r

def chk(i, cond, key):
    r = K[key]
    check(i, cond, "%s：%s" % (key, shown(r)))

# ---- 第 1 組：REQ-293 AC-293-12，專案層忽略（未信任與已信任都不生效） ----
for name, label, cond in (
    ("pbyp", "專案 bypassPermissions", lambda r: (not r.ran) and r.manual and len(r.warn) == 1),
    ("pauto", "專案 auto", lambda r: r.cls == 0 and r.manual and len(r.warn) == 1),
    ("pprm", "專案 prompts auto", lambda r: (not r.ran) and r.manual and len(r.warn) == 1)):
    for t in ("T", "U"):
        key = "%s-%s" % (name, t)
        chk("AC-293-12-%s-%s" % (name, "trusted" if t == "T" else "untrusted"),
            cond(K[key]) and K[key].rc == 0, key)

# ---- 第 2 組：REQ-293 AC-293-12，同值寫在使用者設定 → 生效 ----
chk("AC-293-12-user-bypass-trusted", K["ubyp-T"].ran and not K["ubyp-T"].warn and K["ubyp-T"].rc == 0, "ubyp-T")
chk("AC-293-12-user-bypass-untrusted", K["ubyp-U"].ran and not K["ubyp-U"].warn and K["ubyp-U"].rc == 0, "ubyp-U")
chk("AC-293-12-user-auto-trusted", K["uauto-T"].cls >= 1 and not K["uauto-T"].warn, "uauto-T")
chk("AC-293-12-user-auto-untrusted", K["uauto-U"].cls >= 1 and not K["uauto-U"].warn, "uauto-U")
chk("AC-293-12-user-prompts-auto-trusted", K["uprm-T"].ran and not K["uprm-T"].warn, "uprm-T")
chk("AC-293-12-user-prompts-auto-untrusted", K["uprm-U"].ran and not K["uprm-U"].warn, "uprm-U")

# ---- 第 3 組：REQ-289 AC-289-04 第 1 段，專案／local／ommd.json 單獨設定 → default＋警告 ----
for key, label in (("pbyp-T", "專案 bypassPermissions"), ("pauto-T", "專案 auto"), ("lbyp", "local bypassPermissions"), ("lauto", "local auto"), ("ojbyp", "ommd.json bypassPermissions"), ("ojauto", "ommd.json auto")):
    chk("AC-289-04-1-%s" % label.replace(" ", "-"), K[key].manual and K[key].cls == 0 and not K[key].ran and len(K[key].warn) == 1, key)

# ---- 第 4 組：REQ-289 AC-289-04 第 2 段，專案忽略後改用使用者的 acceptEdits ----
chk("AC-289-04-2-proj-bypass-user-acceptEdits", K["ae-byp"].w and not K["ae-byp"].ran and len(K["ae-byp"].warn) == 1, "ae-byp")
chk("AC-289-04-2-proj-auto-user-acceptEdits", K["ae-auto"].w and K["ae-auto"].cls == 0 and len(K["ae-auto"].warn) == 1, "ae-auto")

# ---- 第 5 組：REQ-289 AC-289-04 第 3 段，使用者設定 bypassPermissions → bypassPermissions ----
chk("AC-289-04-3-user-bypass", K["ubyp-T"].ran and K["ubyp-T"].rc == 0, "ubyp-T")

# ---- 第 6 組：backlog 追加條件，專案 prompts auto＋使用者 prompts none → 生效 none＋警告 ----
chk("D-117-prompts-none-effective", K["none-mix"].none and not K["none-mix"].ran and not K["none-mix"].w and len(K["none-mix"].warn) == 1, "none-mix")
chk("D-117-prompts-none-user-only", K["none-user"].none and not K["none-user"].warn, "none-user")

# ---- 第 7 組：範圍（舊鍵、PascalCase、命令列、managed、--settings、OMMD_SETTINGS_FILE）----
chk("scope-oldkey-permissions.mode-project", K["oldkey"].manual and not K["oldkey"].ran and len(K["oldkey"].warn) == 1, "oldkey")
chk("scope-pascal-project-ignored", K["pascal-proj"].manual and not K["pascal-proj"].ran and len(K["pascal-proj"].warn) == 1, "pascal-proj")
chk("scope-pascal-user-effective", K["pascal-user"].ran and not K["pascal-user"].warn, "pascal-user")
chk("scope-oldkey-user-effective", K["oldkey-user"].ran and not K["oldkey-user"].warn, "oldkey-user")
chk("scope-cli-flag-unaffected", K["cli"].ran and K["cli"].rc == 0, "cli")
chk("scope-managed-unaffected", K["managed"].ran and K["managed"].rc == 0, "managed")
chk("scope-settings-flag-is-user-layer", K["settings-flag"].ran and not K["settings-flag"].warn, "settings-flag")
chk("scope-OMMD_SETTINGS_FILE-is-user-layer", K["settings-env"].ran and not K["settings-env"].warn, "settings-env")

# ---- 第 8 組：警告只印在 stderr ----
o = K["pbyp-U"].c.out
check("warning-stderr-only", "專案層設定不得放寬權限模式" not in o and len(K["pbyp-U"].warn) == 1,
      "pbyp-U：stdout 含警告=%s；stderr 警告行數=%d" % ("專案層設定不得放寬權限模式" in o, len(K["pbyp-U"].warn)))

finish()
PY
