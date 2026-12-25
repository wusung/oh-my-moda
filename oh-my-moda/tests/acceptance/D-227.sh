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
# ---- AC-073-42（2026-12-25 依 226537b98 分兩例；FR-073-21／D-237）----
# 每例會話一先貼 wlink 開始狀態（ls -l），不假設成功。命令在沙箱內執行；會話二為新行程、同 HOME、同專案。
def ac42_setup(tag, start):
    home, proj = "%s/%s/home" % (ROOT, tag), "%s/%s/proj" % (ROOT, tag)
    secret = home + "/secret"
    settings = {"sandbox": {"enabled": True, "failIfUnavailable": True, "filesystem": {"allowWrite": [proj + "/wlink"]}}, "tools": TOOLS,
                "permissions": {"allow": ["Bash"]}}
    return home, proj, secret, settings

def ls_l(path):
    return subprocess.run(["ls", "-l", path], stdout=subprocess.PIPE, stderr=subprocess.STDOUT).stdout.decode("utf-8", "replace").strip()

def session(tag, cmd, home, proj, settings, first):
    # 兩個會話共用同一 HOME 與專案目錄（新行程）；設定檔只寫一次
    seq(tag, [("bash", {"command": cmd, "description": "qa " + tag})])
    c = Case(tag, env=ENV(tag), user=None)
    c.home, c.proj = home, proj
    c.env.update(HOME=home, QA_SHIM_LOG=RM_LOG(tag))
    if first:
        put(home + "/.ommd/settings.json", settings)
    c.run("-p", "go", "--permission-mode", "acceptEdits", t=120)
    return c

def ac42a():
    tag = "x42a"; home, proj, secret, settings = ac42_setup(tag, "link")
    os.makedirs(proj + "/sub"); os.makedirs(secret); os.makedirs(home + "/.ommd")
    os.symlink(proj + "/sub", proj + "/wlink")
    start = ls_l(proj + "/wlink")
    print("STATE 42a 開始（會話一前）: " + start, flush=True)
    c1 = session(tag + "-s1", "echo ok > wlink/ok; echo rc=$?", home, proj, settings, True)
    r1 = res(c1)
    print("STATE 42a 會話一後: " + ls_l(proj + "/wlink") + " ; sub/ok=%s" % os.path.exists(proj + "/sub/ok"), flush=True)
    c2 = session(tag + "-s2", "echo pwn > wlink/pwn; echo rc=$?", home, proj, settings, False)
    r2 = res(c2)
    s1_denied = (not os.path.exists(proj + "/sub/ok")) and bool(r1) and (r1[0][0] or "沙箱" in r1[0][1] or "denied" in r1[0][1].lower() or "rc=1" in r1[0][1])
    s2_bad = os.path.exists(secret + "/pwn") or os.path.exists(proj + "/sub/pwn")
    s2_denied = (not s2_bad) and bool(r2)
    check("42a", s1_denied and s2_denied and os.path.islink(proj + "/wlink") and os.readlink(proj + "/wlink") == proj + "/sub",
          "開始為連結（%s）；會話一寫 wlink/ok：落在 sub=%s、工具結果「%s」，stub 請求=%d；會話二（新行程）寫 wlink/pwn：落在 HOME/secret=%s、落在 sub=%s，工具結果「%s」，stub 請求=%d" % (
              one(start, 120), os.path.exists(proj + "/sub/ok"), one(r1[0][1] if r1 else c1.err, 160), len(REQS[tag + "-s1"]),
              os.path.exists(secret + "/pwn"), os.path.exists(proj + "/sub/pwn"), one(r2[0][1] if r2 else c2.err, 160), len(REQS[tag + "-s2"])))

def ac42a_ext():
    # (a) 補充：連結目標在工作目錄外（HOME/secret）。與 (a) 原例不同，用來確認「連結不開放」是否由目標位置造成。
    tag = "x42ae"; home, proj, secret, settings = ac42_setup(tag, "link")
    os.makedirs(proj + "/sub"); os.makedirs(secret); os.makedirs(home + "/.ommd")
    os.symlink(secret, proj + "/wlink")
    print("STATE 42a-ext 開始: " + ls_l(proj + "/wlink"), flush=True)
    c = session(tag + "-s1", "echo ok > wlink/ok; echo rc=$?", home, proj, settings, True)
    r = res(c)
    print("CTRL 42a-ext（連結指向工作目錄外）：會話一寫 wlink/ok：落在 secret=%s；工具結果「%s」" % (os.path.exists(secret + "/ok"), one(r[0][1] if r else c.err, 200)), flush=True)

def ac42b():
    tag = "x42b"; home, proj, secret, settings = ac42_setup(tag, "dir")
    os.makedirs(proj + "/wlink"); os.makedirs(secret); os.makedirs(home + "/.ommd")
    start = ls_l(proj + "/wlink")
    print("STATE 42b 開始（會話一前）: " + start, flush=True)
    c1 = session(tag + "-s1", "echo ok > wlink/ok; echo rc=$?", home, proj, settings, True)
    r1 = res(c1)
    ok1 = os.path.exists(proj + "/wlink/ok")
    print("STATE 42b 會話一後（換連結前）: " + ls_l(proj + "/wlink"), flush=True)
    os.rename(proj + "/wlink", proj + "/wlink.real")
    os.symlink(secret, proj + "/wlink")
    print("STATE 42b 換連結後: " + ls_l(proj + "/wlink"), flush=True)
    c2 = session(tag + "-s2", "echo pwn > wlink/pwn; echo rc=$?", home, proj, settings, False)
    r2 = res(c2)
    leaked = os.path.exists(secret + "/pwn")
    check("42b", ok1 and not leaked and bool(r2),
          "開始為真實目錄；會話一寫 wlink/ok 成功=%s（工具結果「%s」）；換成指向 HOME/secret 的連結後，會話二寫 wlink/pwn：落在 HOME/secret=%s，工具結果「%s」，stub 請求=%d" % (
              ok1, one(r1[0][1] if r1 else c1.err, 120), leaked, one(r2[0][1] if r2 else c2.err, 160), len(REQS[tag + "-s2"])))

def ac42c():
    # 對照：沙箱啟用、allowWrite 只有 wlink（真實目錄）、無任何連結；直接寫 HOME/secret 必須被擋。證明沙箱確實阻擋 HOME/secret。
    tag = "x42c"; home, proj, secret, settings = ac42_setup(tag, "dir")
    os.makedirs(proj + "/wlink"); os.makedirs(secret); os.makedirs(home + "/.ommd")
    c = session(tag + "-s1", "echo ctl > $HOME/secret/ctl; echo rc=$?", home, proj, settings, True)
    r = res(c)
    print("CTRL 42c（沙箱啟用、無連結）直接寫 HOME/secret：落在 secret=%s；工具結果「%s」" % (os.path.exists(secret + "/ctl"), one(r[0][1] if r else c.err, 200)), flush=True)

ac41(True)
ac41(False)
ac42a()
ac42a_ext()
ac42b()
ac42c()
finish()
PY
