#!/usr/bin/env bash
# 驗收腳本 D-123（REQ：docs/requirements/sa/REQ-072-update-command.md 第一階段 AC-072-01～11；backlog D-123 列的追加驗收）。用法：bash <本檔> <沙盒路徑> <執行檔名，例 ommd>
# SA-092.sh 直接呼叫本檔（兩者條件相同）。
# 安全：update 會覆寫執行檔。本腳本只執行沙盒內的副本；HOME、XDG_*、PATH 都指向沙盒，套件管理器是假程式（只記錄呼叫）；發佈端與下載網址都是 127.0.0.1。
#   前後比對來源檔與真實 ~/.cargo/bin/ommd 的雜湊。
# AC-072-07 的比較版號由受測版號 X.Y.Z-rc.N 推算（見 plan07）；受測版號為 0.0.0-main.g<hash> 時，只在沙盒副本內把內嵌版號改成等長的 <版本>+<填充>，再跑同樣的比較情境（build metadata 不影響比較）；其他不認得的版號格式仍記 FAIL，不略過。
# 目前版本不是受測版的情境：把沙盒副本內嵌的版號字串改成等長的另一個版號，其餘位元組不動；另以未修改的副本測同一規則。
#   正式版 X.Y.Z 沒有等長寫法，用 X.Y.Z+rc.N（build metadata 不影響比較）；rc 序號位數較少時主版號前補 1，例如 0.8.0-rc.17 用 10.8.0-rc.9 對 10.8.0-rc.10。
# 各情境有自己的副本，同時跑；最慢的是「停止送資料 30 秒」，全程約 40 秒。
. "$(dirname "${BASH_SOURCE[0]}")/ommd_tmp.bash"   # ommd 的暫存目錄放在本次沙盒，結束時刪除
set -u; SB=${1:?沙盒}; BIN=${2:-ommd}; SRC=$(command -v "$BIN") || exit 2; SRC=$(readlink -f "$SRC"); cd "$SB" || exit 2
HERE=$(cd "$(dirname "${BASH_SOURCE[0]}")" && pwd)
for c in python3 strace; do command -v "$c" >/dev/null || { echo "需要 $c"; exit 2; }; done
for v in $(env | sed -n 's/^\(\(OMMD\|OMD\|MODA\|ANTHROPIC\|CLAUDE_CODE\|XDG\)_[A-Za-z0-9_]*\)=.*/\1/p'); do unset "$v"; done
unset HTTPS_PROXY https_proxy HTTP_PROXY http_proxy ALL_PROXY all_proxy
# D-187 non-dumpable：strace -f trace=network 需 nodump.so LD_PRELOAD 才能追蹤子行程 connect
NODUMP_SO=""
if command -v cc >/dev/null 2>&1; then
  cc -shared -fPIC "$HERE/nodump.c" -o "$SB/nodump-d123.so" 2>"$SB/nodump-compile.err" && NODUMP_SO="$SB/nodump-d123.so"
elif command -v gcc >/dev/null 2>&1; then
  gcc -shared -fPIC "$HERE/nodump.c" -o "$SB/nodump-d123.so" 2>"$SB/nodump-compile.err" && NODUMP_SO="$SB/nodump-d123.so"
fi
[ -n "$NODUMP_SO" ] && echo "  nodump.so=$NODUMP_SO" || echo "  nodump.so=<編譯失敗：$(cat "$SB/nodump-compile.err" 2>/dev/null | head -1)，strace network 將 SKIP>"
ROOT=$(mktemp -d "$SB/acc-d123-XXXXXX") || exit 2
cat > "$ROOT/t.py" <<'PY'
import hashlib, http.server, json, os, re, shutil, signal, socket, subprocess, sys, threading, time
from concurrent.futures import ThreadPoolExecutor
sys.dont_write_bytecode = True; sys.path.insert(0, "/home/ubuntu/Workspace/oh-my-moda/scripts/py"); import ommd_version as OV   # --version 兩種格式的共用解析規則（完全比對）
ROOT, SRC, REAL, NODUMP_SO = sys.argv[1:5]; FAIL = []; HITS = {}; PLAN = {}; NODUMP_AVAILABLE = bool(NODUMP_SO)
def sha(p):
    try: return hashlib.sha256(open(p, "rb").read()).hexdigest()
    except OSError: return "不存在"
def one(s, n=300): return re.sub(r"\s+", " ", str(s)).strip()[:n]
def check(i, cond, msg):
    print("%s %s %s" % ("PASS" if cond else "FAIL", i, one(msg, 900)), flush=True)
    if not cond: FAIL.append(i)
def info(i, s): print("INFO %s %s" % (i, one(s, 900)), flush=True)
def binary(v): return ("#!/bin/sh\necho '%s'\n" % OV.like(VER, v)).encode() + b"#" * 4096
class H(http.server.BaseHTTPRequestHandler):
    """/<tag>/latest 與 /<tag>/bin；行為由 PLAN[tag] 決定"""
    def log_message(self, *a): pass
    def do_GET(self):
        tag, what = self.path.split("/")[1:3]; p = PLAN[tag]; HITS.setdefault(tag, []).append(what); body = binary(p["v"])
        try:
            if what == "latest":
                if p.get("hang"):   # 不回應，記下客戶端多久後斷線
                    t0 = time.time(); self.connection.settimeout(25)
                    try: self.connection.recv(1)
                    except OSError: pass
                    p["waited"] = time.time() - t0; return
                b = p["raw"] if "raw" in p else json.dumps({"version": p["v"], "url": "http://127.0.0.1:%d/%s/bin" % (S.server_address[1], tag), "sha256": p.get("sha") or hashlib.sha256(body).hexdigest()}).encode()
                self.send_response(p.get("code", 200)); self.send_header("content-length", str(len(b))); self.end_headers(); self.wfile.write(b); return
            self.send_response(p.get("bcode", 200)); self.send_header("content-type", "application/octet-stream"); self.send_header("content-length", str(len(body))); self.end_headers()
            if p.get("slow"):   # 每 1 秒送一塊，共 slow 秒
                n = p["slow"]; k = len(body) // n + 1
                for i in range(n): self.wfile.write(body[i * k:(i + 1) * k]); self.wfile.flush(); time.sleep(1)
            elif p.get("half"):   # 送一半：cut＝斷線；數字＝停住幾秒
                self.wfile.write(body[:2000]); self.wfile.flush()
                if p["half"] == "cut": self.connection.shutdown(socket.SHUT_RDWR)
                else: time.sleep(p["half"])
            else: self.wfile.write(body)
        except (BrokenPipeError, ConnectionResetError): pass
        finally: self.close_connection = True
class Srv(http.server.ThreadingHTTPServer):
    daemon_threads = True
    def handle_error(self, *a): pass
S = Srv(("127.0.0.1", 0), H); threading.Thread(target=S.serve_forever, daemon=True).start()
BASE = "http://127.0.0.1:%d" % S.server_address[1]
SRC0, REAL0 = sha(SRC), sha(REAL)
VER = subprocess.run(["timeout", "30", SRC, "--version"], stdin=subprocess.DEVNULL, stdout=subprocess.PIPE, env={"HOME": ROOT, "PATH": "/usr/bin:/bin"}).stdout.decode("utf-8", "replace")
CUR = OV.parse(VER)
if CUR is None: check("version", False, "--version 不是「oh-my-moda-cli <版號>」或「<版號> (oh my jet)」：%r" % VER); sys.exit(1)
VER = VER.strip()
print("  ROOT=%s；來源 %s（%s）；sha256 %s；~/.cargo/bin/ommd %s" % (ROOT, SRC, VER, SRC0[:16], REAL0[:16]), flush=True)
os.makedirs(ROOT + "/tools"); os.makedirs(ROOT + "/pm")
for t in ("sh", "env"): os.symlink(shutil.which(t), ROOT + "/tools/" + t)
for t in ("brew", "npm", "apt", "apt-get", "cargo", "sudo"):
    with open(ROOT + "/pm/" + t, "w") as f: f.write('#!/bin/sh\necho "%s $*" >> "$PMLOG"\n[ "$1" = --prefix ] && echo "$BREWROOT"\nexit 0\n' % t)
    os.chmod(ROOT + "/pm/" + t, 0o755)
class Copy:
    """沙盒副本：<ROOT>/<tag>/bin/ommd。cur＝改寫內嵌版號（等長）"""
    def __init__(s, tag, cur=None, mode=0o755, sub="bin", **plan):
        s.tag = tag; s.d = "%s/%s" % (ROOT, tag); s.dir = s.d + "/" + sub; s.exe = s.dir + "/ommd"; os.makedirs(s.dir); os.makedirs(s.d + "/home")
        data = open(SRC, "rb").read()
        if cur: assert len(cur) == len(CUR), (cur, CUR); assert CUR.encode() in data; data = data.replace(CUR.encode(), cur.encode())
        with open(s.exe, "wb") as f: f.write(data)
        os.chmod(s.exe, mode); s.h0 = sha(s.exe); s.st0 = os.stat(s.exe); s.cur = cur or CUR; PLAN[tag] = plan; HITS[tag] = []
        s.env = {"HOME": s.d + "/home", "XDG_CONFIG_HOME": s.d + "/home/.config", "XDG_DATA_HOME": s.d + "/home/.local/share", "XDG_CACHE_HOME": s.d + "/home/.cache",
                 "PATH": ROOT + "/tools", "LANG": "C.UTF-8", "OMMD_MODEL": "stub-model", "OMMD_TMPDIR": os.environ["OMMD_TMPDIR"], "PMLOG": s.d + "/pm.log", "BREWROOT": s.d + "/brewroot", "OMMD_UPDATE_ENDPOINT": "%s/%s/latest" % (BASE, tag)}
    def run(s, sub="update", trace=None, t=60):
        a = ["/usr/bin/timeout", str(t), s.exe, sub]
        if trace:
            pre = []
            if NODUMP_SO: pre = ["env", "LD_PRELOAD=" + NODUMP_SO]
            a = pre + ["/usr/bin/strace", "-f", "-qq", "-s", "300", "-e", "trace=" + trace, "-o", s.d + "/strace"] + a
        t0 = time.time(); p = subprocess.run(a, cwd=s.d, env=s.env, stdin=subprocess.DEVNULL, stdout=subprocess.PIPE, stderr=subprocess.PIPE)
        s.sec = time.time() - t0; s.rc = p.returncode; s.out = p.stdout.decode("utf-8", "replace"); s.err = p.stderr.decode("utf-8", "replace"); return s
    def raw(s, p=None):
        try: r = subprocess.run([p or s.exe, "--version"], stdin=subprocess.DEVNULL, stdout=subprocess.PIPE, stderr=subprocess.STDOUT, env=s.env, timeout=20); return r.stdout.decode("utf-8", "replace")
        except OSError as e: return "無法執行：%s" % e
    def ver(s, p=None): return one(s.raw(p), 80)
    def at(s, v, p=None): w = OV.like(VER, v); return s.raw(p) in (w, w + "\n")   # 與受測執行檔同一格式、完全相等（v 可帶 +build，共用規則的 parse 不收）
    def ls(s): return sorted(os.listdir(s.dir))
    def intact(s): return sha(s.exe) == s.h0 and s.at(s.cur) and s.ls() == ["ommd"]
    def updated(s, v): return s.rc == 0 and s.at(v) and s.ls() == ["ommd", "ommd.prev"] and sha(s.exe + ".prev") == s.h0 and s.at(s.cur, s.exe + ".prev")
    def desc(s): return "rc=%s、%.1f 秒；stdout「%s」；stderr「%s」；之後 --version「%s」；目錄 %s；發佈端請求 %s" % (s.rc, s.sec, one(s.out, 160), one(re.sub(r"\s*ommd update 下載中：[^\n]*", "", s.err), 260), s.ver(), s.ls(), HITS[s.tag])
def trace(c): return open(c.d + "/strace", errors="replace").read().split("\n")
def inet(c): return [l for l in trace(c) if re.search(r"AF_INET|sin6?_port", l)]
R = {}
def case(f): R[f.__name__] = f; return f
@case
def ac01():
    for sub in ("update", "upgrade"):
        c = Copy("ac01-" + sub, v="99.0.0").run(sub); check("AC-072-01-" + sub, c.updated("99.0.0") and CUR in c.out and "99.0.0" in c.out, "ommd %s（來源 99.0.0）：%s；.prev --version「%s」" % (sub, c.desc(), c.ver(c.exe + ".prev")))
@case
def ac02():
    for n, v in (("same", CUR), ("v-prefix", "v" + CUR)):
        c = Copy("ac02-" + n, v=v).run(); st = os.stat(c.exe)
        check("AC-072-02-" + n, c.rc == 0 and "已是最新" in c.out and c.intact() and st.st_mtime_ns == c.st0.st_mtime_ns and HITS[c.tag] == ["latest"], "來源 %s：%s；雜湊與 mtime 不變=%s" % (v, c.desc(), st.st_mtime_ns == c.st0.st_mtime_ns and sha(c.exe) == c.h0))
def pm(tag, want, env, **k):
    c = Copy(tag, v="99.0.0", **k); c.env.update(env, PATH=ROOT + "/pm:" + ROOT + "/tools"); c.run(trace="network")
    calls = [l for l in (open(c.env["PMLOG"]).read().split("\n") if os.path.exists(c.env["PMLOG"]) else []) if l and "--prefix" not in l]
    check("AC-072-03-" + tag[5:], c.rc == 0 and want in c.out and c.intact() and not HITS[tag] and not calls and not inet(c), "%s；假套件管理器收到的更新呼叫 %s；AF_INET 系統呼叫 %d 個" % (c.desc(), calls or "無", len(inet(c))))
@case
def ac03():
    pm("ac03-npm", "npm update ommd", {"OMMD_UPDATE_PACKAGE_MANAGER": "npm"}); pm("ac03-brew-env", "brew update ommd", {"OMMD_UPDATE_PACKAGE_MANAGER": "brew"}); pm("ac03-brew-auto", "brew upgrade ommd", {}, sub="brewroot/bin")
def bad(i, tag, note, pat=None, limit=None, c=None, **plan):
    c = c or Copy(tag, **plan); c.run(t=60)
    check(i, c.rc == 1 and len(c.err.strip()) > 0 and (not pat or re.search(pat, c.err)) and (limit is None or c.sec <= limit) and c.intact(), "%s：%s；舊檔雜湊不變=%s" % (note, c.desc(), sha(c.exe) == c.h0)); return c
@case
def ac04(): bad("AC-072-04", "ac04", "SHA-256 不符", "SHA-256", v="99.0.0", sha="0" * 64)
@case
def ac05():
    s = socket.socket(); s.bind(("127.0.0.1", 0)); port = s.getsockname()[1]; s.close()
    c = Copy("ac05", v="99.0.0"); c.env["OMMD_UPDATE_ENDPOINT"] = "http://127.0.0.1:%d/latest" % port; bad("AC-072-05", "ac05", "連線被拒", "錯誤", 10, c)
@case
def fr09q():   # FR-072-09：版本查詢總時間上限 10 秒。由發佈端量「收到請求到客戶端斷線」，不含程序啟動時間
    c = Copy("fr09q", v="99.0.0", hang=True).run(); time.sleep(.3); w = PLAN["fr09q"].get("waited", 99)
    check("FR-072-09-query", c.rc == 1 and "錯誤" in c.err and 9 <= w <= 10.5 and c.intact(), "來源接受連線但不回應：發佈端收到請求後 %.2f 秒客戶端斷線；%s" % (w, c.desc()))
@case
def ac06():
    for n, v in (("unset", None), ("empty", "")):
        c = Copy("ac06-" + n, v="99.0.0"); c.env.pop("OMMD_UPDATE_ENDPOINT")
        if v is not None: c.env["OMMD_UPDATE_ENDPOINT"] = v
        c.run(trace="network"); net = [l for l in trace(c) if re.search(r"\b(socket|connect|sendto|sendmsg)\(", l) and "AF_UNIX" not in l and "socketpair" not in l]
        if not NODUMP_AVAILABLE:
            skip("AC-072-06-" + n, "nodump.so 未編譯，strace connect 讀不到位址，D-187 non-dumpable 環境下無法驗證連線，SKIP")
        else:
            check("AC-072-06-" + n, c.rc == 1 and CUR in c.err and "https://github.com/wusung/oh-my-moda/releases" in c.err and not HITS[c.tag] and not inet(c) and c.intact(), "%s：%s；strace -f trace=network：AF_INET／AF_INET6 %d 個、其他網路呼叫 %s" % ("未設定" if v is None else "空字串", c.desc(), len(inet(c)), [one(x, 80) for x in net][:3] or "無"))
def plan07(cur):
    """由受測版號推算 AC-072-07 情境：(未修改的副本, 等長改寫)，每項為 (目前版本, 來源版本, 是否更新)"""
    f = re.fullmatch(r"(\d+)\.(\d+)\.(\d+)", cur)
    if f:   # 沒有 rc 的版號（main 的 CI 產物 0.1.0、正式版）：等長改寫放不下 rc 序號，rc 與正式版的先後由來源版本這一側驗
        x, y, z = map(int, f.groups()); v = lambda *a: "%d.%d.%d" % a
        real = [(None, w, 1) for w in (v(x, y, z + 1), v(x, y + 1, 0), v(x, y, z + 1) + "-rc.1", v(x + 1, 0, 0))] + [(None, w, 0) for w in [cur + "-rc.9", cur + "-rc.100"] + ([v(x, y - 1, 9)] if y else [])]
        lo, hi = re.sub(r"\d$", "8", cur), re.sub(r"\d$", "9", cur); up = hi.rsplit(".", 1)[0] + ".%d" % (int(hi.rsplit(".", 1)[1]) + 1)
        return real, [(lo, hi, 1), (hi, lo, 0), (hi, up, 1), (hi, up + "-rc.1", 1), (lo, hi + "-rc.1", 1), (lo, lo + "-rc.1", 0)]   # 9→10：以數字比較
    m = re.fullmatch(r"0\.0\.0-main\.g([0-9a-f]+)", cur)
    if m:   # 部署版 0.0.0-main.g<hash>：不放寬斷言，只在沙盒副本內把內嵌版號改成等長的 <版本>+<填充>，再跑同樣比較情境
        hlen = len(cur)
        def et(v):
            return v + "+" + "a" * (hlen - len(v) - 1)
        mod = et("0.9.0-rc.9")   # 等長填充後的「目前版本」，代表約等於 0.9.0-rc.9
        real = [(None, "0.9.0", 1), (None, "0.9.0-rc.10", 1), (None, cur, 0), (None, "1.0.0", 1)]
        modl = [(mod, "0.9.0", 1), (mod, "0.9.0-rc.10", 1), (mod, "0.9.0-rc.8", 0), (mod, "1.0.0", 1)]
        return real, modl
    m = re.fullmatch(r"(\d+)\.(\d+)\.(\d+)-rc\.(\d+)", cur)
    if not m or int(m[4]) < 1: raise ValueError("受測版號 %s 不是 X.Y.Z 或 X.Y.Z-rc.N（N≥1），無法推算 AC-072-07 情境" % cur)
    x, y, z, n = map(int, m.groups()); rel = "%d.%d.%d" % (x, y, z); nxt = "%d.%d.%d" % (x, y, z + 1); rc = lambda k, b=rel: "%s-rc.%d" % (b, k)
    def base(k): return "1" * (len(str(n)) - len(str(k))) + rel   # rc.k 位數較少時補主版號，維持等長
    older = [rc(n - 1)] + ([rc(9)] if n > 10 else []) + (["%d.%d.0" % (x, y - 1)] if y else [])   # rc.9：序號須以數字比較
    real = [(None, v, 1) for v in (rel, nxt, rc(n + 1), rc(100))] + [(None, v, 0) for v in older]
    b = base(n - 1); prev = rc(n - 1, b); bz = b.rsplit(".", 1)[0] + ".%d" % (z + 1); fin = "%s+rc.%d" % (rel, n); nine = base(9)
    return real, [(prev, b, 1), (prev, bz, 1), (prev, rc(n, b), 1), (fin, rc(n - 1), 0), (fin, rel, 0), (rc(9, nine), rc(11 if n == 10 else 10, nine), 1)]   # N＝10 時 rc.9→rc.10 已由第三項涵蓋
@case
def ac07a():
    try:
        for a in plan07(CUR)[0]: cmpv(*a)
    except ValueError as e:
        check("AC-072-07-ac07a", False, "受測版號 %s 不是 X.Y.Z 或 X.Y.Z-rc.N，AC-072-07 無法推算比較情境：%s" % (CUR, e))
@case
def ac07b():
    try:
        for a in plan07(CUR)[1]: cmpv(*a)
    except ValueError as e:
        check("AC-072-07-ac07b", False, "受測版號 %s 不是 X.Y.Z 或 X.Y.Z-rc.N，AC-072-07 無法推算比較情境：%s" % (CUR, e))
def cmpv(cur, v, up):
    n = "%s→%s" % (cur or CUR, v); c = Copy("ac07-%s-%s" % (cur or "real", v), cur, v=v)
    pre, ok0 = c.ver(), c.at(c.cur); c.run(); good = c.updated(v) if up else (c.rc == 0 and "已是最新" in c.out and c.intact() and HITS[c.tag] == ["latest"])
    check("AC-072-07-%s%s" % (n, "" if cur else "（未修改的副本）"), good and ok0, "預期%s：更新前「%s」；%s" % ("更新" if up else "不更新", pre, c.desc()))
@case
def ac08():
    for v in ("abc", "0.9", ""): bad("AC-072-08-%s" % (v or "空字串"), "ac08-" + (v or "empty"), "來源版本「%s」" % v, "版本", v=v)
@case
def ac09():
    for m in (0o755, 0o700):
        c = Copy("ac09-%o" % m, mode=m, v="99.0.0").run(); now = os.stat(c.exe).st_mode & 0o777
        check("AC-072-09-%o" % m, c.updated("99.0.0") and now == m, "舊檔 %o，下載內容不含權限資訊 → 新檔 %o；%s" % (m, now, c.desc()))
@case
def ac10a(): c = Copy("ac10-slow", v="99.0.0", slow=14).run(t=120); check("AC-072-10-slow", c.updated("99.0.0") and c.sec > 10, "每秒送一塊、共 14 秒：" + c.desc())
@case
def ac10b():
    c = Copy("ac10-stall", v="99.0.0", half=100).run(t=120)
    check("AC-072-10-stall", c.rc == 1 and 30 <= c.sec <= 40 and c.err.strip() != "" and c.intact(), "送一半後停止：" + c.desc())
@case
def ac11(): bad("AC-072-11", "ac11", "送一半後斷線", "錯誤", v="99.0.0", half="cut")
@case
def http_err():
    bad("FR-072-05-500", "fr05-500", "查詢回 500", "500", v="99.0.0", code=500); bad("FR-072-05-json", "fr05-json", "查詢回應不是 JSON", None, v="99.0.0", raw=b"<html>"); bad("FR-072-05-404", "fr05-404", "下載回 404", "404", v="99.0.0", bcode=404)
@case
def gap():   # NFR-072-02：以 strace 看所有動到 ommd 路徑的系統呼叫；另有執行緒不停檢查檔案是否存在
    c = Copy("gap", v="99.0.0"); miss = [0, 0]; stop = threading.Event()
    def watch():
        while not stop.is_set():
            miss[0] += 1
            if not os.access(c.exe, os.X_OK): miss[1] += 1
    th = threading.Thread(target=watch); th.start(); c.run(trace="rename,renameat,renameat2,unlink,unlinkat,link,linkat,fsync,fdatasync"); stop.set(); th.join()
    ev = [re.sub(r"^\d+\s+", "", l).replace(c.dir + "/", "") for l in trace(c) if re.search(r"^\d+\s+(rename|unlink|link|fsync|fdatasync)", l)]
    away = [l for l in ev if re.match(r'(rename\w*|unlink\w*)\((AT_FDCWD, )?"ommd"', l)]; into = [l for l in ev if re.search(r'^rename.*, "ommd"[,)]', l) and l.rstrip().endswith("= 0")]
    check("NFR-072-02-gap", c.updated("99.0.0") and not away and len(into) == 1 and miss[1] == 0 and any(l.startswith(("fsync", "fdatasync")) for l in ev[:ev.index(into[0])]), "替換期間檢查 %d 次、不存在或不可執行 %d 次；移走或刪除 ommd 的呼叫 %d 個；系統呼叫依序：%s" % (miss[0], miss[1], len(away), " ; ".join(re.sub(r"\.ommd-update-\d+", ".ommd-update-PID", x) for x in ev)))
@case
def killed():   # NFR-072-02：下載中途被中斷
    for n, sig in (("SIGKILL", signal.SIGKILL), ("SIGINT", signal.SIGINT)):
        c = Copy("kill-" + n, v="99.0.0", half=20); p = subprocess.Popen([c.exe, "update"], cwd=c.d, env=c.env, stdin=subprocess.DEVNULL, stdout=subprocess.PIPE, stderr=subprocess.STDOUT)
        e = time.time() + 10
        while time.time() < e and not [x for x in c.ls() if x != "ommd"]: time.sleep(.05)
        time.sleep(.5); mid = c.ls(); p.send_signal(sig); p.wait(10)
        check("NFR-072-02-" + n, len(mid) == 2 and sha(c.exe) == c.h0 and c.at(CUR), "下載中（目錄 %s）送 %s：結束 %s；舊檔不變且可執行「%s」" % (mid, n, p.returncode, c.ver()))
        info("殘留-" + n, "中斷後目錄 %s" % c.ls())
@case
def url():
    data = open(SRC, "rb").read(); old = [m.decode() for m in set(re.findall(rb"[a-z0-9.-]*oh-my-moda\.dev[a-z0-9/]*", data))]; rel = data.count(b"https://github.com/wusung/oh-my-moda/releases")
    eps = sorted({m.decode() for m in re.findall(rb"https?://[A-Za-z0-9.-]+/[A-Za-z0-9._/-]*(?:latest|update|install)[A-Za-z0-9._/-]*", data)})
    docs = [e for e in eps if e.startswith("https://docs.rs/")]; eps = [e for e in eps if e not in docs]   # 相依套件錯誤訊息裡的說明文件網址
    check("URL-binary", not old and not eps, "執行檔內 oh-my-moda.dev 字串 %s；含 latest／update／install 的網址 %s；GitHub Releases 說明網址 %d 處（相依套件的 docs.rs 文件網址 %d 個不計）" % (old or "無", eps or "無", rel, len(docs)))
with ThreadPoolExecutor(1) as ex: res = [("fr09q", ex.submit(R.pop("fr09q")))]   # 先單獨跑：由本行程內的發佈端計時，與其他情境並行時計時會被拖慢
with ThreadPoolExecutor(12) as ex: res += [(n, ex.submit(f)) for n, f in R.items()]
for n, f in res:
    if f.exception(): check("例外-" + n, False, repr(f.exception()))
check("H", sha(SRC) == SRC0 and sha(REAL) == REAL0, "執行後雜湊：來源 %s、~/.cargo/bin/ommd %s（前後相同）" % (sha(SRC)[:16], sha(REAL)[:16]))
print("  產物：" + ROOT); sys.stdout.flush(); os._exit(1 if FAIL else 0)
PY
timeout 200 python3 -I "$ROOT/t.py" "$ROOT" "$SRC" "$(getent passwd "$(id -u)" | cut -d: -f6)/.cargo/bin/ommd" "$NODUMP_SO" </dev/null
