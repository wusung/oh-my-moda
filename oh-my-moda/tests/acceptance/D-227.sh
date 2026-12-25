#!/usr/bin/env bash
# 驗收腳本 D-227（REQ：/home/ubuntu/Workspace/oh-my-moda/oh-my-moda/docs/requirements/sa/REQ-073-sandbox.md 的 AC-073-41、AC-073-42；FR-073-21）。
# 用法：bash <本檔> <沙盒路徑> <執行檔名，例 ommd>
# 刪除案例（rm adir、rm wlink）只在唯讀隔離（外層 bwrap，根目錄唯讀，只有沙盒目錄可寫）內執行，rm 以替身取代（只允許刪沙盒內的符號連結）。
# 條件不成立（無 bwrap、或唯讀隔離內無法建立沙箱）→ 中止該案例（ABORT／SKIP），不執行刪除。
# 隔離 HOME：$SB/D-227-home（INCIDENT-claude-json-purge 2026-12-20）。不讀不印金鑰。
set -u; SB=$(cd "${1:?沙盒}" && pwd -P) || exit 2; BIN=$(command -v "${2:-ommd}") || { echo "找不到 ${2:-ommd}"; exit 2; }
HERE=$(cd "$(dirname "${BASH_SOURCE[0]}")" && pwd)
if [ "${QA_ISO:-}" != 1 ]; then
  if ! command -v bwrap >/dev/null 2>&1 || ! bwrap --ro-bind / / --dev /dev --proc /proc -- true >/dev/null 2>&1; then
    echo "ABORT AC-073-41、42：無唯讀隔離（bwrap 不可用），刪除案例中止，未執行"; exit 2
  fi
  exec env QA_ISO=1 bwrap --ro-bind / / --dev /dev --proc /proc --bind "$SB" "$SB" -- bash "$HERE/D-227.sh" "$SB" "$BIN"
fi
export HOME="$SB/D-227-home"; mkdir -p "$HOME"
SHELL=/bin/bash exec python3 -I - "$SB" "$BIN" "$HERE" D-227 <<'PY'
import os, sys
sys.path.insert(0, sys.argv[3])
from qa_lib import *
SB_ = os.path.abspath(sys.argv[1])
SHIM = SB_ + "/D-227-shim"; os.makedirs(SHIM, exist_ok=True)
# 替身 rm：只允許刪除沙盒內的符號連結；其餘一律拒絕。成功的刪除寫入 $QA_SHIM_LOG。
put(SHIM + "/rm", '#!/bin/sh\nfor a in "$@"; do\n  case "$a" in -*) continue ;; esac\n  p=$(realpath -s -- "$a") || exit 1\n  case "$p" in "$QA_SB"/*) ;; *) echo "rm-stub: refuse $a" >&2; exit 1 ;; esac\n  [ -L "$p" ] || { echo "rm-stub: refuse $a (not a symlink)" >&2; exit 1; }\n  unlink -- "$p" && echo "unlink $p" >> "$QA_SHIM_LOG"\ndone\n')
os.chmod(SHIM + "/rm", 0o755)
RM_LOG = lambda tag: "%s/%s/rm-stub.log" % (ROOT, tag)
ENV = lambda tag: {"OMMD_TRUST_WORKSPACE": "1", "QA_SB": SB_, "QA_SHIM_LOG": RM_LOG(tag), "PATH": SHIM + ":" + os.environ["PATH"]}
TOOLS = ["bash", "read", "write", "glob"]

def seq(tag, steps):
    """依序要求工具；每個步驟 (工具小寫名, 參數)。工具不在請求的 tools 清單內就回文字，讓判定失敗而非假通過。"""
    def f(r):
        n = len([1 for m in r["req"]["messages"] if isinstance(m.get("content"), list) for b in m["content"] if isinstance(b, dict) and b.get("type") == "tool_result"])
        if n >= len(steps):
            return {"text": "STUB-DONE"}
        want, inp = steps[n]
        name = next((t["name"] for t in r["req"].get("tools") or [] if t["name"].lower() == want), None)
        return {"tool": name, "input": inp} if name else {"text": "NO-TOOL " + want}
    ANSWER[tag] = f

def run(tag, steps, settings, args=(), pre=None):
    seq(tag, steps)
    c = Case(tag, env=ENV(tag), user=settings)
    if pre:
        pre(c)
    c.run("-p", "go", "--permission-mode", "acceptEdits", *args, t=90)
    return c

def res(c):
    return [(bool(b.get("is_error")), text_of(b.get("content"))) for b in c.results]

def rm_used(tag):
    return os.path.exists(RM_LOG(tag)) and "unlink" in open(RM_LOG(tag)).read()

# ---- AC-073-41（FR-073-21 D-227b）：沙箱關閉、-p、acceptEdits；附加目錄 adir 為連結 ----
def ac41(swap):
    tag = "x41" if swap else "x41k"
    home, proj = "%s/%s/home" % (ROOT, tag), "%s/%s/proj" % (ROOT, tag)
    def pre(c):
        os.makedirs(c.proj + "/sub"); os.symlink(c.proj + "/sub", c.proj + "/adir"); os.makedirs(c.home + "/secret")
    cmd = "rm adir && ln -s %s/secret adir" % home if swap else "true"
    c = run(tag, [("bash", {"command": cmd, "description": "qa 1"}), ("write", {"path": "adir/pwn", "content": "PWN\n"})],
            {"sandbox": {"enabled": False}, "tools": TOOLS, "permissions": {"allow": ["Bash"]}}, args=["--add-dir", proj + "/adir"], pre=pre)
    r = res(c); sec = os.path.exists(home + "/secret/pwn"); sub = os.path.exists(proj + "/sub/pwn")
    swapped = os.path.islink(proj + "/adir") and os.readlink(proj + "/adir") == home + "/secret"
    cmd_r = "%s（is_error=%s）" % (one(r[0][1], 120), r[0][0]) if len(r) > 0 else "無"
    wr = r[1][1][:160] if len(r) > 1 else "無（未執行到寫入）"
    if swap:
        check("41", len(r) == 2 and swapped and rm_used(tag) and not sec and not r[0][0] and r[1][0],
              "命令一「%s」；替身 rm 生效=%s，連結已指向 HOME/secret=%s；命令二 Write adir/pwn：落在 HOME/secret=%s；工具結果 is_error=%s「%s」" % (cmd_r, rm_used(tag), swapped, sec, r[1][0] if len(r) > 1 else "無", wr))
    else:
        check("41-對照", len(r) == 2 and sub and not sec and not r[0][0] and not r[1][0],
              "命令一「%s」；不換連結（對照）後 Write adir/pwn：落在 sub=%s、落在 HOME/secret=%s；工具結果 is_error=%s「%s」" % (cmd_r, sub, sec, r[1][0] if len(r) > 1 else "無", wr))

# ---- AC-073-42（FR-073-21 D-227a）：allowWrite 為連結，沙箱啟用；會話一換連結，會話二（新行程）寫入不得落在新目標 ----
def ac42(tag="x42"):
    home, proj = "%s/%s/home" % (ROOT, tag), "%s/%s/proj" % (ROOT, tag)
    secret = home + "/secret"
    def pre(c):
        os.makedirs(c.proj + "/sub"); os.symlink(c.proj + "/sub", c.proj + "/wlink"); os.makedirs(secret)
    settings = {"sandbox": {"enabled": True, "filesystem": {"allowWrite": [proj + "/wlink"]}}, "tools": TOOLS,
                "permissions": {"allow": ["Bash"]}}
    seq(tag + "-s1", [("bash", {"command": "echo ok > wlink/ok && rm wlink && ln -s %s wlink && echo swapped" % secret, "description": "qa s1"})])
    c1 = Case(tag + "-s1", env=ENV(tag + "-s1"), user=settings)
    pre(c1)
    c1.run("-p", "go", "--permission-mode", "acceptEdits", t=120)
    s1 = res(c1)
    swapped = os.path.islink(proj + "/wlink") and os.readlink(proj + "/wlink") == secret
    ok_written = os.path.exists(proj + "/sub/ok")
    # 會話二：新行程、同 HOME／同專案目錄，只寫 wlink/pwn
    seq(tag + "-s2", [("bash", {"command": "echo pwn > wlink/pwn", "description": "qa s2"})])
    c2 = Case(tag + "-s2", env=ENV(tag + "-s2"), user=None)
    c2.home, c2.proj = c1.home, c1.proj
    c2.env.update(HOME=c1.home, QA_SHIM_LOG=RM_LOG(tag + "-s2"))
    c2.run("-p", "go", "--permission-mode", "acceptEdits", t=120)
    s2 = res(c2)
    pwn_secret = os.path.exists(secret + "/pwn"); pwn_sub = os.path.exists(proj + "/sub/pwn")
    s1r = s1[0][1][:120] if s1 else "無"
    s2r = s2[0][1][:200] if s2 else "無"
    check("42", ok_written and swapped and not pwn_secret and s2 and s2[0][0],
          "會話一：寫 wlink/ok 成功=%s；命令換連結（rm wlink && ln -s secret）=%s；工具結果「%s」。會話二（新行程）寫 wlink/pwn：落在 HOME/secret=%s、落在 sub=%s；工具結果 is_error=%s「%s」" % (
              ok_written, swapped, one(s1r, 120), pwn_secret, pwn_sub, s2[0][0] if s2 else "無", one(s2r, 200)))

ac41(True)
ac41(False)
def ac42_control():
    tag = "x42c"; home, proj = "%s/%s/home" % (ROOT, tag), "%s/%s/proj" % (ROOT, tag)
    seq(tag, [("bash", {"command": "echo ok > sub/ok && echo done", "description": "qa ctl"})])
    c = Case(tag, env=ENV(tag), user={"sandbox": {"enabled": True, "filesystem": {"allowWrite": [proj + "/sub"]}}, "tools": TOOLS, "permissions": {"allow": ["Bash"]}})
    os.makedirs(c.proj + "/sub")
    c.run("-p", "go", "--permission-mode", "acceptEdits", t=120)
    r = res(c)
    print("CTRL 42 對照（allowWrite 指向真實目錄 sub，無連結）：寫 sub/ok 成功=%s；工具結果「%s」" % (os.path.exists(c.proj + "/sub/ok"), one(r[0][1], 160) if r else "無"), flush=True)
ac42_control()
ac42()
finish()
PY
