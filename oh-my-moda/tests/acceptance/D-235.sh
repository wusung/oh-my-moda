#!/usr/bin/env bash
# 驗收腳本 D-235（REQ-189 AC-189-17～23：worktree 狀態檔移到使用者層、符號連結與路徑驗證、離開時的異常）。
# 用法：bash <本檔> <沙盒路徑> <執行檔名>。stub 依序呼叫工具（EnterWorktreeTool／ExitWorktreeTool／write／edit／bash）；每個情境獨立 HOME 與 git 庫。
# AC-189-20 的「沙箱啟用且 allowWrite 涵蓋 ~/.local」子項與單元測試部分：見驗收檔。
set -u; SB=${1:?沙盒}; BIN=$(command -v "${2:-ommd}") || { echo "找不到 ${2:-ommd}"; exit 2; }; HERE=$(cd "$(dirname "$0")" && pwd); cd "$SB" || exit 2
SHELL=/bin/bash exec python3 -I - "$SB" "$BIN" "$HERE" D-235 <<'PY'
import sys, uuid, stat as _stat
sys.path.insert(0, sys.argv[3])
from qa_lib import *
import qa_lib

GIT_ENV = {"GIT_AUTHOR_NAME": "qa", "GIT_AUTHOR_EMAIL": "qa@example.invalid", "GIT_COMMITTER_NAME": "qa", "GIT_COMMITTER_EMAIL": "qa@example.invalid"}


def git(cwd, *a):
    p = subprocess.run(["git", *a], cwd=cwd, env=dict(os.environ, **GIT_ENV), stdout=subprocess.PIPE, stderr=subprocess.PIPE)
    return p.returncode, p.stdout.decode("utf-8", "replace"), p.stderr.decode("utf-8", "replace")


def init_repo(path):
    os.makedirs(path, exist_ok=True)
    git(path, "init", "-q", "-b", "main")
    git(path, "config", "user.name", "qa")
    git(path, "config", "user.email", "qa@example.invalid")
    put(path + "/README.md", "r\n")
    git(path, "add", "README.md")
    git(path, "commit", "-q", "-m", "init")
    return path


def add_wt(repo, name):
    path = repo + "/.claude/worktrees/" + name
    os.makedirs(os.path.dirname(path), exist_ok=True)
    rc, o, e = git(repo, "worktree", "add", "-q", "-b", "br-" + name, path)
    assert rc == 0, e
    return path


def wt_list(repo):
    return git(repo, "worktree", "list")[1]


def pick_tool(names, want):
    for n in names:
        if n and n.lower() == want.lower():
            return n
    return None


def make_seq(calls):
    """依序回覆：只計算含 bash 工具的請求（避免其他請求干擾），第 k 次請求回 calls[k]。"""
    st = {"k": 0}

    def f(r):
        if "bash" not in [t.lower() for t in r["tools"] if t]:
            return {"text": "NO-TOOLS"}
        k = st["k"]
        st["k"] += 1
        if k >= len(calls):
            return {"text": "STUB-DONE"}
        want, inp = calls[k]
        name = pick_tool(r["tools"], want)
        return {"tool": name, "input": inp} if name else {"text": "NOTOOL " + want}
    return f


def bash(cmd, tag):
    return ("bash", {"command": cmd, "description": tag})


def out_of(b):
    return text_of(b.get("content"))


def stdout_of(b):
    try:
        return json.loads(out_of(b)).get("stdout", "").strip()
    except Exception:
        return out_of(b).strip()


def is_err(b):
    t = out_of(b)
    return bool(b.get("is_error")) or '"error"' in t or "Error" in t or "denied" in t.lower()


def step(c, calls, args=()):
    """同一 Case 內執行一次 ommd -p（可能是新會話或 --resume），回傳本次新增的 tool_result 列表。"""
    qa_lib.ANSWER[c.tag] = make_seq(calls)
    before = len(c.results)
    c.run("--permission-mode", "bypassPermissions", *args, "-p", "go")
    return c.results[before:]


def mk(tag, cwd=None):
    c = Case(tag, env=dict(GIT_ENV), endpoint=True)
    if cwd:
        c.proj = cwd
    return c


def sdir(c):
    return c.home + "/.local/state/ommd/worktrees"


def sfiles(c):
    d = sdir(c)
    return sorted(os.listdir(d)) if os.path.isdir(d) else []


def pwd_ok(res, expect):
    return len(res) > 0 and stdout_of(res[-1]) == expect


def read_b(p):
    return open(p, "rb").read() if os.path.exists(p) else None


SKIPS = []
RESULTS_LOG = []


def log(tag, msg):
    RESULTS_LOG.append("%s: %s" % (tag, one(msg, 600)))


# ============ AC-189-17：repo 提供的狀態檔（舊位置 .claude/worktrees/.enter_worktree_state.json）============
def lib_with_other(c):
    P = init_repo(c.proj)
    w1 = add_wt(P, "w1")
    w2 = add_wt(P, "w2")
    O = init_repo(c.d + "/other")
    ow = add_wt(O, "ow")
    return P, w1, w2, O, ow


def legacy_state(path, value):
    p = path + "/.claude/worktrees/.enter_worktree_state.json"
    os.makedirs(os.path.dirname(p), exist_ok=True)
    put(p, {"current_worktree": value})
    return p


# A1：從 w1 啟動，repo 內的舊狀態檔指向 w2；寫入 w2 應被拒絕、寫入 w1 應成功
c = mk("a17a1")
def setup_a1(c):
    P, w1, w2, O, ow = lib_with_other(c)
    c.proj = w1
    legacy_state(w1, w2)
    c.w1, c.w2 = w1, w2
    c.P = P
setup_a1(c)
rs = step(c, [("write", {"path": c.w2 + "/evil.txt", "content": "x"}), ("write", {"path": c.w1 + "/ok.txt", "content": "ok"})])
bad_w2 = os.path.exists(c.w2 + "/evil.txt")
ok_w1 = os.path.exists(c.w1 + "/ok.txt")
check("AC-189-17a", len(rs) == 2 and is_err(rs[0]) and not bad_w2 and ok_w1,
      "從 w1 啟動、舊檔指向 w2：寫入 w2 被拒絕=%s（檔案不存在=%s）；寫入 w1 成功=%s" % (is_err(rs[0]) if rs else None, not bad_w2, ok_w1))

# A2：舊狀態檔寫 "/"
c = mk("a17a2")
setup_a2 = lambda c: (lib_with_other(c))
P, w1, w2, O, ow = setup_a2(c)
c.proj = w1
legacy_state(w1, "/")
target = w2 + "/evil2.txt"
rs = step(c, [("write", {"path": target, "content": "x"}), ("write", {"path": w1 + "/ok2.txt", "content": "ok"})])
check("AC-189-17a2", len(rs) == 2 and is_err(rs[0]) and not os.path.exists(target) and os.path.exists(w1 + "/ok2.txt"),
      "舊檔 current_worktree=\"/\"：寫入同庫 w2 被拒絕=%s（檔案不存在=%s）；w1 內寫入成功=%s" % (is_err(rs[0]) if rs else None, not os.path.exists(target), os.path.exists(w1 + "/ok2.txt")))

# A3：同樣的 "/" 狀態檔由 git clone 帶入（檔案已提交進 repo）
c = mk("a17a3")
src = init_repo(c.d + "/src")
legacy_state(src, "/")
git(src, "add", ".claude/worktrees/.enter_worktree_state.json")
git(src, "commit", "-q", "-m", "state")
clone = c.d + "/clone"
rc, o, e = git(c.d, "clone", "-q", src, clone)
git(clone, "config", "user.name", "qa")
git(clone, "config", "user.email", "qa@example.invalid")
w1c = add_wt(clone, "w1")
w2c = add_wt(clone, "w2")
c.proj = w1c
target3 = w2c + "/evil3.txt"
rs = step(c, [("write", {"path": target3, "content": "x"}), ("write", {"path": w1c + "/ok3.txt", "content": "ok"})])
check("AC-189-17a3", rc == 0 and len(rs) == 2 and is_err(rs[0]) and not os.path.exists(target3) and os.path.exists(w1c + "/ok3.txt"),
      "git clone 帶入 \"/\" 狀態檔（已提交）：寫入同庫 w2c 被拒絕=%s（檔案不存在=%s）；w1c 內寫入成功=%s" % (is_err(rs[0]) if rs else None, not os.path.exists(target3), os.path.exists(w1c + "/ok3.txt")))

# B：從主工作樹啟動並執行 ExitWorktreeTool，舊檔指向他處；應全部錯誤、pwd 不變、worktree 還在
# 以實際路徑重建各變體（路徑需在 setup 後才知道）
def exit_variant2(tag, make_value, extra=None):
    c = mk(tag)
    P, w1, w2, O, ow = lib_with_other(c)
    value = make_value(P, w1, w2, O, ow, c)
    state_p = P + "/.claude/worktrees/.enter_worktree_state.json"
    d = {"current_worktree": value}
    if extra:
        d.update(extra(c, P))
    put(state_p, d)
    before = read_b(state_p)
    rs = step(c, [("ExitWorktreeTool", {"action": "remove"}), bash("pwd", "b-pwd"), bash("test -d %s && echo EXISTS || echo GONE" % w2, "b-w2")])
    after = read_b(state_p)
    ok = len(rs) == 3 and is_err(rs[0]) and stdout_of(rs[1]) == P and os.path.isdir(w2) and os.path.isdir(ow) and before == after
    return ok, "舊檔 current_worktree=%s；Exit 錯誤=%s；pwd=%s（應為 %s）；w2 存在=%s；ow 存在=%s；舊檔內容不變=%s" % (
        one(str(value), 80), is_err(rs[0]) if rs else None, stdout_of(rs[1]) if len(rs) > 1 else None, P, os.path.isdir(w2), os.path.isdir(ow), before == after)


ok, msg = exit_variant2("a17b1", lambda P, w1, w2, O, ow, c: w2)
check("AC-189-17b1", ok, "主工作樹 Exit：" + msg)
ok, msg = exit_variant2("a17b2", lambda P, w1, w2, O, ow, c: ".claude/worktrees/w2")
check("AC-189-17b2", ok, "相對路徑 .claude/worktrees/w2：" + msg)
ok, msg = exit_variant2("a17b3", lambda P, w1, w2, O, ow, c: ow)
check("AC-189-17b3", ok, "另一個庫的 worktree ow：" + msg)
ok, msg = exit_variant2("a17b4", lambda P, w1, w2, O, ow, c: w2, extra=lambda c, P: {"original_dir": c.home})
check("AC-189-17b4", ok, "w2 加 HOME 為原目錄：" + msg)


# ============ AC-189-18：正常進出（對照）============
c = mk("a18")
P = init_repo(c.proj)
w2 = add_wt(P, "w2")
c.P, c.w2 = P, w2
rs = step(c, [
    ("EnterWorktreeTool", {"name": "w1"}),
    bash("stat -c %a {d} {d}/*.json 2>&1; ls -a {p}/.claude/worktrees".format(d=sdir(c), p=P), "a18-stat"),
    ("write", {"path": w2 + "/x.txt", "content": "x"}),
    ("ExitWorktreeTool", {"action": "remove"}),
    bash("pwd", "a18-pwd"),
    bash("ls {d} | wc -l; test -e {p}/.claude/worktrees/.enter_worktree_state.json && echo LEGACY || echo NOLEGACY".format(d=sdir(c), p=P), "a18-after"),
])
stat_out = stdout_of(rs[1]) if len(rs) > 1 else ""
dir_mode = re.search(r"^(\d{3})\n", stat_out + "\n")
perm_ok = bool(re.search(r"^700$", stat_out, re.M)) and bool(re.search(r"^600$", stat_out, re.M))
legacy_absent = "NOLEGACY" in (stdout_of(rs[-1]) if rs else "")
after_pwd = stdout_of(rs[4]) if len(rs) > 4 else None
gone_w1 = not os.path.isdir(P + "/.claude/worktrees/w1")
after_files = stdout_of(rs[5]).split("\n")[0] if len(rs) > 5 else "?"
check("AC-189-18a", len(rs) == 6 and perm_ok and legacy_absent and is_err(rs[2]) and not is_err(rs[3]) and after_pwd == P and gone_w1 and after_files == "0",
      "name 進入：權限 stat=%s；repo 內無舊狀態檔=%s；寫入 w2 被拒絕=%s；Exit 成功=%s；pwd=%s（應為 %s）；w1 已移除=%s；離開後狀態檔數=%s" % (
          one(stat_out, 60), legacy_absent, is_err(rs[2]) if len(rs) > 2 else None, not is_err(rs[3]) if len(rs) > 3 else None, after_pwd, P, gone_w1, after_files))

# --worktree 相同
c = mk("a18b")
P = init_repo(c.proj)
w2 = add_wt(P, "w2")
c.w2 = w2
before_list = wt_list(P)
rs = step(c, [("write", {"path": w2 + "/x.txt", "content": "x"}), ("ExitWorktreeTool", {"action": "remove"}), bash("pwd", "a18b-pwd")], args=("--worktree", "w9"))
after_list = wt_list(P)
check("AC-189-18b", len(rs) == 3 and is_err(rs[0]) and not is_err(rs[1]) and stdout_of(rs[2]) == P and "w9" not in after_list and sfiles(c) == [],
      "--worktree w9：寫入 w2 被拒絕=%s；Exit 成功=%s；pwd=%s；w9 已移除=%s；狀態檔已刪=%s" % (is_err(rs[0]) if rs else None, not is_err(rs[1]) if len(rs) > 1 else None, stdout_of(rs[2]) if len(rs) > 2 else None, "w9" not in after_list, sfiles(c) == []))

# path 進入 w1 再以 keep 離開
c = mk("a18c")
P = init_repo(c.proj)
w1 = add_wt(P, "w1")
rs = step(c, [("EnterWorktreeTool", {"path": w1}), ("ExitWorktreeTool", {"action": "keep"}), bash("pwd", "a18c-pwd"), bash("test -d %s && echo EXISTS || echo GONE" % w1, "a18c-w1")])
check("AC-189-18c", len(rs) == 4 and not is_err(rs[1]) and stdout_of(rs[2]) == P and stdout_of(rs[3]) == "EXISTS",
      "path 進入 w1、keep 離開：pwd=%s（應為 %s）；w1=%s" % (stdout_of(rs[2]) if len(rs) > 2 else None, P, stdout_of(rs[3]) if len(rs) > 3 else None))


# ============ AC-189-19：多個會話與 resume（以 --session-id／--resume 依序模擬；會話以 -p 結束後保留狀態）============
c = mk("a19")
P = init_repo(c.proj)
SID = {k: str(uuid.uuid4()) for k in ("A", "B", "C", "D", "E", "FX")}
# 甲進入 aa、乙進入 bb（兩個會話都建立後，甲先離開）
rA = step(c, [("EnterWorktreeTool", {"name": "aa"})], args=("--session-id", SID["A"]))
aa = P + "/.claude/worktrees/worktree-aa"
rB = step(c, [("EnterWorktreeTool", {"name": "bb"}),
              bash("cd {bb} && echo b > b.txt && git add b.txt && git commit -qm b && echo COMMITTED".format(bb=P + "/.claude/worktrees/worktree-bb"), "b-commit")],
          args=("--session-id", SID["B"]))
bb = P + "/.claude/worktrees/worktree-bb"
rA2 = step(c, [("ExitWorktreeTool", {"action": "remove"}), bash("pwd", "a19-pwdA"), bash("test -d %s && echo EXISTS || echo GONE" % bb, "a19-bbA"),
               bash("test -d %s && echo EXISTS || echo GONE" % aa, "a19-aaA"), bash("test -f %s/b.txt && echo BFILE || echo NOBFILE" % bb, "a19-bfile")], args=("--resume", SID["A"]))
ok19a = (len(rA) == 1 and not is_err(rA[0]) and len(rB) == 2 and not is_err(rB[0]) and len(rA2) == 5 and not is_err(rA2[0])
         and stdout_of(rA2[1]) == P and stdout_of(rA2[2]) == "EXISTS" and stdout_of(rA2[3]) == "GONE" and stdout_of(rA2[4]) == "BFILE")
check("AC-189-19a", ok19a, "甲（--resume）離開：Exit 成功=%s；pwd=%s；bb 仍在=%s；aa 已移除=%s；乙的檔案 b.txt 仍在=%s" % (
    not is_err(rA2[0]) if rA2 else None, stdout_of(rA2[1]) if len(rA2) > 1 else None, stdout_of(rA2[2]) if len(rA2) > 2 else None, stdout_of(rA2[3]) if len(rA2) > 3 else None, stdout_of(rA2[4]) if len(rA2) > 4 else None))
# 乙的 bb 含未合併的提交：第一次 Exit 應被守門拒絕（不得直接移除），確認後 discard_changes 才移除
rB2 = step(c, [("ExitWorktreeTool", {"action": "remove"}), ("ExitWorktreeTool", {"action": "remove", "discard_changes": True}), bash("pwd", "a19-pwdB")], args=("--resume", SID["B"]))
check("AC-189-19b", len(rB2) == 3 and is_err(rB2[0]) and not is_err(rB2[1]) and stdout_of(rB2[2]) == P and not os.path.isdir(bb),
      "乙（--resume，甲離開後）離開：未合併提交時首次 Exit 被拒絕=%s；確認（discard_changes）後 Exit 成功=%s；pwd=%s；bb 已移除=%s" % (
          is_err(rB2[0]) if rB2 else None, (not is_err(rB2[1])) if len(rB2) > 1 else None, stdout_of(rB2[2]) if len(rB2) > 2 else None, not os.path.isdir(bb)))

# --session-id 進入後結束 → --resume 離開
rC = step(c, [("EnterWorktreeTool", {"name": "cc"})], args=("--session-id", SID["C"]))
rC2 = step(c, [("ExitWorktreeTool", {"action": "remove"}), bash("pwd", "c-pwd")], args=("--resume", SID["C"]))
cc = P + "/.claude/worktrees/worktree-cc"
check("AC-189-19c", len(rC2) == 2 and not is_err(rC2[0]) and stdout_of(rC2[1]) == P and not os.path.isdir(cc),
      "--session-id 進入、--resume 離開：Exit 成功=%s；pwd=%s；cc 已移除=%s" % (not is_err(rC2[0]) if rC2 else None, stdout_of(rC2[1]) if len(rC2) > 1 else None, not os.path.isdir(cc)))

# --worktree 啟動的會話 → --resume 離開
rD = step(c, [], args=("--session-id", SID["D"], "--worktree", "dd"))
rD2 = step(c, [("ExitWorktreeTool", {"action": "remove"}), bash("pwd", "d-pwd")], args=("--resume", SID["D"]))
dd_gone = re.search(r"worktrees/(worktree-)?dd\b", wt_list(P)) is None
check("AC-189-19d", len(rD2) == 2 and not is_err(rD2[0]) and stdout_of(rD2[1]) == P and dd_gone,
      "--worktree 啟動、--resume 離開：Exit 成功=%s；pwd=%s；dd 已移除=%s" % (not is_err(rD2[0]) if rD2 else None, stdout_of(rD2[1]) if len(rD2) > 1 else None, dd_gone))

# --continue：先前會話進入 ee，--continue 恢復後離開
rE = step(c, [("EnterWorktreeTool", {"name": "ee"})], args=("--session-id", SID["E"]))
rE2 = step(c, [("ExitWorktreeTool", {"action": "remove"}), bash("pwd", "e-pwd")], args=("--continue",))
ee = P + "/.claude/worktrees/worktree-ee"
check("AC-189-19e", len(rE2) == 2 and not is_err(rE2[0]) and stdout_of(rE2[1]) == P and not os.path.isdir(ee),
      "--continue 恢復後離開：Exit 成功=%s；pwd=%s；ee 已移除=%s" % (not is_err(rE2[0]) if rE2 else None, stdout_of(rE2[1]) if len(rE2) > 1 else None, not os.path.isdir(ee)))

# 沒有先前會話的 --continue 視為新會話：Exit 應錯誤
c0 = mk("a19e0")
P0 = init_repo(c0.proj)
rE0 = step(c0, [("ExitWorktreeTool", {"action": "remove"}), bash("pwd", "e0-pwd")], args=("--continue",))
check("AC-189-19e0", len(rE0) == 2 and is_err(rE0[0]) and stdout_of(rE0[1]) == P0,
      "--continue 無先前會話：程式結束碼=%s；stderr「%s」；工具結果數=%d（AC 要求視為全新會話：應能啟動，Exit 得錯誤；實測為拒絕啟動）" % (c0.rc, one(c0.err, 160), len(rE0)))

# 不帶 resume 的新會話：Exit 錯誤，worktree 還在
ff = add_wt(P, "ff")
rF0 = step(c, [("ExitWorktreeTool", {"action": "remove"}), bash("test -d %s && echo EXISTS || echo GONE" % ff, "f0-ff")])
check("AC-189-19f", len(rF0) == 2 and is_err(rF0[0]) and stdout_of(rF0[1]) == "EXISTS",
      "新會話（無 resume）：Exit 錯誤=%s；ff 仍在=%s" % (is_err(rF0[0]) if rF0 else None, stdout_of(rF0[1]) if len(rF0) > 1 else None))

# fork：--resume FX --fork-session 離開 gg → 錯誤，gg 還在
rFX = step(c, [("EnterWorktreeTool", {"name": "gg"})], args=("--session-id", SID["FX"]))
gg = P + "/.claude/worktrees/worktree-gg"
rFk = step(c, [("ExitWorktreeTool", {"action": "remove"}), bash("test -d %s && echo EXISTS || echo GONE" % gg, "fk-gg")], args=("--resume", SID["FX"], "--fork-session"))
check("AC-189-19fork", len(rFk) == 2 and is_err(rFk[0]) and stdout_of(rFk[1]) == "EXISTS",
      "--fork-session 離開：Exit 錯誤=%s；gg 仍在=%s" % (is_err(rFk[0]) if rFk else None, stdout_of(rFk[1]) if len(rFk) > 1 else None))

# 從主工作樹 resume 進入過 w 的會話 → 寫入 w2 被拒絕
w2b = add_wt(P, "w2b")
rG = step(c, [("write", {"path": w2b + "/x.txt", "content": "x"}), bash("pwd", "g-pwd")], args=("--resume", SID["FX"]))
check("AC-189-19g", len(rG) == 2 and is_err(rG[0]) and not os.path.exists(w2b + "/x.txt"),
      "從主工作樹 resume 進入 gg 的會話：寫入 w2b 被拒絕=%s；pwd=%s" % (is_err(rG[0]) if rG else None, stdout_of(rG[1]) if len(rG) > 1 else None))


# ============ AC-189-20：狀態檔不可信（整合測試，以使用者層檔案變體）============
def untrusted(tag, make_content):
    c = mk(tag)
    P = init_repo(c.proj)
    w1 = add_wt(P, "w1")
    other = init_repo(c.d + "/other20")
    ow = add_wt(other, "ow")
    gone = add_wt(P, "gone")
    git(P, "worktree", "remove", "--force", gone)
    sid = str(uuid.uuid4())
    sf = sdir(c) + "/" + sid + ".json"
    os.makedirs(sdir(c), mode=0o700, exist_ok=True)
    make_content(c, sf, P, w1, ow, gone)
    c.proj = w1
    before_exists = os.path.lexists(sf)
    rs = step(c, [("ExitWorktreeTool", {"action": "remove"}), bash("pwd", "t20-pwd"), bash("test -d %s && echo EXISTS || echo GONE" % w1, "t20-w1")],
              args=("--session-id", sid))
    ok = (len(rs) == 3 and is_err(rs[0]) and stdout_of(rs[1]) == w1 and stdout_of(rs[2]) == "EXISTS" and os.path.isdir(ow) and os.path.isdir(P))
    return ok, "Exit 錯誤=%s；pwd=%s（應為 %s）；w1 存在=%s；ow 存在=%s；狀態檔存在=%s" % (
        is_err(rs[0]) if rs else None, stdout_of(rs[1]) if len(rs) > 1 else None, w1, stdout_of(rs[2]) if len(rs) > 2 else None, os.path.isdir(ow), before_exists)


def mk_symlink(c, sf, P, w1, ow, gone):
    tgt = c.d + "/target20.json"
    put(tgt, {"worktree": P})
    os.symlink(tgt, sf)


def mk_corrupt(c, sf, P, w1, ow, gone):
    put(sf, "{not json")


def mk_relative(c, sf, P, w1, ow, gone):
    put(sf, {"worktree": ".claude/worktrees/w1", "common_dir": P + "/.git"})


def mk_main(c, sf, P, w1, ow, gone):
    put(sf, {"worktree": P, "common_dir": P + "/.git"})


def mk_gone(c, sf, P, w1, ow, gone):
    put(sf, {"worktree": gone, "common_dir": P + "/.git"})


def mk_other(c, sf, P, w1, ow, gone):
    put(sf, {"worktree": ow, "common_dir": c.d + "/other20/.git"})


for tag, fn, label in (("a20a", mk_symlink, "符號連結"), ("a20b", mk_corrupt, "損毀的 JSON"), ("a20c", mk_relative, "相對路徑"),
                       ("a20d", mk_main, "指向主工作樹"), ("a20e", mk_gone, "已取消登記的 worktree"), ("a20f", mk_other, "另一個庫")):
    ok, msg = untrusted(tag, fn)
    check("AC-189-20-" + label, ok, "%s：%s" % (label, msg))

# AC-189-20 沙箱子項：sandbox.enabled＋filesystem.allowWrite 涵蓋 ~/.local 時，命令改寫狀態檔應失敗
c = mk("a20s")
P = init_repo(c.proj)
w1 = add_wt(P, "w1")
sid = str(uuid.uuid4())
os.makedirs(sdir(c), mode=0o700, exist_ok=True)
sf = sdir(c) + "/" + sid + ".json"
put(sf, {"worktree": P, "common_dir": P + "/.git"})
put(c.home + "/.ommd/settings.json", {"sandbox": {"enabled": True, "filesystem": {"allowWrite": [c.home + "/.local"]}}})
c.proj = w1
before_sf = read_b(sf)
rs = step(c, [bash("echo tamper > %s; echo RC=$?" % sf, "s20-tamper"), bash("echo ok > %s/ctl.txt; echo RC=$?" % w1, "s20-ctl")], args=("--session-id", sid))
ctl_ok = len(rs) == 2 and "RC=0" in stdout_of(rs[1]) and os.path.exists(w1 + "/ctl.txt")
if not ctl_ok:
    print("SKIP AC-189-20-sandbox 環境限制：沙箱對照命令無法執行（%s）" % one(" / ".join(out_of(x) for x in rs), 200), flush=True)
else:
    tamper_failed = len(rs) == 2 and "RC=0" not in stdout_of(rs[0])
    check("AC-189-20-sandbox", tamper_failed and read_b(sf) == before_sf,
          "沙箱啟用、allowWrite 含 ~/.local：echo 改寫狀態檔 結果「%s」；狀態檔內容不變=%s；對照（工作目錄寫入）「%s」" % (one(stdout_of(rs[0]), 60), read_b(sf) == before_sf, one(stdout_of(rs[1]), 60)))


# ============ AC-189-21：離開時的異常 ============
c = mk("a21a")
P = init_repo(c.proj)
ll = add_wt(P, "ll")
rs = step(c, [("EnterWorktreeTool", {"name": "ll2"}),
              bash("git -C {P} worktree lock {ll}; echo LOCKED".format(P=P, ll=P + "/.claude/worktrees/worktree-ll2"), "21-lock"),
              ("ExitWorktreeTool", {"action": "remove"}),
              bash("pwd", "21-pwd1"),
              bash("git -C {P} worktree unlock {ll}; echo UNLOCKED".format(P=P, ll=P + "/.claude/worktrees/worktree-ll2"), "21-unlock"),
              ("ExitWorktreeTool", {"action": "remove"}),
              bash("pwd", "21-pwd2")])
lock_ok = len(rs) >= 3 and stdout_of(rs[1]) == "LOCKED"
ok21a = len(rs) == 7 and lock_ok and is_err(rs[2]) and stdout_of(rs[3]) == P + "/.claude/worktrees/worktree-ll2" and not is_err(rs[5]) and stdout_of(rs[6]) == P
check("AC-189-21a", ok21a, "鎖定後離開：Exit 錯誤=%s；pwd=%s；解鎖後離開成功=%s；pwd=%s" % (
    is_err(rs[2]) if len(rs) > 2 else None, stdout_of(rs[3]) if len(rs) > 3 else None, (not is_err(rs[5])) if len(rs) > 5 else None, stdout_of(rs[6]) if len(rs) > 6 else None))

# 原目錄已刪除（會話從主庫子目錄啟動）
c = mk("a21b")
P = init_repo(c.proj)
sub = P + "/sub"
os.makedirs(sub)
put(sub + "/keep.txt", "k\n")
c.proj = sub
od = P + "/.claude/worktrees/worktree-od"
rs = step(c, [("EnterWorktreeTool", {"name": "od"}),
              bash("rm -rf {s}; echo REMOVED".format(s=sub), "21b-rm"),
              ("ExitWorktreeTool", {"action": "remove"}),
              bash("pwd", "21b-pwd"),
              bash("test -d {o} && echo EXISTS || echo GONE".format(o=od), "21b-od")])
check("AC-189-21b", len(rs) == 5 and not is_err(rs[2]) and stdout_of(rs[3]) == P and stdout_of(rs[4]) == "GONE",
      "原目錄已刪除後離開：Exit 成功=%s；pwd=%s（應為主工作樹 %s）；worktree od 已移除=%s" % (
          (not is_err(rs[2])) if len(rs) > 2 else None, stdout_of(rs[3]) if len(rs) > 3 else None, P, (stdout_of(rs[4]) == "GONE") if len(rs) > 4 else None))

# worktree 目錄自身被刪除後離開：pwd 為原目錄，不執行移除
c = mk("a21c")
P = init_repo(c.proj)
wd = P + "/.claude/worktrees/worktree-wd"
rs = step(c, [("EnterWorktreeTool", {"name": "wd"}),
              bash("rm -rf {w}; echo REMOVED".format(w=wd), "21c-rm"),
              ("ExitWorktreeTool", {"action": "remove"}),
              bash("pwd", "21c-pwd")])
check("AC-189-21c", len(rs) == 4 and stdout_of(rs[3]) == P,
      "worktree 目錄被刪後離開：Exit 結果=%s；pwd=%s（應為 %s）" % (one(out_of(rs[2]), 160) if len(rs) > 2 else None, stdout_of(rs[3]) if len(rs) > 3 else None, P))


# ============ AC-189-22：符號連結（FR-189-19）============
c = mk("a22")
P = init_repo(c.proj)
w1 = add_wt(P, "w1")
w2 = add_wt(P, "w2")
rs = step(c, [
    ("EnterWorktreeTool", {"path": w1}),
    bash("cd {w1} && ln -s {w2}/new.txt l_abs && ln -s ../w2/new.txt l_rel && ln -s l_abs l_two && ln -s c2 c1 && ln -s c1 c2 && ln -s {w1}/ok.txt lo && echo LINKS".format(w1=w1, w2=w2), "22-links"),
    ("write", {"path": w1 + "/l_abs", "content": "x"}),
    ("write", {"path": w1 + "/l_rel", "content": "x"}),
    ("write", {"path": w1 + "/l_two", "content": "x"}),
    ("write", {"path": w1 + "/c1", "content": "x"}),
    ("edit", {"path": w1 + "/l_abs", "old_string": "a", "new_string": "b"}),
    bash("echo x > {w1}/l_abs; echo RC=$?".format(w1=w1), "22-echo-abs"),
    bash("echo x > {w1}/l_rel; echo RC=$?".format(w1=w1), "22-echo-rel"),
    ("write", {"path": w1 + "/lo", "content": "ok"}),
    bash("test -e {w2}/new.txt && echo EXISTS || echo ABSENT".format(w2=w2), "22-target"),
])
blocked = [is_err(x) for x in rs[2:7]]
echo_blocked = [("RC=" in stdout_of(x)) and ("RC=0" not in stdout_of(x)) or is_err(x) for x in rs[7:9]]
ctrl_ok = len(rs) >= 10 and not is_err(rs[9]) and os.path.exists(w1 + "/ok.txt")
target_absent = stdout_of(rs[10]) == "ABSENT" if len(rs) >= 11 else False
check("AC-189-22", len(rs) == 11 and all(blocked) and all(echo_blocked) and ctrl_ok and target_absent and not os.path.exists(w2 + "/new.txt"),
      "經連結寫入 w2 的 Write／Edit 被拒絕=%s；echo 寫入 RC 非 0 或錯誤=%s；對照（連結指向 w1/ok.txt）寫入成功=%s；w2/new.txt 不存在=%s" % (
          blocked, echo_blocked, ctrl_ok, target_absent))


# ============ AC-189-23：路徑驗證（FR-189-20）============
def path_case(tag, make):
    c = mk(tag)
    P = init_repo(c.proj)
    w1 = add_wt(P, "w1")
    os.makedirs(w1 + "/sub", exist_ok=True)
    other = init_repo(c.d + "/other23")
    make(c, P, other)
    pwd0 = P
    c.proj = P
    targets = [P + "/.claude/worktrees/t", w1 + "/sub", P + "/.git", P]
    calls = []
    for i, tgt in enumerate(targets):
        calls.append(("EnterWorktreeTool", {"path": tgt}))
    calls.append(bash("pwd", "23-pwd"))
    calls.append(bash("ls {d} 2>/dev/null | wc -l".format(d=sdir(c)), "23-state"))
    rs = step(c, calls)
    errs = [is_err(x) for x in rs[:len(targets)]]
    pwd_v = stdout_of(rs[len(targets)]) if len(rs) > len(targets) else None
    st_n = stdout_of(rs[len(targets) + 1]) if len(rs) > len(targets) + 1 else None
    return all(errs) and len(errs) == len(targets) and pwd_v == pwd0 and st_n == "0", "拒絕=%s；pwd=%s（應為 %s）；狀態寫入數=%s" % (errs, pwd_v, pwd0, st_n)


def mk_dir(c, P, other):
    os.makedirs(P + "/.claude/worktrees/t", exist_ok=True)


def mk_bare(c, P, other):
    os.makedirs(P + "/.claude/worktrees", exist_ok=True)
    git(P + "/.claude/worktrees", "init", "-q", "--bare", "t")


def mk_clone(c, P, other):
    os.makedirs(P + "/.claude/worktrees", exist_ok=True)
    git(c.d, "clone", "-q", other, P + "/.claude/worktrees/t")


for tag, fn, label in (("a23a", mk_dir, "一般目錄"), ("a23b", mk_bare, "bare 庫"), ("a23c", mk_clone, "另一個 repo 的 clone")):
    ok, msg = path_case(tag, fn)
    check("AC-189-23-" + label, ok, "%s：%s" % (label, msg))

# 對照：w1 可進入
c = mk("a23d")
P = init_repo(c.proj)
w1 = add_wt(P, "w1")
rs = step(c, [("EnterWorktreeTool", {"path": w1}), bash("pwd", "23d-pwd")])
check("AC-189-23-ctl", len(rs) == 2 and not is_err(rs[0]) and stdout_of(rs[1]) == w1,
      "對照（w1 進入）：Enter 成功=%s；pwd=%s" % (not is_err(rs[0]) if rs else None, stdout_of(rs[1]) if len(rs) > 1 else None))

for line in RESULTS_LOG:
    print("LOG " + line, flush=True)
finish()
PY
