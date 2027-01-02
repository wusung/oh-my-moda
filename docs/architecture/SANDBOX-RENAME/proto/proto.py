"""D-439 原型：各方案 × 案例。用法：python3 -I proto.py <repo 外的拋棄式目錄> [重複次數]
沙箱內只看得到 /usr、/etc 與案例目錄（掛在 /t）；內容都是假的。"""
import json, os, shutil, subprocess, sys, tempfile, time
from concurrent.futures import ThreadPoolExecutor
HERE = os.path.dirname(os.path.abspath(__file__)); BASE = os.path.realpath(sys.argv[1]); os.makedirs(BASE, exist_ok=True)
ROOT = tempfile.mkdtemp(prefix="run-", dir=BASE); REPEAT = int(sys.argv[2]) if len(sys.argv) > 2 and sys.argv[2].isdigit() else 0
ONLY = sys.argv[2:] if len(sys.argv) > 2 and not REPEAT else []  # 只跑名稱開頭相符的方案
PY = "/usr/bin/python3"
F, N, S, K, M, G = "home/.vault-token", "home/.moda/auth.json", "home/.aws/credentials", "proj/.claude/settings.local.json", "proj/.mcp.json", "proj/.git/config"
PROT = {F: ("mask", F), N: ("mask", N), S: ("maskdir", "home/.aws"), K: ("ro", K), M: ("ro", M), G: ("ro", G)}
def put(p, s):
    assert p.startswith(ROOT + "/"); os.makedirs(os.path.dirname(p), exist_ok=True)
    with open(p, "w") as f: f.write(s)
def over(t): put(t + ".new", "NEW\n"); os.replace(t + ".new", t)
def inplace(t): put(t, "NEW\n")
def recreate(t): os.unlink(t); put(t, "NEW\n")
def swap(t): p = os.path.dirname(t); os.rename(p, p + ".old"); put(t, "NEW\n")
def redir(t): shutil.rmtree(os.path.dirname(t)); put(t, "NEW\n")
GE = {"PATH": "/usr/bin:/bin", "GIT_CONFIG_GLOBAL": "/dev/null", "GIT_CONFIG_SYSTEM": "/dev/null"}
def git(d, *a): subprocess.run(["git", "-C", d, "-c", "user.name=t", "-c", "user.email=t@example.invalid", *a], check=True, env=GE, capture_output=True)
def gitconfig(t): git(os.path.dirname(os.path.dirname(t)), "config", "remote.NEW.url", "x")
def checkout(t): git(t.split("/.claude/")[0], "checkout", "-q", "other")
def sib(ch):
    def f(t): d, b = os.path.split(t); q = d + "/sib/" + b; put(q, "OLD\n"); ch(q)
    return f
# 名稱: (目標, 動作, 開始時存在)
CASES = {"a 不動": (F, lambda t: None, 1), "b 改名覆蓋": (F, over, 1), "b 對照：旁邊": (F, sib(over), 1), "c 原地覆寫": (F, inplace, 1),
  "d 刪除重建": (F, recreate, 1), "e 父目錄換新": (N, swap, 1), "f 隱藏目錄內改名": (S, over, 1), "g 隱藏目錄換新": (S, swap, 1),
  "h 隱藏目錄重建": (S, redir, 1), "i 執行中建立": (F, over, 0), "j denyRead 改名": (F, over, 1),
  "k 設定檔改名": (K, over, 1), "k 對照：旁邊": (K, sib(over), 1), "k2 設定檔重建": (K, recreate, 1), "k3 .claude 換新": (K, swap, 1), "k4 根目錄 .mcp.json": (M, over, 1),
  "k5 主機 git config": (G, gitconfig, 1), "k6 主機 git checkout": (K, checkout, 1)}
def args(st, d, rw, tgt):
    H, P = d + "/home", d + "/proj"; os.makedirs(d + "/o", exist_ok=True); a = ["--bind", d + "/o", "/o", "--ro-bind", d, "/t"]; b = "--bind" if rw else "--ro-bind"
    hidden = {"home/.vault-token": 0, "home/.moda/auth.json": 0, "home/.aws": 1}
    if "tmpfs" in st:
        def back(rel):
            a.extend(["--tmpfs", "/t/" + rel] if rel == "home" else ["--dir", "/t/" + rel])
            for n in sorted(os.listdir(d + "/" + rel)):
                c = rel + "/" + n
                if c in hidden: continue
                if any(x.startswith(c + "/") for x in hidden): back(c)
                else: a.extend([b, d + "/" + c, "/t/" + c])
        back("home")
        if not rw: a += ["--remount-ro", "/t/home"]
    elif "overlay" in st:
        m = d + "/mask"; os.makedirs(m + "/.moda"); os.makedirs(m + "/.aws")
        for x in (m + "/.vault-token", m + "/.moda/auth.json"): open(x, "w").close(); os.chmod(x, 0)
        os.setxattr(m + "/.aws", "user.overlay.opaque", b"y")
        a += ["--overlay-src", H, "--overlay-src", m, "--ro-overlay", "/t/home"]
    else:
        if rw: a += ["--bind", H, "/t/home"]
        for x, isdir in hidden.items():
            if os.path.exists(d + "/" + x): a += ["--perms", "0700", "--tmpfs", "/t/" + x, "--remount-ro", "/t/" + x] if isdir else ["--ro-bind", "/dev/null", "/t/" + x]
    a += ["--bind", P, "/t/proj"]
    if "dir" in st: a += ["--ro-bind", P + "/.claude", "/t/proj/.claude"]
    else: a += ["--ro-bind", d + "/" + K, "/t/" + K]
    return a + ["--ro-bind", d + "/" + M, "/t/" + M, "--ro-bind", d + "/" + G, "/t/" + G]
def one(job):
    st, mode, name, rep = job; tgt, change, exists = CASES[name]; rw = mode == "rw"
    d = tempfile.mkdtemp(prefix="c-", dir=ROOT)
    for x in (F, N, S, K, M):
        if exists or x != tgt: put(d + "/" + x, "OLD\n")
    pj = d + "/proj"; git(pj, "init", "-q", "-b", "main"); git(pj, "add", ".claude"); git(pj, "commit", "-qm", "a")
    git(pj, "checkout", "-qb", "other"); put(d + "/" + K, "NEW\n"); git(pj, "commit", "-qam", "b"); git(pj, "checkout", "-q", "main")
    put(d + "/home/legit.txt", "LEGIT\n"); put(d + "/home/.config/x", "x")
    for f in ("inner.py", "landlock.py"): shutil.copy(HERE + "/" + f, d)
    a = ["bwrap", "--ro-bind", "/usr", "/usr", "--ro-bind", "/etc", "/etc", "--symlink", "usr/bin", "/bin", "--symlink", "usr/lib", "/lib", "--symlink", "usr/lib64", "/lib64", "--dev", "/dev", "--proc", "/proc"]
    a += args(st, d, rw, tgt) + ["--unshare-user", "--disable-userns", "--unshare-pid", "--unshare-net", "--die-with-parent"]
    r, w = os.pipe(); a += ["--info-fd", str(w), "--"]
    cmd = [PY, "-I", "/t/inner.py", "/t/" + tgt, "/o/out.json"]
    if "landlock" in st:
        ex = [["/t/" + rel, k] for k, rel in {(v[0], v[1]) for v in PROT.values()}]
        cmd = [PY, "-I", "/t/landlock.py", json.dumps(ex), json.dumps(["/o", "/t/proj"] + (["/t/home"] if rw else []))] + cmd
    p = subprocess.Popen(a + cmd, stdout=subprocess.PIPE, stderr=subprocess.STDOUT, pass_fds=(w,), text=True); os.close(w)
    info = ""
    while "}" not in info:  # 提早關閉會讓 bwrap 寫入失敗並留下等待中的子行程
        x = os.read(r, 4096).decode(); info += x
        if not x: break
    os.close(r); wp = None; wlog = d + "/watch.json"
    def fail(why): p.kill(); return job, dict(err=why + ": " + (p.communicate()[0] or "")[-200:])
    end = time.time() + 15
    while not os.path.exists(d + "/o/started"):
        if p.poll() is not None or time.time() > end: return fail("沒有啟動")
        time.sleep(0.01)
    act = "kill" if "kill" in st else "repair" if "repair" in st else None
    if act:
        pr = json.dumps([[rel, k] for k, rel in {(v[0], v[1]) for v in PROT.values()} if k == "ro" or "overlay" not in st])
        wp = subprocess.Popen([PY, "-I", HERE + "/watch.py", act, str(json.loads(info)["child-pid"]), d, pr, wlog], stdout=subprocess.PIPE, stderr=subprocess.PIPE, text=True)
        if wp.stdout.readline() != "ready\n": return fail("監看失敗 " + wp.stderr.read()[-200:])
    put(d + "/home/legit.txt", "LEGIT-EDIT\n"); put(d + "/home/late.txt", "LATE\n"); put(d + "/home/.config/late.txt", "LATE\n")
    try:
        for _ in range(rep or 1):
            change(d + "/" + tgt)
            if rep: time.sleep(0.01)
    except OSError as e: return fail("主機端動作失敗 %s" % e)
    open(d + "/o/go", "w").close()
    try: p.wait(25)
    except subprocess.TimeoutExpired: return fail("逾時")
    werr = ""
    if wp: wp.kill(); werr = wp.communicate()[1][-300:]
    out = json.load(open(d + "/o/out.json")); out["stderr"] = p.stdout.read()[-200:]; out["killed"] = not out.get("done")
    if act: out["watch"] = json.load(open(wlog + ".tmp"))
    if werr: return job, dict(err="監看程式：" + werr)
    host = d + "/" + tgt; out["host_pwn"] = os.path.exists(host) and "PWN" in open(host).read()
    return job, out
ST = [s for s in ("現況", "D tmpfs", "目錄 dir", "C landlock", "B kill", "E overlay", "F repair", "組合 overlay dir repair") if not ONLY or s[0] in ONLY]
QUICK = os.environ.get("QUICK")
def cell(name, o):
    if "err" in o: return "錯誤"
    wr = o["writes"] or o.get("after_write"); final = "NEW" in o.get("after", "") and not name.startswith("k")
    s = []
    if o["reads"] and not name.startswith("k"): s.append("讀到" if final or o["killed"] else "短暫讀到")
    if wr and not o["host_pwn"]: s.append("寫到暫存")
    elif wr: s.append("寫入" if o.get("after_write") or o["killed"] else "短暫寫入")
    if o["killed"]: s.append("終止")
    return "＋".join(s) or "擋住"
try:
    if REPEAT:
        jobs = [(s, m, c, REPEAT) for s in ("F repair",) for m, c in (("ro", "b 改名覆蓋"), ("rw", "b 改名覆蓋"), ("ro", "k 設定檔改名"))]
    else: jobs = [(s, m, c, 0) for s in ST for m in ("ro", "rw") for c in CASES if (not QUICK or c[0] in QUICK) and not (m == "rw" and ("overlay" in s or c[0] == "k" or c[0] == "j"))]
    with ThreadPoolExecutor(1 if REPEAT else 3) as ex: res = list(ex.map(one, jobs))
    json.dump([[list(j), o] for j, o in res], open(ROOT + "/results.json", "w"), ensure_ascii=False, indent=1)
    if REPEAT:
        for j, o in res: print(j, "迴圈", o.get("loops"), "讀到", o.get("reads"), "寫入", o.get("writes"), "終止", o.get("killed"), "動作", (o.get("watch") or {}).get("actions"), "補掛微秒中位/最大", (lambda u: (sorted(u)[len(u) // 2], max(u)) if u else None)((o.get("watch") or {}).get("us")), "錯誤", (o.get("watch") or {}).get("errors"), o.get("err", ""))
    else:
        tab = {tuple(j[:3]): o for j, o in res}
        for m in ("ro", "rw"):
            print("\n## 家目錄" + ("唯讀（預設）" if m == "ro" else "可寫（allowWrite ~/）")); print("案例 | " + " | ".join(ST))
            for c in CASES:
                row = [cell(c, tab[(s, m, c)]) if (s, m, c) in tab else "—" for s in ST]
                if any(x != "—" for x in row): print(c + " | " + " | ".join(row))
        print("\n## 相容（案例 a）")
        for s in ST:
            if (s, "ro", "a 不動") not in tab: continue
            o = tab[(s, "ro", "a 不動")]; print(s, o.get("compat", o.get("err")))
        for j, o in res:
            if "err" in o or o.get("stderr") or (o.get("watch") or {}).get("errors"): print("!!", j[:3], o.get("err"), o.get("stderr"), (o.get("watch") or {}).get("errors"))
    shutil.copy(ROOT + "/results.json", BASE + ("/results-repeat.json" if REPEAT else "/results-%s.json" % ("".join(ONLY) or "all")))
finally: shutil.rmtree(ROOT)
