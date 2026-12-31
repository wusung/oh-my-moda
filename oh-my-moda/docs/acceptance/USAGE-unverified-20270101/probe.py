"""D-257 黑箱探針。引數：<沙盒> <ommd 包裝檔> <qa_lib 目錄> D-257。"""
import sys

sys.path.insert(0, sys.argv[3])
from qa_lib import *

SENT = {}
_post = Handler.do_POST


def do_POST(h):
    _post(h)
    SENT.setdefault(h.path.split("/")[1], []).append(time.time())


Handler.do_POST = do_POST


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


def run(tag, mode, sandbox, calls, t=60, trace=False):
    c = Case(tag, env={"QA_SECCOMP": mode, "OMMD_TRUST_WORKSPACE": "1", "SHELL": "/bin/bash"})
    put(c.home + "/.ommd/settings.json", {"sandbox": {"enabled": sandbox, "failIfUnavailable": True}})
    times = []

    def answer(r):
        times.append(time.time())
        n = len([1 for m in r["req"]["messages"] if isinstance(m.get("content"), list) for b in m["content"] if isinstance(b, dict) and b.get("type") == "tool_result"])
        name = next(x["name"] for x in r["req"]["tools"] if x["name"].lower() == "bash")
        return {"tool": name, "input": dict(calls[n], description="qa %d" % n)} if n < len(calls) else {"text": "STUB-DONE"}

    ANSWER[tag] = answer
    pre = ("strace", "-f", "-qq", "-e", "trace=pidfd_open", "-o", c.d + "/strace.txt") if trace else ()
    start = time.time()
    c.run("-p", "go", "--permission-mode", "bypassPermissions", t=t, pre=pre)
    total = time.time() - start
    last = [b for m in (c.reqs[-1]["req"]["messages"] if c.reqs else []) if isinstance(m.get("content"), list) for b in m["content"] if isinstance(b, dict) and b.get("type") == "tool_result"]
    info(tag, "seccomp=%s sandbox=%s rc=%s 總時間=%.1f s 模型請求=%d" % (mode, sandbox, c.rc, total, len(c.reqs)))
    for i, b in enumerate(last):
        sec = times[i + 1] - SENT[tag][i] if i + 1 < len(times) else -1
        info(tag, "命令 %d %s：耗時 %.1f s is_error=%s 工具結果=%r" % (i, json.dumps(calls[i], ensure_ascii=False), sec, bool(b.get("is_error")), text_of(b.get("content"))[:500]))
    info(tag, "專案目錄內容=%s" % sorted(os.listdir(c.proj)))
    info(tag, "stderr 的 sandbox 訊息=%r" % [l for l in c.err.splitlines() if "sandbox" in l.lower() or "沙箱" in l][:5])
    info(tag, "結束後殘留行程=%s" % leftovers(c.d))
    if trace:
        lines = [l for l in open(c.d + "/strace.txt") if "pidfd_open" in l]
        info(tag, "strace pidfd_open 共 %d 行，例=%r" % (len(lines), lines[-3:]))


FG = {"command": "touch ./ran.txt", "timeout": 8000}
for mode in ("none", "harmless"):
    run("on-" + mode, mode, True, [FG])
for mode in ("eperm", "enosys"):
    run("on-" + mode, mode, True, [FG])
    run("off-" + mode, mode, False, [FG])
run("trace-eperm", "eperm", True, [FG], trace=True)
run("bg-eperm", "eperm", True, [{"command": "touch ./ran-bg.txt", "run_in_background": True}, {"command": "sleep 5; ls", "timeout": 8000}], t=60)
run("default-eperm", "eperm", True, [{"command": "touch ./ran.txt"}], t=200)
finish()
