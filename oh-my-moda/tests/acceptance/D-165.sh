#!/usr/bin/env bash
# 驗收腳本 D-165（defect：ommd purge 刪掉不該刪的資料；docs/requirements/backlog.md D-165 列）。
# 依據：docs/requirements/sa/REQ-069-purge-command.md（78b610c0a）AC-069-06～09、FR-069-08～11、NFR-069-02；
#   /home/ubuntu/Workspace/oh-my-moda/handoff/D-164-D-165-scratchpad-purge-rel-triage.md AC 第 6～9 列（編號＝列號＋字母，與 AC-069 的末碼相同）。
# 對應關係：
#   AC-069-06 其他鍵不變：6a、6b（<path>）、6c、6d（--all）
#   AC-069-07 專案檔案：7a（<path> --dry-run）、7b（<path> -y）、7c（--all --dry-run）、7d（--all -y）
#   AC-069-08 無效 JSON：8a～8h，末碼 1＝<path>、2＝--all。AC 列的三種：8d `{ bad`、8e `[]`、8h `{"projects":[]}`；
#     另加 8a 截斷、8b 空檔、8c 非空陣列、8f 有 mcpServers 且 projects 為空陣列、8g projects 為非空陣列
#   AC-069-09 備份與寫入：9a（同一秒兩次，兩份備份）；9b～9d（符號連結，目標與備份都是 0600）；9e～9g（原檔 0600、0644、0640，umask 000）
#   FR 明文但 AC 沒有列的條件，也計分：8i（FR-069-10：--dry-run 相同）、9h（FR-069-08：寫入須為原子操作）、9i（FR-069-11：摘要印出備份路徑）
#   8x 依 OQ-1（PM 2026-12-23）：無效時整個命令停止，假 HOME 內所有檔案（含專案資料與會話檔）都不得刪改。
#   不在範圍：AC-069-10～12（會話清除）。INFO 不計分。
# 用法：bash <本檔> <沙盒路徑> <執行檔名，例 ommd>。約 5 秒；所有檔案都在沙盒內。
# 防呆（INCIDENT-claude-json-purge，2026-12-20）：HOME 必須在沙盒之下且不等於 getent passwd 的家目錄，開頭與每次執行 purge 前都檢查，不符就 exit 2。
# 2026-12-23 新寫；同日依 REQ-069 78b610c0a 補 8d～8h、9a 同一秒、9e～9g 的 umask 000，8x 改為 stderr 要含檔案路徑。
set -u; SB=$(cd "${1:?沙盒}" && pwd -P) || exit 2; BIN=$(command -v "${2:-ommd}") || { echo "找不到 ${2:-ommd}"; exit 2; }
HERE=$(cd "$(dirname "${BASH_SOURCE[0]}")" && pwd); cd "$SB" || exit 2
REAL=$(getent passwd "$(id -u)" | cut -d: -f6); REAL=$(cd "${REAL:-/nonexistent}" 2>/dev/null && pwd -P) || { echo "ABORT 查不到真實家目錄"; exit 2; }
T=${SB%/}; case "$REAL/" in "$T"/*) echo "ABORT 沙盒 $SB 等於或包含真實家目錄 $REAL"; exit 2;; esac
export HOME="$SB/acc-purge-home"; mkdir -p "$HOME" || exit 2; unset CLAUDE_CONFIG_DIR; umask 022
SHELL=/bin/bash exec python3 -I - "$SB" "$BIN" "$HERE" D-165 <<'PY'
import hashlib, json, pwd, stat, sys
sys.path.insert(0, sys.argv[3])
from qa_lib import *
def safe(home):
    """HOME 必須真的在沙盒之下，且不是目前使用者的家目錄。"""
    h, s = os.path.realpath(home or "/"), os.path.realpath(SB)
    return h.startswith(s + "/") and h != os.path.realpath(pwd.getpwuid(os.getuid()).pw_dir)
def purge(c, *a, pre=()):
    if not safe(c.env.get("HOME")) or "CLAUDE_CONFIG_DIR" in c.env:
        print("ABORT HOME 未隔離：%s" % c.env.get("HOME"), flush=True); os._exit(2)
    return c.run("purge", *a, pre=pre)
KINDS = ("transcripts", "tasks", "file-history")
canon = lambda v: json.dumps(v, sort_keys=True, ensure_ascii=False)   # 區分 1、1.0、true、null
rd = lambda p: open(p, "rb").read()
mode = lambda p: stat.S_IMODE(os.stat(p).st_mode)
TOP = {"numStartups": 7, "mcpServers": {"keep": {"type": "stdio", "command": "node", "args": ["-v", ""], "env": {"QA_FAKE": "值=1", "EMPTY": ""}}, "h": {"type": "http", "url": "https://example.invalid/mcp", "headers": {"X-A": "b"}}},
       "userNote": "中文設定「引號」\n換行\t與 emoji 𠮷", "bigInt": 9007199254740993, "u64Max": 18446744073709551615, "negInt": -9007199254740993, "ratio": 0.1,
       "nothing": None, "emptyObj": {}, "emptyArr": [], "flag": False, "zero": 0, "deep": {"a": [{"b": None}, {"projects": {"x": 1}}]}}
class P(Case):
    """假 HOME：proj、other 兩個專案的 purge 資料與 ~/.claude.json；專案根目錄另有使用者自己的同名目錄。"""
    def __init__(s, tag, text=None, mine=False, link=None, perm=0o600):
        super().__init__(tag); s.other = s.d + "/other"; os.makedirs(s.other); s.cj = s.file = s.home + "/.claude.json"
        s.data = {p: s.home + "/.claude/projects/" + re.sub(r"[^A-Za-z0-9]", "-", os.path.realpath(p)) for p in (s.proj, s.other)}
        for p, d in s.data.items():
            for x in KINDS: put("%s/%s/f1" % (d, x), x + " of " + p)
            if mine:
                for x in KINDS:
                    put("%s/%s/%s" % (p, x, "main.yml" if x == "tasks" else "x"), "使用者的 %s\n" % x); put("%s/%s/sub/deep/b.bin" % (p, x), "\0\1" + x); os.makedirs("%s/%s/emptydir" % (p, x))
                put(p + "/src/main.rs", "fn main() {}\n")
        s.obj = dict(TOP, projects={s.proj: {"allowedTools": ["a"]}, s.other: {"allowedTools": ["b"], "未知欄位": {"n": 9007199254740993, "z": None, "e": {}}, "lastCost": 0.25}, s.d + "/gone": {"history": []}})
        if link: s.file = s.home + "/dot/real.json"
        put(s.file, json.dumps(s.obj, ensure_ascii=False, indent=2) if text is None else text)
        if link: os.symlink(s.file if link == "abs" else "dot/real.json", s.cj)
        os.chmod(s.file, perm); s.orig = rd(s.file)
        for x in (".json", ".messages.jsonl"): put(s.home + "/.moda/sessions/11111111-2222-4333-8444-555555555555" + x, '{"id": "11111111-2222-4333-8444-555555555555", "cwd": %s, "created_unix": %d, "last_used_unix": %d}\n' % (json.dumps(s.proj), time.time(), time.time()))
    def all(s):
        """假 HOME 內全部檔案的內容（無效 JSON 時應什麼都不刪、不改）。"""
        return {q: rd(q) for r, _, fs in os.walk(s.home) for q in (os.path.join(r, f) for f in fs)}
    def cfg(s):
        try: return json.loads(rd(s.cj))
        except (OSError, ValueError) as e: return {"<讀取失敗>": type(e).__name__}
    def root(s):
        """兩個專案目錄的完整快照：目錄、檔案內容、權限。"""
        return {os.path.join(r, n): (mode(os.path.join(r, n)), None if n in ds else rd(os.path.join(r, n))) for p in (s.proj, s.other) for r, ds, fs in os.walk(p) for n in ds + fs}
    left = lambda s, p: [x for x in KINDS if os.path.exists("%s/%s" % (s.data[p], x))]
    msg = lambda s, n=200: one((s.out + " " + s.err).replace(s.d, "…"), n)
    def baks(s, want=None):
        """~/.claude.json 本身以外，內容與 want（預設為原始檔）逐位元組相同的檔案。"""
        want = s.orig if want is None else want
        return sorted(q for r, _, fs in os.walk(s.d) for q in (os.path.join(r, f) for f in fs) if q not in (s.cj, s.file) and os.path.isfile(q) and rd(q) == want)
    rel = lambda s, l: [q.replace(s.home, "~") for q in l]
def topdiff(c, g): return [k for k in TOP if k not in g or canon(g[k]) != canon(TOP[k])] + ["多出 " + k for k in g if k not in TOP and k != "projects"]

def ac6():
    c = P("6p"); purge(c, c.proj, "-y"); g = c.cfg(); d = topdiff(c, g)
    check("6a", c.rc == 0 and not d, "purge <path> -y：rc=%s；其他頂層鍵 %d 個，遺失或改變=%s" % (c.rc, len(TOP), d or "無"))
    want = {k: v for k, v in c.obj["projects"].items() if k != c.proj}
    check("6b", c.rc == 0 and canon(g.get("projects")) == canon(want), "purge <path> -y：本專案條目存在=%s；其他 %d 個條目（含未知欄位）相同=%s" % (c.proj in (g.get("projects") or {}), len(want), canon({k: v for k, v in (g.get("projects") or {}).items() if k != c.proj}) == canon(want)))
def ac6all():
    c = P("6a"); purge(c, "--all", "-y"); g = c.cfg(); d = topdiff(c, g)
    check("6c", c.rc == 0 and not d, "purge --all -y：rc=%s；其他頂層鍵遺失或改變=%s" % (c.rc, d or "無"))
    check("6d", c.rc == 0 and g.get("projects") == {}, "purge --all -y：projects=%s" % one(canon(g.get("projects")), 200))

def ac7(tag, a, i1, i2, what):
    c = P(tag, mine=True); b = c.root(); u = lambda p: [p + "/" + x for x in KINDS]; ps = (c.proj, c.other) if "--all" in a else (c.proj,)
    a = [c.proj if x == "PATH" else x for x in a]; dt = [c.data[p] + "/" + x for p in ps for x in KINDS]
    purge(c, *a, "--dry-run"); bad = [q for p in (c.proj, c.other) for q in u(p) if q in c.out + c.err]; miss = [q for q in dt if q not in c.out]; same = c.root() == b
    check(i1, c.rc == 0 and not bad and not miss and same, "%s --dry-run：rc=%s；列出使用者目錄=%s；該列而沒列的紀錄=%d；專案目錄未變=%s" % (what, c.rc, [q.replace(c.d, "…") for q in bad] or "無", len(miss), same))
    purge(c, *a, "-y"); g = c.root(); lost = sorted(q.replace(c.d, "…") for q in b if g.get(q) != b[q]); lf = [x for p in ps for x in c.left(p)]
    keep = "--all" in a or len(c.left(c.other)) == 3
    check(i2, c.rc == 0 and g == b and not lf and keep, "%s -y：rc=%s；專案目錄 %d 個項目，遺失或改變 %d 個%s；~/.claude/projects 下應刪的殘留=%s；另一專案的紀錄正確=%s" % (what, c.rc, len(b), len(lost), "（例 %s）" % lost[:3] if lost else "", lf or "無", keep))

TRUNC = json.dumps(dict(TOP, projects={"/x": {}}), ensure_ascii=False)[:-9]
BROKEN = {"a": ("截斷的 JSON", TRUNC), "b": ("空檔", ""), "c": ("非空陣列", '[{"projects": {}}, 1]\n'), "d": ("{ bad", "{ bad"), "e": ("[]", "[]"),
          "f": ("mcpServers＋projects 空陣列", json.dumps({"mcpServers": TOP["mcpServers"], "projects": []}, ensure_ascii=False)),
          "g": ("projects 非空陣列", '{"numStartups": 7, "projects": [{"allowedTools": []}, "x"]}'), "h": ('{"projects":[]}', '{"projects":[]}')}
def ac8():
    todo = [("8%s%d" % (k, n), k, n, ["-y"]) for k in BROKEN for n in (1, 2)] + [("8i%d" % n, "d", n, ["--dry-run"]) for n in (1, 2)]
    for i, k, n, o in todo:
        what, t = BROKEN[k]; c = P(i, text=t); b = c.all(); purge(c, *([c.proj] if n == 1 else ["--all"]), *o); g = c.all(); lost = [q.replace(c.home, "~") for q in b if g.get(q) != b[q]]; same = g.get(c.cj) == c.orig
        path = c.cj in c.err or "~/.claude.json" in c.err
        check(i, not lost and c.rc not in (0, 101, 124) and path, "%s，%s %s：rc=%s；檔案逐位元組未變=%s；被刪或改變的檔案=%d/%d%s；stderr 含檔案路徑=%s；訊息「%s」" % (what, "<path>" if n == 1 else "--all", o[0], c.rc, same, len(lost), len(b), "（例 %s）" % lost[0] if lost else "", path, c.msg()))

LOOSE = ("sh", "-c", 'umask 000; exec "$@"', "sh")    # 寬鬆的 umask：權限若靠預設值就會變寬
def ac9a():
    for n in range(1, 9):
        c = P("9a%d" % n); time.sleep(1.02 - time.time() % 1); t0 = time.time()      # 對齊到剛過整秒
        purge(c, c.proj, "-y", pre=LOOSE); r = c.rc; mid = rd(c.cj); purge(c, c.other, "-y", pre=LOOSE); t1 = time.time()
        if int(t0) == int(t1): break
    else: return check("9a", False, "無法判定：重試 %d 次，兩次 purge 都沒有落在同一秒（最後一次 %.3f～%.3f）" % (n, t0, t1))
    b0, b1 = c.baks(), c.baks(mid); pr = c.cfg().get("projects") or {}; gone = c.proj not in pr and c.other not in pr
    check("9a", r == c.rc == 0 and gone and mid != c.orig and b0 and b1, "同一秒內（%.3f～%.3f，第 %d 次嘗試）purge 兩個專案 rc=%s／%s，兩個條目都移除=%s；第一次之前的內容在備份=%s；第二次之前的內容在備份=%s" % (t0 % 60, t1 % 60, n, r, c.rc, gone, c.rel(b0) or "無", c.rel(b1) or "無"))
def modes(c, b): return ["%s %04o" % (q.replace(c.home, "~"), mode(q)) for q in b] or "無"
def ac9link(i, link, all_):
    c = P(i, link=link); t = os.readlink(c.cj); purge(c, *(["--all"] if all_ else [c.proj]), "-y", pre=LOOSE); il = os.path.islink(c.cj); t2 = os.readlink(c.cj) if il else None
    try: pr = json.loads(rd(c.file)).get("projects")
    except (OSError, ValueError): pr = None
    upd = isinstance(pr, dict) and (pr == {} if all_ else c.proj not in pr and c.other in pr); b = c.baks()
    check(i, c.rc == 0 and il and t == t2 and upd and mode(c.file) == 0o600 and b and all(mode(q) == 0o600 for q in b), "%s symlink，%s -y：rc=%s；仍是連結=%s 指向不變=%s；目標檔已更新=%s 權限=%04o；備份=%s" % ("絕對" if link == "abs" else "相對", "--all" if all_ else "<path>", c.rc, il, t == t2, upd, mode(c.file), modes(c, b)))
def ac9perm(i, perm):
    c = P(i, perm=perm); purge(c, c.proj, "-y", pre=LOOSE); b = c.baks(); wide = [q for q in b if mode(q) & ~perm]; ok = c.proj not in (c.cfg().get("projects") or {c.proj: 0})
    check(i, c.rc == 0 and ok and mode(c.cj) == perm and b and not wide, "原權限 %04o（umask 000）：rc=%s 已更新=%s；之後 %04o；備份=%s" % (perm, c.rc, ok, mode(c.cj), modes(c, b)))

def infos():
    c = P("i1"); ino = os.stat(c.cj).st_ino; purge(c, c.proj, "-y"); info("原子-1", "purge 後 inode 改變=%s（改變表示以改名取代；不變表示原地覆寫）；HOME 檔案=%s" % (os.stat(c.cj).st_ino != ino, sorted(os.listdir(c.home))))
    c = P("i2"); os.chmod(c.home, 0o555); purge(c, c.proj, "-y"); os.chmod(c.home, 0o755)
    info("原子-2", "HOME 目錄唯讀：rc=%s；~/.claude.json 未變=%s；專案紀錄殘留=%d/3；「%s」" % (c.rc, rd(c.cj) == c.orig, len(c.left(c.proj)), c.msg()))
    # 緊湊格式的原檔略小於 8192，備份寫得下；重新排版後變大，寫入會在中途被 RLIMIT_FSIZE 中斷。填充放在另一專案的條目，現行版本也會保留它
    c = P("i3"); o = json.loads(json.dumps(c.obj)); pad = o["projects"][c.other]["pad"] = []; size = lambda: len(json.dumps(o, separators=(",", ":"), ensure_ascii=False).encode())
    while size() < 8150: pad.append(1)
    put(c.cj, json.dumps(o, separators=(",", ":"), ensure_ascii=False)); c.orig = rd(c.cj); purge(c, c.proj, "-y", pre=("prlimit", "--fsize=8192:8192", "--core=0:0")); n = rd(c.cj); g = c.cfg()
    st = "未變" if n == c.orig else "毀損（%d 位元組，不是合法 JSON）" % len(n) if "<讀取失敗>" in g else "是合法 JSON，已更新"
    check("9h", n == c.orig or ("<讀取失敗>" not in g and not topdiff(c, g)), "寫入中途被檔案大小上限（8192）中斷：rc=%s；原檔 %d 位元組；之後~/.claude.json %s；「%s」" % (c.rc, len(c.orig), st, c.msg(120)))
    c = P("i4"); os.unlink(c.cj); purge(c, c.proj, "-y"); r = c.rc; m = c.msg(100); purge(c, "--all", "-y")
    info("無檔案", "沒有 ~/.claude.json：<path> rc=%s「%s」紀錄殘留=%d/3；--all rc=%s 另一專案殘留=%d/3；建立了 ~/.claude.json=%s" % (r, m, len(c.left(c.proj)), c.rc, len(c.left(c.other)), os.path.exists(c.cj)))
    c = P("i5"); purge(c, c.proj, "-y"); b = c.baks(); check("9i", c.rc == 0 and b and any(q in c.out + c.err or q.replace(c.home, "~") in c.out + c.err for q in b), "摘要印出備份路徑=%s；「%s」" % (any(q in c.out + c.err or q.replace(c.home, "~") in c.out + c.err for q in b), c.msg(160)))

rh = pwd.getpwuid(os.getuid()).pw_dir
check("0", not any(safe(x) for x in (rh, rh + "/", "/", None, SB)) and safe(SB + "/x"), "防呆自我測試：真實家目錄、/、未設定、沙盒本身都判為不安全（沒有執行 purge）")
par([ac6, ac6all, lambda: ac7("7p", ["PATH"], "7a", "7b", "purge <path>"), lambda: ac7("7l", ["--all"], "7c", "7d", "purge --all"), ac8, ac9a,
     lambda: ac9link("9b", "abs", False), lambda: ac9link("9c", "rel", False), lambda: ac9link("9d", "abs", True), lambda: ac9perm("9e", 0o600), lambda: ac9perm("9f", 0o644), lambda: ac9perm("9g", 0o640), infos], 4)
finish()
PY
