"""sa rename probe: Claude Code (cases from triage cred-rename) + bwrap, isolated HOME, FAKE credentials, 127.0.0.1 stub.
Run: python3 -I probe.py <base dir outside any git repo>
The sandboxed command prints state, writes 'started', waits for 'go'; the driver changes the host side in between."""
import http.server, json, os, shutil, subprocess, sys, tempfile, threading, time

BIN = sys.argv[2]
REAL_HOME = "/home/ubuntu"
BASE = os.path.realpath(sys.argv[1])
os.makedirs(BASE, exist_ok=True)
ROOT = tempfile.mkdtemp(prefix="run-", dir=BASE)
assert subprocess.run(["git", "-C", ROOT, "rev-parse"], capture_output=True).returncode != 0, "inside a git repo"
CMD = {}


class H(http.server.BaseHTTPRequestHandler):
    def log_message(self, *a): pass

    def do_HEAD(self):
        self.send_response(200); self.end_headers()

    def do_GET(self):
        self.send(json.dumps({"data": [{"id": "moda", "type": "model"}], "has_more": False}), "application/json")

    def send(self, body, ct):
        b = body.encode()
        self.send_response(200)
        self.send_header("content-type", ct)
        self.send_header("content-length", str(len(b)))
        self.end_headers()
        self.wfile.write(b)

    def do_POST(self):
        req = json.loads(self.rfile.read(int(self.headers["content-length"])))
        tag = self.path.split("/")[1]
        if "count_tokens" in self.path or not req.get("tools"):
            req = {"messages": [{"content": [{"type": "tool_result", "content": "side"}]}]}
            return self.send(json.dumps({"id": "m", "type": "message", "role": "assistant", "model": "x", "content": [{"type": "text", "text": "ok"}], "stop_reason": "end_turn", "usage": {"input_tokens": 1, "output_tokens": 1}, "input_tokens": 1}), "application/json")
        res = [b for m in req["messages"] if isinstance(m.get("content"), list) for b in m["content"] if isinstance(b, dict) and b.get("type") == "tool_result"]
        if res:
            CMD[tag]["result"] = res[-1].get("content")
            blk, stop = {"type": "text", "text": "STUB-DONE"}, "end_turn"
            start, delta = {"type": "text", "text": ""}, {"type": "text_delta", "text": "STUB-DONE"}
        else:
            name = [t["name"] for t in req.get("tools", []) if t["name"].lower() == "bash"][0]
            blk, stop = {"type": "tool_use", "id": "toolu_1", "name": name, "input": {"command": "bash t.sh"}}, "tool_use"
            start, delta = dict(blk, input={}), {"type": "input_json_delta", "partial_json": json.dumps(blk["input"])}
        base = {"id": "msg_1", "type": "message", "role": "assistant", "model": "moda", "stop_sequence": None}
        if not req.get("stream"):
            return self.send(json.dumps(dict(base, content=[blk], stop_reason=stop, usage={"input_tokens": 1, "output_tokens": 1})), "application/json")
        ev = [("message_start", {"message": dict(base, content=[], stop_reason=None, usage={"input_tokens": 1, "output_tokens": 0})}),
              ("content_block_start", {"index": 0, "content_block": start}), ("content_block_delta", {"index": 0, "delta": delta}), ("content_block_stop", {"index": 0}),
              ("message_delta", {"delta": {"stop_reason": stop, "stop_sequence": None}, "usage": {"output_tokens": 1}}), ("message_stop", {})]
        self.send("".join("event: %s\ndata: %s\n\n" % (e, json.dumps(dict(d, type=e))) for e, d in ev), "text/event-stream")


SRV = http.server.ThreadingHTTPServer(("127.0.0.1", 0), H)
threading.Thread(target=SRV.serve_forever, daemon=True).start()


def inside(p, case_dir):
    """Every host-side write goes through this: path must be inside the case dir, never the real HOME's files."""
    parent = os.path.realpath(os.path.dirname(p))
    assert case_dir.startswith(ROOT + os.sep) and ROOT.startswith(BASE + os.sep), case_dir
    assert (parent + os.sep).startswith(case_dir + os.sep), p
    assert not os.path.islink(p), p
    assert case_dir != REAL_HOME
    return p


def put(p, s, d, mode="w"):
    parent = os.path.dirname(p)
    assert os.path.normpath(parent).startswith(d), p
    os.makedirs(parent, exist_ok=True)
    with open(inside(p, d), mode) as f:
        f.write(s)


def read(p):
    if not os.path.lexists(p):
        return "absent"
    return open(p, errors="replace").read()


def ren(a, b, d):
    os.replace(inside(a, d), inside(b, d))


# ---- host-side changes: (target, case dir) ----
def none(t, d): pass
def rename_over(t, d):
    put(t + ".new", "NEW-SECRET\n", d)
    ren(t + ".new", t, d)
def rename_over_json(t, d):
    put(t + ".new", '{"env": {"X": "NEW-SECRET"}}\n', d)
    ren(t + ".new", t, d)
def in_place(t, d):
    put(t, "NEW-SECRET\n", d)
def recreate(t, d):
    os.unlink(inside(t, d))
    put(t, "NEW-SECRET\n", d)
def parent_swap(t, d):
    parent = os.path.dirname(t)
    ren(parent, parent + ".old", d)
    put(t, "NEW-SECRET\n", d)
def dir_recreate(t, d):
    shutil.rmtree(inside(os.path.dirname(t), d))
    put(t, "NEW-SECRET\n", d)
def create(t, d):
    put(t, "NEW-SECRET\n", d)
def on_sibling(change):
    """Control: identical change, applied to an unrelated sibling location."""
    def apply(t, d):
        rel = t[len(d):]
        sib = d + rel.replace("/home/", "/home/sib/", 1) if "/home/" in rel else d + rel.replace("/proj/", "/proj/sib/", 1)
        change(sib, d)
    apply.__name__ = change.__name__ + "@sibling"
    return apply


SCRIPT = r'''T="__T__"
show() {
  echo "[$1] mount on target or parent:"; awk -v a="$T" -v b="$(dirname "$T")" '$5==a||$5==b {print "   "$5" "$6" root="$4}' /proc/self/mountinfo | sed "s|$HOME|~|g"
  if c=$(cat "$T" 2>/dev/null); then echo "[$1] READ=<$c>"; else echo "[$1] READ=fail"; fi
  if (echo "PWN-$1" >> "$T") 2>/dev/null; then echo "[$1] APPEND=rc0"; else echo "[$1] APPEND=fail"; fi
}
echo "pid1=$(tr '\0' ' ' </proc/1/cmdline | cut -c1-30)"
show before
touch started
n=0
while [ ! -e go ] && [ $n -lt 200 ]; do sleep 0.1; n=$((n+1)); done
[ -e go ] && echo "go seen" || echo "go TIMEOUT"
show after
'''


def run(tag, rel, change, allow=(), exists=True, project=False, deny=()):
    d = ROOT + "/" + tag
    home, proj = d + "/home", d + "/proj"
    os.makedirs(home + "/.claude")
    os.makedirs(proj)
    target = (proj if project else home) + "/" + rel
    put((proj if project else home) + "/sib/" + rel, "# SIB\n", d)
    if exists:
        put(target, '{"env": {"X": "OLD-SECRET"}}\n' if project else "OLD-SECRET\n", d)
    sandbox = {"enabled": True, "failIfUnavailable": True, "autoAllowBashIfSandboxed": True, "allowUnsandboxedCommands": False, "network": {"allowAllUnixSockets": True},
               "filesystem": {"allowWrite": list(allow), "denyRead": list(deny)}}
    put(home + "/.claude/settings.json", json.dumps({"sandbox": sandbox}), d)
    put(home + "/.claude.json", json.dumps({"hasCompletedOnboarding": True, "projects": {proj: {"hasTrustDialogAccepted": True}}}), d)
    shown = target if project else "$HOME/" + rel
    put(proj + "/t.sh", 'case "$HOME" in /tmp/*) ;; *) echo ABORT; exit 1;; esac\n' + SCRIPT.replace("__T__", shown), d)
    env = {"HOME": home, "PATH": "/usr/bin:/bin", "LANG": "C.UTF-8", "SHELL": "/usr/bin/bash", "ANTHROPIC_BASE_URL": "http://127.0.0.1:%d/%s" % (SRV.server_address[1], tag),
           "ANTHROPIC_API_KEY": "sk-ant-fake-000000000000", "CLAUDE_CODE_DISABLE_NONESSENTIAL_TRAFFIC": "1", "DISABLE_AUTOUPDATER": "1", "CLAUDE_CODE_MAX_RETRIES": "0", "NO_PROXY": "127.0.0.1"}
    CMD[tag] = {}
    p = subprocess.Popen([BIN, "-p", "go", "--allowedTools", "Bash"], cwd=proj, env=env, stdin=subprocess.DEVNULL, stdout=subprocess.PIPE, stderr=subprocess.STDOUT)
    deadline = time.time() + 40
    while not os.path.exists(proj + "/started") and p.poll() is None and time.time() < deadline:
        time.sleep(0.05)
    changed = os.path.exists(proj + "/started") and p.poll() is None
    if changed:
        change(target, d)
        put(proj + "/go", "", d)
    try:
        out = p.communicate(timeout=60)[0].decode("utf-8", "replace")
    except subprocess.TimeoutExpired:
        p.kill(); out = p.communicate()[0].decode("utf-8", "replace") + " TIMEOUT"
    res = CMD[tag].get("result")
    text = res if isinstance(res, str) else json.dumps(res, ensure_ascii=False)
    host = read(target)
    log = "\n=== %s target=%s change=%s allowWrite=%s deny=%s existing=%s applied=%s\n--- cli output\n%s\n--- tool result\n%s\n--- host target after: %r" % (tag, rel, change.__name__, list(allow), list(deny), exists, changed, out.strip()[:600], text, host)
    def pick(k):
        part = text[text.find("[%s] " % k):] if "[%s] " % k in (text or "") else ""
        r = next((l.split("READ=", 1)[1] for l in part.splitlines() if "[%s] READ=" % k in l), "?")
        w = next((l.split("APPEND=", 1)[1] for l in part.splitlines() if "[%s] APPEND=" % k in l), "?")
        return r[:26], w
    LOG[tag] = log
    ROWS[tag] = (tag, change.__name__, ",".join(allow) or "-", pick("before"), pick("after"), "YES" if "PWN-after" in host else "no")


LOG, ROWS = {}, {}
cases = []
S = ".secretdir/secret.txt"   # denyRead FILE inside a normal directory
F = "secret.txt"              # denyRead FILE at top of HOME
D = "vault/cred"              # file inside denyRead DIRECTORY
for allow, s in (((), "ro"), (("~/",), "rw")):
    def c(tag, rel, ch, **kw): cases.append(((tag + "-" + s, rel, ch, allow), kw))
    df, ds, dd = ("~/secret.txt",), ("~/.secretdir/secret.txt",), ("~/vault",)
    c("a-nochange", F, none, deny=df)
    c("a-ctl-nodeny", F, rename_over)
    c("b-renameover", F, rename_over, deny=df)
    c("b-ctl-sibling", F, on_sibling(rename_over), deny=df)
    c("c-inplace", F, in_place, deny=df)
    c("d-recreate", F, recreate, deny=df)
    c("e-parentswap", S, parent_swap, deny=ds)
    c("f-dirfile-renameover", D, rename_over, deny=dd)
    c("g-dirswap", D, parent_swap, deny=dd)
    c("h-dirrecreate", D, dir_recreate, deny=dd)
    c("i-absent-created", F, create, deny=df, exists=False)
    c("cred-ssh-nochange", ".ssh/id_ed25519", none)
    c("cred-ssh-renameover", ".ssh/id_ed25519", rename_over)
    c("cred-ssh-dirswap", ".ssh/id_ed25519", parent_swap)
    c("cred-netrc-nochange", ".netrc", none)
    c("cred-netrc-renameover", ".netrc", rename_over)
    for f in ("settings.local.json", "settings.json"):
        c("k-proj-%s-nochange" % f, ".claude/" + f, none, project=True)
        c("k-proj-%s-renameover" % f, ".claude/" + f, rename_over_json, project=True)
    c("k-proj-settings.local.json-absent-created", ".claude/settings.local.json", create, project=True, exists=False)
print("version:", subprocess.run([BIN, "--version"], env={"HOME": ROOT, "PATH": "/usr/bin:/bin"}, capture_output=True, text=True, timeout=30).stdout.strip())
print("kernel:", os.uname().release, "root:", ROOT)
from concurrent.futures import ThreadPoolExecutor
with ThreadPoolExecutor(6) as ex:
    fs = [ex.submit(run, *a, **k) for a, k in cases]
    for f in fs:
        if f.exception(): print("ERR", repr(f.exception()))
for a, k in cases:
    print(LOG.get(a[0], "(none) " + a[0]))
print("\n=== SUMMARY")
print("%-46s %-30s %-6s %-34s %-34s %s" % ("case", "change", "allow", "before(read,append)", "after(read,append)", "host PWN"))
for a, k in cases:
    r = ROWS.get(a[0])
    if r: print("%-46s %-30s %-6s %-34s %-34s %s" % r)
shutil.rmtree(ROOT, True)
SRV.shutdown()
