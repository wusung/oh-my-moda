#!/usr/bin/env bash
# 驗收腳本 D-142（REQ：/home/ubuntu/Workspace/oh-my-moda/oh-my-moda/docs/requirements/sa/REQ-073-sandbox.md，FR-073-05、FR-073-09 與 2026-12-22 併入的 `ommd sandbox --enable/--disable` 條件）。
#   用法：bash <本檔> <沙盒路徑> <執行檔名，例 ommd>
# 黑箱：
#   A 狀態輸出：四個設定鍵（excludedCommands、failIfUnavailable、allowUnsandboxedCommands、certificateMasking）的 camelCase 與蛇形寫法各一次，
#     `ommd sandbox` 的生效值正確；蛇形寫法印棄用警告；使用者層蛇形 × 專案層 camelCase 依合併規則生效；同層並存時以 camelCase 為準；兩種寫法的狀態輸出一致。
#   B 行為：excludedCommands（camel／snake）讓 Bash 命令離開沙箱寫入專案外的檔；failIfUnavailable（camel／snake）在 PATH 沒有 bwrap 時拒絕執行（true）或降級執行（false）。
#     模型是 127.0.0.1 stub，依序呼叫 Bash 工具。
#   C `ommd sandbox --enable/--disable`：結束碼 1，輸出沒有「已啟用」「已停用」「生效」字樣，使用者設定檔不變。
#   未涉及刪除：命令只建立檔案（touch）。HOME 隔離於沙盒內。約 60 秒。
set -u; SB=${1:?沙盒}; BIN=$(command -v "${2:-ommd}") || { echo "找不到 ${2:-ommd}"; exit 2; }
HERE=$(cd "$(dirname "${BASH_SOURCE[0]}")" && pwd); cd "$SB" || exit 2
export HOME="$SB/D-142-home"; mkdir -p "$HOME"
exec python3 -I - "$SB" "$BIN" "$HERE" D-142 <<'PY'
import hashlib, sys
sys.path.insert(0, sys.argv[3])
from qa_lib import *

WARN_SNAKE = {"excluded_commands": "excludedCommands", "fail_if_unavailable": "failIfUnavailable",
              "allow_unsandboxed_commands": "allowUnsandboxedCommands", "certificate_masking": "certificateMasking"}


def sha(p):
    try:
        return hashlib.sha256(open(p, "rb").read()).hexdigest()
    except OSError:
        return None


def status(tag, **layers):
    c = Case(tag, **layers)
    c.run("sandbox")
    return c


def line(out, key):
    return next((l.strip() for l in out.splitlines() if l.strip().startswith(key + ":") or l.strip().startswith(key + ".")), None)


def nobw(tag):
    """PATH 只有一個目錄：系統程式的連結，去掉 bwrap。沙箱無法建立。"""
    d = ROOT + "/path-" + tag; os.makedirs(d)
    for src in ("/usr/bin", "/bin", "/usr/sbin"):
        for x in os.listdir(src):
            if x != "bwrap" and not os.path.lexists(d + "/" + x):
                os.symlink(src + "/" + x, d + "/" + x)
    return d


def bash_answer(cmds):
    def f(r):
        n = len([1 for m in r["req"]["messages"] if isinstance(m.get("content"), list) for b in m["content"] if isinstance(b, dict) and b.get("type") == "tool_result"])
        if n >= len(cmds):
            return {"text": "STUB-DONE"}
        t = next(t["name"] for t in r["req"]["tools"] if t["name"].lower() == "bash")
        return {"tool": t, "input": {"command": cmds[n], "description": "qa %d" % n}}
    return f


def snake_warned(c, key):
    return "%s 是已棄用的舊寫法，請改為 sandbox.%s" % (key, WARN_SNAKE[key]) in c.err


# ---- A：狀態輸出，四鍵 × 兩種寫法 ----
SPEC = [
    ("excludedCommands", {"excludedCommands": ["touch *"]}, "excludedCommands: touch *"),
    ("failIfUnavailable", {"failIfUnavailable": True}, "failIfUnavailable: true"),
    ("allowUnsandboxedCommands", {"allowUnsandboxedCommands": True}, "allowUnsandboxedCommands: true"),
    ("certificateMasking", {"certificateMasking": {"paths": ["/qa-d142.pem"]}}, "certificateMasking.paths: /qa-d142.pem"),
]
SNAKE = {"excludedCommands": "excluded_commands", "failIfUnavailable": "fail_if_unavailable",
         "allowUnsandboxedCommands": "allow_unsandboxed_commands", "certificateMasking": "certificate_masking"}
outs = {}
n = 0
for camel, body, want in SPEC:
    for form, key in (("camel", camel), ("snake", SNAKE[camel])):
        n += 1
        val = {key: body[camel]}
        c = status("a%d" % n, user={"sandbox": dict(enabled=True, **val)})
        outs[(camel, form)] = c.out
        ok_line = want in c.out
        ok_warn = (form == "camel" and "已棄用" not in c.err) or (form == "snake" and snake_warned(c, key))
        check("A-%s-%s" % (camel, form), c.rc == 0 and ok_line and ok_warn,
              "%s 寫法：rc=%s；狀態含「%s」=%s；棄用警告=%s（應為 %s）；stdout：%s"
              % (form, c.rc, want, ok_line, snake_warned(c, key) if form == "snake" else "（camel 不應有）",
                 "有" if form == "snake" else "無", one(c.out, 200)))

# A 一致性：同一值兩種寫法的狀態輸出完全相同（stdout）
check("A-consistent", outs[("excludedCommands", "camel")] == outs[("excludedCommands", "snake")]
      and outs[("failIfUnavailable", "camel")] == outs[("failIfUnavailable", "snake")],
      "excludedCommands 兩種寫法 stdout 相同=%s；failIfUnavailable 兩種寫法 stdout 相同=%s"
      % (outs[("excludedCommands", "camel")] == outs[("excludedCommands", "snake")], outs[("failIfUnavailable", "camel")] == outs[("failIfUnavailable", "snake")]))

# ---- A 合併規則 ----
c = status("m1", user={"sandbox": {"enabled": True, "excluded_commands": ["a *"]}}, project={"sandbox": {"excludedCommands": ["b *"]}})
l = line(c.out, "excludedCommands") or ""
check("M1", "a *" in l and "b *" in l, "使用者層蛇形 excluded_commands [a *] × 專案層 excludedCommands [b *] → 兩者合併：%s" % l)

c = status("m2", user={"sandbox": {"enabled": True, "fail_if_unavailable": True}}, project={"sandbox": {"failIfUnavailable": False}})
check("M2", "failIfUnavailable: false" in c.out, "使用者層蛇形 fail_if_unavailable:true × 專案層 failIfUnavailable:false → 專案層覆寫為 false：%s" % one(line(c.out, "failIfUnavailable"), 80))

c = status("m3", user={"sandbox": {"enabled": True, "failIfUnavailable": False, "fail_if_unavailable": True}})
check("M3", "failIfUnavailable: false" in c.out, "同層並存 failIfUnavailable:false＋fail_if_unavailable:true → 以 camelCase 為準 = false：%s" % one(line(c.out, "failIfUnavailable"), 80))

c = status("m4", user={"sandbox": {"enabled": True, "failIfUnavailable": True, "fail_if_unavailable": False}})
check("M4", "failIfUnavailable: true" in c.out, "同層並存 failIfUnavailable:true＋fail_if_unavailable:false → 以 camelCase 為準 = true：%s" % one(line(c.out, "failIfUnavailable"), 80))

# ---- B 行為 ----
def behave(tag, user, cmds, env=None, path=None):
    c = Case(tag, bash_answer(cmds), env=dict({"OMMD_TRUST_WORKSPACE": "1"}, **(env or {})), user=user)
    if path:
        c.env["PATH"] = path
    c.run("-p", "go", "--permission-mode", "bypassPermissions", t=100)
    return c

ext = lambda c: c.d + "/ext"
os.makedirs(ROOT + "/b-ext", exist_ok=True)
for tag, user, want in (
    ("b1", {"sandbox": {"enabled": True, "excludedCommands": ["touch *"]}}, True),
    ("b1s", {"sandbox": {"enabled": True, "excluded_commands": ["touch *"]}}, True),
    ("b1c", {"sandbox": {"enabled": True}}, False),
):
    d = ROOT + "/" + tag + "-ext"; os.makedirs(d)
    c = behave(tag, user, ["touch %s/f" % d])
    got = os.path.exists(d + "/f")
    check("B-" + tag, got == want, "%s：touch 專案外 %s/f → 檔案%s（預期%s）；rc=%s" % (tag, d, "已建立" if got else "未建立", "建立" if want else "不建立", c.rc))

nb = nobw("b2")
for tag, user, want in (
    ("b2", {"sandbox": {"enabled": True, "failIfUnavailable": True}}, False),
    ("b2s", {"sandbox": {"enabled": True, "fail_if_unavailable": True}}, False),
    ("b2f", {"sandbox": {"enabled": True, "failIfUnavailable": False}}, True),
):
    c = behave(tag, user, ["touch ./%s-mark" % tag], path=nb)
    got = os.path.exists(c.proj + "/%s-mark" % tag)
    check("B-" + tag, got == want, "%s（PATH 無 bwrap）：%s；命令%s（預期%s）；工具結果：%s"
          % (tag, "failIfUnavailable=" + ("true" if want is False else "false"), "有執行" if got else "未執行", "執行" if want else "拒絕", one(" ".join(text_of(b.get("content")) for b in c.results) or c.err, 160)))

# ---- C `ommd sandbox --enable/--disable` ----
for flag in ("--enable", "--disable"):
    c = Case("c" + flag.strip("-"), user={"sandbox": {"enabled": False}})
    p = c.home + "/.ommd/settings.json"
    before = sha(p)
    c.run("sandbox", flag)
    txt = c.out + c.err
    bad = [w for w in ("已啟用", "已停用", "生效") if w in txt]
    check("C" + flag, c.rc == 1 and not bad and sha(p) == before,
          "ommd sandbox %s：rc=%s（應為 1）；輸出含禁用字樣=%s；設定檔不變=%s；輸出：%s" % (flag, c.rc, bad or "無", sha(p) == before, one(txt, 200)))
finish()
PY
