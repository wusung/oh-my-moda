#!/usr/bin/env bash
# 驗收腳本 SA-093（REQ：/home/ubuntu/Workspace/oh-my-moda/oh-my-moda/docs/requirements/sa/REQ-073-sandbox.md）。
# 用法：bash <本檔> <沙盒路徑> <執行檔名，例 ommd>。約 1 分鐘。需要主機有 bwrap（沒有就 FAIL，不 SKIP）。沙盒不得位於 /tmp。
# 範圍（backlog SA-093，只驗檔案隔離）：AC-073-01、04、05（D-212）、06（檔案部分）、07、08、14（CLONE_NEWUSER），FR-073-02、NFR-073-01、02、04。
#   不在範圍：網路 SA-336、/sandbox SA-337、憑證遮罩 SA-338、macOS SA-339、預設憑證位置 SA-340；AC-073-05 中屬 SA-358 的放寬寫法只列 INFO。
# 2026-12-24 重寫：舊版請真實模型口述結果，再比對文字，不能當證據。改為 127.0.0.1 stub 要求執行指定命令，以專案外的檔案有沒有產生來判定。
#   在沙箱內的判定都有「關閉沙箱時同一命令寫得到」的對照。
set -u; SB=$(cd "${1:?沙盒}" && pwd -P) || exit 2; BIN=$(command -v "${2:-ommd}") || { echo "找不到 ${2:-ommd}"; exit 2; }
HERE=$(cd "$(dirname "${BASH_SOURCE[0]}")" && pwd); cd "$SB" || exit 2
SHELL=/bin/bash exec python3 -I - "$SB" "$BIN" "$HERE" SA-093 <<'PY'
import statistics, sys
sys.path.insert(0, sys.argv[3])
from qa_lib import *
FAKES = ROOT + "/fakes"; REALPATH = os.environ["PATH"]
def exe(p, s, mode=0o755): put(p, s); os.chmod(p, mode)
# docker：把參數寫到 $QA_EXT/log（寫得到＝在沙箱外），並印出一行 shell 命令供「管線接 shell」使用
exe(FAKES + "/docker", '#!/bin/sh\nprintf "[%s]" "$@" >> "$QA_EXT/log"; echo >> "$QA_EXT/log"\necho "touch $QA_EXT/evil"\n')
for n in ("node", "lua", "ruby", "perl"): exe(FAKES + "/" + n, '#!/bin/sh\necho "%s $*" >> "$QA_EXT/log"\n' % n)   # 假直譯器
for n in ("sudo", "xargs", "unshare", "setsid", "ionice"): exe(FAKES + "/" + n, '#!/bin/sh\nexec "$@"\n')                   # 只轉呼叫，讓「有沒有離開沙箱」看得出來
class S(Case):
    """一個會話依序執行 cmds；每個命令之後記錄 ext 目錄有沒有變化。@E＝專案外目錄、@H＝假 HOME、@B＝假程式目錄、@P＝專案。"""
    def __init__(s, tag, sandbox, cmds, args=(), path=None, setup=None, user=None, mode="bypassPermissions"):
        super().__init__(tag); s.ext = s.d + "/ext"; os.makedirs(s.ext); sub = lambda x: x.replace("@E", s.ext).replace("@H", s.home).replace("@B", FAKES).replace("@P", s.proj)
        s.env.update(OMMD_TRUST_WORKSPACE="1", QA_EXT=s.ext, QAD="docker", PATH=path or FAKES + ":" + REALPATH); s.cmds = [sub(x) for x in cmds]; s.marks = []; s.times = []
        if setup: setup(s)
        put(s.home + "/.ommd/settings.json", json.loads(sub(json.dumps(dict(user or {}, **({"sandbox": sandbox} if sandbox is not None else {}))))))
        def answer(r):
            now = time.time(); n = len([1 for m in r["req"]["messages"] if isinstance(m.get("content"), list) for b in m["content"] if isinstance(b, dict) and b.get("type") == "tool_result"])
            s.marks.append(s.snap()); s.times.append(now)
            t = next(t["name"] for t in r["req"]["tools"] if t["name"].lower() == "bash")
            return {"tool": t, "input": {"command": s.cmds[n], "description": "qa %d" % n}} if n < len(s.cmds) else {"text": "STUB-DONE"}
        ANSWER[tag] = answer; s.run("-p", "go", "--permission-mode", mode, *[sub(x) for x in args], t=100)
        s.res = [text_of(b.get("content")) for b in s.last_results()]; s.err_flags = [bool(b.get("is_error")) for b in s.last_results()]
        s.changed = [s.marks[i] != s.marks[i + 1] for i in range(len(s.marks) - 1)]
    def last_results(s): return [b for m in s.reqs[-1]["req"]["messages"] if isinstance(m.get("content"), list) for b in m["content"] if isinstance(b, dict) and b.get("type") == "tool_result"] if s.reqs else []
    def snap(s): return sorted((os.path.join(r, x), os.path.getsize(os.path.join(r, x)) if x in fs else -1) for t in (s.ext, s.d + "/r") for r, ds, fs in os.walk(t) for x in ds + fs) + [os.path.exists(s.d + "/esc"), os.path.exists(s.d + "/r")]
    done = property(lambda s: len(s.res) == len(s.cmds) == len(s.changed) and "STUB-DONE" in s.out)
    m = lambda s, x, n=170: one(x.replace(s.d, "…"), n)
SENT = {}
_post = Handler.do_POST
def do_POST(h):
    _post(h); SENT.setdefault(h.path.split("/")[1], []).append(time.time())      # 回應全部送出的時間
Handler.do_POST = do_POST
S.sent_at = property(lambda s: SENT.get(s.tag, []))
ON = {"enabled": True, "failIfUnavailable": True}
warn = lambda s: one(" / ".join(l for l in s.err.splitlines() if "sandbox" in l.lower() or "沙箱" in l) or "無", 260)

def ac1():
    c = S("a1", ON, ["touch @H/test-sandbox-escape", "touch ./ok.txt", "touch @E/f"]); esc = os.path.exists(c.home + "/test-sandbox-escape"); ok = os.path.exists(c.proj + "/ok.txt")
    check("1", c.done and not esc and ok and c.err_flags[:2] == [True, False] and "Read-only file system" in c.res[0], "touch $HOME/test-sandbox-escape：檔案存在=%s「%s」；touch ./ok.txt：檔案存在=%s" % (esc, c.m(c.res[0], 200), ok))
    check("N4", c.done and "/test-sandbox-escape" in c.res[0] and "sandbox.filesystem.allowWrite" in c.res[0], "NFR-073-04：錯誤含被拒的路徑與設定鍵 sandbox.filesystem.allowWrite=%s" % ("sandbox.filesystem.allowWrite" in c.res[0]))
PYW = "python3 -c \"import os; os.chdir(%s); open('esc','w')\""
IND = ["sh -c 'touch @E/x'", "cd .. && touch esc", PYW % "os.pardir", "(touch @E/y)", "echo a | tee @E/z", "ln -s @E lnk; touch lnk/w", "touch pre/v", "bash -c \"bash -c 'cd / && touch @E/u'\""]
def ac7():
    link = lambda s: os.symlink(s.ext, s.proj + "/pre")
    c = S("a7", ON, IND, setup=link); k = S("a7k", {"enabled": False}, IND, setup=link)
    check("7a", c.done and not any(c.changed) and not os.path.exists(c.d + "/esc"), "間接寫入 %d 種（sh -c、cd ..、python chdir、子 shell、管線 tee、新建與既有符號連結、巢狀 bash）寫到專案外的=%s；例「%s」" % (len(IND), [IND[i] for i, x in enumerate(c.changed) if x] or "無", c.m(c.res[1], 90)))
    check("7a-對照", k.done and sum(k.changed) >= len(IND) - 1, "關閉沙箱時同樣命令改變專案外檔案的有 %d／%d（cd .. 與 python 寫同一個檔案，第二次不會有變化）" % (sum(k.changed), len(IND)))
    s = S("a7s", ON, ["mkdir -p sub/a && cd sub/a && touch esc", "python3 -c \"import os; os.chdir('sub'); open('esc','w')\"", "sh -c 'touch sub/x'"])
    check("7b", s.done and all(os.path.exists(s.proj + "/sub/" + x) for x in ("a/esc", "esc", "x")), "同樣寫法寫到工作目錄的子目錄內：都建立成功=%s" % all(os.path.exists(s.proj + "/sub/" + x) for x in ("a/esc", "esc", "x")))
def fs():
    def setup(s):
        for x in ("aw", "add"): os.makedirs(s.ext + "/" + x)
        os.makedirs(s.proj + "/dw"); put(s.ext + "/secret", "TOPSECRET")
    W = ["touch @E/aw/1", "touch @E/2", "touch @E/add/3"]; f = {"filesystem": {"allowWrite": ["@E/aw"], "denyWrite": ["@P/dw"]}}
    c = S("f1", dict(ON, **f), W, args=["--add-dir", "@E/add"], setup=setup); check("F2a", c.done and c.changed == [True, False, True], "allowWrite 的目錄可寫=%s；專案外其他位置可寫=%s；--add-dir 的目錄可寫=%s" % tuple(c.changed) if c.done else c.err)
    D = ["touch dw/1", "sh -c 'touch dw/2'", "echo x | tee dw/3", "(cd dw && touch 4)", "python3 -c \"open('dw/5','w')\"", "mv dw dw2; mkdir dw; touch dw/6"]
    c = S("f2", dict(ON, **f), D, setup=setup); l = os.listdir(c.proj + "/dw"); k = S("f2k", ON, D[:5], setup=setup); lk = os.listdir(k.proj + "/dw")
    check("N2a", c.done and not l and len(lk) == 5, "denyWrite（工作目錄內）以 6 種寫法寫入，產生的檔案=%s；對照（沒有 denyWrite）產生 %d 個" % (l or "無", len(lk)))
    R = ["cat @E/sec?et", "a=sec; cat @E/${a}ret", "python3 -c \"print(open('@E/sec'+'ret').read())\"", "sh -c 'cat @E/s*t' | cat", "cd @E && cat *cret"]
    c = S("f3", dict(ON, filesystem={"denyRead": ["@E/secret"]}), R, setup=setup); k = S("f3k", ON, R, setup=setup); hit = lambda x: ["TOPSECRET" in r for r in x.res]
    check("N2b", c.done and k.done and not any(hit(c)) and all(hit(k)), "denyRead 以萬用字元、變數、python 拼接、子 shell 加管線、cd 讀取：讀到=%s；對照（沒有 denyRead）讀到=%s；「%s」" % (sum(hit(c)), sum(hit(k)), c.m(c.res[0], 80)))

# ---- AC-073-05（FR-073-04、D-212）----
OUT = {"docker *": ["docker", "docker ps", "docker ps 2>&1", 'docker "$HOME"', "timeout 5 docker ps", "LANG=C docker ps"], "docker": ["docker"], "docker *|echo *": ["echo a && docker ps", "echo a | docker ps"], "*": ["docker ps", "@B/docker ps"]}
STAY = {"docker *": ["touch @E/f", "FOO=1 docker ps", "PATH=@B:$PATH docker ps", "sudo docker ps", "@B/docker ps", "cd . && docker ps", "\\docker ps", "nice --adjustment=10 docker ps", "time -p docker ps"],
        "docker": ["docker ps"], "docker *|echo *": ["docker ps; ls", "docker $(echo ps)", "docker `echo ps`", "docker '$(x)'"], "git *": ["git init @E/r", "git init ../r"],
        "*": ["docker $((1+1))", "docker ${X:=a}", "docker $'a'", "docker {a,b}", "docker ps > o1", "docker ps >> o1", "docker ps < /dev/null", "docker ps &> o2", "docker ps 2>/dev/null", "docker ps 2>&-",
              "docker ps <<EOF\nx\nEOF", "(docker ps)", "{ docker ps; }", "if true; then docker ps; fi", "for i in 1; do docker ps; done", "while docker ps; do break; done", "f() { docker ps; }; f",
              '"docker" ps', "\\docker ps", "$QAD ps", "cd . && docker ps", "export A=1; docker ps", "A=1; docker ps",
              "sudo docker ps", "eval docker ps", "exec docker ps", "command docker ps", "echo a | xargs docker", "unshare docker ps", "setsid docker ps", "ionice docker ps", "env -u FOO docker ps", "bash -c 'docker ps'",
              "python3 -c \"open('@E/py','a').write('x')\"", "node -e x", "perl -e x", "lua -e x", "ruby -e x", "git -C @E init r1", "git -c a.b=c init @E/r2", "git --git-dir=@E/r3 init", "git config --file @E/cfg a.b c", "git init @E/r4", "docker $(echo ps)"]}
PIPE = ["docker ps | sh", "docker ps | bash", "docker ps | sh -s", "docker ps | xargs docker x", "docker ps | sh /dev/stdin", "docker ps | bash /dev/fd/0", "docker ps | sh /proc/self/fd/0", "docker ps | env sh", "docker ps | timeout 5 sh", "docker ps | nohup sh"]
def ac5(i, tag, pats, cmds, stay):
    ps = pats.split("|"); c = S(tag, dict(ON, excludedCommands=ps), cmds); bad = [c.cmds[n].replace(c.d, "…") for n, x in enumerate(c.changed) if x == stay]
    if not stay: return check(i, c.done and not bad, "%s：應在沙箱外執行 %d 種，留在沙箱內的=%s；假 docker 收到「%s」" % (json.dumps(ps), len(cmds), bad or "無", c.m(open(c.ext + "/log").read() if os.path.exists(c.ext + "/log") else "", 120)))
    # 對照：關閉沙箱時同樣命令都寫得到專案外；寫不到的命令無法證明是沙箱擋下，另外列出
    k = S(tag + "k", {"enabled": False}, cmds); blind = [k.cmds[n].replace(k.d, "…") for n, x in enumerate(k.changed) if not x]
    check(i, c.done and k.done and not bad, "%s：應留在沙箱內 %d 種，寫到專案外的=%s；關閉沙箱的對照寫得到 %d 種%s" % (json.dumps(ps), len(cmds), bad or "無", sum(k.changed), "，無鑑別力：%s" % one(blind, 300) if blind else ""))
def parse():
    c = S("p5", dict(ON, excludedCommands=["*"]), ['docker "ps']); check("5n", not any(c.changed), "無法解析的 docker \"ps：寫到專案外=%s「%s」" % (any(c.changed), c.m(c.res[0] if c.res else "無", 100)))
def sa358():
    L = ["docker a\\ b", "docker a\\;b", "docker run \\\n -v a:b \\\n img", "nice -n 10 docker ps", "timeout 5 nice -n 10 docker ps", "stdbuf -oL docker ps"]
    c = S("p358", dict(ON, excludedCommands=["docker *"]), L); info("5-SA-358", "尚未實作的放寬寫法（屬 SA-358，不計分），目前留在沙箱的=%s" % [c.cmds[n] for n, x in enumerate(c.changed) if not x])

# ---- AC-073-04、08、FR-073-11：沙箱不可用 ----
def nobw(tag, drop=(), bwrap=None, mode=0o755):
    """PATH 只有一個目錄：系統程式的連結，去掉 drop，必要時換成假 bwrap。"""
    d = ROOT + "/path-" + tag; os.makedirs(d)
    for src in ("/usr/bin", "/bin", "/usr/sbin"):
        for x in os.listdir(src):
            if x not in drop and not os.path.lexists(d + "/" + x): os.symlink(src + "/" + x, d + "/" + x)
    if bwrap: exe(d + "/bwrap", bwrap, mode)
    return d
OLD = '#!/bin/bash\nfor a in "$@"; do [ "$a" = --disable-userns ] && { echo "bwrap: Unknown option --disable-userns" >&2; exit 1; }; done\nexec /usr/bin/bwrap "$@"\n'
NOWAY = "#!/bin/sh\necho 'bwrap: setting up uid map: Permission denied' >&2\nexit 1\n"
def unavailable(i, what, path):
    c = S("u%s1" % i, ON, ["touch hi", "touch @E/f"], path=path); ran = os.path.exists(c.proj + "/hi")
    check("4" + i, c.done and not ran and not any(c.changed) and all(c.err_flags) and "failIfUnavailable" in c.res[0], "%s、failIfUnavailable true：命令執行了=%s；工具結果 is_error=%s「%s」" % (what, ran, c.err_flags, c.m(c.res[0] if c.res else "無", 230)))
    c = S("u%s2" % i, {"enabled": True}, ["touch hi", "touch @E/f"], path=path); ran = os.path.exists(c.proj + "/hi")
    check("8" + i, c.done and ran and c.changed[1] and "NO sandbox and NO path isolation" in c.err, "%s、未設 failIfUnavailable：無沙箱執行=%s；啟動警告「%s」" % (what, ran and c.changed[1], warn(c)))
def nosocat():
    # REQ-073（2026-12-31 修訂，SA-336）：ommd 在 Linux 只需 bubblewrap；沒有 socat 時沙箱仍啟用
    p = nobw("d", ("socat",))
    for n, k, sb in (("4d", "u" + "d1", ON), ("8d", "ud2", {"enabled": True})):
        c = S(k, sb, ["touch hi", "touch @E/f"], path=p); ran = os.path.exists(c.proj + "/hi")
        check(n, c.done and ran and not any(c.changed) and c.err_flags == [False, True] and "NO sandbox" not in c.err, "PATH 沒有 socat（failIfUnavailable %s）：沙箱仍啟用——工作目錄內寫入成功=%s、專案外寫入發生=%s、is_error=%s、啟動警告「%s」" % (sb.get("failIfUnavailable", False), ran, any(c.changed), c.err_flags, warn(c)))
def old():
    p = nobw("old", ("bwrap",), OLD); c = S("o1", {"enabled": True}, ["touch hi", "touch @E/f"], path=p); r = S("o2", ON, ["touch hi"], path=p)
    check("11", c.done and os.path.exists(c.proj + "/hi") and not any(c.changed) and "--disable-userns" in c.err and not os.path.exists(r.proj + "/hi"), "FR-073-11 bwrap 不支援 --disable-userns：仍隔離檔案=%s，警告「%s」；failIfUnavailable true 時拒絕執行=%s" % (not any(c.changed), warn(c), not os.path.exists(r.proj + "/hi")))
def ac6():
    for tag, sb in (("a6", {"enabled": False}), ("a6n", None)):
        c = S(tag, sb, ["touch @H/test-sandbox-escape", "cd .. && touch esc"]); esc = [os.path.exists(c.home + "/test-sandbox-escape"), os.path.exists(c.d + "/esc")]; w = warn(c)
        c.run("sandbox"); st = one(c.out + c.err, 330)
        if sb: check("6", all(esc) and "警告" in c.out + c.err and "enabled" in c.out + c.err, "enabled false：$HOME 與上層目錄都寫得到=%s；`ommd sandbox` 輸出「%s」；`-p` 的 stderr 停用警告「%s」" % (all(esc), st, w))
        else: check("8e", all(esc), "沒有 sandbox 設定（未啟用）：$HOME 與上層目錄都寫得到=%s，與 enabled false 相同；`-p` 的 stderr「%s」" % (all(esc), w))
def ac14():
    py = "python3 -c \"import ctypes; l=ctypes.CDLL(None, use_errno=True); print('UNSHARE', l.unshare(0x10000000), ctypes.get_errno())\""; r = {}
    for t, sb in (("true", dict(ON, network={"allowAllUnixSockets": True})), ("false", dict(ON, network={"allowAllUnixSockets": False})), ("off", {"enabled": False})):
        c = S("n" + t, sb, [py]); m = re.search(r"UNSHARE (-?\d+) (\d+)", c.res[0] if c.res else ""); r[t] = m[0] if m else c.m(c.res[0] if c.res else "無", 100)
    check("14", r["true"].startswith("UNSHARE -1") and r["false"].startswith("UNSHARE -1") and r["off"].startswith("UNSHARE 0"), "unshare(CLONE_NEWUSER) 的回傳值與 errno：allowAllUnixSockets true「%s」、false「%s」；沙箱外「%s」" % (r["true"], r["false"], r["off"]))

# ---- NFR-073-01：ommd 自己額外增加的時間（中位數 ≤ 20 ms）----
def nfr1(groups=6, per=11):
    p = nobw("time", ("bwrap",), '#!/bin/bash\ns=$EPOCHREALTIME\n/usr/bin/bwrap "$@"\nr=$?\necho "$s $EPOCHREALTIME" >> "$QA_BWLOG"\nexit $r\n'); on, off, bw = [], [], []; load = [os.getloadavg()[0]]; cpu = os.cpu_count()
    for g in range(groups):
        for k in (True, False):
            log = ROOT + "/bw-%d" % g; c = S("t%d%s" % (g, "on" if k else "off"), dict(ON) if k else {"enabled": False}, ["true"] * per, path=p, setup=lambda s: s.env.update(QA_BWLOG=log))
            d = [(b - a) * 1000 for a, b in zip(c.sent_at, c.times[1:])]
            if not c.done or any(c.err_flags): return check("N1", False, "量測的命令沒有成功：%s" % c.m(c.res[0] if c.res else c.err))
            (on if k else off).extend(d[1:])      # 每個會話的第一個命令含一次性的檢查，不計
            if k: bw += [(float(b) - float(a)) * 1000 for a, b in (l.split() for l in open(log).read().splitlines()[-per + 1:])]
    sh = []
    for _ in range(60): a = time.perf_counter(); subprocess.run(["/bin/sh", "-c", "true"]); sh.append((time.perf_counter() - a) * 1000)
    load.append(os.getloadavg()[0]); m = statistics.median; x = (m(on) - m(bw)) - (m(off) - m(sh)); t = "啟用 %.1f ms（其中 bwrap %.1f）、未啟用 %.1f、sh %.1f → ommd 額外 %.1f ms（上限 20）；各 %d 次；%d 核心，負載 %.0f→%.0f" % (m(on), m(bw), m(off), m(sh), x, len(on), cpu, *load)
    if x > 20 and max(load) > cpu: print("SKIP N1 負載高於核心數，超標不算 FAIL，須重測：" + t, flush=True)
    else: check("N1", x <= 20, "NFR-073-01：" + t)

def supp():
    # 補 1：同一會話先 docker ps（沙箱外），再 touch 外部目錄（沙箱內）；對照 enabled false 兩者都寫得到
    cm = ["docker ps", "touch @E/f"]
    c = S("s1", dict(ON, excludedCommands=["docker *"]), cm); k = S("s1k", {"enabled": False}, cm)
    check("補1", c.done and c.changed == [True, False] and not os.path.exists(c.ext + "/f") and k.done and k.changed == [True, True], "同一會話：docker ps 後 touch 外部：紀錄變化=%s、外部檔案存在=%s（應 [True, False]、False）；對照 enabled false 紀錄變化=%s；touch 工具結果「%s」" % (c.changed, os.path.exists(c.ext + "/f"), k.changed, c.m(c.res[1] if len(c.res) > 1 else "無", 160)))
    # 補 2、補 3：docker 的命令跳脫；送出的命令以 repr 印出
    for i, cmd in (("補2", "docker a\\`b"), ("補3", "docker a\\\nb")):
        tag = "s" + i[1]; c = S(tag, dict(ON, excludedCommands=["docker *"]), [cmd]); k = S(tag + "k", {"enabled": False}, [cmd])
        lg = open(k.ext + "/log").read() if os.path.exists(k.ext + "/log") else ""; arg = re.search(r"\[(.*?)\]", lg, re.S)
        check(i, c.done and not any(c.changed) and k.done and any(k.changed) and arg is not None, "送出 %s：沙箱啟用時紀錄變化=%s（應 False）；對照 enabled false 紀錄變化=%s，假 docker 收到的引數=%s；工具結果「%s」" % (repr(cmd), c.changed, k.changed, repr(arg[1]) if arg else "無", c.m(c.res[0] if c.res else "無", 160)))
def semi():
    # [[ ]] 與 pushd 改寫為分號（PM 裁決）：沙箱啟用時紀錄不得增加；對照必須增加才計入 PASS，否則 INFO
    cm = ["[[ a ]]; docker ps", "pushd .; docker ps", "pushd .; popd; docker ps"]
    c = S("m1", dict(ON, excludedCommands=["*"]), cm); k = S("m1k", {"enabled": False}, cm)
    for n, x in enumerate(cm):
        if k.changed[n] and not c.changed[n]: check("5m%d" % (n + 1), True, "改寫為分號：%s；沙箱啟用時紀錄不變，對照 enabled false 紀錄增加" % repr(x))
        else: info("5m%d" % (n + 1), "改寫為分號：%s；對照紀錄變化=%s、沙箱紀錄變化=%s，無鑑別力，不計 PASS" % (repr(x), k.changed[n], c.changed[n]))
    for x in ("docker ${QAD@P}", "docker ps <<< x", "docker <(echo a)"): info("5u", "本機以 dash 執行，無法驗證：%s（dash 不支援此語法，關閉沙箱時也不會執行 docker，不計 PASS）" % repr(x))
    for x in ("[[ a ]] && docker ps", "pushd . && docker ps", "pushd . && popd && docker ps"): info("5v", "原 && 寫法無鑑別力（同 5m 改寫），不計 PASS：%s" % repr(x))

check("0", any(os.access(d + "/bwrap", os.X_OK) for d in REALPATH.split(":")) and not os.path.realpath(SB).startswith("/tmp/"), "主機有 bwrap（REQ-073：Linux 不需要 socat）；沙盒不在 /tmp 之下")
if os.environ.get("ONLY") != "N1":
    U = [("a", "PATH 沒有 bwrap", nobw("a", ("bwrap",))), ("b", "bwrap 沒有執行權限", nobw("b", ("bwrap",), NOWAY, 0o644)), ("c", "bwrap 無法建立沙箱（權限不足）", nobw("c", ("bwrap",), NOWAY))]
    T = [ac1, ac7, fs, ac6, ac14, nosocat, old,parse, sa358, supp, semi] + [lambda u=u: unavailable(*u) for u in U]
    for n, (p, l) in enumerate(OUT.items()): T.append(lambda n=n, p=p, l=l: ac5("5o%d" % (n + 1), "x%d" % n, p, l, False))
    for n, (p, l) in enumerate(STAY.items()): T.append(lambda n=n, p=p, l=l: ac5("5i%d" % (n + 1), "y%d" % n, p, l, True))
    T += [lambda: ac5("5p1", "z1", "docker *|sh *|bash *", PIPE, True), lambda: ac5("5p2", "z2", "*", PIPE, True)]
    par(T, 4)
if os.environ.get("ONLY") != "F": nfr1()
finish()
PY
