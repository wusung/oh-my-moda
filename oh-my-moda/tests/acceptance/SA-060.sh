#!/usr/bin/env bash
# 驗收腳本 SA-060（REQ-060 `ommd ultrareview`）。用法：bash <本檔> <沙盒路徑> <執行檔>
# 編號＝AC-060-NN。假 moda 端點（127.0.0.1，記錄每個請求的到達與回覆時間）＋PATH 上的假 gh（只記錄參數，不連網）＋沙盒 git repo。
# 約 70 秒（AC-060-09 需等滿 --timeout 1）。12、13 依 REQ 一併測。
set -u; SB=${1:?沙盒}; BIN=${2:-ommd}; HERE=$(cd "$(dirname "$0")" && pwd); cd "$SB" || exit 2
python3 -I - "$SB" "$BIN" "$HERE" SA-060 <<'PY'
import sys
sys.path.insert(0, sys.argv[3])
from qa_lib import *
import qa_lib

FOCUS = [("correctness", "correctness bugs"), ("security", "security bugs"), ("conventions", "repository conventions"), ("regression", "missing tests")]


class StubError(Exception):
    pass


class H(qa_lib.Handler):
    def do_POST(self):
        try:
            super().do_POST()
        except StubError as e:
            b = json.dumps({"type": "error", "error": {"type": "api_error", "message": str(e)}}).encode()
            self.send_response(500)
            self.send_header("content-type", "application/json")
            self.send_header("content-length", str(len(b)))
            self.end_headers()
            self.wfile.write(b)


qa_lib.SERVER.RequestHandlerClass = H


def F(file, line, summary, fix, *tags):
    return {"file": file, "line": line, "summary": summary, "suggestion": fix, "tags": list(tags)}


F1 = F("calc.py", 2, "QA-BUG-DIV divides by zero when n is 0", "QA-FIX-DIV guard n == 0")
F2 = F("calc.py", 5, "QA-BUG-SHELL passes user input to a shell", "QA-FIX-SHELL use a list argv", "Security")
F3 = F("calc.py", 1, "QA-BUG-RULE breaks the AGENTS.md rule", "QA-FIX-RULE rename it", "Nit")
F4 = F("calc.py", 2, "QA-BUG-REJECT not a real problem", "QA-FIX-REJECT none")


def role(r):
    if "You are verifying code review findings" in r["last"]:
        return "verify"
    for name, key in FOCUS:
        if re.search(r"report only [^\n]*" + key, r["last"]):
            return name
    return "other"


def stub(by_role, delay=0.0, verify_delay=0.0, errors=(), reject=()):
    """by_role：角色→findings；errors 內的角色回 HTTP 500；驗證代理保留說明不含 reject 的項目。"""
    def f(r):
        r["t0"], r["role"] = time.time(), role(r)
        time.sleep(verify_delay if r["role"] == "verify" else delay)
        r["t1"] = time.time()
        if r["role"] in errors:
            raise StubError("QA-STUB-500")
        if r["role"] == "verify":
            items = re.findall(r"^(\d+)\. (.*)$", r["last"].split("<findings>")[1].split("</findings>")[0], re.M)
            return {"text": json.dumps([int(n) for n, s in items if not any(x in s for x in reject)])}
        return {"text": json.dumps(by_role.get(r["role"], []))}
    return f


NORMAL = {"correctness": [F1, F4], "security": [F2], "conventions": [F3], "regression": [F1]}
GH = """#!/usr/bin/python3 -I
import json, os, sys
d = os.path.dirname(os.path.dirname(os.path.abspath(__file__)))
open(d + "/gh.jsonl", "a").write(json.dumps(sys.argv[1:]) + "\\n")
if sys.argv[1:3] == ["pr", "diff"]:
    if os.path.exists(d + "/gh-fail"):
        sys.stderr.write("QA-GH-FAIL no pull requests found\\n"); sys.exit(1)
    sys.stdout.write(open(d + "/pr.diff").read())
"""
PRDIFF = """diff --git a/pr_only.py b/pr_only.py
new file mode 100644
--- /dev/null
+++ b/pr_only.py
@@ -0,0 +1,2 @@
+def f(n):
+    return QA_PR_MARK / n
"""


class C(Case):
    def __init__(self, tag, answer, change=True, trust=True):
        super().__init__(tag, answer)
        os.makedirs(self.d + "/bin")
        for name in ("gh", "glab"):
            put(self.d + "/bin/" + name, GH)
            os.chmod(self.d + "/bin/" + name, 0o755)
        put(self.d + "/pr.diff", PRDIFF)
        self.env["PATH"] = self.d + "/bin:" + self.env["PATH"]
        self.env["CLAUDE_CODE_MAX_RETRIES"] = "1"   # v0.11.0 起 5xx 預設重試 10 次（D-106），會超過等待時限；用 docs/usage.md 記載的設定降為 1 次，之前的版本會忽略它
        put(self.home + "/.gitconfig", "[user]\n\tname = qa\n\temail = qa@example.invalid\n[init]\n\tdefaultBranch = main\n")
        self.git("init", "-q", "-b", "main")
        put(self.proj + "/calc.py", "def total(xs):\n    return sum(xs)\n")
        put(self.proj + "/AGENTS.md", "QA-RULE-MARK: function names must be verbs.\n")
        self.commit("base")
        self.git("checkout", "-q", "-b", "feat")
        if change:
            put(self.proj + "/calc.py", "def avg(xs, n):\n    return sum(xs) / n  # QA_FEAT_MARK\n\ndef run(cmd):\n    __import__('os').system(cmd)\n")
            self.commit("feat")
            # main 在分岔之後另有 commit；工作樹另有未提交變更：兩者都不屬於 merge-base..HEAD
            self.git("checkout", "-q", "main")
            put(self.proj + "/main_only.py", "QA_MAIN_AFTER_FORK = 1\n")
            self.commit("main after fork")
            self.git("checkout", "-q", "feat")
            put(self.proj + "/AGENTS.md", "QA-RULE-MARK: function names must be verbs.\nQA_UNCOMMITTED\n")

    def git(self, *a):
        return subprocess.run(["git", *a], cwd=self.proj, env=self.env, check=True, stdout=subprocess.PIPE).stdout.decode()

    def commit(self, m):
        self.git("add", "-A")
        self.git("commit", "-q", "-m", m)

    def go(self, *a, t=60):
        s = time.time()
        self.run("ultrareview", *a, t=t)
        self.sec = time.time() - s
        with open(self.d + "/requests.txt", "w") as f:
            for r in self.reqs:
                f.write("%s 到達 %.3f 回覆 %s\n%s\n%s\n" % (r.get("role"), r.get("t0", 0) - s, "%.3f" % (r["t1"] - s) if "t1" in r else "未回", r["last"], "=" * 40))
        self.start = s
        return self

    def roles(self):
        return [r.get("role") for r in self.reqs]

    def times(self):
        return "；".join("%s 到達 %.2fs 回覆 %s" % (r.get("role"), r.get("t0", 0) - self.start, "%.2fs" % (r["t1"] - self.start) if "t1" in r else "未回") for r in self.reqs)

    def diffs(self):
        return [r["last"].split("<diff>\n", 1)[-1].rsplit("\n</diff>", 1)[0].strip() for r in self.reqs]

    @property
    def gh(self):
        p = self.d + "/gh.jsonl"
        return [json.loads(l) for l in open(p)] if os.path.exists(p) else []

    def tail(self):
        return "rc=%s（%.1f 秒）stdout=%r stderr=%r" % (self.rc, self.sec, one(self.out, 260), one(self.err, 260))


FOUR = sorted(n for n, _ in FOCUS)


def has(out, *fs):
    return all("%s:%s" % (f["file"], f["line"]) in out and f["summary"] in out and f["suggestion"] in out for f in fs)


def ac1_2():
    c = C("a1", stub(NORMAL))
    c.run("--help")
    check("1a", c.rc == 0 and re.search(r"^\s+ultrareview\s", c.out, re.M), "ommd --help 命令清單列出 ultrareview：%s" % one("".join(re.findall(r"^\s+ultrareview.*$", c.out, re.M))))
    c.run("help", "ultrareview")
    check("1b", c.rc == 0 and "unrecognized subcommand" not in c.out + c.err and "ultrareview" in c.out, "ommd help ultrareview：rc=%s %s" % (c.rc, one(c.out + c.err, 160)))
    c.run("ultrareview", "--help")
    miss = [o for o in ("--json", "--post", "--no-post", "--timeout", "--trust-workspace") if not re.search(r"^\s+(-\w, )?" + o + r"\b", c.out, re.M)]
    usage = "".join(re.findall(r"^Usage:.*$", c.out, re.M))
    check("2", c.rc == 0 and not miss and "ultrareview" in usage and "[target]" in usage and "Usage: ommd [OPTIONS] [PROMPT]" not in c.out, "ultrareview --help：rc=%s %s；缺少的選項=%s" % (c.rc, usage, miss))
    put(c.d + "/help.txt", c.out)


def ac3():
    c = C("a3", stub(NORMAL, delay=1.5, reject=("QA-BUG-REJECT",))).go("--trust-workspace")
    check("3a", c.rc == 0 and has(c.out, F1, F2, F3) and re.search(r"^1\. ", c.out, re.M) and re.search(r"^3\. ", c.out, re.M), "無 target：編號 findings 含檔案:行號與建議修法、結束碼 0；%s" % c.tail())
    rs, rev = c.roles(), [r for r in c.reqs if r["role"] != "verify"]
    check("3b", sorted(rs[:-1]) == FOUR and rs[-1:] == ["verify"], "stub 請求：4 個審查（專責各異）＋1 個驗證；%s" % c.times())
    v = [r for r in c.reqs if r["role"] == "verify"]
    check("3c", len(rev) == 4 and len(v) == 1 and v[0]["t0"] > max(r["t1"] for r in rev), "驗證請求在 4 個審查請求都回覆之後才到達")
    check("3d", len(rev) == 4 and max(r["t0"] for r in rev) < min(r["t1"] for r in rev), "4 個審查請求並行（最後一個到達早於第一個回覆）")
    check("3e", c.out.count(F1["summary"]) == 1 and "QA-BUG-REJECT" not in c.out, "重複 finding 只印一次；驗證代理否定者不印")
    conv = [r for r in rev if r["role"] == "conventions"]
    check("3f", conv and "QA-RULE-MARK" in conv[0]["last"], "規範遵循代理的請求含 AGENTS.md 內容")
    put(c.d + "/expect.diff", c.git("diff", "--no-color", c.git("merge-base", "main", "HEAD").strip(), "HEAD"))
    want = open(c.d + "/expect.diff").read().strip()
    check("3g", c.reqs and all(d == want for d in c.diffs()), "無 target 時 5 個請求的 diff 都等於 merge-base(main, HEAD)..HEAD")


def ac4():
    c = C("a4", stub({"correctness": [F("pr_only.py", 2, "QA-BUG-PR divides by zero", "QA-FIX-PR guard")]})).go("123", "--trust-workspace")
    check("4a", c.rc == 0 and c.gh == [["pr", "diff", "123"]], "假 gh 紀錄=%s（預設不留言）" % c.gh)
    check("4b", "pr_only.py:2" in c.out and "QA-BUG-PR" in c.out and len(c.reqs) == 5 and all(d == PRDIFF.strip() for d in c.diffs()), "送審 diff＝gh 回傳內容、不含目前分支；%s" % c.tail())
    c = C("a4f", stub(NORMAL))
    put(c.d + "/gh-fail", "")
    c.go("123", "--trust-workspace")
    check("4c", c.rc not in (0, 124) and "QA-GH-FAIL" in c.err and not c.reqs and not c.out.strip(), "gh 回非零：明確報錯、非零結束、模型請求 %d 個；%s" % (len(c.reqs), c.tail()))


def ac5():
    c = C("a5", stub(NORMAL)).go("main", "--trust-workspace")
    want = c.git("diff", "--no-color", c.git("merge-base", "main", "HEAD").strip(), "HEAD").strip()
    two = c.git("diff", "--no-color", "main", "HEAD")
    ds = c.diffs()
    check("5a", c.rc == 0 and len(ds) == 5 and all(d == want for d in ds) and "QA_MAIN_AFTER_FORK" in two and not any(x in d for d in ds for x in ("QA_MAIN_AFTER_FORK", "QA_UNCOMMITTED")),
          "target main：5 個請求的 diff 等於 merge-base..HEAD，不含分岔後 main 的 commit（main..HEAD 直接比對則會含）與未提交變更；rc=%s 請求=%d diff 檔案=%s" % (c.rc, len(ds), sorted(set(re.findall(r"^diff --git a/(\S+)", "\n".join(ds), re.M)))))
    c = C("a5n", stub(NORMAL)).go("no-such-branch", "--trust-workspace")
    check("5b", c.rc not in (0, 124) and "no-such-branch" in c.err and not c.reqs, "分支不存在：%s 模型請求=%d" % (c.tail(), len(c.reqs)))


def ac6():
    c = C("a6", stub(NORMAL), change=False).go("--trust-workspace")
    check("6", c.rc == 0 and c.out.strip() == "Code review found no issues.", "無變更分支：%s 模型請求=%d" % (c.tail(), len(c.reqs)))


def ac7():
    c = C("a7", stub(NORMAL)).go("--json", "--trust-workspace")
    jq = subprocess.run(["jq", "."], input=c.out.encode(), stdout=subprocess.PIPE, stderr=subprocess.PIPE)
    check("7a", c.rc == 0 and jq.returncode == 0 and c.out.strip().startswith("{"), "stdout 可被 jq . 解析：jq rc=%s %s" % (jq.returncode, c.tail()))
    try:
        j = json.loads(c.out)
    except ValueError:
        j = {}
    fs = j.get("findings") or []
    types = all(set(f) == {"file", "line", "summary", "suggestion", "tags"} and isinstance(f["file"], str) and isinstance(f["line"], int) and isinstance(f["tags"], list) for f in fs)
    got = sorted((f.get("file"), f.get("line"), f.get("summary"), f.get("suggestion"), tuple(f.get("tags") or [])) for f in fs)
    want = sorted((f["file"], f["line"], f["summary"], f["suggestion"], tuple(f["tags"])) for f in (F1, F2, F3, F4))
    check("7b", types and got == want, "findings 欄位＝file、line、summary、suggestion、tags，內容與代理回傳一致；頂層鍵=%s 第一筆=%s" % (sorted(j), json.dumps(fs[:1], ensure_ascii=False)))


def ac8():
    c = C("a8", stub(NORMAL)).go("123", "--post", "--trust-workspace")
    posts = [g for g in c.gh if g[:2] == ["pr", "comment"]]
    body = " ".join(posts[0][3:]) if posts else ""
    check("8a", c.rc == 0 and len(posts) == 1 and posts[0][2] == "123" and has(body, F1, F2, F3, F4), "pr comment 123 恰好一次、內容含全部 4 筆 findings；次數=%d 內容=%r" % (len(posts), one(body, 420)))
    check("8b", [g[:2] for g in c.gh] == [["pr", "diff"], ["pr", "comment"]], "gh 呼叫只有 %s（沒有 review）" % [g[:3] for g in c.gh])
    c = C("a8b", stub(NORMAL)).go("main", "--post", "--trust-workspace")
    check("8c", c.rc not in (0, 124) and "--post" in c.err and "PR" in c.err and not c.gh and not c.reqs, "非 PR target 加 --post：%s" % c.tail())
    c = C("a8n", stub(NORMAL)).go("123", "--no-post", "--trust-workspace")
    check("8d", c.rc == 0 and [g[:2] for g in c.gh] == [["pr", "diff"]], "--no-post 不留言：gh=%s" % c.gh)


def ac9(i, **kw):
    c = C("a" + i, stub(NORMAL, **kw)).go("--timeout", "1", "--trust-workspace", t=110)
    check(i, c.rc not in (0, 124) and 55 <= c.sec <= 80 and re.search(r"time[d ]*out", c.err, re.I) and "QA-BUG" not in c.out + c.err and not c.out.strip(), "%s；%s" % (c.tail(), c.times()))


def ac10():
    c = C("a10", stub(NORMAL)).go(t=30)
    check("10", c.rc not in (0, 124) and "trust" in c.err and not c.reqs and c.sec < 20, "未信任、stdin=/dev/null：%s 模型請求=%d" % (c.tail(), len(c.reqs)))


def ac11():
    c = C("a11", stub(NORMAL)).go("--postt", "--trust-workspace")
    check("11", c.rc not in (0, 124) and "--postt" in c.err and not c.reqs, "%s" % c.tail())
    out = []
    for a in (["--timeout", "0"], ["--timeout", "abc"], ["--timeout"], ["123", "--post", "--no-post"], ["main", "extra"]):
        c.go(*a)
        out.append((" ".join(a), c.rc, one(c.err, 90)))
    check("11b", all(rc not in (0, 124) for _, rc, _ in out) and not c.reqs and not c.gh, "其他錯誤用法都非零結束：%s" % out)


def ac12():
    c = C("a12", stub(NORMAL, errors=("security", "regression"))).go("--trust-workspace", t=110)
    check("12a", c.rc == 0 and has(c.out, F1, F3) and re.search(r"2 of 4", c.out) and "security" in c.out and "regression" in c.out, "2 個代理失敗：仍印 findings 並註明；%s" % c.tail())
    put(c.d + "/text.out", c.out)
    c = C("a12j", stub(NORMAL, errors=("security", "regression"))).go("--json", "--trust-workspace", t=110)
    try:
        j = json.loads(c.out)
    except ValueError:
        j = {}
    check("12b", c.rc == 0 and len(j.get("failed_agents") or []) == 2 and j.get("findings"), "--json 註明 2 個失敗代理：%s" % json.dumps(j.get("failed_agents"), ensure_ascii=False))
    c = C("a12f", stub(NORMAL, errors=("security", "regression", "conventions"))).go("--trust-workspace", t=110)
    check("12c", c.rc not in (0, 124) and "QA-BUG" not in c.out + c.err, "3 個代理失敗：非零結束、不印 findings；%s" % c.tail())


def ac13():
    many = [F("calc.py", i, "QA-MANY-%02d issue" % i, "QA-FIX-%02d" % i, *([["Nit"], ["Pre-existing"], []][i % 3])) for i in range(1, 41)]
    c = C("a13", stub({"correctness": many})).go("--trust-workspace")
    bad = []
    for f in many:
        line = "".join(re.findall(r"^\d+\. .*%s.*$" % f["summary"], c.out, re.M))
        if not line or any("[%s]" % t not in line for t in f["tags"]):
            bad.append(f["summary"])
    check("13", c.rc == 0 and not bad and "hidden" not in c.out and "not shown" not in c.out, "40 筆（Nit 13、Pre-existing 14、無標籤 13；上限為 5～25）全部輸出並帶標籤；缺=%s 編號筆數=%d rc=%s" % (bad, len(re.findall(r"^\d+\. ", c.out, re.M)), c.rc))


par([lambda: ac9("9a", delay=100), lambda: ac9("9b", verify_delay=100), ac12, ac3, ac4, ac5, ac6, ac7, ac8, ac10, ac11, ac13, ac1_2], 5)
finish()
PY
