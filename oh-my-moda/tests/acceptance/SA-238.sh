#!/usr/bin/env bash
# 驗收腳本 SA-238（依據 docs/requirements/sa/REQ-238-environment-memory-injection.md 的 AC-238-01～04）。
# 用法：bash <本檔> <沙盒路徑> <執行檔名，例 ommd>。約 10 秒。
# 2026-12-23 改寫：舊版 4 條全部 SKIP（以讀原始碼代替）。改由 127.0.0.1 stub 擷取 ommd 實際送出的 system prompt，
#   與同一時間由 pwd／uname／date／git 取得的實際值逐欄比對。
# 對照：兩個不同目錄（1）、兩個日期必定不同的時區（3）、乾淨／已改／未追蹤／已暫存／提交後／非 git 目錄（4）。
set -u; SB=${1:?沙盒}; BIN=$(command -v "${2:-ommd}") || { echo "找不到 ${2:-ommd}"; exit 2; }
HERE=$(cd "$(dirname "${BASH_SOURCE[0]}")" && pwd); cd "$SB" || exit 2
SHELL=/bin/bash exec python3 -I - "$SB" "$BIN" "$HERE" SA-238 <<'PY'
import sys
sys.path.insert(0, sys.argv[3])
from qa_lib import *
os.environ["OMMD_TRUST_WORKSPACE"] = "1"   # D-114：視同已信任測試資料夾，不出現信任對話框；沒有 D-114 的版本會忽略
for k in [k for k in os.environ if k.startswith("GIT_")]: del os.environ[k]
# 測試用 repo 的作者只在沙盒內使用；GIT_CEILING_DIRECTORIES 避免往上找到沙盒外的 repo
GENV = {"GIT_CEILING_DIRECTORIES": ROOT, "GIT_CONFIG_NOSYSTEM": "1", "GIT_AUTHOR_NAME": "qa", "GIT_AUTHOR_EMAIL": "qa@example.invalid",
        "GIT_COMMITTER_NAME": "qa", "GIT_COMMITTER_EMAIL": "qa@example.invalid"}
def sh(c, *a, **env):
    return subprocess.run(a, cwd=c.proj, env=dict(c.env, **env), stdout=subprocess.PIPE, stderr=subprocess.DEVNULL).stdout.decode().strip()
def field(s, rx):
    # 只在同一行內比對：v0.9.0 起另有「Git/PR flow (REQ-243):」標題行，跨行會誤抓到下一行
    m = re.search(r"^[-* \t]*(?:%s)[ \t]*:[ \t]*(\S.*?)[ \t]*$" % rx, s or "", re.M | re.I)
    return m.group(1) if m else None
def ask(c, name, *a):
    """執行一次 ommd -p，回傳這次第一則請求的 system prompt（沒收到請求為 None）。"""
    n = len(c.reqs); c.run(*a, "-p", "hi")
    s = text_of(c.reqs[n]["req"].get("system")) if len(c.reqs) > n else None
    put("%s/sys-%s.txt" % (c.d, name), s or "（沒有收到請求）"); return s
def git_real(c):
    return sh(c, "git", "rev-parse", "--abbrev-ref", "HEAD"), bool(sh(c, "git", "status", "--porcelain"))
def git_ok(s, branch, dirty):
    g = field(s, "git[^:\n]*") or ""
    return bool(re.search(r"(?<![\w/-])%s(?![\w/-])" % re.escape(branch), g)) and bool(re.search("dirty|uncommitted", g, re.I)) == dirty and bool(re.search(r"\bclean\b", g, re.I)) != dirty
R = {}
def repo():
    c = R["repo"] = Case("repo", env=GENV); r = R["git"] = []
    def step(name, want):
        s = ask(c, name); real = git_real(c); r.append((name, s, real, want))
    sh(c, "git", "init", "-q", "-b", "qa-alpha"); put(c.proj + "/f.txt", "a\n"); sh(c, "git", "add", "-A"); sh(c, "git", "commit", "-q", "-m", "f")
    step("乾淨", ("qa-alpha", False))
    put(c.proj + "/f.txt", "b\n"); step("已改未提交", ("qa-alpha", True))
    sh(c, "git", "checkout", "-q", "--", "f.txt"); sh(c, "git", "checkout", "-q", "-b", "feat/qa-beta"); step("切分支後乾淨", ("feat/qa-beta", False))
    put(c.proj + "/new.txt", "n\n"); step("只有未追蹤檔", ("feat/qa-beta", True))
    sh(c, "git", "add", "-A"); step("只有已暫存", ("feat/qa-beta", True))
    sh(c, "git", "commit", "-q", "-m", "g"); step("提交後", ("feat/qa-beta", False))
    os.makedirs(c.proj + "/sub/dir"); top = c.proj; c.proj = top + "/sub/dir"; R["sub"] = (c.proj, ask(c, "子目錄")); c.proj = top
    sh(c, "git", "checkout", "-q", "--detach"); R["detach"] = ask(c, "detached")
    R["excl"] = ask(c, "exclude", "--exclude-dynamic-system-prompt-sections"); R["excl_msg"] = text_of(c.reqs[-1]["req"]["messages"][0].get("content")); R["excl_rc"] = c.rc
def nogit():
    c = R["nogit"] = Case("nogit", env=GENV); R["ng"] = ask(c, "nogit"); R["ng_real"] = sh(c, "git", "rev-parse", "--is-inside-work-tree")
def unborn():
    c = Case("unborn", env=GENV); sh(c, "git", "init", "-q", "-b", "qa-unborn"); put(c.proj + "/x", "x"); R["unborn"] = ask(c, "unborn")
def dates():
    R["date"] = []
    for tz in ("Etc/GMT+12", "Pacific/Kiritimati"):       # UTC-12 與 UTC+14，日期必定不同
        c = Case("tz%d" % len(R["date"]), env=dict(GENV, TZ=tz)); a = sh(c, "date", "+%F"); s = ask(c, "tz"); b = sh(c, "date", "+%F")
        R["date"].append((tz, a, b, field(s, "date|today[^:\n]*|current date")))
    c = Case("tzlocal", env=GENV); a = sh(c, "date", "+%F"); s = ask(c, "tz"); b = sh(c, "date", "+%F")
    R["date"].append(("本機時區", a, b, field(s, "date|today[^:\n]*|current date")))
par([repo, nogit, unborn, dates], 4)
CWD, PLAT = "cwd|working directory", "platform|os"
s0 = R["git"][0][1]; got = [("repo", R["repo"].proj, s0), ("子目錄",) + R["sub"], ("非 git 目錄", R["nogit"].proj, R["ng"])]
check("0", all(s for _, _, s in got), "stub 收到請求且含 system prompt：長度 %s" % [len(s or "") for _, _, s in got])
check("1", all(field(s, CWD) == p and os.path.isabs(p) for _, p, s in got),
      "AC-238-01 cwd 與實際目錄完全相同：" + "；".join("%s 送出=%s 實際=%s" % (n, (field(s, CWD) or "無").replace(ROOT, "<ROOT>"), p.replace(ROOT, "<ROOT>")) for n, p, s in got))
u = os.uname(); pl = field(s0, PLAT) or ""
check("2", re.search(r"\b%s\b" % u.sysname, pl) and re.search(r"\b%s\b" % u.machine, pl), "AC-238-02 平台：送出=%s；uname=%s %s" % (pl or "無", u.sysname, u.machine))
D = R["date"]
check("3", all(g and any(x in g for x in (a, b)) for _, a, b, g in D) and D[0][3] != D[1][3],
      "AC-238-03 日期：" + "；".join("%s 送出=%s 實際=%s" % (tz, g, a) for tz, a, b, g in D))
for i, (name, s, real, want) in enumerate(R["git"]):
    check("4%s" % "abcdefg"[i], real == want and git_ok(s, *real), "AC-238-04 %s：送出=%s；git 實際 分支=%s 有未提交變更=%s" % (name, field(s, "git[^:\n]*"), real[0], real[1]))
check("4g", R["ng"] and R["ng_real"] == "" and field(R["ng"], "git[^:\n]*") is None and "qa-alpha" not in R["ng"], "AC-238-04 非 git 目錄：送出的 git 欄位=%s（預期沒有）" % field(R["ng"], "git[^:\n]*"))
info("4h", "detached HEAD 時 git 欄位=%s；git init 後尚無提交（分支 qa-unborn、有未追蹤檔）時 git 欄位=%s" % (field(R["detach"], "git[^:\n]*"), field(R["unborn"], "git[^:\n]*")))
info("5", "FR-238-05（歸 REQ-144，不在本項 AC）--exclude-dynamic-system-prompt-sections：rc=%s，system 含 cwd 欄位=%s，第一則 user 訊息含 cwd=%s" % (R["excl_rc"], field(R["excl"], CWD) is not None, R["repo"].proj in R["excl_msg"]))
# 互動模式：會話中變更 git 狀態後的下一則請求（OQ-1 未裁決，只記錄）
c = Case("tui", env=GENV); sh(c, "git", "init", "-q", "-b", "qa-tui"); put(c.proj + "/f", "a"); sh(c, "git", "add", "-A"); sh(c, "git", "commit", "-q", "-m", "f"); c.tui()
def say(m):
    n = len(c.reqs); c.key(m); end = time.time() + 15
    while time.time() < end:
        h = [r for r in c.reqs[n:] if m in r["last"]]
        if h: time.sleep(1.5); return field(text_of(h[0]["req"].get("system")), "git[^:\n]*")
        time.sleep(0.1)
    return "（沒有收到請求）"
if c.wait(PROMPT):
    a = say("QA-ONE"); sh(c, "git", "checkout", "-q", "-b", "qa-tui2"); put(c.proj + "/f", "b"); info("6", "互動模式同一會話：第一則 git 欄位=%s；切到 qa-tui2 並修改檔案後，下一則=%s" % (a, say("QA-TWO")))
else: info("6", "互動模式未出現輸入提示：" + c.screen()[-200:])
finish()
PY
