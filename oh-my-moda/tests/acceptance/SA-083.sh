#!/usr/bin/env bash
# 驗收腳本 SA-083（docs/requirements/sa/REQ-063-plugin-command.md，AC-063-01～05）。
# 用法：bash <本檔> <沙盒路徑> <執行檔名，例 ommd>。外掛的列出、安裝、停用／啟用、驗證、建立、移除。約 15 秒。
# 含 uninstall：每個情境都用沙盒內的假 HOME，執行前檢查 HOME 在沙盒之下，否則 exit 2。
# 2026-12-23 改寫：原腳本把「指令被接受」當成通過（不存在的外掛也算安裝成功），也沒有驗「下次啟動可被識別」與「skills 不再被載入」；
#   改為建立真的本機 marketplace 與外掛，並用互動模式的 /skill available 確認工作階段看不看得到。
set -u; SB=${1:?沙盒}; BIN=$(command -v "${2:-ommd}") || { echo "找不到 ${2:-ommd}"; exit 2; }
HERE=$(cd "$(dirname "${BASH_SOURCE[0]}")" && pwd); cd "$SB" || exit 2
SHELL=/bin/bash exec python3 -I - "$SB" "$BIN" "$HERE" SA-083 <<'PY'
import sys
sys.path.insert(0, sys.argv[3])
from qa_lib import *
os.environ["OMMD_TRUST_WORKSPACE"] = "1"   # D-114：視同已信任測試資料夾，不出現信任對話框；沒有 D-114 的版本會忽略
N = "my-test-plugin"
def case(tag, **k):
    c = Case(tag, **k)
    if not os.path.realpath(c.home).startswith(os.path.realpath(SB) + "/") or c.env["HOME"] != c.home:
        print("HOME 不在沙盒內，停止：" + c.env["HOME"]); os._exit(2)
    return c
def cli(c, *a): c.run("plugin", *a); return "rc=%s %s" % (c.rc, one(c.out + " " + c.err, 200))
def row(c, name):
    c.run("plugin", "list"); return next((l.strip() for l in c.out.split("\n") if re.search(r"(^|\s)%s\b" % re.escape(name), l)), "")
def skills(c, sess):
    """開新的互動工作階段，回傳 /skill available 的輸出（畫面）。"""
    t = Case.__new__(Case); t.__dict__.update(c.__dict__); t.tag = sess; REQS.setdefault(sess, [])
    t.tui()
    if not t.wait(PROMPT, 25): return "（沒有出現輸入提示）"
    t.key("/skill available"); t.wait(r"No skills installed|Installed skills", 10); time.sleep(0.5); s = t.screen(); t.key("/exit")
    return one(s[s.rfind("/skill available"):].replace("─", ""), 400)
def ac1():
    c = case("a1"); a = cli(c, "list"); check("1", a.startswith("rc=0") and "No plugins installed" in c.out and not c.err.strip(), "沒有外掛時 `plugin list` → " + a)
def ac2():
    c = case("a2"); m = c.d + "/mkt"; P = "qa-mkt-plugin"
    put(m + "/.claude-plugin/marketplace.json", {"name": "qa-mkt", "owner": {"name": "qa"}, "plugins": [{"name": P, "source": "./plugins/" + P, "version": "1.2.3", "description": "d"}]})
    put(m + "/plugins/%s/.claude-plugin/plugin.json" % P, {"name": P, "version": "1.2.3", "description": "d"})
    for f in ("/plugins/%s/SKILL.md" % P, "/plugins/%s/skills/%s/SKILL.md" % (P, P)): put(m + f, "---\nname: %s\ndescription: QA-MKT-CONTENT\n---\nQA-MKT-CONTENT\n" % P)
    put(c.home + "/.claude/settings.json", {"extraKnownMarketplaces": {"qa-mkt": {"source": {"source": "directory", "path": m}}}})
    add = cli(c, "marketplace", "add", m); a = cli(c, "install", P + "@qa-mkt"); arc = c.rc
    s = [row(c, P)]; r = []
    for x in ("disable", "disable", "enable", "enable"): r.append("%s rc=%s" % (x, cli(c, x, P)[3:4])); s.append(row(c, P))
    st = [(re.search(r"\b(enabled|disabled)\b", x) or ["無"])[0] for x in s]
    check("2a", arc == 0 and st == ["enabled", "disabled", "disabled", "enabled", "enabled"] and all(x.endswith("rc=0") for x in r), "`install %s@qa-mkt` → %s；list 的狀態依序（安裝、停用×2、啟用×2）=%s；%s" % (P, a, st, "、".join(r)))
    got = subprocess.run(["grep", "-rl", "QA-MKT-CONTENT", c.home], stdout=subprocess.PIPE).stdout.decode().split()
    check("2b", bool(got) and "1.2.3" in s[0], "外掛確實取自 marketplace：`marketplace add <目錄>` → %s；HOME 內的外掛內容 %d 檔；list：%s" % (add, len(got), s[0] or "（沒有）"))
    e = [(x, cli(c, "install", x), row(c, x.split("@")[0])) for x in ("no-such-plugin@qa-mkt", "no-such-two")]
    check("2c", all(not b.startswith("rc=0 ") and not l for _, b, l in e), "FR-063-01 marketplace 沒有的外掛要報錯且不註冊：" + "；".join("`install %s` → %s，list：%s" % (x, b, l or "無") for x, b, l in e))
def ac3():
    c = case("a3"); f = c.d + "/marketplace.json"; good = '{\n  "name": "qa-mkt",\n  "owner": {"name": "qa"},\n  "plugins": []\n}\n'
    put(f, good.replace('"owner": {"name": "qa"}', '"owner": {"name": }')); a = cli(c, "validate", f); loc = re.search(r"line 3\b.{0,12}column (\d+)|:3:(\d+)", c.err + c.out)
    put(f, good); b = cli(c, "validate", f)
    check("3", not a.startswith("rc=0 ") and bool(loc) and b.startswith("rc=0"), "第 3 行有語法錯誤的 marketplace.json → %s；改正後 → %s" % (a.replace(f, "<檔>"), b.replace(f, "<檔>")))
def ac45():
    c = case("a4"); d = c.home + "/.claude/skills/" + N; a = cli(c, "init", N); mf = [p for p in (d + "/plugin.json", d + "/.claude-plugin/plugin.json") if os.path.isfile(p)]
    try: man = json.load(open(mf[0]))
    except (IndexError, ValueError): man = {}
    v = cli(c, "validate", d)
    check("4a", a.startswith("rc=0") and os.path.isdir(d) and man.get("name") == N and man.get("version") and v.startswith("rc=0"), "`init %s` rc=%s；~/.claude/skills/%s/ 存在=%s；manifest=%s；`validate <目錄>` → %s" % (N, a[3:4], N, os.path.isdir(d), man, v.replace(d, "<目錄>")))
    s = skills(c, "s4"); listed = row(c, N)
    # 對照：設定指到同一目錄時看得到，證明探針有效、外掛內容也沒問題
    put(c.home + "/.ommd/settings.json", {"skills": {"paths": [c.home + "/.claude/skills"]}}); s2 = skills(c, "s4b")
    check("4b", N + " - " in s, "建立後下次啟動，預設設定 `/skill available` → %s；`plugin list`：%s（對照：settings 的 skills.paths 指到同一目錄時看得到=%s）" % (s, listed or "沒有列出", N + " - " in s2))
    i = cli(c, "install", d); l1 = row(c, N); u = cli(c, "uninstall", N); l2 = row(c, N); s3 = skills(c, "s5")
    check("5a", i.startswith("rc=0") and "enabled" in l1 and u.startswith("rc=0") and not l2 and not os.path.exists(d), "移除前 list：%s；`uninstall %s` → %s；移除後 list：%s；目錄仍存在=%s" % (l1 or "無", N, u, l2 or "無", os.path.exists(d)))
    check("5b", N + " - " in s2 and "No skills installed" in s3 and N + " - " not in s3, "同一設定（skills.paths）下新工作階段：移除前看得到=%s，移除後 → %s" % (N + " - " in s2, s3))
    z = cli(c, "uninstall", N); info("5c", "再移除一次 → " + z)
par([ac1, ac2, ac3, ac45], 4)
finish()
PY
