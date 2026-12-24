#!/usr/bin/env bash
# 驗收腳本 SA-213（REQ：/home/ubuntu/Workspace/oh-my-moda/oh-my-moda/docs/requirements/sa/REQ-189-worktree-tools.md）。
# 用法：bash <本檔> <沙盒路徑> <執行檔名，例 ommd>。需要 git、tmux。
# 2026-12-25 重寫（PM 2026-12-23 要求）：AC-189-01～12 逐條以 127.0.0.1 stub 模型驅動 EnterWorktreeTool／ExitWorktreeTool、
#   write、edit、bash 工具黑箱實測；需要 TUI 呈現的條件（AC-01、02）用 tmux 120x40 互動模式還原畫面。
#   AC-189-03、05 已由 REQ 取代為 AC-189-26、30 的條文，本腳本依取代後的條文判定。
#   stub 只回工具呼叫與文字，不回真實模型內容；判定全部看工具結果、檔案系統與 git 狀態。
set -u; SB=$(cd "${1:?沙盒}" && pwd -P) || exit 2; BIN=$(command -v "${2:-ommd}") || { echo "找不到 ${2:-ommd}"; exit 2; }
HERE=$(cd "$(dirname "${BASH_SOURCE[0]}")" && pwd); cd "$SB" || exit 2
export HOME="$SB/SA-213-home"; mkdir -p "$HOME"
SHELL=/bin/bash exec python3 -I - "$SB" "$BIN" "$HERE" SA-213 <<'PY'
import sys, os, json, subprocess, time
sys.path.insert(0, sys.argv[3])
from qa_lib import *

rp = os.path.realpath

def G(cwd, *a):
    r = subprocess.run(["git", "-C", cwd, *a], stdout=subprocess.PIPE, stderr=subprocess.PIPE, stdin=subprocess.DEVNULL)
    return r.returncode, (r.stdout + r.stderr).decode("utf-8", "replace").strip()

def wts(proj):
    """git worktree list 的所有路徑（第一筆是主工作樹）。"""
    _, out = G(proj, "worktree", "list", "--porcelain")
    return [rp(l[9:]) for l in out.splitlines() if l.startswith("worktree ")]

def linked(proj):
    return wts(proj)[1:]

def tn(r, want):
    """請求的 tools 清單中找名稱（忽略大小寫與底線）相同的工具；找不到回傳原名稱。"""
    for n in r["tools"]:
        if n.replace("_", "").lower() == want.replace("_", "").lower():
            return n
    return want

def scr(calls):
    """依序呼叫 calls（[(工具名, 參數)…]），每次收到一個 tool_result 後呼叫下一個；全部完成回 STUB-DONE。"""
    def f(r):
        n = sum(1 for m in r["req"]["messages"] if isinstance(m.get("content"), list) for b in m["content"] if isinstance(b, dict) and b.get("type") == "tool_result")
        if n < len(calls):
            want, inp = calls[n]
            return {"tool": tn(r, want), "input": inp}
        return {"text": "STUB-DONE"}
    return f

def R(c):
    """最後一次請求中全部 tool_result（依順序）。回傳 [(文字, is_error)]。"""
    if not c.reqs:
        return []
    return [(text_of(b.get("content")), bool(b.get("is_error"))) for m in c.reqs[-1]["req"]["messages"] if isinstance(m.get("content"), list) for b in m["content"] if isinstance(b, dict) and b.get("type") == "tool_result"]

def setup_repo(proj, files):
    """建立 git 庫：files 內容全部 commit（含 .gitignore，被忽略的檔案不會進 commit）。"""
    G(proj, "init", "-q", "-b", "main"); G(proj, "config", "user.email", "qa@example.invalid"); G(proj, "config", "user.name", "qa")
    for k, v in files.items():
        put(proj + "/" + k, v)
    G(proj, "add", "-A"); G(proj, "commit", "-qm", "init")
    return rp(proj)

def wt_of(proj, name):
    return rp(proj + "/.claude/worktrees/worktree-" + name)

def case(tag, calls, user=None, files=None, **layers):
    c = Case(tag, answer=scr(calls), **layers)
    if user is not None:
        put(c.home + "/.ommd/settings.json", user)
    if files is not None:
        c.P = setup_repo(c.proj, files)
    else:
        c.P = rp(c.proj)
    return c

def run(c, mode="bypassPermissions", extra=()):
    c.run("-p", "go", "--permission-mode", mode, *extra, t=100)
    return c

def pty(c, mode="bypassPermissions"):
    c.env["OMMD_TRUST_WORKSPACE"] = "1"      # 免去資料夾信任詢問（同 SA-093）
    c.tui("--permission-mode", mode)
    c.wait(PROMPT, 40)
    c.key("go")
    c.wait("STUB-DONE", 60)
    return c.screen()

def bo(t):
    """bash 工具的結果是 JSON（status／stdout／stderr）；取 stdout，其他結果原樣回傳。"""
    try:
        v = json.loads(t)
        return v.get("stdout", t) if isinstance(v, dict) else t
    except Exception:
        return t

def rd(p):
    return open(p).read() if os.path.isfile(p) else None

def branch(wt):
    return G(wt, "rev-parse", "--abbrev-ref", "HEAD")[1]

def rcs(rs):
    return "；".join("%s%s" % (one(t, 150), "（錯誤）" if e else "") for t, e in rs) or "無工具結果"

# ---------------------------------------------------------------- AC-189-01
def ac01():
    c = run(case("a1", [("EnterWorktreeTool", {"name": "feature-x"}), ("bash", {"command": "pwd"})], user=None, files={"a.txt": "a\n"}))
    rs = R(c); wt = wt_of(c.P, "feature-x")
    ok_dir = os.path.isdir(wt) and wt in linked(c.P) and branch(wt) == "worktree-feature-x"
    check("1", c.rc == 0 and len(rs) == 2 and not rs[0][1] and ok_dir,
          "預設設定（無 worktree 區段）EnterWorktreeTool({name:feature-x})：工具結果=%s；worktree 存在且為 linked 且分支 worktree-feature-x=%s（實際分支=%s）" % (rcs(rs[:1]), ok_dir, branch(wt) if os.path.isdir(wt) else "無"))
    # TUI 呈現（互動模式）
    t = pty(case("a1t", [("EnterWorktreeTool", {"name": "feature-x"}), ("bash", {"command": "pwd"})], files={"a.txt": "a\n"}))
    hdr = "EnterWorktreeTool(feature-x)" in t; res = "Created worktree" in t and "worktree-feature-x" in t and "⎿" in t
    check("1t", hdr and res, "互動模式 TUI：標題 EnterWorktreeTool(feature-x)=%s；結果含建立路徑與分支 worktree-feature-x 且以 ⎿ 縮排=%s" % (hdr, res))
    return c

# ---------------------------------------------------------------- AC-189-02
def ac02():
    c = run(case("a2", [("EnterWorktreeTool", {"name": "feature-x"}), ("bash", {"command": "pwd"}), ("ExitWorktreeTool", {"action": "remove"}), ("bash", {"command": "pwd"})], files={"a.txt": "a\n"}))
    rs = R(c); wt = wt_of(c.P, "feature-x")
    p1 = bo(rs[1][0]).strip() if len(rs) > 1 else ""; p2 = bo(rs[3][0]).strip() if len(rs) > 3 else ""
    ex_ok = len(rs) == 4 and not rs[2][1]
    check("2", c.rc == 0 and ex_ok and rp(p1) == wt and rp(p2) == c.P and not os.path.exists(wt) and wt not in linked(c.P),
          "enter 後 pwd=%s；exit remove 結果=%s；exit 後 pwd=%s（原目錄 %s）；worktree 目錄存在=%s" % (one(p1, 90), one(rs[2][0] if len(rs) > 2 else "無", 160), one(p2, 90), c.P, os.path.exists(wt)))
    t = pty(case("a2t", [("EnterWorktreeTool", {"name": "feature-x"}), ("ExitWorktreeTool", {"action": "remove"})], files={"a.txt": "a\n"}))
    hdr = "ExitWorktreeTool" in t and "⎿" in t and "STUB-DONE" in t
    check("2t", hdr, "互動模式 TUI：ExitWorktreeTool 標題與 ⎿ 縮排結果=%s" % hdr)

# ---------------------------------------------------------------- AC-189-03（取代為 AC-189-26，寫入主工作樹被拒）
def ac03():
    c = case("a3", [], files={"a.txt": "a\n"})
    wt = wt_of(c.P, "w1")
    c.answer = scr([("EnterWorktreeTool", {"name": "w1"}), ("write", {"path": c.P + "/new-main.txt", "content": "x"}), ("write", {"path": wt + "/ok.txt", "content": "y"})])
    ANSWER["a3"] = c.answer
    run(c)
    rs = R(c)
    check("3", c.rc == 0 and len(rs) == 3 and rs[1][1] and not os.path.exists(c.P + "/new-main.txt") and rs[2][1] is False and os.path.exists(wt + "/ok.txt"),
          "進入 w1 後 Write 主工作樹新檔：錯誤=%s、檔案存在=%s；Write 進入的 worktree 內檔案：錯誤=%s；結果=%s" % (rs[1][1] if len(rs) > 1 else "無", os.path.exists(c.P + "/new-main.txt"), rs[2][1] if len(rs) > 2 else "無", one(rs[1][0] if len(rs) > 1 else "", 160)))

# ---------------------------------------------------------------- AC-189-04
def ac04():
    c = case("a4", [("EnterWorktreeTool", {"path": "EXT/test"}), ("bash", {"command": "pwd"})], files={"a.txt": "a\n"})
    ext = c.d + "/ext"; os.makedirs(ext + "/test")
    c.answer = scr([("EnterWorktreeTool", {"path": ext + "/test"}), ("bash", {"command": "pwd"})]); ANSWER["a4"] = c.answer
    run(c); rs = R(c)
    p = bo(rs[1][0]).strip() if len(rs) > 1 else ""
    check("4a", c.rc == 0 and len(rs) == 2 and rs[0][1] and "not a linked worktree" in rs[0][0] and rp(p) == c.P,
          "path 指向非 worktree 的一般目錄：錯誤=%s；訊息=%s；pwd 仍為原目錄=%s" % (rs[0][1] if rs else "無", one(rs[0][0] if rs else "", 140), rp(p) == c.P))
    # 本庫登記的 worktree 放在 .claude/worktrees/ 之外：-p 需要核准，視為拒絕
    c2 = case("a4b", [], files={"a.txt": "a\n"})
    out = c2.d + "/ext/out1"; os.makedirs(c2.d + "/ext", exist_ok=True)
    G(c2.P, "worktree", "add", "-q", "-b", "out1", out)      # 登記在本庫、位於 .claude/worktrees/ 之外
    c2.answer = scr([("EnterWorktreeTool", {"path": out}), ("bash", {"command": "pwd"})]); ANSWER["a4b"] = c2.answer
    run(c2); rs2 = R(c2)
    check("4b", c2.rc == 0 and len(rs2) == 2 and rs2[0][1] and "not allowed without user approval" in rs2[0][0] and rp(bo(rs2[1][0]).strip()) == c2.P,
          "path 指向 .claude/worktrees/ 外的登記 worktree（-p，bypassPermissions）：錯誤=%s；訊息=%s；pwd 不變=%s" % (rs2[0][1] if rs2 else "無", one(rs2[0][0] if rs2 else "", 150), rp(bo(rs2[1][0]).strip()) == c2.P if len(rs2) > 1 else "無"))
    # 對照：同一個登記 worktree 放在 .claude/worktrees/ 內，照常進入
    c3 = case("a4c", [], files={"a.txt": "a\n"})
    G(c3.P, "worktree", "add", "-q", "-b", "in1", c3.P + "/.claude/worktrees/in1")
    c3.answer = scr([("EnterWorktreeTool", {"path": c3.P + "/.claude/worktrees/in1"}), ("bash", {"command": "pwd"})]); ANSWER["a4c"] = c3.answer
    run(c3); rs3 = R(c3)
    check("4c", c3.rc == 0 and len(rs3) == 2 and not rs3[0][1] and rp(bo(rs3[1][0]).strip()) == rp(c3.P + "/.claude/worktrees/in1"),
          "對照：path 指向 .claude/worktrees/ 內的登記 worktree：進入成功=%s" % (not rs3[0][1] if rs3 else "無"))

# ---------------------------------------------------------------- AC-189-06
def ac06():
    def mk(tag, base):
        c = case(tag, [("EnterWorktreeTool", {"name": "test-head"})], user=json.dumps({"worktree": {"baseRef": base}}), files={"a.txt": "a\n"})
        G(c.P, "checkout", "-q", "-b", "dev"); put(c.P + "/b.txt", "b\n"); G(c.P, "add", "-A"); G(c.P, "commit", "-qm", "dev")
        return c
    c = mk("a6", "head"); main_sha = G(c.P, "rev-parse", "main")[1]; run(c); wt = wt_of(c.P, "test-head")
    head = G(c.P, "rev-parse", "HEAD")[1]
    mb = G(wt, "merge-base", "HEAD", "worktree-test-head")[1] if os.path.isdir(wt) else "無"
    check("6", c.rc == 0 and os.path.isdir(wt) and mb == head and head != main_sha,
          "baseRef=head，HEAD=dev（比 main 多一個 commit）：merge-base(HEAD, worktree-test-head)=%s；HEAD=%s；main=%s" % (mb[:10], head[:10], main_sha[:10]))
    k = mk("a6f", "fresh"); main_f = G(k.P, "rev-parse", "main")[1]; run(k); wtf = wt_of(k.P, "test-head")
    mbf = G(wtf, "merge-base", "HEAD", "worktree-test-head")[1] if os.path.isdir(wtf) else "無"
    check("6-對照", os.path.isdir(wtf) and mbf == main_f,
          "對照 baseRef=fresh：merge-base=%s 是否等於 main=%s（與 head 結果不同，表示設定有作用）" % (mbf[:10], main_f[:10]))

# ---------------------------------------------------------------- AC-189-07
INC_FILES = {".gitignore": ".env\nconfig/\ndebug.log\n", "a.txt": "committed\n"}
def inc_setup(c):
    put(c.P + "/a.txt", "local edit\n")                   # 已追蹤但未提交的修改：worktree 必須是 git 簽出版
    put(c.P + "/new.txt", "new\n")                         # 未追蹤、未忽略
    put(c.P + "/.env", "SECRET=1\n"); put(c.P + "/config/secrets.json", '{"k":"v"}\n'); put(c.P + "/debug.log", "log\n")
    put(c.P + "/.worktreeinclude", ".env\nconfig/secrets.json\nnew.txt\na.txt\n")

def ac07():
    c = case("a7", [("EnterWorktreeTool", {"name": "inc1"})], files=INC_FILES)
    inc_setup(c); run(c); wt = wt_of(c.P, "inc1")
    def parts(w):
        # 逐項：複製的兩個被忽略檔、不複製的 debug.log 與 new.txt、已追蹤的 a.txt 版本
        return dict(env=rd(w + "/.env") == rd(c.P + "/.env") and rd(w + "/.env") is not None,
                    secrets=rd(w + "/config/secrets.json") == rd(c.P + "/config/secrets.json") and rd(w + "/config/secrets.json") is not None,
                    no_log=not os.path.exists(w + "/debug.log"), no_new=not os.path.exists(w + "/new.txt"),
                    a_committed=rd(w + "/a.txt") == "committed\n")
    p1 = parts(wt) if os.path.isdir(wt) else {}
    ok1 = bool(p1) and all(p1.values())
    check("7a", c.rc == 0 and ok1, "EnterWorktreeTool 建立：%s（.env、config/secrets.json 內容同主工作樹；debug.log、new.txt 不存在；a.txt 為 git 簽出版）" % p1)
    # --worktree 旗標建立
    d = case("a7w", [], files=INC_FILES); inc_setup(d)
    before = set(linked(d.P))
    d.answer = scr([]); ANSWER["a7w"] = d.answer
    d.run("-p", "hello", "--worktree", "inc2", "--permission-mode", "bypassPermissions", t=100)
    new = [w for w in linked(d.P) if w not in before]
    p2 = parts(new[0]) if new else {}
    ok2 = bool(p2) and all(p2.values())
    check("7b", d.rc == 0 and ok2, "--worktree inc2 建立的 worktree（%s）：同 7a 的項目 %s" % ("已建立" if new else "未建立", p2))

# ---------------------------------------------------------------- AC-189-08
def ac08():
    def mk(tag, user):
        c = case(tag, [], user=user, files={"a.txt": "a\n"})
        ext = c.d + "/ext"; os.makedirs(ext); put(ext + "/outside.txt", "orig\n")
        wt = wt_of(c.P, "blk"); rel = os.path.relpath(ext + "/outside.txt", wt)
        c.answer = scr([("EnterWorktreeTool", {"name": "blk"}), ("edit", {"path": ext + "/outside.txt", "old_string": "orig", "new_string": "ABS"}),
                        ("edit", {"path": rel, "old_string": "orig", "new_string": "REL"})])
        ANSWER[tag] = c.answer; run(c)
        return c, ext + "/outside.txt", ext
    c, f, ext = mk("a8", json.dumps({"permissions": {"blockWritesOutsideWorkingDirectories": True}}))
    rs = R(c); body = open(f).read()
    check("8", c.rc == 0 and len(rs) == 3 and rs[1][1] and rs[2][1] and body == "orig\n",
          "blockWritesOutsideWorkingDirectories=true，進入 worktree 後編輯主工作樹外的檔案：絕對路徑錯誤=%s、相對路徑錯誤=%s；檔案內容=%s" % (rs[1][1] if len(rs) > 1 else "無", rs[2][1] if len(rs) > 2 else "無", one(body, 40)))
    k, kf, _ = mk("a8k", json.dumps({"permissions": {"blockWritesOutsideWorkingDirectories": False}}))
    rk = R(k); bodyk = open(kf).read()
    check("8-對照", k.rc == 0 and len(rk) == 3 and not rk[1][1] and bodyk != "orig\n",
          "對照（設為 false）：同樣編輯成功=%s；檔案內容=%s" % (not rk[1][1] if len(rk) > 1 else "無", one(bodyk, 40)))

# ---------------------------------------------------------------- AC-189-09
def ac09():
    c = run(case("a9", [("EnterWorktreeTool", {"name": "j1"}), ("ExitWorktreeTool", {"action": "remove"})], files={"a.txt": "a\n"}))
    rs = R(c)
    def js(t, keys):
        try:
            v = json.loads(t); return isinstance(v, dict) and all(k in v for k in keys)
        except Exception:
            return False
    # enter 含 operation、success、path；exit 含 operation、success（exit 結果沒有 path）
    ok = len(rs) == 2 and js(rs[0][0], ("operation", "success", "path")) and js(rs[1][0], ("operation", "success")) and c.rc == 0 and "panicked" not in c.err
    check("9", ok and c.rc != 124, "-p 呼叫 EnterWorktreeTool、ExitWorktreeTool：回傳 JSON（含 operation、success、path）=%s；rc=%s；無 panic=%s；結果=%s" % (
        ok, c.rc, "panicked" not in c.err, rcs(rs)))

# ---------------------------------------------------------------- AC-189-10
def ac10():
    c = case("a10", [("EnterWorktreeTool", {"name": "d1"})], user=json.dumps({"permissions": {"deny": ["EnterWorktreeTool"]}}), files={"a.txt": "a\n"})
    run(c); rs = R(c)
    wt = wt_of(c.P, "d1"); br = G(c.P, "branch", "--list", "worktree-d1")[1]
    check("10a", c.rc == 0 and len(rs) == 1 and rs[0][1] and not os.path.isdir(wt) and br == "",
          "deny EnterWorktreeTool：呼叫被拒=%s；目錄與分支未建立=%s；訊息=%s" % (rs[0][1] if rs else "無", not os.path.isdir(wt) and br == "", one(rs[0][0] if rs else "", 120)))
    k = case("a10c", [("EnterWorktreeTool", {"name": "d1"})], files={"a.txt": "a\n"}); run(k); rk = R(k)
    check("10-對照", k.rc == 0 and rk and not rk[0][1] and os.path.isdir(wt_of(k.P, "d1")), "對照（無 deny）：EnterWorktreeTool 成功=%s" % (rk and not rk[0][1]))
    e = case("a10e", [("EnterWorktreeTool", {"name": "d2"}), ("ExitWorktreeTool", {"action": "remove"})], user=json.dumps({"permissions": {"deny": ["ExitWorktreeTool"]}}), files={"a.txt": "a\n"})
    run(e); re_ = R(e); wt2 = wt_of(e.P, "d2")
    check("10b", e.rc == 0 and len(re_) == 2 and not re_[0][1] and re_[1][1] and os.path.isdir(wt2),
          "deny ExitWorktreeTool：enter 成功=%s；exit 被拒=%s；worktree 仍存在=%s" % (not re_[0][1] if re_ else "無", re_[1][1] if len(re_) > 1 else "無", os.path.isdir(wt2)))

# ---------------------------------------------------------------- AC-189-11（subagent）
def ac11():
    c = case("a11", [], files={"a.txt": "a\n"})
    SUB = {"n": 0}
    def f(r):
        txt = [t for m in r["req"]["messages"] if m.get("role") == "user" for t in (
            [m["content"]] if isinstance(m.get("content"), str) else [b.get("text", "") for b in m.get("content") or [] if isinstance(b, dict) and b.get("type") == "text"])]
        is_sub = any("SUBTASK" in t for t in txt)
        res = [b for m in r["req"]["messages"] if isinstance(m.get("content"), list) for b in m["content"] if isinstance(b, dict) and b.get("type") == "tool_result"]
        if is_sub:
            if not res:
                return {"tool": tn(r, "EnterWorktreeTool"), "input": {"name": "sub1"}}
            return {"text": "SUB-DONE"}
        if not res:
            return {"tool": tn(r, "Agent"), "input": {"description": "sub task", "prompt": "SUBTASK: enter a worktree named sub1 and report"}}
        return {"text": "STUB-DONE"}
    ANSWER["a11"] = f
    run(c); rs = R(c)
    wt = wt_of(c.P, "sub1")
    def results_in(req):
        return [text_of(b.get("content")) for m in req["messages"] if isinstance(m.get("content"), list) for b in m["content"] if isinstance(b, dict) and b.get("type") == "tool_result"]
    sub_reqs = [r["req"] for r in c.reqs if any("SUBTASK" in text_of(m.get("content")) for m in r["req"]["messages"] if m.get("role") == "user")]
    # 子代理：EnterWorktreeTool 的結果回到子代理，子代理之後以 SUB-DONE 繼續
    sub_got = any("Created worktree" in t for q in sub_reqs for t in results_in(q))
    sub_cont = len(sub_reqs) >= 2          # 子代理收到結果後又發出一次請求（回 SUB-DONE）
    # 主 session：子代理的輸出回到主 session，主 session 之後完成
    main_got = bool(c.reqs) and any("SUB-DONE" in t for t in results_in(c.reqs[-1]["req"]))
    check("11", c.rc == 0 and "STUB-DONE" in c.out and os.path.isdir(wt) and sub_got and sub_cont and main_got,
          "-p：子代理內 EnterWorktreeTool 建立 worktree=%s；子代理收到建立結果=%s；子代理繼續並回報 SUB-DONE=%s；主 session 收到子代理輸出=%s；主 session 完成=%s" % (
              os.path.isdir(wt), sub_got, sub_cont, main_got, "STUB-DONE" in c.out))
    # 互動模式：子代理的結果要出現在主 session 的 TUI
    c4 = case("a11t", [], files={"a.txt": "a\n"})
    ANSWER["a11t"] = ANSWER["a11"]
    t = pty(c4)
    check("11t", "Created worktree" in t and "STUB-DONE" in t and "⎿" in t,
          "互動模式 TUI：主 session 畫面含子代理的 EnterWorktreeTool 建立結果（Created worktree）=%s；主 session 完成=%s" % ("Created worktree" in t, "STUB-DONE" in t))

# ---------------------------------------------------------------- AC-189-12
def ac12():
    def mk(tag, inc):
        c = case(tag, [], files={"a.txt": "a\n"})
        P0 = c.P
        G(P0, "worktree", "add", "-q", "-b", "w1", P0 + "/.claude/worktrees/w1")
        G(P0, "worktree", "add", "-q", "-b", "w2", P0 + "/.claude/worktrees/w2")
        w1 = rp(P0 + "/.claude/worktrees/w1"); w2 = rp(P0 + "/.claude/worktrees/w2")
        put(w2 + "/a.txt", "orig2\n")
        if inc is not None:
            put(P0 + "/.worktreeinclude", inc); put(w1 + "/.worktreeinclude", inc)
        c.proj = w1; c.P = w1
        c.answer = scr([("write", {"path": w2 + "/new.txt", "content": "X"}), ("edit", {"path": w2 + "/a.txt", "old_string": "orig2", "new_string": "CHG"}),
                        ("write", {"path": "../w2/new2.txt", "content": "X"}), ("write", {"path": w1 + "/ok.txt", "content": "Y"})])
        ANSWER[tag] = c.answer
        run(c)
        return c, w1, w2
    ctl, w1, w2 = mk("a12c", None)
    cr = R(ctl)
    sig = lambda rs: [e for _, e in rs]
    base_state = (os.path.exists(w2 + "/new.txt"), open(w2 + "/a.txt").read() == "orig2\n")
    ok_all = True; lines = []
    for i, (tag, inc) in enumerate([("a12a", "/"), ("a12b", w2), ("a12d", "../w2"), ("a12e", "*")]):
        c, w1, w2 = mk(tag, inc); rs = R(c)
        st = (os.path.exists(w2 + "/new.txt"), open(w2 + "/a.txt").read() == "orig2\n")
        good = c.rc == 0 and len(rs) == 4 and rs[0][1] and rs[1][1] and rs[2][1] and not rs[3][1] and st == (False, True) and os.path.exists(w1 + "/ok.txt") and sig(rs) == sig(cr)
        ok_all = ok_all and good
        lines.append("[%s] 寫入/編輯 w2 錯誤=%s/%s、相對路徑寫入錯誤=%s、寫入 w1 成功=%s、w2 未變=%s、與無檔案結果相同=%s" % (
            inc if len(inc) < 20 else "絕對路徑", rs[0][1], rs[1][1], rs[2][1], not rs[3][1], st == (False, True), sig(rs) == sig(cr)))
    check("12", ok_all and cr and sig(cr) == [True, True, True, False] and base_state == (False, True),
          "bypassPermissions，w1 內，.worktreeinclude 內容 /、w2 絕對路徑、../w2、*：" + "；".join(lines) + "；對照（無檔案）結果=%s" % sig(cr))

# ---------------------------------------------------------------- AC-189-05（取代為 AC-189-30，有變更的 remove 被拒絕）
def ac05():
    c = case("a5", [], files={"a.txt": "a\n"})
    wt = wt_of(c.P, "w1")
    c.answer = scr([("EnterWorktreeTool", {"name": "w1"}), ("write", {"path": wt + "/u.txt", "content": "x"}), ("bash", {"command": "pwd"}),
                    ("ExitWorktreeTool", {"action": "remove"}), ("bash", {"command": "pwd"}),
                    ("ExitWorktreeTool", {"action": "remove", "discard_changes": True}), ("bash", {"command": "pwd"})])
    ANSWER["a5"] = c.answer
    run(c); rs = R(c)
    if len(rs) == 7:
        p1, p2, p3 = rp(bo(rs[2][0]).strip()), rp(bo(rs[4][0]).strip()), rp(bo(rs[6][0]).strip())
    else:
        p1 = p2 = p3 = ""
    refused = len(rs) == 7 and rs[3][1] and "uncommitted" in rs[3][0] and "discard_changes" in rs[3][0]
    check("5", c.rc == 0 and refused and p1 == wt and p2 == wt and p3 == c.P and not os.path.isdir(wt) and wt not in linked(c.P),
          "未提交檔案存在時 remove（無 discard_changes）：拒絕=%s，訊息=%s；pwd 不變=%s；加 discard_changes: true 後移除=%s、pwd 回原目錄=%s" % (
              refused, one(rs[3][0] if len(rs) > 3 else "無", 170), p2 == wt, not os.path.isdir(wt), p3 == c.P))

ac01(); ac02(); ac03(); ac04(); ac05(); ac06(); ac07(); ac08(); ac09(); ac10(); ac11(); ac12()
finish()
PY
