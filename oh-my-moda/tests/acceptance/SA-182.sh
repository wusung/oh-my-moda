#!/usr/bin/env bash
# SA-182 黑箱驗收（只含 REQ-182 AC-182-08、AC-182-11(c)，27fa45626 更正後的條文）。
# 觀察點：本機 stub 收到的請求內容是否含規則檔的標記字串。假 HOME、假金鑰；每個情境的專案自建 git repo。
# 用法：SA-182.sh <沙盒> [ommd]
set -u; SB=${1:?沙盒}; BIN=${2:-ommd}; HERE=$(cd "$(dirname "$0")" && pwd)
python3 -I - "$SB" "$BIN" "$HERE" SA-182 <<'PY'
import sys
sys.path.insert(0, sys.argv[3])
from qa_lib import *

READS = {}


def reader(r):
    """依序以 read 工具讀 READS[tag] 的檔案，全部讀完回 STUB-DONE。"""
    tag = next(t for t in READS if t in REQS and any(x is r for x in REQS[t]))
    files = READS[tag]
    n = sum(1 for m in r["req"]["messages"] if isinstance(m.get("content"), list) for b in m["content"] if isinstance(b, dict) and b.get("type") == "tool_result")
    if n < len(files):
        name = next(t for t in r["tools"] if t.lower() == "read")
        return {"tool": name, "input": {"path": files[n]}}
    return {"text": "STUB-DONE"}


def rule(paths, mark):
    return ("---\n%s\n---\n" % paths if paths else "") + "規則內容 %s\n" % mark


def mk(tag, files, links=(), reads=()):
    """files：{相對於情境目錄的路徑: 內容}；links：[(連結, 目標)]；reads：相對於 proj 的檔名。"""
    c = Case(tag, env={"OMMD_TRUST_WORKSPACE": "1"})
    subprocess.run(["git", "init", "-q", c.proj], check=True)
    for p, s in files.items():
        put(c.d + "/" + p, s)
    for link, target in links:
        os.makedirs(os.path.dirname(c.d + "/" + link), exist_ok=True)
        os.symlink(c.d + "/" + target, c.d + "/" + link)
    for f in reads:
        put(c.proj + "/" + f, "檔案內容 " + f + "\n")
    READS[tag] = [c.proj + "/" + f for f in reads]
    ANSWER[tag] = reader
    c.run("-p", "go", "--debug-file", c.d + "/debug.log")
    c.debug = open(c.d + "/debug.log", errors="replace").read() if os.path.exists(c.d + "/debug.log") else ""
    return c


def at(c, mark):
    """(第一個請求含標記, 最後一個請求含標記)"""
    has = [mark in json.dumps(r["req"], ensure_ascii=False) for r in c.reqs]
    return (has[0], has[-1]) if has else (None, None)


def ran(i, c, n):
    check(i, c.rc == 0 and len(c.reqs) == n + 1 and all(c.results for _ in [0] if n), "%s：rc=%s、請求 %d 次（預期 %d）" % (c.tag, c.rc, len(c.reqs), n + 1))


def results(c):
    """最後一個請求裡的工具結果（用來確認 read 真的成功）。"""
    return [(bool(b.get("is_error")), text_of(b.get("content"))[:60]) for m in c.reqs[-1]["req"]["messages"] if isinstance(m.get("content"), list)
            for b in m["content"] if isinstance(b, dict) and b.get("type") == "tool_result"]


def lines(c, rx):
    return [l for l in c.debug.splitlines() if re.search(rx, l, re.I)]


# AC-182-08：paths: [unclosed 是文字樣式
NAMES = ["foo.ts", "unclosed", "u"]
a = mk("sa182unclosed", {"proj/.claude/rules/bad.md": rule("paths: [unclosed", "MARK_UNCLOSED"),
                         "proj/.claude/rules/ctrl.md": rule('paths:\n  - "**/*.ts"', "MARK_TSRULE")}, reads=NAMES)
ran("08-run", a, len(NAMES))
info("08-read", results(a))
check("08a", at(a, "MARK_UNCLOSED")[0] is False, "paths: [unclosed 的規則啟動時不注入（第一個請求含標記=%s）" % at(a, "MARK_UNCLOSED")[0])
check("08b", at(a, "MARK_UNCLOSED")[1] is False, "讀 %s 後仍未注入（最後請求含標記=%s）" % (NAMES, at(a, "MARK_UNCLOSED")[1]))
check("08c", at(a, "MARK_TSRULE") == (False, True), "對照：同一情境的合法 paths 規則啟動時不注入、讀 foo.ts 後注入 %s" % (at(a, "MARK_TSRULE"),))

b = mk("sa182yamlbad", {"proj/.claude/rules/bad.md": rule("paths:\n  - **/*.ts", "MARK_YAMLBAD")})
ran("08-run2", b, 0)
check("08d", at(b, "MARK_YAMLBAD")[0] is True, "對照：清單項目寫成 - **/*.ts（frontmatter 失效）→ 啟動時注入=%s" % at(b, "MARK_YAMLBAD")[0])
hit = lines(b, r"frontmatter-error.*/bad\.md")
check("08e", len(hit) == 1, "--debug 輸出解析錯誤一行（相符 %d 行）：%s" % (len(hit), hit[:2]))
info("08-dbg", "[unclosed 情境的 debug 中提到 bad.md 的行：%s" % lines(a, r"bad\.md")[:4])

# AC-182-11(c)：使用者層外部連結直接載入；對照：同一目標由專案規則連結 → 不載入
ext = {"external/shared.md": rule(None, "MARK_EXT")}
u = mk("sa182userlink", ext, links=[("home/.claude/rules/link.md", "external/shared.md")])
p = mk("sa182projlink", ext, links=[("proj/.claude/rules/link.md", "external/shared.md")])
ran("11-run1", u, 0)
ran("11-run2", p, 0)
check("11c-user", at(u, "MARK_EXT")[0] is True, "使用者層外部連結、未設白名單 → 載入=%s" % at(u, "MARK_EXT")[0])
check("11c-proj", at(p, "MARK_EXT")[0] is False, "對照：同一目標由專案規則連結 → 載入=%s" % at(p, "MARK_EXT")[0])
info("11c-dbg", "專案連結的 debug 行：%s" % lines(p, r"link\.md|unapproved")[:3])

# FR-182-08（同條）：使用者層外部連結的規則含 paths 者照常按路徑載入
q = mk("sa182userpaths", {"external/shared.md": rule('paths:\n  - "**/*.ts"', "MARK_EXTP")},
       links=[("home/.claude/rules/link.md", "external/shared.md")], reads=["foo.ts"])
ran("11-run3", q, 1)
info("11-read", results(q))
check("11c-paths", at(q, "MARK_EXTP") == (False, True), "使用者層外部連結帶 paths：啟動不注入、讀 foo.ts 後注入 %s" % (at(q, "MARK_EXTP"),))


# ---- 補驗：AC-182-01～07、09、10、11(a)(b)、12～14 ----
def seq(calls):
    def f(r):
        n = sum(1 for m in r["req"]["messages"] if isinstance(m.get("content"), list) for b in m["content"] if isinstance(b, dict) and b.get("type") == "tool_result")
        if n < len(calls):
            return {"tool": next(t for t in r["tools"] if t.lower() == calls[n][0]), "input": calls[n][1]}
        return {"text": "STUB-DONE"}
    return f


def go(tag, files, calls=(), links=(), args=(), env=None, trust=True, **layers):
    """與 mk 相同，但可指定任意工具呼叫、旗標、環境變數與設定層。{D} 代換為情境目錄、{P} 代換為專案目錄。"""
    d = "%s/%s" % (ROOT, tag)

    def sub(x):
        return json.loads(json.dumps(x).replace("{D}", d).replace("{P}", d + "/proj"))

    e = {"OMMD_TRUST_WORKSPACE": "1"} if trust else {}
    e.update(sub(env or {}))
    c = Case(tag, env=e, **{k: sub(v) for k, v in layers.items()})
    subprocess.run(["git", "init", "-q", c.proj], check=True)
    for p, s in files.items():
        if isinstance(s, bytes):
            os.makedirs(os.path.dirname(d + "/" + p), exist_ok=True)
            open(d + "/" + p, "wb").write(s)
        else:
            put(d + "/" + p, s)
    for link, target in links:
        os.makedirs(os.path.dirname(d + "/" + link), exist_ok=True)
        os.symlink(target if target.startswith("/") or not target.startswith(("proj", "home", "external")) else d + "/" + target, d + "/" + link)
    ANSWER[tag] = seq(sub(list(calls)))
    c.run("-p", "go", "--permission-mode", "bypassPermissions", "--debug-file", d + "/debug.log", *sub(list(args)))
    c.debug = open(d + "/debug.log", errors="replace").read() if os.path.exists(d + "/debug.log") else ""
    return c


def body(c, i=-1):
    return json.dumps(c.reqs[i]["req"], ensure_ascii=False) if c.reqs else ""


def rd(p):
    return ("read", {"path": "{P}/" + p})


def paths(*ps):
    return "paths:\n" + "\n".join("  - '%s'" % p for p in ps)


def ok_run(c, calls):
    return c.rc == 0 and len(c.reqs) == calls + 1


def n_lines(c, rx):
    return len(lines(c, rx))


R = "proj/.claude/rules/"

# 01
c1 = go("ac01", {R + "a.md": rule(None, "MARK_A01")})
c1x = go("ac01x", {"proj/.claude/notes/a.md": rule(None, "MARK_A01")})
tagline = "<!-- project rule: %s/proj/.claude/rules/a.md -->" % c1.d
check("01", ok_run(c1, 0) and "MARK_A01" in body(c1) and tagline in body(c1), "啟動注入含內容=%s、標記含絕對路徑=%s" % ("MARK_A01" in body(c1), tagline in body(c1)))
check("01-ctrl", ok_run(c1x, 0) and "MARK_A01" not in body(c1x), "對照（檔案不在 rules/ 下）：注入=%s" % ("MARK_A01" in body(c1x)))

# 02：使用者規則取名 z、專案規則取名 a，只靠路徑字典序會排反
c2 = go("ac02", {"home/.claude/rules/z.md": rule(None, "MARK_USER02"), R + "a.md": rule(None, "MARK_PROJ02")})
b = body(c2)
i_u, i_p = b.find("MARK_USER02"), b.find("MARK_PROJ02")
check("02", 0 <= i_u < i_p and 0 <= b.find("<!-- user rule:") < b.find("<!-- project rule:"), "user 區塊先於 project（位置 %d < %d）" % (i_u, i_p))
c2x = go("ac02x", {R + "z.md": rule(None, "MARK_USER02"), R + "a.md": rule(None, "MARK_PROJ02")})
b = body(c2x)
check("02-ctrl", 0 <= b.find("MARK_PROJ02") < b.find("MARK_USER02"), "對照（z 改放專案層）：順序反過來=%s（偵測方式能分辨順序）" % (b.find("MARK_PROJ02") < b.find("MARK_USER02")))

# 03、04
api = {R + "api.md": rule(paths("src/api/**/*.ts"), "MARK_API"), "proj/src/api/x.ts": "x\n", "proj/src/other/x.ts": "x\n"}
c3 = go("ac03", api, [rd("src/api/x.ts"), rd("src/api/x.ts")])
cnt = body(c3).count("MARK_API")
check("03", ok_run(c3, 2) and "MARK_API" not in body(c3, 0) and "MARK_API" in body(c3, 1) and cnt == 1 and n_lines(c3, r"on-demand.*api\.md") == 1,
      "啟動不含=%s、第一次 read 後含=%s、讀兩次後注入計數=%d、debug on-demand 行數=%d" % ("MARK_API" not in body(c3, 0), "MARK_API" in body(c3, 1), cnt, n_lines(c3, r"on-demand.*api\.md")))
c3x = go("ac03x", api, [rd("src/other/x.ts")])
check("03-ctrl", ok_run(c3x, 1) and "MARK_API" not in body(c3x), "對照（read src/other/x.ts）：注入=%s" % ("MARK_API" in body(c3x)))
w = {R + "api.md": rule(paths("src/api/**/*.ts"), "MARK_API")}
c4 = go("ac04", w, [("write", {"path": "{P}/src/api/y.ts", "content": "y\n"})])
c4x = go("ac04x", w, [("write", {"path": "{P}/src/other/z.ts", "content": "z\n"})])
check("04", ok_run(c4, 1) and os.path.exists(c4.proj + "/src/api/y.ts") and "MARK_API" in body(c4), "Write src/api/y.ts 後注入=%s" % ("MARK_API" in body(c4)))
check("04-ctrl", ok_run(c4x, 1) and os.path.exists(c4x.proj + "/src/other/z.ts") and "MARK_API" not in body(c4x), "對照（Write src/other/z.ts）：注入=%s" % ("MARK_API" in body(c4x)))

# 05：每個命令一個獨立會話與專屬檔案、規則
TEXT = "".join("x %d\n" % i for i in range(1, 13))
YES = ["cat f", "cat -n f", "cat 'f'", "cat {P}/f", "head f", "head -n 5 f", "head -n5 f", "head -5 f", "head --lines=5 f", "head f -n 5", "tail -n 20 f",
       "sed -n '1,5p' f", "sed -n 5p f", "sed -ne 1p f", "nl f", "grep -n x f", "grep -A 3 x f", "rg x f", "FOO=bar cat f", "(cat f)", "cat f; echo x", "echo x && cat f"]
TWO = ["cat f && cat g", "head -n 5 f && head -n 5 g"]
NO = ["head -c 100 f", "tail -c 100 f", "tail -n +3 f", "head -q f", "head -n 0 f", "cat -A f", "cat -- f", "sed -n '5,$p' f", "sed -n '/x/p' f", "sed 1,5p f",
      "sed -i s/a/b/ f", "grep -c x f", "grep -l x f", "less f", "more f", "awk 1 f", "wc -l f", "/bin/cat f", "timeout 5 cat f",
      "cat f g", "cat f | head", "cat f > /dev/null", "cat f 2>&1", "cat < f", "cat f || true", "cat $PWD/f", "cat $(echo f)", "cat f*", "cd sub && cat ../f",
      "cat f; ls", "cat f && grep x g", "grep -n x f; echo x", "grep nomatch f", "cat f; false", "sed -n '100,200p' f"]
FG = {R + "f.md": rule(paths("/f"), "MARK_F05"), R + "g.md": rule(paths("/g"), "MARK_G05"), "proj/f": TEXT, "proj/g": TEXT, "proj/sub/keep": "k\n"}
CMDS = YES + TWO + NO
cases = par([lambda i=i, cmd=cmd: go("ac05-%02d" % i, FG, [("bash", {"command": cmd})]) for i, cmd in enumerate(CMDS)], 6)
bad = {"yes": [], "two": [], "no": [], "run": []}
for cmd, c in zip(CMDS, cases):
    got = ("MARK_F05" in body(c), "MARK_G05" in body(c))
    res = results(c) if c.reqs else []
    if not (ok_run(c, 1) and res):
        bad["run"].append(cmd)
    if cmd in YES and got != (True, False):
        bad["yes"].append((cmd, got, res))
    if cmd in TWO and got != (True, True):
        bad["two"].append((cmd, got, res))
    if cmd in NO and got != (False, False):
        bad["no"].append((cmd, got, res))
    info("05-cmd", "%s｜注入 f=%s g=%s｜工具 %s" % (cmd, got[0], got[1], [(r[0], r[1][:30]) for r in res]))
check("05-run", not bad["run"], "%d 個命令都實際執行並回傳結果；未成立：%s" % (len(CMDS), bad["run"]))
check("05-yes", not bad["yes"], "觸發清單 %d 個；不符：%s" % (len(YES), bad["yes"]))
check("05-two", not bad["two"], "觸發兩個檔案 %d 個；不符：%s" % (len(TWO), bad["two"]))
check("05-no", not bad["no"], "不觸發清單 %d 個；不符：%s" % (len(NO), bad["no"]))
m = lines(cases[CMDS.index("cat f")], r"bash-read-match .*/f\b")
nm = lines(cases[CMDS.index("cat f | head")], r"bash-read-nomatch")
check("05-debug", len(m) >= 1 and len(nm) >= 1, "debug：bash-read-match %d 行、bash-read-nomatch %d 行：%s" % (len(m), len(nm), [x[25:80] for x in m[:1] + nm[:1]]))

# 06
for tag, fm in (("str", 'paths: "src/**/*.{ts,tsx}"'), ("list", 'paths:\n  - "src/**/*.{ts,tsx}"')):
    fs = {R + "r.md": rule(fm, "MARK_B06"), "proj/src/a/m.tsx": "m\n", "proj/src/a/m.js": "m\n"}
    y = go("ac06-" + tag, fs, [rd("src/a/m.tsx")])
    n = go("ac06-" + tag + "x", fs, [rd("src/a/m.js")])
    check("06-" + tag, ok_run(y, 1) and "MARK_B06" in body(y) and "MARK_B06" not in body(y, 0), "%s 寫法：read .tsx 後注入=%s" % (tag, "MARK_B06" in body(y)))
    check("06-%s-ctrl" % tag, ok_run(n, 1) and "MARK_B06" not in body(n), "對照（read .js）：注入=%s" % ("MARK_B06" in body(n)))
fs = {R + "r.md": rule(paths("photos [2024/**", "**/*.md"), "MARK_BR06"), "proj/photos [2024/a.png": "p\n", "proj/n.md": "n\n"}
y = go("ac06-br", fs, [rd("photos [2024/a.png")])
o = go("ac06-br2", fs, [rd("n.md")])
check("06-bracket", ok_run(y, 1) and not results(y)[0][0] and "MARK_BR06" not in body(y), "[ 不成對的 pattern 不匹配：read 成功、注入=%s" % ("MARK_BR06" in body(y)))
check("06-bracket-ctrl", ok_run(o, 1) and "MARK_BR06" in body(o), "對照（同清單 **/*.md）：注入=%s" % ("MARK_BR06" in body(o)))


# 07：一個 pattern 展開 1,000 個（預算內）對 1,001 個（超出）
def budget(k):
    pat = "{%s}.dat" % ",".join("b%d" % i for i in range(k))
    return go("ac07-%d" % k, {R + "r.md": rule(paths(pat, "**/*.md"), "MARK_B07"), "proj/b7.dat": "d\n", "proj/n.md": "n\n"}, [rd("b7.dat"), rd("n.md")])


lo, hi = budget(1000), budget(1001)
check("07-ctrl", ok_run(lo, 2) and "MARK_B07" in body(lo, 1), "對照（1,000 個）：read b7.dat 後即注入=%s" % ("MARK_B07" in body(lo, 1)))
check("07", ok_run(hi, 2) and not results(hi)[0][0] and "MARK_B07" not in body(hi, 1), "1,001 個：read b7.dat 後注入=%s、rc=%s、有回覆=%s" % ("MARK_B07" in body(hi, 1), hi.rc, "STUB-DONE" in hi.out))
check("07-other", "MARK_B07" in body(hi, 2), "超出預算時同清單其他 pattern（**/*.md）照常：%s" % ("MARK_B07" in body(hi, 2)))
info("07-dbg", "超出預算的 debug 行：%s" % [x[25:200] for x in lines(hi, r"budget|預算|expan|展開")][:2])

# 09
fs = {"home/.claude/rules/u.md": rule(None, "MARK_U09"), R + "p.md": rule(None, "MARK_P09"), R + "q.md": rule(paths("**/*.ts"), "MARK_Q09"), "proj/x.ts": "x\n"}
y = go("ac09", fs, [rd("x.ts")], args=["--setting-sources", "user"])
n = go("ac09x", fs, [rd("x.ts")], args=["--setting-sources", "user,project"])
g = lambda c: ("MARK_U09" in body(c), "MARK_P09" in body(c), "MARK_Q09" in body(c))
check("09", ok_run(y, 1) and g(y) == (True, False, False), "--setting-sources user：(user, project 啟動, project 按需)=%s" % (g(y),))
check("09-ctrl", ok_run(n, 1) and g(n) == (True, True, True), "對照 user,project：%s" % (g(n),))


# 10
def ex(pats):
    return {"claudeMdExcludes": pats}


fs = {R + "p.md": rule(None, "MARK_P10"), "home/.claude/rules/u.md": rule(None, "MARK_U10")}
y = go("ac10", fs, user=ex(["{P}/.claude/rules/**"]))
n = go("ac10x", fs, user=ex(["{P}/.claude/nothing/**"]))
check("10", "MARK_P10" not in body(y) and "MARK_U10" in body(y), "排除 <proj>/.claude/rules/**：專案規則注入=%s、使用者規則仍在=%s" % ("MARK_P10" in body(y), "MARK_U10" in body(y)))
check("10-ctrl", "MARK_P10" in body(n), "對照（排除不相干路徑）：注入=%s" % ("MARK_P10" in body(n)))
fs = {"proj/shared/target.md": rule(None, "MARK_L10")}
lk = [(R + "link.md", "proj/shared/target.md")]
for tag, pat in (("link", "{P}/.claude/rules/link.md"), ("target", "{P}/shared/target.md"), ("none", "{P}/shared/other.md")):
    c = go("ac10-" + tag, fs, links=lk, user=ex([pat]))
    want = tag == "none"
    check("10-sym-" + tag, ok_run(c, 0) and ("MARK_L10" in body(c)) == want, "symlink 規則，排除 %s：注入=%s（預期 %s）" % (pat, "MARK_L10" in body(c), want))

# 11(a)
ext = {"external/e.md": rule(None, "MARK_E11")}
el = [(R + "e.md", "external/e.md")]
c = go("ac11a", ext, links=el)
u = lines(c, r"external-unapproved")
check("11a-unapproved", ok_run(c, 0) and "MARK_E11" not in body(c) and len(u) == 1, "外部、未列白名單：注入=%s、debug external-unapproved %d 行" % ("MARK_E11" in body(c), len(u)))
c = go("ac11a-in", {"proj/shared/e.md": rule(None, "MARK_E11")}, links=[(R + "e.md", "proj/shared/e.md")])
check("11a-inside", ok_run(c, 0) and "MARK_E11" in body(c), "對照（目標在專案內）：注入=%s" % ("MARK_E11" in body(c)))
c = go("ac11a-loop", {R + "ok.md": rule(None, "MARK_OK11")}, links=[(R + "a.md", "b.md"), (R + "b.md", "a.md"), (R + "d/back", "..")])
lp = lines(c, r"\[rules\].*/rules/(a\.md|b\.md|d/back)$")
check("11a-loop", c.rc == 0 and "MARK_OK11" in body(c) and body(c).count("MARK_OK11") == 1 and len(lp) == 3, "循環連結（a↔b、目錄回指）：rc=%s、正常規則注入 %d 次、debug 中三個循環連結的行 %d 行：%s" % (c.rc, body(c).count("MARK_OK11"), len(lp), [x.split("[rules] ")[1].split("/proj/")[0][:40] + " " + x.rsplit("/rules/", 1)[1] for x in lp]))
c = go("ac11a-net", {}, links=[(R + "n.md", "/net/qa-nohost/n.md")], user={"trustedExternalRules": ["/net/", "/net/qa-nohost/n.md"]})
info("11a-net", "網路路徑連結（目標不存在，無法以內容分辨）：rc=%s、debug=%s" % (c.rc, [x[25:220] for x in lines(c, r"n\.md|network|/net")][:3]))


# 11(b)
def wl(entry):
    return {"trustedExternalRules": [entry]}


for tag, entry in (("abs", "{D}/external/e.md"), ("dir", "{D}/external/")):
    c = go("ac11b-" + tag, ext, links=el, user=wl(entry))
    a_ = lines(c, r"external-approved")
    check("11b-" + tag, ok_run(c, 0) and "MARK_E11" in body(c) and len(a_) == 1, "user 層白名單（%s）：注入=%s、external-approved %d 行" % (tag, "MARK_E11" in body(c), len(a_)))
c = go("ac11b-miss", ext, links=el, user=wl("{D}/external/other.md"))
check("11b-miss", "MARK_E11" not in body(c), "對照（白名單列別的檔案）：注入=%s" % ("MARK_E11" in body(c)))
pf = {"external/e.md": rule(paths("**/*.ts"), "MARK_EP11"), "proj/x.ts": "x\n"}
c = go("ac11b-paths", pf, [rd("x.ts")], links=el, user=wl("{D}/external/"))
check("11b-paths", ok_run(c, 1) and "MARK_EP11" not in body(c, 0) and "MARK_EP11" not in body(c), "白名單內但帶 paths：啟動與 read 後注入=%s／%s" % ("MARK_EP11" in body(c, 0), "MARK_EP11" in body(c)))
c = go("ac11b-pathsin", {"proj/shared/e.md": pf["external/e.md"], "proj/x.ts": "x\n"}, [rd("x.ts")], links=[(R + "e.md", "proj/shared/e.md")])
check("11b-paths-ctrl", "MARK_EP11" in body(c), "對照（同一規則、目標在專案內）：read 後注入=%s" % ("MARK_EP11" in body(c)))
for tag, trust in (("proj-trusted", True), ("proj-untrusted", False)):
    c = go("ac11b-" + tag, ext, links=el, trust=trust, project=wl("{D}/external/"))
    check("11b-" + tag, c.rc == 0 and len(c.reqs) == 1 and "MARK_E11" not in body(c), "project 層白名單無效（%s）：rc=%s、注入=%s" % ("資料夾已信任" if trust else "未信任", c.rc, "MARK_E11" in body(c)))
c = go("ac11b-managed", ext, links=el, managed=wl("{D}/external/"))
check("11b-managed", ok_run(c, 0) and "MARK_E11" in body(c) and lines(c, r"external-approved"), "managed 層白名單有效：注入=%s" % ("MARK_E11" in body(c)))

# 13
good = {R + "ok.md": rule(None, "MARK_OK13")}
c = go("ac13", dict(good, **{R + "bin.md": b"MARK_BIN13 \xff\xfe\x80\n"}))
warn = [x for x in c.err.splitlines() if "bin.md" in x]
check("13", c.rc == 0 and "STUB-DONE" in c.out and len(warn) == 1 and "MARK_BIN13" not in body(c) and "MARK_BIN13" not in c.err and "MARK_OK13" in body(c),
      "非 UTF-8：rc=%s、警告 %d 行（%s）、該規則注入=%s、其他規則注入=%s、警告不含內容=%s" % (c.rc, len(warn), warn[:1], "MARK_BIN13" in body(c), "MARK_OK13" in body(c), "MARK_BIN13" not in c.err))
c = go("ac13x", dict(good, **{R + "bin.md": b"MARK_BIN13 ok\n"}))
check("13-ctrl", "MARK_BIN13" in body(c) and "bin.md" not in c.err, "對照（同檔改為合法 UTF-8）：注入=%s、無警告=%s" % ("MARK_BIN13" in body(c), "bin.md" not in c.err))

# 14
fs = {"dir2/.claude/rules/plain.md": rule(None, "MARK_D14"), "dir2/.claude/rules/scoped.md": rule(paths("**/*.ts"), "MARK_S14"),
      R + "scoped.md": rule(paths("**/*.ts"), "MARK_PS14"), "dir2/x.ts": "x\n", "proj/x.ts": "x\n"}
calls = [("read", {"path": "{D}/dir2/x.ts"}), rd("x.ts")]
y = go("ac14", fs, calls, args=["--add-dir", "{D}/dir2"], env={"CLAUDE_CODE_ADDITIONAL_DIRECTORIES_CLAUDE_MD": "1"})
n = go("ac14x", fs, calls, args=["--add-dir", "{D}/dir2"])
g = lambda c: ("MARK_D14" in body(c), "MARK_S14" in body(c), "MARK_PS14" in body(c))
check("14", ok_run(y, 2) and g(y) == (True, False, True), "有環境變數：(dir2 無 paths, dir2 有 paths, 專案 paths 規則)=%s（兩次 read=%s）" % (g(y), [r[0] for r in results(y)]))
check("14-ctrl", ok_run(n, 2) and g(n) == (False, False, True), "對照（沒有環境變數）：%s" % (g(n),))


# 12：互動 /compact 後再次 read
def compact_stub(r):
    last = r["last"]
    for key in ("READ-ONE", "READ-TWO"):
        if key in last and not r["results"]:
            return {"tool": next(t for t in r["tools"] if t.lower() == "read"), "input": {"path": compact_stub.path}}
    return {"text": "REPLY-%d" % len(REQS[compact_stub.tag])}


def compact(tag, do_compact):
    c = Case(tag, env={"OMMD_TRUST_WORKSPACE": "1"})
    subprocess.run(["git", "init", "-q", c.proj], check=True)
    put(c.d + "/" + R + "r.md", rule(paths("**/*.ts"), "MARK_C12"))
    put(c.proj + "/x.ts", "x\n")
    compact_stub.path, compact_stub.tag = c.proj + "/x.ts", tag
    ANSWER[tag] = compact_stub
    c.tui("--permission-mode", "bypassPermissions", "--debug-file", c.d + "/debug.log")

    def turn(text, n):
        c.key(text)
        end = time.time() + 30
        while time.time() < end and len(c.reqs) < n:
            time.sleep(0.2)
        time.sleep(2)

    up = c.wait(PROMPT, 30)
    turn("READ-ONE", 2)
    turn("filler question", 3)
    if do_compact:
        turn("/compact", 4)
    base = len(c.reqs)
    turn("READ-TWO", base + 2)
    c.key("/exit")
    time.sleep(1)
    c.debug = open(c.d + "/debug.log", errors="replace").read()
    c.base, c.up = base, up
    return c


for tag, do in (("ac12", True), ("ac12x", False)):
    c = compact(tag, do)
    od = n_lines(c, r"on-demand.*r\.md")
    two = [json.dumps(r["req"], ensure_ascii=False).count("MARK_C12") for r in c.reqs]
    ok = c.up and len(c.reqs) == c.base + 2 and two[1] == 1
    if do:
        check("12", ok and od == 2 and two[c.base] == 0 and two[-1] == 1, "/compact 後：on-demand %d 行、各請求中的標記次數=%s（第 %d 個起為第二次 read 回合）" % (od, two, c.base + 1))
    else:
        check("12-ctrl", ok and od == 1 and two[-1] == 1, "對照（沒有 /compact）：on-demand %d 行、各請求中的標記次數=%s" % (od, two))
finish()
PY
