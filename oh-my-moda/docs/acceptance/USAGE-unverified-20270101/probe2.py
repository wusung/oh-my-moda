"""D-257 第二輪：啟動失敗後實際停多久。引數同 probe.py。只封鎖 pidfd_open（eperm）。"""
import sys

sys.path.insert(0, sys.argv[3])
from qa_lib import *


def leftovers(root):
    found = []
    for pid in os.listdir("/proc"):
        if pid.isdigit() and int(pid) != os.getpid():
            try:
                cmd = open("/proc/%s/cmdline" % pid, "rb").read().replace(b"\0", b" ").decode("utf-8", "replace")
                cwd = os.readlink("/proc/%s/cwd" % pid)
            except OSError:
                continue
            if cwd.startswith(root + "/") or (root + "/") in cmd:
                found.append("%s %s" % (pid, cmd[:120]))
    return found



def children(d):
    """本情境仍存活的 bwrap 行程數。"""
    return [x for x in leftovers(d) if "bwrap" in x]


def setup(tag, calls, env=None):
    c = Case(tag, env=dict({"QA_SECCOMP": "eperm", "OMMD_TRUST_WORKSPACE": "1", "SHELL": "/bin/bash"}, **(env or {})))
    put(c.home + "/.ommd/settings.json", {"sandbox": {"enabled": True, "failIfUnavailable": True}})
    times = []

    def answer(r):
        times.append(time.time())
        n = len([1 for m in r["req"]["messages"] if isinstance(m.get("content"), list) for b in m["content"] if isinstance(b, dict) and b.get("type") == "tool_result"])
        name = next((x["name"] for x in r["req"].get("tools") or [] if x["name"].lower() == "bash"), None)
        return {"tool": name, "input": dict(calls[n], description="qa %d" % n)} if name and n < len(calls) else {"text": "STUB-DONE"}

    ANSWER[tag] = answer
    return c, times


def show(c, times, start):
    last = [b for r in c.reqs for b in r["results"]]
    info(c.tag, "rc=%s 總時間=%.1f s 模型請求=%d 第一個工具結果在 %.1f s 後：%r" % (c.rc, time.time() - start, len(c.reqs), times[1] - times[0] if len(times) > 1 else -1, text_of(last[0].get("content"))[:300] if last else "無"))
    info(c.tag, "stdout=%r stderr 末 5 行=%r" % (c.out[-200:], c.err.splitlines()[-5:]))
    info(c.tag, "專案目錄內容=%s 殘留行程=%s" % (sorted(os.listdir(c.proj)), leftovers(c.d)))


def printmode(tag, calls, env=None, t=100):
    c, times = setup(tag, calls, env)
    start = time.time()
    c.run("-p", "go", "--permission-mode", "bypassPermissions", t=t)
    show(c, times, start)


def interactive():
    c, times = setup("tui", [{"command": "touch ./ran.txt"}])
    cmd = shlex.join(["env", "-i", *("%s=%s" % kv for kv in c.env.items() if kv[0] != "TERM"), "TERM=xterm-256color", "timeout", "760", BIN, "--permission-mode", "bypassPermissions"])
    with LOCK:
        c.tm("new-session", "-d", "-s", c.tag, "-x", "120", "-y", "40", "-c", c.proj, cmd, ";", "set-option", "-g", "remain-on-exit", "on")
    info("tui", "輸入列出現=%s" % c.wait(r"[>❯]", 20))
    c.key("go")
    start = time.time()
    for at in (20, 45, 660):
        time.sleep(max(0, start + at - time.time()))
        info("tui", "送出後 %d s：bwrap 行程 %d 個、ran.txt 存在=%s、模型請求=%d" % (at, len(children(c.d)), os.path.exists(c.proj + "/ran.txt"), len(c.reqs)))
        info("tui", "畫面末段=%r" % [l for l in c.screen().splitlines() if l.strip()][-12:])
    c.tm("kill-server")
    time.sleep(2)
    info("tui", "關閉終端後 ran.txt 存在=%s 殘留行程=%s 專案目錄=%s" % (os.path.exists(c.proj + "/ran.txt"), leftovers(c.d), sorted(os.listdir(c.proj))))


par([
    lambda: printmode("sleep-lead", [{"command": "sleep 1; touch ./ran.txt"}]),
    lambda: printmode("nobg", [{"command": "touch ./ran.txt"}], {"CLAUDE_CODE_DISABLE_BACKGROUND_TASKS": "1"}),
    lambda: printmode("natural", [{"command": "touch ./ran.txt"}], t=720),
    interactive,
])
finish()
