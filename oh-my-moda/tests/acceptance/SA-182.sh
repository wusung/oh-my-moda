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
finish()
PY
