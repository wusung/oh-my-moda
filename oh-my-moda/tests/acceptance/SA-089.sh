#!/usr/bin/env bash
# 驗收腳本 SA-089（REQ：docs/requirements/sa/REQ-069-purge-command.md，AC-069-01～05、10～13，含 D-170；AC-069-06～09 由 D-165.sh 驗，AC-069-14～18 屬 SA-344）。
# 用法：bash <本檔> <沙盒路徑> <執行檔名，例 ommd>。約 15 秒。
# 2026-12-24（v0.11.0-rc.1）：新增 10a～13b（ommd 自己的會話、無法判定、執行中、計畫檔）與 170a～170c（--all -i 逐項詢問）。
# 2026-12-23 改寫：
#   1. 防呆改為對照 getent passwd 的家目錄：本檔開頭檢查一次，之後每次執行 ommd 前（guard）再檢查一次，不符就 exit 2。
#      INCIDENT-claude-json-purge（2026-12-20）：當時未隔離 HOME，purge --all -y 清掉使用者真實的 ~/.claude.json。
#   2. 每個情境用自己的假 HOME；加整個 HOME 的檔案快照、其他專案與其他設定鍵是否保留，以及 ommd 自己產生的會話檔。
set -u; SB=$(cd "${1:?沙盒}" && pwd -P) || exit 2; BIN=$(command -v "${2:-ommd}") || { echo "找不到 ${2:-ommd}"; exit 2; }
HERE=$(cd "$(dirname "${BASH_SOURCE[0]}")" && pwd); cd "$SB" || exit 2
REAL=$(getent passwd "$(id -u)" | cut -d: -f6); REAL=$(cd "${REAL:-/nonexistent}" 2>/dev/null && pwd -P) || { echo "ABORT 查不到真實家目錄"; exit 2; }
T=${SB%/}; case "$REAL/" in "$T"/*) echo "ABORT 沙盒 $SB 等於或包含真實家目錄 $REAL"; exit 2;; esac
export HOME="$SB/acc-purge-home"; mkdir -p "$HOME" || exit 2; unset CLAUDE_CONFIG_DIR
SHELL=/bin/bash exec python3 -I - "$SB" "$BIN" "$HERE" SA-089 <<'PY'
import hashlib, json, pwd, sys
sys.path.insert(0, sys.argv[3])
from qa_lib import *
def safe(home):
    """HOME 必須真的在沙盒之下，且不是目前使用者的家目錄。"""
    h, s = os.path.realpath(home or "/"), os.path.realpath(SB)
    return h.startswith(s + "/") and h != os.path.realpath(pwd.getpwuid(os.getuid()).pw_dir)
def ommd(c, *a):
    if not safe(c.env.get("HOME")) or "CLAUDE_CONFIG_DIR" in c.env:
        print("ABORT HOME 未隔離：%s" % c.env.get("HOME"), flush=True); os._exit(2)
    return c.run(*a)
key = lambda p: re.sub(r"[^A-Za-z0-9]", "-", os.path.realpath(p))
KINDS = ("transcripts", "tasks", "file-history")
class P(Case):
    """假 HOME 內有兩個專案（本專案 proj、另一個 other）的假資料與 ~/.claude.json。"""
    def __init__(s, tag, seed=True, **k):
        super().__init__(tag, **k); s.other = s.d + "/other"; os.makedirs(s.other); s.cj = s.home + "/.claude.json"
        s.data = {p: s.home + "/.claude/projects/" + key(p) for p in (s.proj, s.other)}
        if seed:
            for p, d in s.data.items():
                for x in KINDS: put("%s/%s/f1" % (d, x), x + " of " + p)
            put(s.cj, {"numStartups": 7, "mcpServers": {"keep": {"command": "true"}}, "projects": {s.proj: {"allowedTools": ["a"]}, s.other: {"allowedTools": ["b"], "n": 1}}})
    def snap(s):
        return {os.path.join(r, f): hashlib.sha256(open(os.path.join(r, f), "rb").read()).hexdigest() for t in (s.home, s.proj, s.other) for r, _, fs in os.walk(t) for f in fs}
    left = lambda s, p: [x for x in KINDS if os.path.exists("%s/%s" % (s.data[p], x))]
    cfg = lambda s: json.load(open(s.cj))
    msg = lambda s, n=300: one((s.out + " " + s.err).replace(s.d, "…"), n)

def ac1():
    c = P("a1"); b = c.snap(); h = hashlib.sha256(open(c.cj, "rb").read()).hexdigest(); ommd(c, "purge", c.proj, "--dry-run"); o = c.out
    miss = [x for x in KINDS if "%s/%s" % (c.data[c.proj], x) not in o] + ([] if ".claude.json" in o else [".claude.json"]); h2 = hashlib.sha256(open(c.cj, "rb").read()).hexdigest()
    check("1", c.rc == 0 and not miss and h == h2 and c.snap() == b and c.data[c.other] not in o, "rc=%s；缺列=%s；~/.claude.json sha256 %s→%s；其他檔案未變=%s；輸出「%s」" % (c.rc, miss or "無", h[:12], h2[:12], c.snap() == b, c.msg(420)))

def ac2():
    c = P("a2"); o0 = {k: v for k, v in c.snap().items() if k.startswith(c.data[c.other])}; before = c.cfg(); ommd(c, "purge", c.proj, "-y"); g = c.cfg()
    o1 = {k: v for k, v in c.snap().items() if k.startswith(c.data[c.other])}
    check("2a", c.rc == 0 and not c.left(c.proj) and c.proj not in g["projects"] and g["projects"].get(c.other) == before["projects"][c.other] and o0 == o1 and len(o1) == 3,
          "rc=%s；本專案殘留=%s、條目存在=%s；另一專案條目=%s、檔案未變=%s；「%s」" % (c.rc, c.left(c.proj) or "無", c.proj in g["projects"], g["projects"].get(c.other), o0 == o1, c.msg(260)))
    lost = [k for k in before if k != "projects" and g.get(k) != before[k]]
    check("2b", not lost, "~/.claude.json 其他頂層鍵：執行前 %s，執行後 %s；遺失=%s（FR-069-01 只刪該專案條目）" % (sorted(before), sorted(g), lost or "無"))

def ac2c():
    # 真正的 ommd 會話：-p 執行一次，再 purge 同一個專案
    c = P("a2c", seed=False); mark = "QA-REAL-" + os.urandom(4).hex(); ommd(c, "-p", mark + " hello")
    find = lambda: sorted(x.replace(c.home, "~") for x in subprocess.run(["grep", "-rl", mark, c.home], stdout=subprocess.PIPE).stdout.decode().split())
    b = find(); ommd(c, "purge", c.proj, "-y"); a = find()
    check("2c", b and c.reqs and c.rc == 0 and not a, "ommd -p 產生的逐字稿=%s；purge -y rc=%s「%s」；之後仍含提示內容的檔案=%s" % (b, c.rc, c.msg(200), a or "無"))

def ac2d():
    # 專案自己的 tasks/、transcripts/ 目錄（使用者的原始碼）；REQ 的刪除對象是 ommd 的紀錄。只列 INFO，AC 沒有明寫
    c = P("a2d", seed=False); put(c.proj + "/tasks/main.yml", "user source"); put(c.proj + "/src/a", "x"); ommd(c, "purge", c.proj, "-y")
    info("2d", "專案根目錄有使用者自己的 tasks/main.yml：purge -y rc=%s「%s」；檔案還在=%s" % (c.rc, c.msg(200), os.path.exists(c.proj + "/tasks/main.yml")))

def ac3():
    c = P("a3"); b = c.snap(); ommd(c, "purge", "--all", "--dry-run"); o = c.out; r = c.rc; m = c.msg(200); same = c.snap() == b
    miss = [p for p in (c.proj, c.other) if p not in o] + [d + "/" + x for d in c.data.values() for x in KINDS if d + "/" + x not in o]
    ommd(c, "purge", "--all", "-y"); g = c.cfg().get("projects")
    check("3", r == 0 and not miss and same and c.rc == 0 and g == {} and not c.left(c.proj) and not c.left(c.other), "dry-run rc=%s 缺列=%s 檔案未變=%s「%s」；--all -y rc=%s「%s」projects=%s 殘留=%s" % (r, miss or "無", same, m, c.rc, c.msg(120), g, c.left(c.proj) + c.left(c.other) or "無"))

def ac4():
    c = P("a4"); b = c.snap(); ommd(c, "purge", c.proj)
    check("4", c.rc != 0 and re.search("non-interactive|非互動|--yes|-y", c.out + c.err) and c.snap() == b, "rc=%s；檔案未變=%s；「%s」" % (c.rc, c.snap() == b, c.msg()))

def ac5():
    c = P("a5"); b = c.snap(); ommd(c, "purge", "/nonexistent", "-y"); s = c.snap() == b
    check("5a", c.rc != 0 and "/nonexistent" in c.err + c.out and re.search("No ommd project data found", c.err + c.out) and s, "rc=%s；檔案未變=%s；「%s」" % (c.rc, s, c.msg()))
    ommd(c, "purge", "--all", c.proj, "-y"); s = c.snap() == b
    check("5b", c.rc != 0 and "--all" in c.err + c.out and re.search("mutually exclusive|互斥|cannot be used with", c.err + c.out) and s, "rc=%s；檔案未變=%s；「%s」" % (c.rc, s, c.msg()))
    n = len(c.reqs); info("NFR-01", "purge 期間 stub 收到 %d 個請求" % n)

# ---- AC-069-10～13：ommd 自己的會話 ----
TRUST = {"OMMD_TRUST_WORKSPACE": "1"}
def at(c, cwd, mark):
    """在 cwd 以 -p 建立一個會話，回傳會話 id。"""
    os.makedirs(cwd, exist_ok=True); sd = c.env.get("OMMD_SESSIONS_DIR", c.home + "/.moda/sessions"); b = set(os.listdir(sd)) if os.path.isdir(sd) else set()
    old, c.proj = c.proj, cwd; ommd(c, "-p", mark); c.proj = old
    return next((x[:-15] for x in sorted(set(os.listdir(sd)) - b) if x.endswith(".messages.jsonl")), None)
def tree(d): return {os.path.join(r, f): open(os.path.join(r, f), "rb").read() for r, _, fs in os.walk(d) for f in fs}
def ac10(tag, custom):
    c = Case(tag); app = c.d + "/app"; sd = c.home + "/.moda/sessions"
    if custom: sd = c.env["OMMD_SESSIONS_DIR"] = c.d + "/sess"
    ids = [at(c, app, "QA10-app"), at(c, app + "/sub", "QA10-sub"), at(c, c.d + "/app-2", "QA10-two")]; b = tree(sd)
    ommd(c, "purge", app, "--dry-run"); dry = c.out; keep = tree(sd) == b; ommd(c, "purge", app, "-y"); a = tree(sd)
    has = lambda t: any(t.encode() in v for v in a.values()); two = {k: v for k, v in b.items() if ids[2] and ids[2] in k}
    ok = all(ids) and keep and ids[0] in dry and ids[1] in dry and ids[2] not in dry and c.rc == 0 and not has("QA10-app") and not has("QA10-sub") and len(two) >= 2 and {k: v for k, v in a.items() if ids[2] in k} == two and not any(ids[0] in k or ids[1] in k for k in a)
    check("10b" if custom else "10a", ok, "%s：dry-run 列出 app、app/sub、app-2＝%s 且檔案未變=%s；-y rc=%s；殘留檔=%s；app-2 的 %d 個檔案未變=%s；「%s」" % ("OMMD_SESSIONS_DIR" if custom else "預設目錄", [bool(i) and i in dry for i in ids], keep, c.rc, sorted(os.path.basename(k)[:8] for k in a if ids[2] not in k) or "無", len(two), {k: v for k, v in a.items() if ids[2] in k} == two, one(c.out.replace(c.d, "…"), 130)))
def ac11():
    c = Case("a11"); sd = c.home + "/.moda/sessions/"; u = lambda n: "%s1111111-2222-4333-8444-555555555555" % n
    put(sd + u("a") + ".json", {"id": u("a"), "created_unix": int(time.time()), "last_used_unix": int(time.time())}); put(sd + u("a") + ".messages.jsonl", "{}\n")
    put(sd + u("b") + ".json", "{ bad"); put(sd + u("b") + ".messages.jsonl", "{}\n"); put(sd + u("c") + ".messages.jsonl", "{}\n"); put(sd + "notes.txt", "mine"); b = tree(sd)
    ommd(c, "purge", c.proj, "-y"); k = tree(sd) == b; m = re.search(r"Kept (\d+) session[^\n]*", c.out); ommd(c, "purge", "--all", "-y"); l = sorted(os.listdir(sd))
    check("11", k and m and m[1] == "3" and l == ["notes.txt"], "<path> -y：全部保留=%s「%s」；--all -y rc=%s 之後剩 %s" % (k, m[0] if m else "沒有列出數量", c.rc, l))
def ac12():
    c = Case("a12", env=TRUST); sd = c.home + "/.moda/sessions"; c.tui(); c.wait(PROMPT, 30); time.sleep(1); c.key("QA12-first"); c.wait("STUB-DONE", 30); time.sleep(1.5); b = sorted(os.listdir(sd))
    ommd(c, "purge", c.proj, "-y"); r, o, a = c.rc, c.out, tree(sd); n = len(c.reqs); c.key("QA12-second"); end = time.time() + 20
    while time.time() < end and c.screen().count("STUB-DONE") < 2: time.sleep(0.2)
    time.sleep(1.5); rep = c.screen().count("STUB-DONE"); f = tree(sd); cw = [k for k, v in f.items() if k.endswith(".json") and json.loads(v).get("cwd") == os.path.realpath(c.proj)]
    check("12a", b and r == 0 and not a and "still running" in o, "會話閒置時 purge -y：rc=%s；原有 %d 個檔案，之後 %d 個；提醒「%s」" % (r, len(b), len(a), next((l for l in o.splitlines() if "still running" in l), "無")))
    check("12b", rep >= 2 and len(c.reqs) > n and cw, "再送一則：畫面回覆數=%d；重新產生含 cwd 的紀錄檔=%d 個（目錄內 %s）" % (rep, len(cw), [os.path.basename(k)[8:] for k in f]))
    ommd(c, "purge", c.proj, "-y"); check("12c", c.rc == 0 and f and not tree(sd), "再次 purge：rc=%s；之後會話目錄剩 %d 個檔案" % (c.rc, len(tree(sd))))
def ac13():
    c = Case("a13"); o = c.d + "/other"; A, B = at(c, c.proj, "QA13-A"), at(c, o, "QA13-B"); m = c.home + "/.moda/"
    for i in (A, B): put("%splans/%s-1.md" % (m, i), "plan " + i)
    put(m + "checkpoints/x", "cp"); ommd(c, "purge", c.proj, "-y"); l = sorted(os.listdir(m + "plans"))
    check("13a", c.rc == 0 and l == [B + "-1.md"] and os.path.exists(m + "checkpoints/x") and "checkpoints" in c.out and "paste-cache" in c.out, "rc=%s；計畫檔剩下 B 的=%s；checkpoints 檔還在=%s；輸出說明 checkpoints、paste-cache 未清除=%s" % (c.rc, l == [B + "-1.md"], os.path.exists(m + "checkpoints/x"), "checkpoints" in c.out and "paste-cache" in c.out))
    c = Case("a13b"); pd = c.proj + "/myplans"; put(c.home + "/.ommd/settings.json", {"permissions": {"plansDirectory": pd}}); A = at(c, c.proj, "QA13-C"); put("%s/%s-1.md" % (pd, A), "p"); put(pd + "/own.md", "q"); b = tree(pd)
    ommd(c, "purge", c.proj, "-y"); check("13b", c.rc == 0 and "1/1" in c.out and tree(pd) == b and pd in c.out, "plansDirectory 在專案內：rc=%s；目錄內 %d 個檔案未變=%s；輸出列出目錄=%s" % (c.rc, len(b), tree(pd) == b, pd in c.out))

# ---- D-170（FR-069-04）：--all -i 對每個 ~/.claude.json 專案條目各詢問一次 ----
def d170(i, tag, want):
    c = P(tag, env=TRUST); raw = open(c.cj, "rb").read()
    if not safe(c.env["HOME"]): os._exit(2)
    c.tui("purge", "--all", "-i"); n = 0; asked = []
    while n < 20:
        end = time.time() + 15; s = ""
        while time.time() < end:
            s = c.screen()
            if "Pane is dead" in s or len(re.findall(r"\[y/N\]", s)) > n: break
            time.sleep(0.1)
        if len(re.findall(r"\[y/N\]", s)) <= n: break
        n += 1; q = re.findall(r"Delete ([^?]*)\?\s*\[y/N\]", s.replace("\n", ""))[n - 1]; e = next((p for p in (c.other, c.proj) if q == "~/.claude.json entry for " + p), None); asked += [e] if e else []
        c.key("y" if want == "one" and e == c.proj else "" if want == "enter" else "n")
    c.wait("Pane is dead", 10); s = c.screen(); now = open(c.cj, "rb").read(); g = json.loads(now)["projects"]; bk = [x for x in os.listdir(c.home) if "purge.bak" in x]; sm = re.search(r"\d+/\d+ item\(s\) deleted|No[^\n]*deleted[^\n]*", s); kept = not any(len(c.left(p)) != 3 for p in (c.proj, c.other))
    each = sorted(asked) == sorted([c.proj, c.other])
    ok = each and kept and (sorted(g) == [c.other] and g[c.other] == {"allowedTools": ["b"], "n": 1} and len(bk) == 1 and sm and sm[0].startswith("1/") if want == "one" else now == raw and not bk and sm and not sm[0].startswith("1/"))
    check(i, ok, "%s：共詢問 %d 次，兩個專案條目各一次=%s；剩餘條目=%s；~/.claude.json 未變=%s；備份=%s；資料檔都保留=%s；摘要「%s」" % ({"n": "全部答 n", "enter": "全部直接按 Enter", "one": "只對本專案條目答 y"}[want], n, each, [os.path.basename(x) for x in g], now == raw, bk or "無", kept, sm[0] if sm else one(s[-200:])))

rh = pwd.getpwuid(os.getuid()).pw_dir
check("0", not safe(rh) and not safe(rh + "/") and not safe("/") and not safe(None) and safe(SB + "/x"), "防呆自我測試：真實家目錄、/、未設定都判為不安全；沙盒內判為安全（沒有執行 purge）")
par([ac12, ac1, ac2, ac2c, ac2d, ac3, ac4, ac5, lambda: ac10("a10", False), lambda: ac10("a10s", True), ac11, ac13, lambda: d170("170a", "dn", "n"), lambda: d170("170b", "de", "enter"), lambda: d170("170c", "dy", "one")], 4)
finish()
PY
