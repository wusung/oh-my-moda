#!/usr/bin/env bash
# 驗收腳本 SA-239（REQ：/home/ubuntu/Workspace/oh-my-moda/oh-my-moda/docs/requirements/sa/REQ-239-subagent-system-prompt.md，AC-239-01、03、04）。
# 用法：bash <本檔> <沙盒路徑> <執行檔名，例 ommd>
# 模型請求只送 127.0.0.1 stub；每個情境獨立假 HOME、假金鑰（qa_lib.py）。
# AC-239-01 是模型回應行為的比較，stub 無法執行，只印 SKIP 與 system prompt 的旁證。
set -u; SB=${1:?沙盒}; BIN=${2:-ommd}; HERE="$(cd "$(dirname "${BASH_SOURCE[0]}")" && pwd)"; cd "$SB" || exit 2
export HOME="$SB/SA-239-home"; mkdir -p "$HOME"
exec python3 -I - "$SB" "$BIN" "$HERE" SA-239 <<'PY'
import sys, uuid
sys.path.insert(0, sys.argv[3])
from qa_lib import *

U, P, L = "MARK-USER-111", "MARK-PROJECT-222", "MARK-LOCAL-333"
H, F, S = "SECRET-HIST-901", "SECRET-FILE-902", "SECRET-SKILL-903"


def blob(rec):
    return json.dumps(rec["req"], ensure_ascii=False)


def is_sub(rec):
    return "SUBTASK" in text_of(rec["req"]["messages"][0].get("content"))


def ndone(rec):
    return sum(1 for m in rec["req"]["messages"] if isinstance(m.get("content"), list) for b in m["content"] if isinstance(b, dict) and b.get("type") == "tool_result")


def spawner(subtype, sub_prompt="SUBTASK 列出 1 到 3", before=(), base=0):
    """主模型：依序呼叫 before，再呼叫 Agent；子代理一律回 SUB-DONE。"""
    def f(r):
        if is_sub(r):
            return {"text": "SUB-DONE"}
        inp = {"description": "qa task", "prompt": sub_prompt}
        if subtype:
            inp["subagent_type"] = subtype
        calls = list(before) + [("Agent", inp)]
        n = ndone(r) - base
        return {"tool": calls[n][0], "input": calls[n][1]} if 0 <= n < len(calls) else {"text": "MAIN-DONE"}
    return f


def split(c, n0=0):
    main = [r for r in c.reqs[n0:] if not is_sub(r)]
    sub = [r for r in c.reqs[n0:] if is_sub(r)]
    return main, sub


def layers(c):
    put(c.home + "/.claude/AGENTS.md", "user rule " + U + "\n")
    put(c.proj + "/AGENTS.md", "project rule " + P + "\n")
    put(c.proj + "/AGENTS.local.md", "local rule " + L + "\n")
    put(c.home + "/.claude/agents/qa-custom.md", "---\nname: qa-custom\ndescription: qa custom agent\n---\nYou are the qa custom agent.\n")
    put(c.home + "/.claude/agents/qa-omit.md", "---\nname: qa-omit\ndescription: qa omit agent\nomitClaudeMd: true\n---\nYou are the qa omit agent.\n")


def has(rec):
    b = blob(rec)
    return [k for k, v in (("user", U), ("project", P), ("local", L)) if v in b]


# ---------------- AC-239-04 ----------------
for repo in (False, True):
    for t, want in (("default", 3), ("qa-custom", 3), ("general-purpose", 3), ("explorer", 0), ("plan", 0), ("qa-omit", 0)):
        tag = ("g-" if repo else "n-") + t
        c = Case(tag, spawner(t))
        layers(c)
        if repo:
            subprocess.run(["git", "-C", c.proj, "init", "-q", "-b", "main"], check=True)
        c.run("-p", "MAINTASK spawn", "--permission-mode", "bypassPermissions")
        main, sub = split(c)
        ok = c.rc == 0 and bool(sub) and len(has(sub[0])) == want and bool(main) and all(len(has(r)) == 3 for r in main)
        check("04-" + tag, ok, "%s 類型 %s：子代理請求數=%d 含標記=%s（預期 %d 個）；主會話各請求含=%s；rc=%s %s" % (
            "repo 內" if repo else "非 repo", t, len(sub), has(sub[0]) if sub else None, want, [len(has(r)) for r in main], c.rc,
            "" if sub else "out=" + one(c.out + c.err, 200) + " results=" + one(c.results, 200)))

# ---------------- AC-239-03 ----------------
def mem(tag, label, secret, before=(), hist=False, explicit=False, repo=False):
    sub_prompt = "SUBTASK 列出 1 到 3" + (" 附帶脈絡 " + secret if explicit else "")
    c = Case(tag, spawner("general-purpose", sub_prompt, before=before))
    if repo:
        subprocess.run(["git", "-C", c.proj, "init", "-q", "-b", "main"], check=True)
    put(c.proj + "/secret.txt", "file content " + F + "\n")
    put(c.home + "/.claude/skills/qa-secret/SKILL.md", "---\nname: qa-secret\ndescription: qa secret skill\n---\nskill body " + S + "\n")
    n0 = 0
    if hist:
        sid = str(uuid.uuid4())
        keep = ANSWER[tag]
        ANSWER[tag] = lambda r: {"text": "記住了"}
        c.run("--session-id", sid, "-p", "請記住 " + secret)
        ANSWER[tag] = keep
        n0 = len(c.reqs)
        c.run("--resume", sid, "-p", "MAINTASK spawn", "--permission-mode", "bypassPermissions")
    else:
        c.run("-p", "MAINTASK spawn", "--permission-mode", "bypassPermissions")
    main, sub = split(c, n0)
    in_main = bool(main) and secret in blob(main[-1])
    in_sub = bool(sub) and any(secret in blob(r) for r in sub)
    ok = c.rc == 0 and bool(sub) and in_main and in_sub == explicit
    check(tag, ok, "%s：主會話最後請求含記憶內容=%s；子代理請求數=%d 含=%s（預期 %s）；rc=%s %s" % (
        label, in_main, len(sub), in_sub, explicit, c.rc, "" if ok else "out=" + one(c.out + c.err, 200) + " results=" + one(c.results, 300)))
    return c


read = ("read", {"path": "secret.txt"})
skill = ("Skill", {"skill": "qa-secret"})
for repo in (False, True):
    x, w = ("g", "repo 內") if repo else ("n", "非 repo")
    mem("03-hist-" + x, w + " 對話歷史", H, hist=True, repo=repo)
    mem("03-file-" + x, w + " 已讀檔案", F, before=(read,), repo=repo)
    mem("03-skill-" + x, w + " 已載入技能", S, before=(skill,), repo=repo)
mem("03-hist-x", "對照：明確寫進 Agent prompt（歷史內容）", H, hist=True, explicit=True)
mem("03-file-x", "對照：明確寫進 Agent prompt（檔案內容）", F, before=(read,), explicit=True)
mem("03-skill-x", "對照：明確寫進 Agent prompt（技能內容）", S, before=(skill,), explicit=True)

# ---------------- AC-239-01（旁證） ----------------
c = Case("i01", spawner(None))
c.run("-p", "MAINTASK spawn", "--permission-mode", "bypassPermissions")
main, sub = split(c)


def system(rec):
    return text_of(rec["req"].get("system") or "")


if main and sub:
    m, s = system(main[0]), system(sub[0])
    paras = [p.strip() for p in m.split("\n\n") if len(p.strip()) > 20]
    miss = [p for p in paras if p not in s]
    info("01", "system 長度 主=%d 子=%d；主會話段落 %d 段中子代理缺 %d 段：%s" % (len(m), len(s), len(paras), len(miss), [one(p, 70) for p in miss]))
    info("01", "子代理代理段落：" + one(s[s.find("You are running as agent type"):][:600], 600))
print("SKIP 01 AC-239-01 比較主代理與子代理的回應語氣、長度、專業程度需要真實模型，本腳本只用 stub，未執行", flush=True)
finish()
PY
