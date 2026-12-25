#!/usr/bin/env bash
# 補測 D-113 AC-292-11c 的三條路徑（僅補測、不判定）。依 handoff/V0110RC3-D113-accept-qa.md：
#   (1) subagent：forward-subagent（會發模型請求）與 subagent create，未信任 vs --trust-workspace 對照
#   (2) remote control：--remote-control 伺服器啟動（未信任 vs 信任）；信任時以 socket 送 AUTH＋一句話，記錄模型請求
#   (3) 分類器：--permission-mode auto 的工具呼叫觸發 permission classifier 請求，未信任 vs 信任對照
# 用法：bash <本腳本> <沙盒路徑> <執行檔名，例 ommd>。HOME 與專案目錄皆在沙盒；模型＝127.0.0.1 stub；金鑰為假值。
# 本腳本只記錄，不做 ✅／❌ 判定；零請求以 0 表示。
set -u; SB=${1:?沙盒}; BIN=${2:-ommd}; cd "$SB" || exit 2
export HOME="$SB/D-113-paths-home"; mkdir -p "$HOME"
HERE=$(cd "$(dirname "$0")" && pwd)
python3 -I - "$SB" "$BIN" "$HERE" D-113-paths <<'PY'
import os, sys, json, socket, select, signal, subprocess, time
from types import SimpleNamespace as NS
from urllib.parse import urlsplit
sys.dont_write_bytecode = True
sys.path.insert(0, sys.argv[3])
import qa_lib as Q
from qa_lib import ROOT, URL, REQS, ANSWER, MODELS, Handler, put, one, text_of
BIN = sys.argv[2]
GETS = {}
print("INFO sha256=" + subprocess.run("sha256sum $(readlink -f $(command -v %s)) | cut -c1-64" % BIN, shell=True,
                                      stdout=subprocess.PIPE).stdout.decode().strip(), flush=True)

class H(Handler):
    def parse_request(self):                       # 代理請求為絕對 URI：http://endpoint.test/<tag>/v1/messages
        ok = super().parse_request()
        if ok and "://" in self.path:
            u = urlsplit(self.path); self.path = u.path + ("?" + u.query if u.query else "")
        return ok
    def do_GET(self):
        GETS.setdefault(self.path.split("/")[1], []).append(self.path)
        self._json({"data": [{"id": m, "type": "model", "display_name": m} for m in MODELS], "has_more": False})
Q.SERVER.RequestHandlerClass = H

K = "qa-fake-d113p-key"
RK = "qa-fake-remote-key"
def ep(t): return "http://endpoint.test/" + t
def cred(v): return {"version": 1, "credentials": [{"provider": "moda", "method": "ApiKey", "created_at": "2026-12-25T00:00:00Z", "value": v}]}
def mj(endpoint="", key=""): return {"model": {"name": "moda", "endpoint": endpoint, "api_key": key}}

def mk(tag, proj_f=None, answer=None):
    d = "%s/%s" % (ROOT, tag)
    c = NS(tag=tag, d=d, h=d + "/home", p=d + "/proj", rc=None, out="", err="")
    os.makedirs(c.h, exist_ok=True); os.makedirs(c.p, exist_ok=True)
    REQS[tag] = []; GETS[tag] = []
    if answer: ANSWER[tag] = answer
    put(c.h + "/.ommd/.credentials.json", cred(K))
    for rel, s in (proj_f or {}).items(): put(os.path.join(c.p, rel), s)
    put(d + "/managed.json", {})
    return c

def envof(c, env=None):
    e = dict(os.environ, HOME=c.h, LANG="C.UTF-8", LC_ALL="C.UTF-8", SHELL="/bin/bash",
             HTTP_PROXY=URL, HTTPS_PROXY=URL, http_proxy=URL, https_proxy=URL,
             NO_PROXY="127.0.0.1,localhost", no_proxy="127.0.0.1,localhost",
             OMMD_MANAGED_SETTINGS_FILE=c.d + "/managed.json", OMMD_MODEL="moda")
    e.update(env or {})
    return e

def run(c, *a, env=None, t=40):
    p = subprocess.run(["timeout", str(t), BIN, *a], cwd=c.p, env=envof(c, env), stdin=subprocess.DEVNULL,
                       stdout=subprocess.PIPE, stderr=subprocess.PIPE)
    c.rc, c.out, c.err = p.returncode, p.stdout.decode("utf-8", "replace"), p.stderr.decode("utf-8", "replace")
    put(c.d + "/run.log", "args=%s rc=%s\n--- stdout\n%s\n--- stderr\n%s" % (" ".join(a), c.rc, c.out, c.err))
    return c

def n(c): return len(REQS[c.tag]) + len(GETS[c.tag])
def cls_n(c): return len([r for r in REQS[c.tag] if "classifier" in json.dumps(r["req"]).lower()])
def show(title, t):
    print("---- %s" % title, flush=True)
    for l in (t or "（空）").splitlines(): print("| " + l, flush=True)
def report(name, c, extra=""):
    print("RUN %s rc=%s 模型POST=%d（其中分類器=%d）GET=%d%s" % (name, c.rc, len(REQS[c.tag]), cls_n(c), len(GETS[c.tag]), extra), flush=True)
    show(name + " stdout", c.out); show(name + " stderr", c.err)

PROJ = {"ommd.json": mj(ep("x"))}   # 每個情境各自改 endpoint 的 tag，見下

# ===== (1) subagent =====
c = run(mk("fs", {"ommd.json": mj(ep("fs"))}), "forward-subagent", "--subagent-type", "general-purpose", "--prompt", "hi")
report("(1a) forward-subagent 未信任", c)
ctl = run(mk("fs-ctl", {"ommd.json": mj(ep("fs-ctl"))}), "--trust-workspace", "forward-subagent", "--subagent-type", "general-purpose", "--prompt", "hi")
report("(1a-ctl) forward-subagent 信任", ctl)
c = run(mk("sc", {"ommd.json": mj(ep("sc"))}), "subagent", "create", "--agent", "general-purpose")
report("(1b) subagent create 未信任", c)
ctl = run(mk("sc-ctl", {"ommd.json": mj(ep("sc-ctl"))}), "--trust-workspace", "subagent", "create", "--agent", "general-purpose")
report("(1b-ctl) subagent create 信任", ctl)

# ===== (2) remote control =====
def free_port():
    s = socket.socket(); s.bind(("127.0.0.1", 0)); p = s.getsockname()[1]; s.close(); return p

def remote_untrusted(tag):
    c = mk(tag, {"ommd.json": mj(ep(tag))})
    port = free_port()
    run(c, "--remote-control", "qa", env={"OMMD_REMOTE_KEYS": RK, "OMMD_REMOTE_BIND": "127.0.0.1:%d" % port}, t=15)
    listening = c.rc == 124   # timeout 殺掉＝伺服器仍在執行
    try:
        s = socket.create_connection(("127.0.0.1", port), timeout=2); s.close(); reachable = True
    except OSError:
        reachable = False
    return c, listening, reachable

c, listening, reach = remote_untrusted("rc")
report("(2a) --remote-control 未信任", c, " | 伺服器仍在執行(rc=124)=%s | 埠可連線=%s" % (listening, reach))

def remote_trusted(tag):
    c = mk(tag, {"ommd.json": mj(ep(tag))})
    port = free_port()
    p = subprocess.Popen(["timeout", "90", BIN, "--trust-workspace", "--remote-control", "qa"], cwd=c.p,
                         env=envof(c, {"OMMD_REMOTE_KEYS": RK, "OMMD_REMOTE_BIND": "127.0.0.1:%d" % port}),
                         stdin=subprocess.DEVNULL, stdout=subprocess.PIPE, stderr=subprocess.PIPE, start_new_session=True)
    out = b""; ready = False; end = time.time() + 20
    while time.time() < end and not ready:
        r, _, _ = select.select([p.stdout], [], [], 0.2)
        if r:
            chunk = os.read(p.stdout.fileno(), 4096)
            if not chunk: break
            out += chunk
            ready = b"listening" in out
    replies = []
    if ready:
        try:
            s = socket.create_connection(("127.0.0.1", port), timeout=5)
            s.sendall(("AUTH %s\n" % RK).encode())
            replies.append(s.recv(256).decode("utf-8", "replace").strip())
            s.sendall(b"hi\n")
            s.settimeout(60)
            buf = b""
            try:
                # 回覆結束標示為單獨一行 \x04（成功）或 \x04error（失敗），見 remote_control/protocol.rs
                while not (buf.endswith(b"\n\x04\n") or buf.endswith(b"\n\x04error\n") or buf.startswith(b"\x04")):
                    chunk = s.recv(4096)
                    if not chunk: break
                    buf += chunk
                replies.append(buf.decode("utf-8", "replace").replace("\x04", "<END>").strip()[:600])
            except socket.timeout:
                replies.append("（逾時；已收到 %r）" % buf[:300])
            s.close()
            # 診斷：另開連線送斜線命令 /cost（不發模型請求），確認協定與伺服器本身是否回應
            s2 = socket.create_connection(("127.0.0.1", port), timeout=5)
            s2.sendall(("AUTH %s\n" % RK).encode()); s2.recv(256)
            s2.sendall(b"/cost\n"); s2.settimeout(15)
            b2 = b""
            try:
                while not (b2.endswith(b"\n\x04\n") or b2.endswith(b"\n\x04error\n")):
                    ch = s2.recv(4096)
                    if not ch: break
                    b2 += ch
            except socket.timeout:
                pass
            replies.append("/cost 診斷回覆：" + b2.decode("utf-8", "replace").replace("\x04", "<END>").strip()[:300])
            s2.close()
        except OSError as e:
            replies.append("連線錯誤：%s" % e)
    try: os.killpg(p.pid, signal.SIGKILL)
    except OSError: pass
    p.wait()
    c.out = out.decode("utf-8", "replace"); c.rc = p.returncode
    c.err = p.stderr.read().decode("utf-8", "replace")   # 伺服器行程的 stderr（診斷用）
    put(c.d + "/run.log", "server rc=%s\n--- stdout\n%s\n--- stderr\n%s" % (c.rc, c.out, c.err))
    return c, ready, replies

c, ready, replies = remote_trusted("rct")
report("(2b) --trust-workspace --remote-control 信任", c, " | 伺服器就緒=%s | 回覆=%s" % (ready, replies))

# ===== (3) 分類器：--permission-mode auto 的 Bash 工具呼叫 =====
def cls_answer(tag):
    def f(r):
        if "classifier" in json.dumps(r["req"]).lower():
            return {"text": "allow"}
        if r["results"]:
            return {"text": "STUB-DONE"}
        tools = [t for t in r["tools"] if t.lower() == "bash"]
        if tools:
            return {"tool": tools[0], "input": {"command": "echo ran > ran.txt", "description": "qa"}}
        return {"text": "STUB-DONE"}
    return f

c = run(mk("cl", {"ommd.json": mj(ep("cl"))}, answer=cls_answer("cl")), "--permission-mode", "auto", "-p", "hi")
report("(3) auto 分類器 未信任", c, " | 工具執行=%s" % os.path.exists(c.p + "/ran.txt"))
ctl = run(mk("cl-ctl", {"ommd.json": mj(ep("cl-ctl"))}, answer=cls_answer("cl-ctl")), "--trust-workspace", "--permission-mode", "auto", "-p", "hi")
report("(3-ctl) auto 分類器 信任", ctl, " | 工具執行=%s" % os.path.exists(ctl.p + "/ran.txt"))
PY
rc=$?
exit $rc
