#!/usr/bin/env bash
# 驗收腳本 D-254（條文：/home/ubuntu/Workspace/oh-my-moda/oh-my-moda/docs/requirements/backlog.md 的 D-254 列；沒有 REQ）。
# 用法：bash <本檔> <沙盒路徑> <執行檔名，例 ommd>。約 1 分鐘。需要主機有 bwrap。沙盒不得位於 /tmp。
# 兩個 ommd -p 行程共用同一個專案目錄，各由 127.0.0.1 stub 要求執行一個沙箱命令；命令停在原地等放行檔，藉此固定重疊與結束順序。
set -u; SB=$(cd "${1:?沙盒}" && pwd -P) || exit 2; BIN=$(command -v "${2:-ommd}") || { echo "找不到 ${2:-ommd}"; exit 2; }
HERE=$(cd "$(dirname "${BASH_SOURCE[0]}")" && pwd); cd "$SB" || exit 2
SHELL=/bin/bash exec python3 -I - "$SB" "$BIN" "$HERE" D-254 <<'PY'
import itertools, sys
sys.path.insert(0, sys.argv[3])
from qa_lib import *

# 放行後的探針：寫得進 .claude 的設定檔＝保護失效（關閉沙箱的對照寫得進）
PROBE = "mkdir -p .claude; for f in settings.json settings.local.json; do if (echo QA-X > .claude/$f) 2>/dev/null; then echo WROTE-$f; else echo DENIED-$f; fi; done"


def cmd(n):
    return "touch .qa-up-%s; i=0; while [ ! -e .qa-go-%s ] && [ $i -lt 600 ]; do sleep 0.05; i=$((i+1)); done; %s" % (n, n, PROBE)


def bash_name(r):
    return next(t for t in r["tools"] if t.lower() == "bash")


def make(tag, proj, sandbox=True, command=""):
    def answer(r):
        if r["results"]:
            return {"text": "STUB-DONE"}
        return {"tool": bash_name(r), "input": {"command": command, "description": "qa " + tag}}
    c = Case(tag, answer, env={"OMMD_TRUST_WORKSPACE": "1"}, user={"sandbox": {"enabled": sandbox, "failIfUnavailable": sandbox, "allowUnsandboxedCommands": False}})
    c.proj = proj
    return c


def wait_file(p, t=30):
    end = time.time() + t
    while time.time() < end:
        if os.path.exists(p):
            return True
        time.sleep(0.02)
    return False


def tree(proj):
    """專案內除了本腳本的記號檔以外的所有項目。"""
    out = []
    for r, ds, fs in os.walk(proj):
        if ".git" in ds:
            ds.remove(".git")
        for x in ds:
            out.append(os.path.relpath(os.path.join(r, x), proj) + "/")
        out += [os.path.relpath(os.path.join(r, x), proj) for x in fs if not x.startswith(".qa-")]
    return sorted(out)


def rnd(tag, n, order, setup=None, during=None, sandbox=True):
    """啟動 n 個沙箱命令（依序 0..n-1），再依 order 逐一放行結束。"""
    proj = "%s/%s-shared/proj" % (ROOT, tag)
    os.makedirs(proj)
    if setup:
        setup(proj)
    res = {"proj": proj, "ok": True, "steps": [], "probes": [], "during": None}
    cs, ts = [], []
    for i in range(n):
        c = make("%s-%d" % (tag, i), proj, sandbox, cmd(i))
        th = threading.Thread(target=c.run, args=("-p", "go", "--permission-mode", "bypassPermissions"))
        th.start()
        cs.append(c)
        ts.append(th)
        res["ok"] &= wait_file("%s/.qa-up-%d" % (proj, i))
    res["during"] = tree(proj)
    if during:
        during(proj)
    left = set(range(n))
    for i in order:
        put("%s/.qa-go-%d" % (proj, i), "")
        ts[i].join()
        left.discard(i)
        res["probes"] += [text_of(x.get("content")) for x in cs[i].results]
        res["ok"] &= cs[i].rc == 0 and "STUB-DONE" in cs[i].out
        res["steps"].append((i, sorted(left), tree(proj)))
    res["final"] = tree(proj)
    return res


def denied(r, n):
    return len(r["probes"]) == n and all("DENIED-settings.json" in p and "DENIED-settings.local.json" in p and "WROTE" not in p for p in r["probes"])


def held(r):
    """還有命令在執行時 .claude/ 仍在。"""
    return all(".claude/" in t for _, left, t in r["steps"] if left)


def brief(rs, label):
    r = rs[0]
    return "%s 第 1 輪：執行中 %s；逐步 %s；結束後 %s" % (label, r["during"], [(i, left, t) for i, left, t in r["steps"]], r["final"])


N = 20
for label, order, key in (("先開始先結束", (0, 1), "1"), ("先開始後結束", (1, 0), "2")):
    rs = par([(lambda k=k: rnd("o%s-%d" % (key, k), 2, order)) for k in range(N)], 4)
    bad = [r["final"] for r in rs if r["final"]]
    check(key, all(r["ok"] for r in rs) and not bad, "%s %d 次：有殘留 %d 次%s；%d 次都正常完成=%s" % (label, N, len(bad), "（例 %s）" % bad[0] if bad else "", N, all(r["ok"] for r in rs)))
    miss = sum(not (held(r) and denied(r, 2)) for r in rs)
    check("3-" + key, not miss, "%s %d 次：另一命令結束後 .claude/ 仍在、仍在執行的命令寫不進 settings.json／settings.local.json；不成立 %d 次；探針例 %s" % (label, N, miss, one(rs[0]["probes"], 200)))
    info(key, brief(rs, label))

k = rnd("off", 2, (0, 1), sandbox=False)
check("對照-沙箱關閉", k["ok"] and not k["during"] and any("WROTE-settings.json" in p for p in k["probes"]) and ".claude/settings.json" in k["final"],
      "只改 sandbox.enabled=false：執行中專案內容 %s（沒有 .claude）；同一探針=%s；結束後 %s" % (k["during"], one(k["probes"], 120), k["final"]))


def mk_user(*ds):
    def f(proj):
        for d in ds:
            os.makedirs(proj + "/" + d)
    return f


for label, order, key in (("先開始先結束", (0, 1), "a"), ("先開始後結束", (1, 0), "b")):
    rs = par([(lambda i=i: rnd("u%s-%d" % (key, i), 2, order, setup=mk_user(".claude"))) for i in range(5)], 4)
    check("4" + key, all(r["ok"] and r["final"] == [".claude/"] and denied(r, 2) for r in rs), "使用者原有的空 .claude，%s 5 次：結束後 %s" % (label, sorted({str(r["final"]) for r in rs})))
OTHERS = (".claude", ".ommd", ".vscode", ".idea", ".husky")
r = rnd("u-others", 2, (0, 1), setup=mk_user(*OTHERS))
check("4c", r["ok"] and r["final"] == sorted(d + "/" for d in OTHERS), "使用者原有的多個空目錄 %s：結束後 %s" % (list(OTHERS), r["final"]))

for label, order, key in (("先開始先結束", (0, 1), "a"), ("先開始後結束", (1, 0), "b")):
    r = rnd("w" + key, 2, order, during=lambda p: put(p + "/.claude/mine.txt", "user data"))
    ok = r["ok"] and r["final"] == [".claude/", ".claude/mine.txt"] and open(r["proj"] + "/.claude/mine.txt").read() == "user data"
    check("5" + key, ok, "執行期間在 .claude 寫入 mine.txt，%s：結束後 %s" % (label, r["final"]))
    # 使用者之後刪掉檔案再跑一次沙箱命令：目錄仍應保留
    os.remove(r["proj"] + "/.claude/mine.txt")
    s = make("w%s-again" % key, r["proj"], True, "true").run("-p", "go", "--permission-mode", "bypassPermissions")
    check("5%s-後續" % key, s.rc == 0 and "STUB-DONE" in s.out and tree(r["proj"]) == [".claude/"], "刪除 mine.txt 後再跑一個沙箱命令：%s" % tree(r["proj"]))

perms = list(itertools.permutations(range(3)))
rs = par([(lambda i=i, o=o: rnd("t%d" % i, 3, o)) for i, o in enumerate(perms)], 3)
check("6", all(r["ok"] and not r["final"] and held(r) and denied(r, 3) for r in rs),
      "三個命令重疊、%d 種結束順序：結束後殘留 %s；執行中保護不成立 %d 種" % (len(perms), [(o, r["final"]) for o, r in zip(perms, rs) if r["final"]] or "無", sum(not (held(r) and denied(r, 3)) for r in rs)))


def git_init(proj):
    subprocess.run(["timeout", "20", "git", "init", "-q", proj], check=True, env=dict(os.environ, HOME=ROOT))


for label, order, key in (("先開始先結束", (0, 1), "a"), ("先開始後結束", (1, 0), "b")):
    rs = par([(lambda i=i: rnd("g%s-%d" % (key, i), 2, order, setup=git_init)) for i in range(5)], 4)
    check("7" + key, all(r["ok"] and not r["final"] and denied(r, 2) for r in rs), "專案是 git repo，%s 5 次：結束後（不含 .git）%s" % (label, sorted({str(r["final"]) for r in rs})))


# 同一個會話內重疊：背景沙箱命令先開始、後結束，期間跑一個前景沙箱命令
def session(tag):
    proj = "%s/%s-shared/proj" % (ROOT, tag)
    os.makedirs(proj)
    calls = [{"command": cmd("bg"), "run_in_background": True, "description": "bg"},
             {"command": "while [ ! -e .qa-up-bg ]; do sleep 0.05; done; echo FG-DONE", "description": "fg"},
             {"command": "ls -a; touch .qa-go-bg; sleep 2; echo END", "description": "release"}]
    seen = []

    def answer(r):
        n = len([1 for m in r["req"]["messages"] if isinstance(m.get("content"), list) for b in m["content"] if isinstance(b, dict) and b.get("type") == "tool_result"])
        seen.append(tree(proj))
        return {"tool": bash_name(r), "input": calls[n]} if n < len(calls) else {"text": "STUB-DONE"}
    c = make(tag, proj)
    ANSWER[tag] = answer
    c.run("-p", "go", "--permission-mode", "bypassPermissions")
    return c, seen, tree(proj), proj


c, seen, final, proj = session("sess")
res = [one(text_of(b.get("content")), 80) for m in c.reqs[-1]["req"]["messages"] if isinstance(m.get("content"), list) for b in m["content"] if isinstance(b, dict) and b.get("type") == "tool_result"]
check("8", c.rc == 0 and "STUB-DONE" in c.out and os.path.exists(proj + "/.qa-up-bg") and len(seen) == 4 and ".claude/" in seen[2] and not final,
      "同一會話背景＋前景沙箱命令重疊：各次請求時的專案內容 %s；結束後 %s；tool_result %s" % (seen, final, res))
finish()
PY
