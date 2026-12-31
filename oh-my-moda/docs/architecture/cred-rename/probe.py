"""cred-rename probe: deployed ommd + bwrap, isolated HOME, FAKE credentials, 127.0.0.1 stub.
Run: python3 -I probe.py <base dir outside any git repo>
The sandboxed command prints state, writes 'started', waits for 'go'; the driver changes the host side in between."""
import http.server, json, os, shutil, subprocess, sys, tempfile, threading, time

BIN = "/home/ubuntu/.cargo/bin/ommd"
REAL_HOME = "/home/ubuntu"
BASE = os.path.realpath(sys.argv[1])
os.makedirs(BASE, exist_ok=True)
ROOT = tempfile.mkdtemp(prefix="run-", dir=BASE)
assert subprocess.run(["git", "-C", ROOT, "rev-parse"], capture_output=True).returncode != 0, "inside a git repo"
CMD = {}


class H(http.server.BaseHTTPRequestHandler):
    def log_message(self, *a): pass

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


def run(tag, rel, change, allow=(), exists=True, project=False, sandbox_extra=None):
    d = ROOT + "/" + tag
    home, proj = d + "/home", d + "/proj"
    os.makedirs(home)
    os.makedirs(proj)
    os.makedirs(d + "/tmp")
    target = (proj if project else home) + "/" + rel
    # sibling tree for controls
    sib = (proj if project else home) + "/sib/" + rel
    put(sib, "# SIB\n", d)
    if exists:
        put(target, '{"env": {"X": "OLD-SECRET"}}\n' if project else "OLD-SECRET\n", d)
    fs = {"allowWrite": list(allow)}
    sandbox = {"enabled": True, "failIfUnavailable": True, "allowUnsandboxedCommands": False, "filesystem": fs}
    for k, v in (sandbox_extra or {}).items():
        sandbox[k] = v
    put(home + "/.claude/settings.json", json.dumps({"permissions": {"allow": ["Bash"]}, "sandbox": sandbox}), d)
    put(d + "/managed.json", "{}", d)
    shown = target if project else "$HOME/" + rel
    put(proj + "/t.sh", SCRIPT.replace("__T__", shown), d)
    env = {"HOME": home, "PATH": "/usr/local/bin:/usr/bin:/bin", "LANG": "C.UTF-8", "OMMD_TMPDIR": d + "/tmp", "OMMD_MANAGED_SETTINGS_FILE": d + "/managed.json",
           "OMMD_BASE_URL": "http://127.0.0.1:%d/%s" % (SRV.server_address[1], tag), "OMMD_API_KEY": "fake-cred-rename", "OMMD_MODEL": "moda", "NO_PROXY": "127.0.0.1", "BIN": BIN}
    CMD[tag] = {}
    p = subprocess.Popen(["bash", "-c", 'timeout 60 "$BIN" -p go </dev/null 2>&1 | head -200'], cwd=proj, env=env, stdout=subprocess.PIPE)
    deadline = time.time() + 40
    while not os.path.exists(proj + "/started") and p.poll() is None and time.time() < deadline:
        time.sleep(0.05)
    changed = os.path.exists(proj + "/started") and p.poll() is None
    if changed:
        change(target, d)
        put(proj + "/go", "", d)
    out = p.communicate(timeout=70)[0].decode("utf-8", "replace")
    res = CMD[tag].get("result")
    res = res if isinstance(res, str) else json.dumps(res, ensure_ascii=False)
    print("\n=== %s target=%s change=%s allowWrite=%s existing=%s extra=%s host_change_applied=%s" % (tag, rel, change.__name__, list(allow), exists, sandbox_extra, changed))
    print("--- ommd output\n%s\n--- tool result\n%s" % (out.strip(), res))
    host = read(target)
    print("--- host target after: %r" % host)
    try:
        text = json.loads(res)["stdout"]
    except (ValueError, KeyError, TypeError):
        text = ""
    after = text[text.find("[after] "):].splitlines() if "[after] " in text else []
    r = next((l.split("READ=", 1)[1] for l in after if "READ=" in l), "?")
    if r.startswith("<") and not r.endswith(">"):
        r += " ..."
    SUMMARY.append((tag, change.__name__, ",".join(allow) or "-", r, "YES" if "PWN-after" in host else "no"))


SUMMARY = []
ver = subprocess.run(["bash", "-c", 'timeout 60 "%s" --version </dev/null 2>&1 | head -5' % BIN], env={"HOME": ROOT, "PATH": "/usr/bin:/bin"}, capture_output=True, text=True).stdout.strip()
print("version:", ver)
print("kernel:", os.uname().release)
print("bwrap:", subprocess.run(["bwrap", "--version"], capture_output=True, text=True).stdout.strip())
print("root:", ROOT)

W = ("~/",)
F = ".vault-token"              # hidden FILE at top of HOME
N = ".moda/auth.json"           # hidden FILE inside a normal directory
D = ".aws/credentials"          # file inside hidden DIRECTORY ~/.aws
NONE = {"credentials": {"preset": "none"}}
for allow, s in (((), "ro"), (W, "rw")):
    run("a-nochange-" + s, F, none, allow)
    run("a-ctl-preset-none-" + s, F, none, allow, sandbox_extra=NONE)
    run("b-renameover-" + s, F, rename_over, allow)
    run("b-ctl-sibling-" + s, F, on_sibling(rename_over), allow)
    run("c-inplace-" + s, F, in_place, allow)
    run("d-recreate-" + s, F, recreate, allow)
    run("d-ctl-sibling-" + s, F, on_sibling(recreate), allow)
    run("e-parentswap-" + s, N, parent_swap, allow)
    run("e-ctl-sibling-" + s, N, on_sibling(parent_swap), allow)
    run("f-dirfile-renameover-" + s, D, rename_over, allow)
    run("g-dirswap-" + s, D, parent_swap, allow)
    run("g-ctl-sibling-" + s, D, on_sibling(parent_swap), allow)
    run("h-dirrecreate-" + s, D, dir_recreate, allow)
    run("i-absent-created-" + s, F, create, allow, exists=False)
# same mechanism on other protections
run("j-denyread-renameover", "secret.txt", rename_over, (), sandbox_extra={"filesystem": {"denyRead": ["~/secret.txt"]}})
run("k-projsettings-nochange", ".claude/settings.local.json", none, project=True)
run("k-projsettings-renameover", ".claude/settings.local.json", rename_over_json, project=True)

print("\n=== SUMMARY (after host change)\n%-28s %-24s %-10s %-22s %s" % ("case", "change", "allowWrite", "read", "host got PWN"))
for row in SUMMARY:
    print("%-28s %-24s %-10s %-22s %s" % row)
shutil.rmtree(ROOT)
SRV.shutdown()
