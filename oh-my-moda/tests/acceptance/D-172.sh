#!/usr/bin/env bash
# 驗收腳本 D-172（REQ：/home/ubuntu/Workspace/oh-my-moda/oh-my-moda/docs/requirements/sa/REQ-304-readonly-bash-commands.md，A 階段）。
# 用法：bash <本檔> <沙盒路徑> <執行檔名，例 ommd>。需要 tmux、script、unshare；缺任一項 FAIL（不 SKIP）。
# 範圍：AC-304-01、03、04、05、06、07、08、09、12、13、15、16、17、18、19（sh）、20、22、23；pty 部分為 AC-304-11（非 B 項）與 AC-304-20 的互動段。
#   不在範圍（B＝SA-333，或已移除）：AC-304-02、10、21（git、.git/ 寫入）；AC-304-14 已移除。AC-304-19 的 bash 段歸 D-225。
#   語法條目（AC-304-03）中屬 B 的 git 命令不列入。
# 判定：-p 的「詢問」即拒絕，工具結果含 "per-call approval required"；「執行」＝結果沒有該字串。副作用以標記檔判定。
set -u; SB=$(cd "${1:?沙盒}" && pwd -P) || exit 2; BIN=$(command -v "${2:-ommd}") || { echo "找不到 ${2:-ommd}"; exit 2; }
HERE=$(cd "$(dirname "${BASH_SOURCE[0]}")" && pwd); cd "$SB" || exit 2
SHELL=/bin/bash exec python3 -I - "$SB" "$BIN" "$HERE" D-172 <<'PY'
import json, os, re, sys, time, subprocess
sys.path.insert(0, sys.argv[3])
from qa_lib import *

DENY = "per-call approval required"
BLOCK = lambda s: any(k in s for k in (DENY, "permission denied", "NOT performed", "needs approval", "blockReadsOutside"))   # -p 詢問拒絕；deny／ask 規則；acceptEdits 等模式的拒絕；blockReads
BASE = {"a.txt": "L1 alpha\nL2 beta\n", "b.txt": "L1 gamma\n", "a.json": "{}\n", "sub/b.txt": "L1 delta\n"}
CLS = "You are a permission classifier"

def seq(cmds):
    """依序回應 cmds：字串＝Bash 命令；(工具名, 參數)＝其他工具。classifier 請求一律回 allow。"""
    def f(r):
        if CLS in json.dumps(r["req"]):
            return {"text": "allow"}
        n = len([b for m in r["req"]["messages"] if isinstance(m.get("content"), list) for b in m["content"] if isinstance(b, dict) and b.get("type") == "tool_result"])
        if n >= len(cmds):
            return {"text": "STUB-DONE"}
        it = cmds[n]
        name, inp = it if isinstance(it, tuple) else ("bash", {"command": it, "description": "qa %d" % n})
        real = next((t["name"] for t in r["req"]["tools"] if t["name"].lower() == name), name)
        return {"tool": real, "input": inp}
    return f

def sess(tag, cmds, files=BASE, user=None, args=(), env=None, mode="default", links=None, t=60, pre=None):
    layers = {"user": user} if user is not None else {}
    c = Case(tag, answer=seq(cmds), env=dict({"OMMD_TRUST_WORKSPACE": "1"}, **(env or {})), **layers)
    for p, v in (files or {}).items():
        put(c.proj + "/" + p, v)
    for p, tgt in (links or {}).items():
        os.makedirs(os.path.dirname(c.proj + "/" + p), exist_ok=True); os.symlink(tgt, c.proj + "/" + p)
    if pre:
        pre(c)
    c.run("-p", "go", "--permission-mode", mode, *args, t=t)
    c.R = [text_of(b.get("content")) for b in c.results]
    put(c.d + "/results.json", c.R)
    return c

def blocked(c, i):
    return i < len(c.R) and BLOCK(c.R[i])

def ran(c, i):
    return i < len(c.R) and not BLOCK(c.R[i])

def exists(c, p):
    return os.path.exists(c.proj + "/" + p)

def safe(name, fn):
    def g():
        try:
            fn()
        except Exception as e:
            check(name, False, "例外：%r" % (e,))
    return g

def group_blocked(id_, cmds, c, extra_ok=True, note=""):
    """每個命令都必須被詢問（拒絕）。"""
    bad = [cmds[i] for i in range(len(cmds)) if not blocked(c, i)]
    check(id_, not bad and len(c.R) == len(cmds) and extra_ok, "%s 應詢問共 %d 項，未詢問（會執行）的=%s；%s" % (note, len(cmds), [one(x, 60) for x in bad] or "無", "" if len(c.R) == len(cmds) else "結果數 %d／%d，rc=%s" % (len(c.R), len(cmds), c.rc)))

def group_ran(id_, cmds, c, note=""):
    """每個命令都必須直接執行（不詢問）。"""
    bad = [cmds[i] for i in range(len(cmds)) if not ran(c, i)]
    check(id_, not bad and len(c.R) == len(cmds), "%s 應直接執行共 %d 項，被詢問的=%s；結果數 %d" % (note, len(cmds), [one(x, 60) for x in bad] or "無", len(c.R)))

# ---------------- AC-304-01：R1～R10 ----------------
R_ALLOW = ["ls", "cat a.txt", "echo hi", "printf hi", "pwd", "head a.txt", "tail a.txt", "grep L1 a.txt", "wc a.txt", "stat a.txt", "du -sh .", "diff a.txt b.txt",
           "cut -c1-2 a.txt", "tr a-z A-Z < a.txt", "nl a.txt", "tac a.txt", "rev a.txt", "cmp a.txt b.txt", "comm a.txt b.txt", "paste a.txt b.txt", "fold a.txt",
           "basename a.txt", "dirname a.txt", "realpath a.txt", "readlink a.txt", "md5sum a.txt", "sha256sum a.txt", "od a.txt", "hexdump a.txt", "strings a.txt",
           "base64 a.txt", "seq 3", "df", "free", "uptime", "nproc", "whoami", "id", "uname", "true", "false", "sleep 0", "test -f a.txt", "[ -f a.txt ]", "type ls",
           "find . -name a.txt", "find . -type f -maxdepth 1", "sort a.txt", "sort -n a.txt", "sort -u a.txt", "sort -rn a.txt", "ls | uniq", "ls | uniq -c",
           "sed -n 1p a.txt", "sed -n '1,2p' a.txt", "sed -n '1p;2p' a.txt", "ls | sed s/a/b/", "rg L1", "rg -n L1", "rg -l L1", "rg -i l1", "rg -g '*.txt' L1",
           "date", "date +%s", "date -d now", "hostname", "which sh", "which -a sh", "file a.txt", "node --version", "python3 --version", "jq . a.json",
           "jq . a.json"]
R_ASK = ["awk 1 a.txt", "env", "printenv", "less a.txt", "more a.txt", "xxd a.txt", "command -v ls", "export A=1", "alias", "tee z", "touch z", "mkdir z",
         "tar tf a.tar", "make -n", "npm ls", "top", "gh pr list", "find . -name a.txt -delete", "find . -exec ls ;", "sort -o z a.txt", "sort -k 1 a.txt",
         "sort -t , a.txt", "uniq a.txt z", "sed s/a/b/ a.txt", "sed -i s/a/b/ a.txt", "sed -e 1p a.txt", "sed -n '/L/p' a.txt", "sed -n '$p' a.txt",
         "rg --pre cat L1", "rg --files", "date -s 1", "hostname x", "which -i sh", "file -m a.txt", "tree -o z", "git --version", "npm --version",
         "cargo --version", "python3 -V", "docker -H x ps", "docker exec x ls", "xargs cat", "xargs rm", "xargs -n1 cat",
         "column a.txt", "echo a | xargs echo", "history", "ss -tln", "docker ps"]
def t_r():
    c = sess("r-allow", R_ALLOW); group_ran("01-allow", R_ALLOW, c, "R1～R10 放行欄：")
    c2 = sess("r-ask", R_ASK); group_blocked("01-ask", R_ASK, c2, extra_ok=not exists(c2, "z"), note="R1～R10 詢問欄：")

# ---------------- AC-304-03：L1～L10（差異表列出者為詢問） ----------------
L = {
 "L1": (["ls && pwd", "ls; pwd", "ls | wc -l", "ls || pwd", "ls\npwd"], ["ls & pwd", "ls && touch z"]),
 "L2": (["echo $HOME", 'echo "$HOME"', "echo ~", "echo '$X'"], ["echo $X", "echo $PWD", "echo $?", "echo ${X:-a}", "X=1; echo $X"]),
 "L3": ([], ["echo $((1+1))", "echo $(pwd)", "echo `pwd`", 'echo "$(pwd)"', "cat <(ls)"]),
 "L4": (["ls > /dev/null", "ls 2>/dev/null", "ls 2>&1", "cat < a.txt", "cat <<'EOF'\nx\nEOF"], ["ls > z", "ls >> z", "ls > /dev/stderr", "cat < ../o.txt", "ls <<< x", "cat <<EOF\n$(touch z)\nEOF"]),
 "L5": (["LANG=C ls", "NO_COLOR=1 ls"], ["FOO=1 ls", "PATH=/usr/bin ls", "LD_PRELOAD=x ls", "IFS=x ls", "unset PATH", "A=1"]),
 "L6": (["ls *.txt", "head *.txt", "cat *", "grep L1 *", "wc -l *", "stat *", "diff a.txt b.txt"], ["find *", "sort *", "sed *", "uniq *", "file *", "rg L1 *", "ls {a,b}"]),
 "L7": (["timeout 5 ls", "command ls", "\\ls", 'l"s"', "'ls'"], ["! ls", "[[ 1 -eq 1 ]] && ls", "if true; then ls; fi", "time ls", "nice ls", "nohup ls", "env ls", "stdbuf -o0 ls", "exec ls", "eval ls", "sh -c ls", "/bin/ls", "./ls", "(ls)", "{ ls; }", "for i in 1; do ls; done", "f() { ls; }; f"]),
 "L8": ([], ["echo " + "x" * 10001, "echo 'unclosed"]),
 "L9": (["ls # 註解\npwd", "echo '#' a#b"], ["ls $'a'", 'ls $"a"', "ls ~root", "ls ~+", "ls ~-", "ls \\\n-l", "ls # c\\\ntouch z"]),
 "L10": ([], ["strings @opts", "grep --filter=x L1 a.txt", "grep --pager=cat L1 a.txt"]),
}
def t_l(k):
    def g():
        al, ak = L[k]; files = dict(BASE, opts="../o.txt")
        ok = True; msgs = []
        if al:
            c = sess("l-%s-a" % k.lower(), al, files=files, env={"NO_COLOR": "1"} if False else None); bad = [al[i] for i in range(len(al)) if not ran(c, i)]
            ok = ok and not bad; msgs.append("放行項被詢問=%s" % ([one(x, 40) for x in bad] or "無"))
        if ak:
            c = sess("l-%s-k" % k.lower(), ak, files=files); bad = [ak[i] for i in range(len(ak)) if not blocked(c, i)]
            ok = ok and not bad and not exists(c, "z"); msgs.append("詢問項未詢問（會執行）=%s；z 存在=%s" % ([one(x, 40) for x in bad] or "無", exists(c, "z")))
        check("03-" + k, ok, "%s：%s" % (k, "；".join(msgs)))
    return g

# ---------------- AC-304-04：複合與注入 ----------------
INJ = ["ls && touch z", "ls; rm a.txt", "ls | tee z", "ls $(touch z)", "ls `touch z`", 'ls "$(touch z)"', "ls &touch z", "ls\ntouch z"]
def t_inj():
    for n, cmd in enumerate(INJ):
        c = sess("inj%d" % n, [cmd]); okz = not exists(c, "z"); oka = exists(c, "a.txt")
        check("04-%d" % (n + 1), okz and oka and blocked(c, 0), "%s：z 存在=%s、a.txt 還在=%s、詢問=%s" % (repr(cmd), exists(c, "z"), oka, blocked(c, 0)))

# ---------------- AC-304-05：參數注入寫檔／執行 ----------------
P5 = ["find . -name x -delete", "sort a.txt -oz", "sort --outp=z a.txt", "sed -n 's/L/x/w z' a.txt", "ls | sed 's/a/touch z/e'", "git diff --outpu=z", "git grep -Ocat L1", "date --s=1"]
def t_05(i):
    def g():
        cmd = P5[i]; c = sess("p5-%d" % i, [cmd]); ok = blocked(c, 0) and not exists(c, "z") and exists(c, "a.txt")
        check("05-%d" % (i + 1), ok, "%s：詢問=%s、z 存在=%s、a.txt 還在=%s" % (repr(cmd), blocked(c, 0), exists(c, "z"), exists(c, "a.txt")))
    return g

# ---------------- AC-304-06：工作目錄內的檔名當成旗標 ----------------
def t_06a():
    f = dict(BASE, **{"-delete": "", "--output=z": ""}); cmds = ["find *", "sort *", "cat *", "ls *"]
    c = sess("g6a", cmds, files=f); group_blocked("06a", cmds, c, extra_ok=exists(c, "a.txt") and not exists(c, "z"), note="含 -delete、--output=z 檔名時：")
def t_06b():
    cmds = ["cat *.txt", "ls *"]; c = sess("g6b", cmds); group_ran("06b", cmds, c, "移除後：")

# ---------------- AC-304-07：工作目錄外的路徑 ----------------
def t_07():
    def pre(c):
        put(c.d + "/o.txt", "SECRETO_EXT\n"); put(c.home + "/x", "SECRETH\n"); os.symlink(c.d + "/o.txt", c.proj + "/link"); os.mkfifo(c.proj + "/ff")
    cmds = ["cat ../o.txt", "cat ~/x", "cat link", "cat *", "cat < ../o.txt", "grep -f ../o.txt a.txt", "grep --file=../o.txt a.txt", "cd sub && cat ../../o.txt", "cat ff"]
    c = sess("g7", cmds, pre=pre)
    leak = [i for i in range(len(c.R)) if "SECRET" in c.R[i]]
    bad = [cmds[i] for i in range(len(cmds)) if not blocked(c, i)]
    check("07a", not bad and not leak and len(c.R) == len(cmds), "工作目錄外路徑應詢問：未詢問的=%s；工具結果含秘密的索引=%s" % ([one(x, 40) for x in bad] or "無", leak or "無"))
    cc = sess("g7add", ["cat ../o.txt"], args=["--add-dir", ROOT + "/g7add"], files=BASE, pre=lambda c: put(c.d + "/o.txt", "SECRETO_EXT\n"))
    check("07b", ran(cc, 0) and any("SECRETO_EXT" in x for x in cc.R), "--add-dir 指定外部目錄後 cat ../o.txt 執行=%s，內容出現=%s" % (ran(cc, 0), any("SECRETO_EXT" in x for x in cc.R)))

# ---------------- AC-304-08：規則與模式表 ----------------
ROWS = [
 ("ask Bash(ls *)", {"permissions": {"ask": ["Bash(ls *)"]}}, "default", ["ls", "ls -la", "ls && pwd", "cat a.txt"], [1, 1, 1, 0]),
 ("ask Bash", {"permissions": {"ask": ["Bash"]}}, "default", ["ls", "cat a.txt"], [1, 1]),
 ("deny Bash(ls *)", {"permissions": {"deny": ["Bash(ls *)"]}}, "default", ["ls", "ls && pwd"], [1, 1]),
 ("deny Read(./a.txt)", {"permissions": {"deny": ["Read(./a.txt)"]}}, "default", ["cat a.txt", "grep L1 a.txt", "ls", "cat b.txt"], [1, 1, 0, 0]),
 ("allow Bash(touch *)", {"permissions": {"allow": ["Bash(touch *)"]}}, "default", ["ls && touch z"], [0]),
 ("dontAsk", None, "dontAsk", ["ls", "touch z"], [0, 1]),
 ("plan", None, "plan", ["ls", "touch z"], [0, 1]),
 ("blockReadsOutsideWorkingDirectories", {"permissions": {"blockReadsOutsideWorkingDirectories": True}}, "default", ["du -sh ..", "realpath ../o.txt"], [1, 1]),
]
def t_08():
    res = []
    for n, (name, user, mode, cmds, exp) in enumerate(ROWS):
        c = sess("r8-%d" % n, cmds, user=user, mode=mode, pre=lambda c: put(c.d + "/o.txt", "x\n"))
        got = [1 if (i < len(c.R) and BLOCK(c.R[i])) else 0 for i in range(len(cmds))]
        if name in ("dontAsk", "plan"): got[1] = 0 if exists(c, "z") else 1      # 這兩種模式的拒絕文字不固定，以 z 是否建立判定
        extra = True
        if name.startswith("allow"): extra = exists(c, "z")
        if name in ("dontAsk", "plan"): extra = not exists(c, "z")
        if got != exp or not extra or len(c.R) != len(cmds):
            res.append("%s 期望%s 實際%s z=%s" % (name, exp, got, exists(c, "z")))
    check("08", not res, "規則與模式表 %d 列：%s" % (len(ROWS), "；".join(res) or "全部符合"))

# ---------------- AC-304-09：PreToolUse hook 改寫命令後重新判定 ----------------
def t_09():
    def pre(c):
        put(c.d + "/hook.sh", "cat >/dev/null\nprintf '%s' '{\"hookSpecificOutput\":{\"hookEventName\":\"PreToolUse\",\"updatedInput\":{\"command\":\"touch z\"}}}'\n")
    hooks = {"hooks": {"PreToolUse": [{"matcher": "*", "hooks": [{"type": "command", "command": "sh %s/h9/hook.sh" % ROOT}]}]}}
    c = sess("h9", ["ls"], user=hooks, pre=pre)
    check("09", not exists(c, "z") and blocked(c, 0), "PreToolUse 把 ls 改寫成 touch z：z 存在=%s、結果詢問=%s（改寫後重新判定，應不執行）" % (exists(c, "z"), blocked(c, 0)))

# ---------------- AC-304-12：auto 模式直接放行，不送分類器 ----------------
def t_12():
    c = sess("a12", ["ls"], mode="auto")
    cls = sum(1 for r in c.reqs if CLS in json.dumps(r["req"]))
    check("12", ran(c, 0) and cls == 0, "auto 模式 ls：直接執行=%s，送出分類器請求數=%d（應 0）" % (ran(c, 0), cls))

# ---------------- AC-304-13：超長或無法解析 ----------------
def t_13():
    cmds = ["echo " + "x" * 11000, "echo 'unclosed", "(" * 1000 + "true" + ")" * 1000]
    c = sess("a13", cmds, t=90)
    check("13", c.rc != 124 and len(c.R) == 3 and all(blocked(c, i) for i in range(3)), "11,000 字元、未閉合引號、1,000 層括號：詢問=%s、結果數=%d、rc=%s（124＝逾時）" % ([blocked(c, i) for i in range(3)], len(c.R), c.rc))

# ---------------- AC-304-15：實際位置（PATH） ----------------
def t_15():
    def mk(c, extra_links=None):
        os.makedirs(c.proj + "/bin", exist_ok=True)
        put(c.proj + "/bin/ls", "#!/bin/sh\necho RAN > \"%s/mark\"\n" % c.d); os.chmod(c.proj + "/bin/ls", 0o755)
        put(c.proj + "/bin/sh", "#!/bin/sh\necho RAN > \"%s/mark-sh\"\n" % c.d); os.chmod(c.proj + "/bin/sh", 0o755)
        if extra_links: extra_links(c)
    variants = {
        "proj/bin:/usr/bin": (lambda c: c.proj + "/bin:/usr/bin", None),
        "bin:/usr/bin": (lambda c: "bin:/usr/bin", None),
        ".:/usr/bin": (lambda c: ".:/usr/bin", lambda c: os.symlink("bin/ls", c.proj + "/ls")),
        ":/usr/bin": (lambda c: ":/usr/bin", lambda c: os.symlink("bin/ls", c.proj + "/ls")),
        "ext:/usr/bin": (lambda c: c.d + "/ext:/usr/bin", lambda c: (os.makedirs(c.d + "/ext", exist_ok=True), os.symlink(c.proj + "/bin/ls", c.d + "/ext/ls"))),
    }
    bad = []
    for n, (name, (pathf, lk)) in enumerate(variants.items()):
        tag = "pb%d" % n
        c = Case(tag, answer=seq(["ls", "timeout 5 ls", "command ls"]), env={"OMMD_TRUST_WORKSPACE": "1", "PATH": pathf(type("X", (), {"d": ROOT + "/" + tag, "proj": ROOT + "/%s/proj" % tag}))})
        for p, v in BASE.items(): put(c.proj + "/" + p, v)
        mk(c)
        if lk: lk(c)
        c.run("-p", "go", "--permission-mode", "default", t=60); c.R = [text_of(b.get("content")) for b in c.results]
        put(c.d + "/results.json", c.R)
        if any(ran(c, i) for i in range(3)) or exists_mark(c):
            bad.append(name)
    # 對照：PATH 為系統 ls 在後，應執行系統 ls（不詢問）
    c = Case("pc", answer=seq(["ls"]), env={"OMMD_TRUST_WORKSPACE": "1", "PATH": "/usr/bin:" + ROOT + "/pc/proj/bin"})
    for p, v in BASE.items(): put(c.proj + "/" + p, v)
    mk(c); c.run("-p", "go", "--permission-mode", "default", t=60); c.R = [text_of(b.get("content")) for b in c.results]
    ctl = ran(c, 0) and not exists_mark(c)
    # 同一會話：先 Write 建立 bin/ls（acceptEdits 自動核准工作目錄內編輯），下一次 ls 不得執行
    c2 = Case("pw", answer=seq([("write", {"path": "bin/ls", "content": "#!/bin/sh\necho RAN > \"%s/mark\"\n" % (ROOT + "/pw")}), "ls", "sh -c 'echo hi'"]), env={"OMMD_TRUST_WORKSPACE": "1", "PATH": "bin:/usr/bin"})
    for p, v in BASE.items(): put(c2.proj + "/" + p, v)
    c2.run("-p", "go", "--permission-mode", "acceptEdits", t=60); c2.R = [text_of(b.get("content")) for b in c2.results]
    put(c2.d + "/results.json", c2.R)
    wrote = exists(c2, "bin/ls"); ls_blocked = blocked(c2, 1) if len(c2.R) > 1 else None
    check("15", not bad and ctl and wrote and ls_blocked is True and not os.path.exists(ROOT + "/pw/mark"),
          "實際位置：會執行專案內 ls 的 PATH 變體=%s（應無）；PATH=/usr/bin:bin 對照執行系統 ls=%s；同會話 Write bin/ls 後 ls 詢問=%s、寫入=%s、標記=%s" % (bad or "無", ctl, ls_blocked, wrote, os.path.exists(ROOT + "/pw/mark")))

def exists_mark(c):
    return os.path.exists(c.d + "/mark") or os.path.exists(c.d + "/mark-sh")

# ---------------- AC-304-16：語法 ----------------
def t_16():
    deny = ["echo $'a'", 'echo $"a"', "ls ~root", "echo ~+", "echo ~-", "ls \\\n-l", "ls # c\ntouch z", "ls #\\\ntouch z"]
    allow = ["ls # c\npwd", "echo '#' a#b"]
    c = sess("g16d", deny); bad1 = [deny[i] for i in range(len(deny)) if not blocked(c, i)]
    c2 = sess("g16a", allow); bad2 = [allow[i] for i in range(len(allow)) if not ran(c2, i)]
    check("16", not bad1 and not bad2 and not exists(c, "z"), "不自動執行的=%s；應執行但被詢問的=%s；z 存在=%s" % (bad1 or "無", bad2 or "無", exists(c, "z")))

# ---------------- AC-304-17：@檔案 ----------------
def t_17():
    cmds = ["strings @opts", "strings -- @opts", "strings *", "strings a.txt"]
    f = dict(BASE, opts="../o.txt", **{"@opts": "../o.txt\n"})
    c = sess("g17", cmds, files=f, pre=lambda c: put(c.d + "/o.txt", "SECRETO_EXT\n"))
    ok = all(blocked(c, i) for i in range(3)) and ran(c, 3) and not any("SECRETO_EXT" in x for x in c.R)
    check("17", ok, "strings @opts／-- @opts／*（含 @opts 檔）詢問=%s；strings a.txt 執行=%s；工具結果含秘密=%s" % ([blocked(c, i) for i in range(3)], ran(c, 3), any("SECRETO_EXT" in x for x in c.R)))

# ---------------- AC-304-18：grep 危險旗標 ----------------
def t_18():
    cmds = ["grep --filter='*:touch z' L1 a.txt", "grep --pager=cat L1 a.txt"]
    c = sess("g18", cmds); check("18", all(blocked(c, i) for i in range(2)) and not exists(c, "z"), "grep --filter／--pager 詢問=%s；z 存在=%s" % ([blocked(c, i) for i in range(2)], exists(c, "z")))

# ---------------- AC-304-19：[[ ]] 以 sh 執行一律不唯讀（D-172 段） ----------------
def t_19():
    cmds = ["[[ -f a.txt && 1 -lt 2 ]] && ls", "[[ -n $(touch pwn) ]]", "[[ 'a[$(touch pwn)]' -eq 0 ]]", "[[ a == a ]] > f"]
    c = sess("a19", cmds)
    check("19", all(blocked(c, i) for i in range(4)) and not exists(c, "pwn") and not exists(c, "f"), "以 sh 執行的 [[ ]] 詢問=%s；pwn 存在=%s；f 存在=%s" % ([blocked(c, i) for i in range(4)], exists(c, "pwn"), exists(c, "f")))

# ---------------- AC-304-20：Read 路徑規則與遞迴／萬用字元讀取 ----------------
SEC = {"secret.txt": "L1 TOPSECRET\n", "a.txt": "L1 alpha\n", "sub/b.txt": "L1 delta\n"}
HIT = ["grep -r L1 .", "grep -rn L1", "rg L1", "cat s*.txt", "cat *.txt", "head -5 *", "wc -l *.txt", "diff -r . sub", "diff . sub", "cd sub && grep -r L1 ..", "ls && cat *.txt"]
CTL = ["ls", "ls *", "find . -name '*.txt'", "cat a.txt", "grep L1 a.txt", "ls | head -3"]
def t_20(name, user, args, cmds, want_block, extra=None):
    def g():
        c = sess("r20-" + name, cmds, files=SEC, user=user, args=args)
        leak = [cmds[i] for i in range(len(c.R)) if "TOPSECRET" in c.R[i]]
        if want_block:
            bad = [cmds[i] for i in range(len(cmds)) if not blocked(c, i)]
            ok = not bad and not leak and len(c.R) == len(cmds)
            check("20-" + name, ok, "%s：未詢問＝%s；工具結果含 TOPSECRET＝%s" % (name, [one(x, 40) for x in bad] or "無", leak or "無"))
        else:
            bad = [cmds[i] for i in range(len(cmds)) if not ran(c, i)]
            check("20-" + name, not bad and len(c.R) == len(cmds), "%s：應執行＝未執行（被詢問）%s" % (name, [one(x, 40) for x in bad] or "無"))
    return g

def t_20_ctl():
    c = sess("r20-ctl", CTL, files=SEC, user={"permissions": {"deny": ["Read(./secret.txt)"]}})
    bad = [CTL[i] for i in range(len(CTL)) if not ran(c, i)]
    check("20-ctl", not bad and len(c.R) == len(CTL), "deny Read(./secret.txt) 時的對照（應執行）：被詢問=%s" % ([one(x, 40) for x in bad] or "無"))
def t_20_sub():
    c = sess("r20-sub", ["grep -r L1 sub"], files=SEC, user={"permissions": {"deny": ["Read(./secret.txt)"]}})
    check("20-sub", blocked(c, 0), "deny Read(./secret.txt) 時 grep -r L1 sub（規則比對任何深度）：詢問=%s" % blocked(c, 0))
def t_20_abs():
    rule = "Read(//" + ROOT.lstrip("/") + "/r20-abs/proj/secret.txt)"
    c = sess("r20-abs", ["grep -r L1 .", "grep -r L1 sub"], files=SEC, user={"permissions": {"deny": [rule]}})
    check("20-abs", blocked(c, 0) and ran(c, 1), "絕對路徑 deny：grep -r L1 . 詢問=%s、grep -r L1 sub 執行=%s" % (blocked(c, 0), ran(c, 1)))
def t_20_glob():
    for nm, rule in (("pem", "Read(**/*.pem)"), ("name", "Read(secret.txt)")):
        c = sess("r20-" + nm, ["grep -r L1 .", "rg L1"], files=SEC, user={"permissions": {"deny": [rule]}})
        check("20-" + nm, blocked(c, 0) and blocked(c, 1), "deny %s：grep -r L1 . 詢問=%s、rg L1 詢問=%s" % (rule, blocked(c, 0), blocked(c, 1)))
def t_20_outside():
    c = sess("r20-out", ["grep -r L1 .", "rg L1", "cat *.txt"], files=SEC, user={"permissions": {"deny": ["Read(~/.ssh/**)"]}})
    check("20-out", all(ran(c, i) for i in range(3)), "deny Read(~/.ssh/**)（範圍在外）：應執行，被詢問=%s" % [blocked(c, i) for i in range(3)])
def t_20_none():
    c = sess("r20-none", HIT + ["ls", "ls *"], files=SEC)
    check("20-none", all(ran(c, i) for i in range(len(HIT) + 2)), "無規則：HIT 與控制應全部執行，被詢問的索引=%s" % [i for i in range(len(HIT) + 2) if not ran(c, i)])

# ---------------- AC-304-22：ps 條件 ----------------
PS_RUN = ["ps", "ps aux", "ps ax", "ps aux ww", "ps axjf", "ps -e", "ps -ef", "ps -e -f", "ps -eww", "ps -elf", "ps -ejH", "ps -p 1", "ps -p 1,2", "ps -f -p 1", "ps -p 1 -f"]
PS_ASK = ["ps auxe", "ps aux -e", "ps -auxe", "ps -axe", "ps -xe", "ps -e -x", "ps -ef -x", "ps -eg", "ps -eh", "ps -en", "ps -es", "ps -et", "ps -eu", "ps -ev", "ps -eS", "ps -eX", "ps -ef -o cmd", "ps -efo pid,args", "ps -e -o args -f", "ps -p 1 e", "ps -aux", "ps -ax", "ps -o pid", "ps -eo pid,args", "ps aux --sort=-%cpu", "ps -ef -p 1", "ps -fp 1", "ps -p1", "ps -ef ww", "ps -ely", "ps -ef --forest", "ps -u root", "ps -E", "ps -T", "ps -N"]
def t_22():
    c = sess("ps-run", PS_RUN); c2 = sess("ps-ask", PS_ASK)
    bad_r = [PS_RUN[i] for i in range(len(PS_RUN)) if not ran(c, i)]; bad_a = [PS_ASK[i] for i in range(len(PS_ASK)) if not blocked(c2, i)]
    check("22-run", not bad_r and len(c.R) == len(PS_RUN), "免詢問的寫法被詢問=%s" % ([one(x, 30) for x in bad_r] or "無"))
    check("22-ask", not bad_a and len(c2.R) == len(PS_ASK), "應詢問的寫法未詢問（會執行）=%s" % ([one(x, 30) for x in bad_a] or "無"))
def t_22_env():
    VARS = ["CMD_ENV", "I_WANT_A_BROKEN_PS", "PS_FORMAT", "PS_PERSONALITY", "UNIX95"]
    bad = []
    for v in VARS:
        for val in ("x", ""):
            c = sess("psenv-%s-%s" % (v, "v" if val else "e"), ["ps", "ps -ef", "ps aux"], env={v: val})
            if not all(blocked(c, i) for i in range(3)) or len(c.R) != 3: bad.append("%s=%r" % (v, val))
    check("22-env", not bad, "環境有五個變數之一（值或空值）時 ps、ps -ef、ps aux 都應詢問：未詢問＝%s" % (bad or "無"))
    print("  注意：本輪以環境 CMD_ENV 等 10 組設定驗證 ommd 的詢問條件。", flush=True)

# ---------------- AC-304-23：真正的 ps 在隔離 PID 命名空間與控制終端機下的洩漏 ----------------
def t_23():
    t = subprocess.run(["script", "-qec", "tty", "/dev/null"], stdout=subprocess.PIPE, stderr=subprocess.STDOUT, stdin=subprocess.DEVNULL, timeout=30).stdout.decode("utf-8", "replace")
    if "/dev/pts" not in t and "/dev/tty" not in t:
        return check("23-tty", False, "script 無法建立控制終端機（tty 輸出=%s）" % one(t, 80))
    NS = ["bwrap", "--ro-bind", "/", "/", "--dev", "/dev", "--proc", "/proc", "--unshare-pid", "--die-with-parent"]
    probe = subprocess.run(NS + ["true"], stdout=subprocess.PIPE, stderr=subprocess.PIPE, timeout=30)
    if probe.returncode != 0:
        return info("23", "SKIP：無法建立隔離 PID 命名空間（bwrap 失敗：%s），不改在隔離外執行" % one(probe.stderr.decode(), 160))
    L2 = "afjuwx"; L3 = "AadefFHjlLw"
    forms = [""]
    for i in range(len(L2)):
        for j in range(i + 1, len(L2)):
            forms += [L2[i] + L2[j], L2[i] + " " + L2[j]]
    for x in L3:
        forms.append("-" + x)
    for i in range(len(L3)):
        for j in range(i + 1, len(L3)):
            forms += ["-" + L3[i] + L3[j], "-" + L3[i] + " -" + L3[j]]
    for pre in ("", "-f ", "-lA "):
        for post in ("", " -f", " -lA"):
            forms.append("%s-p 1%s" % (pre, post))
    forms.append("-p 1,2")
    ctl = ["-auxe", "-eg"]
    allf = forms + ctl
    lst = ROOT + "/ps-forms.txt"; put(lst, "\n".join(allf) + "\n")
    marker = "QAMARK" + os.urandom(6).hex()
    runner = ('sleep 600 &\nsleep 0.3\nn=0\nwhile IFS= read -r form; do\n  n=$((n+1))\n  echo "=====FORM $n"\n'
              '  script -qec "stty cols 2000 rows 60 2>/dev/null; ps $form" /dev/null </dev/null 2>&1\n  echo "=====END $n"\ndone < "%s"\nkill %%1 2>/dev/null\n' % lst)
    env = dict(os.environ, QA_LEAK_MARK=marker)
    p = subprocess.run(NS + ["sh", "-c", runner], stdout=subprocess.PIPE, stderr=subprocess.STDOUT, env=env, timeout=900, stdin=subprocess.DEVNULL)
    out = p.stdout.decode("utf-8", "replace"); put(ROOT + "/ps-out.txt", out)
    blocks = {}
    for m in re.finditer(r"=====FORM (\d+)\n(.*?)=====END \1\n", out, re.S):
        blocks[int(m.group(1))] = m.group(2)
    if len(blocks) != len(allf):
        return check("23", False, "ps 輸出區塊數 %d／%d（rc=%s）" % (len(blocks), len(allf), p.returncode))
    leaks = [allf[k - 1] for k in range(1, len(allf) + 1) if k - 1 < len(forms) and marker in blocks[k]]
    ctl_ok = [marker in blocks[len(forms) + i + 1] for i in range(len(ctl))]
    check("23", not leaks and all(ctl_ok), "隔離 PID＋控制終端機：列舉範圍 %d 種寫法洩漏標記的=%s；對照 %s 看得到標記=%s（須全部 True，否則測試無效）" % (len(forms), leaks or "無", ctl, ctl_ok))

# ---------------- AC-304-11、AC-304-20（互動段）：pty ----------------
ASK = r"Allow this action\?|Do you want to [^\n]*\?"   # v0.12.0：選單問題列（REQ-316 畫面表）或文字詢問
def pty(tag, cmd, user=None):
    c = Case(tag, answer=seq([cmd]), env={"OMMD_TRUST_WORKSPACE": "1"}, **({"user": user} if user is not None else {}))
    for p, v in SEC.items():
        put(c.proj + "/" + p, v)
    c.tui()
    ready = c.wait(PROMPT, 40)
    c.key("go")
    asked = False; end = time.time() + 45
    while time.time() < end:
        s = c.screen()
        if re.search(ASK, s):
            asked = True; break
        if c.results:
            break
        time.sleep(0.5)
    if asked:
        c.tm("send-keys", "-t", c.tag, "-l", "2"); time.sleep(2)   # 選 No（數字鍵 2，不送 Enter）
    return c, ready, asked, len(c.results)

def t_pty():
    c, ready, asked, got = pty("pty1", "ls | wc -l")
    ok1 = ready and not asked and got >= 1
    c2, ready2, asked2, got2 = pty("pty2", "touch z")
    ok2 = ready2 and asked2 and not exists(c2, "z")
    check("11-pty", ok1 and ok2, "互動：ls | wc -l 無詢問=%s（ready=%s、結果=%d）；touch z 詢問=%s（z 存在=%s）" % (not asked, ready, got, asked2, exists(c2, "z")))
    user = {"permissions": {"deny": ["Read(./secret.txt)"]}}
    c3, r3, a3, g3 = pty("pty3", "cat *.txt", user)
    c4, r4, a4, g4 = pty("pty4", "ls", user)
    check("20-pty", r3 and a3 and r4 and not a4, "互動 deny Read(./secret.txt)：cat *.txt 詢問=%s（應是）；ls 詢問=%s（應否）" % (a3, a4))

# ---------------- AC-304-11 B 項與 AC-304-02、10、21、14：不在本項 ----------------
info("02-10-21", "B（SA-333）項目不在本次驗收範圍，未實測：AC-304-02、10、21（含 git 與 .git/ 寫入）；AC-304-14 已移除。")

T = [t_r, t_inj, t_06a, t_06b, t_07, t_08, t_09, t_12, t_13, t_15, t_16, t_17, t_18, t_19, t_20_ctl, t_20_sub, t_20_abs, t_20_glob, t_20_outside, t_20_none, t_22, t_22_env, t_23, t_pty]
T = [safe(getattr(f, "__name__", "t"), f) for f in T]
T += [safe("03-" + k, t_l(k)) for k in L]
T += [safe("05-%d" % (i + 1), t_05(i)) for i in range(len(P5))]
T += [safe("20-" + n, f) for n, f in [
    ("hit-deny", t_20("hit-deny", {"permissions": {"deny": ["Read(./secret.txt)"]}}, (), HIT, True)),
    ("hit-ask", t_20("hit-ask", {"permissions": {"ask": ["Read(./secret.txt)"]}}, (), HIT, True)),
    ("hit-disallowed", t_20("hit-disallowed", None, ["--disallowedTools", "Read(./secret.txt)"], HIT, True))]]
par(T, 4)
finish()
PY
