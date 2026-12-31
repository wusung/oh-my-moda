#!/usr/bin/env bash
# 驗收腳本 SA-127（REQ：/home/ubuntu/Workspace/oh-my-moda/oh-my-moda/docs/requirements/sa/REQ-118-managed-hooks-load-failure-warning.md）。
# 用法：bash <本檔> <沙盒路徑> <執行檔名，例 ommd>。只用本機 stub 模型與隔離 HOME；managed 檔以 OMMD_MANAGED_SETTINGS_FILE 指定（本機需無 /etc/oh-my-moda/managed-settings.json）。
# 預期取自 REQ-118、handoff/SA-127-swe-20262773.md、docs/usage.md「無法載入的 hook」。約 30 秒。
set -u; SB=${1:?沙盒}; BIN=$(command -v "${2:-ommd}") || { echo "找不到 ${2:-ommd}"; exit 2; }; HERE=$(cd "$(dirname "$0")" && pwd); cd "$SB" || exit 2
export HOME="$SB/SA-127-home"; mkdir -p "$HOME"
[ ! -e /etc/oh-my-moda/managed-settings.json ] || { echo "SKIP all 本機有 /etc 的 managed 檔，無法以環境變數指定測試檔"; exit 0; }
SHELL=/bin/bash exec python3 -I - "$SB" "$BIN" "$HERE" SA-127 <<'PY'
import sys
sys.path.insert(0, sys.argv[3])
from qa_lib import *
os.environ["OMMD_TRUST_WORKSPACE"] = "1"

READY = r"^[>❯]\s*$|^[>❯] (?!No, exit)"


def cmd(c):
    return {"type": "command", "command": c}


def mark(name, tag="x"):
    return cmd("echo %s >> %s/%s/%s" % (tag, ROOT, name, "mark-" + tag))


def marks(c, tag="x"):
    try:
        return len(open(c.d + "/mark-" + tag).read().split())
    except OSError:
        return 0


def hooks(**ev):
    return {"hooks": {k: [{"hooks": v}] if isinstance(v, list) else v for k, v in ev.items()}}


def lines(c, *must):
    return [l for l in c.err.splitlines() if all(m in l for m in must)]


def hook_lines(c):
    return [l for l in c.err.splitlines() if "hooks." in l]


def case(tag, **kw):
    c = Case(tag, **kw)
    c.run("-p", "go")
    print("INFO %s rc=%s stderr=%s" % (tag, c.rc, one(c.err.replace(ROOT, "<R>"), 900)), flush=True)
    return c


def start(c):
    c.tui()
    c.wait("Trust this folder|" + READY, 25)
    if "Trust this folder" in c.screen():
        c.tm("send-keys", "-t", c.tag, "Down")
        time.sleep(0.3)
        c.tm("send-keys", "-t", c.tag, "Enter")
        time.sleep(1.5)
    c.wait(READY, 25)
    time.sleep(0.8)


def missing():
    bad = "/no/such/SENTINEL-127 ARG-127"
    c = case("miss", managed=hooks(Stop=[cmd(bad)]))
    w = lines(c, "找不到執行檔")
    check("AC1a", len(w) == 1 and c.d + "/managed.json" in w[0] and "Stop" in w[0], "-p：managed 指向不存在腳本 → 警告含檔案路徑、事件與原因：%s" % w)
    print("INFO 疑點 找不到執行檔的警告只靠檔案路徑辨識層級（handoff 裁決允許）：%s" % [x.replace(ROOT, "<R>") for x in w], flush=True)
    check("AC4a", w and not any("SENTINEL-127" in l or "ARG-127" in l for l in w), "載入警告不含命令路徑與參數")
    print("INFO 疑點 執行期的 hook 失敗訊息（非載入警告）：%s" % one(lines(c, "Stop hook failed")), flush=True)
    ctl = case("miss-ctl")
    check("AC2a", c.rc == ctl.rc == 0 and "STUB-DONE" in c.out, "-p 結束碼與無 hooks 相同（%s／%s），回應照常" % (c.rc, ctl.rc))
    check("AC2b", "找不到執行檔" not in c.out, "警告不寫進 stdout")
    os.makedirs(ROOT + "/bin", exist_ok=True)
    put(ROOT + "/bin/real.sh", "#!/bin/sh\nexit 0\n")
    os.chmod(ROOT + "/bin/real.sh", 0o755)
    ok = case("miss-ok", managed=hooks(Stop=[cmd(ROOT + "/bin/real.sh")]))
    check("AC1c", not lines(ok, "找不到執行檔") and not hook_lines(ok), "對照：改成可執行的真實檔案 → 沒有警告")
    put(ROOT + "/bin/noexec.sh", "#!/bin/sh\nexit 0\n")
    ne = case("noexec", managed=hooks(Stop=[cmd(ROOT + "/bin/noexec.sh")]))
    w = [l for l in hook_lines(ne) if "可執行" in l]
    check("FR4a", len(w) == 1 and ne.d + "/managed.json" in w[0], "沒有執行權限 → 警告指出原因類別：%s" % w)
    c.run("-p", "go")
    put(c.d + "/managed.json", hooks(Stop=[cmd(ROOT + "/bin/real.sh")]))
    c.run("-p", "go")
    check("AC5a", not hook_lines(c), "修正 managed 後重新啟動 → 警告消失（修正前有，見 AC1a）")


def mixed():
    bad = {"type": "command", "command": ["SENTINEL-127A"]}
    c = case("mix", managed=hooks(UserPromptSubmit=[mark("mix"), bad]))
    w = hook_lines(c)
    check("AC3a", c.rc == 0 and marks(c) == 1, "同一群組一好一壞：好的 hook 有執行（次數 %d），rc=%s" % (marks(c), c.rc))
    check("AC3b", len(w) == 1 and "managed settings" in w[0] and c.d + "/managed.json" in w[0] and "hooks.UserPromptSubmit.0.hooks.1.command" in w[0] and "必須是字串" in w[0], "壞的 hook 恰一行警告，含 managed、路徑、位置、原因：%s" % w)
    check("AC4b", "SENTINEL-127A" not in c.err, "警告不含壞 hook 的內容")
    put(c.d + "/managed.json", hooks(UserPromptSubmit=[mark("mix"), mark("mix", "y")]))
    c.run("-p", "go")
    check("AC5b", not hook_lines(c) and marks(c, "y") == 1, "修正後重新啟動：警告消失、修好的 hook 有執行")


def kinds():
    m = {"hooks": {
        "UserPromptSubmit": [{"hooks": [mark("kinds"), {"type": "command"}, cmd("   "), "SENTINEL-127S",
                                        {"type": "command", "command": "true", "timeout": "SENTINEL-127T"}]},
                             "SENTINEL-127G", {"hooks": "SENTINEL-127H"}, {"hooks": [mark("kinds", "y")]}],
        "Stop": "SENTINEL-127E"}}
    c = case("kinds", managed=m)
    w = [l for l in hook_lines(c) if "timeout" not in l]
    print("INFO 疑點 timeout 型別錯（hook 仍載入、改用預設值）的警告：%s" % [l for l in hook_lines(c) if "timeout" in l], flush=True)
    want = ["hooks.UserPromptSubmit.0.hooks.1.command", "hooks.UserPromptSubmit.0.hooks.2.command", "hooks.UserPromptSubmit.0.hooks.3",
            "hooks.UserPromptSubmit.1", "hooks.UserPromptSubmit.2", "hooks.Stop"]
    miss = [x for x in want if len([l for l in w if re.search(re.escape(x) + r"(?![.\d])", l)]) != 1]
    check("FR1a", not miss and len(w) == len(want), "缺 command、空白、非物件、群組非物件、hooks 非陣列、事件值非陣列：每個錯誤各一行（共 %d 行，缺 %s）" % (len(w), miss))
    check("FR4b", w and all(c.d + "/managed.json" in l and "managed settings" in l for l in w), "每行都含 managed 檔路徑與 managed 字樣")
    check("FR6a", c.rc == 0 and marks(c) == 1 and marks(c, "y") == 1, "其餘群組與 hook 照常執行（%d、%d），不中止啟動 rc=%s" % (marks(c), marks(c, "y"), c.rc))
    check("AC4c", "SENTINEL-127" not in c.err, "所有警告都不含設定值")
    pre = {l.split("warning")[0] if "warning" in l else l[:12] for l in w}
    print("INFO NFR2 各行開頭：%s" % sorted({l[:40] for l in w}), flush=True)
    check("NFR2", w and len({re.match(r"^\s*(\S+)", l)[1] for l in w}) == 1, "各行警告有相同的固定前綴")


def env_values():
    c = case("envv", env={"QA_SECRET_127": "SENTINEL-ENV-127"}, managed=hooks(Stop=[cmd("/no/such/$QA_SECRET_127"), {"type": "command", "command": 5}, cmd("/no/such/prog-x SENTINEL-ARG2 $QA_SECRET_127")]))
    w = hook_lines(c)
    check("AC4d", w and not any("SENTINEL-ENV-127" in l or "SENTINEL-ARG2" in l for l in w), "載入警告不含環境變數值與參數（%d 行）" % len(w))
    print("INFO 疑點 執行期失敗訊息含展開後的環境變數值：%s" % any("SENTINEL-ENV-127" in l for l in lines(c, "Stop hook failed")), flush=True)


def once():
    m = hooks(UserPromptSubmit=[{"type": "command", "command": 5}])
    c = start_case = Case("once", managed=m)
    start(c)
    for i, t in enumerate(("QA-ONE", "QA-TWO")):
        c.key(t)
        c.wait(r"(?s)(?:STUB-DONE.*?){%d}" % (i + 1), 20)
        time.sleep(0.5)
    s = c.screen()
    n = s.count("hooks.UserPromptSubmit.0.hooks.0.command")
    check("AC1d", n >= 1 and "managed settings" in s, "互動模式畫面顯示警告（含 managed settings）：出現 %d 次" % n)
    check("FR7a", n == 1 and len(c.reqs) == 2, "兩個回合只警告一次（次數 %d，回合 %d）" % (n, len(c.reqs)))
    c2 = Case("once-miss", managed=hooks(Stop=[cmd("/no/such/SENTINEL-127 ARG-127")]))
    start(c2)
    c2.key("QA-ONE")
    c2.wait("STUB-DONE", 20)
    time.sleep(1)
    s = c2.screen()
    n = len(re.findall("找不到執行檔，這個 hook", s))
    check("AC1e", n == 1, "互動模式畫面顯示不存在腳本的警告一次（%d）" % n)
    c3 = Case("once-ctl", managed=hooks(Stop=[cmd("true")]))
    start(c3)
    check("AC1f", "hooks." not in c3.screen(), "對照：正確的 managed hook → 畫面沒有警告")
    c4 = Case("once-again", managed=m)
    start(c4)
    check("FR7b", c4.screen().count("hooks.UserPromptSubmit.0.hooks.0.command") == 1, "再次啟動重新評估並再次警告")


def layers():
    bad = hooks(UserPromptSubmit=[{"type": "command", "command": 5}])
    for tag, kw, rel in (("lu", {"user": bad}, "home/.ommd/settings.json"), ("lp", {"project": bad}, "proj/.claude/settings.json"),
                         ("ll", {"local": bad}, "proj/.claude/settings.local.json")):
        c = case(tag, **kw)
        w = hook_lines(c)
        shown = [x.replace(ROOT, "<R>") for x in w]
        check("AC6-" + tag, len(w) == 1 and rel.split("/", 1)[1] in w[0] and "managed" not in w[0], "%s 層：警告指出該層的檔案、不標成 managed：%s" % (tag, shown))
        check("DOC1-" + tag, len(w) == 1 and c.d + "/" + rel in w[0], "%s 層：訊息含設定檔完整路徑（usage.md）：%s" % (tag, shown))


def guard():
    def run(tag, event):
        m = {"permissions": {"allow": ["Bash(touch *)"]}, "hooks": {event: [{"hooks": [{"type": "command", "command": 5}]}]}}
        c = Case(tag, managed=m)
        ANSWER[tag] = script([("bash", {"command": "touch %s/made" % c.proj, "description": "t"})])
        c.run("-p", "go")
        print("INFO %s rc=%s made=%s err=%s" % (tag, c.rc, os.path.exists(c.proj + "/made"), one(c.err.replace(ROOT, "<R>"), 600)), flush=True)
        return c
    a, b = run("pg", "PreToolUse"), run("pgc", "Stop")
    check("G1", a.results and not os.path.exists(a.proj + "/made") and "fail-closed" in a.err, "PreToolUse hook 無法載入 → 同檔 permissions 不套用（命令未執行）並標示 fail-closed")
    check("G2", os.path.exists(b.proj + "/made"), "對照：同樣的錯放在 Stop → permissions 照常套用（命令有執行）")


def missing_guard():
    def run(tag, extra):
        h = dict(cmd("/no/such/guard-127"), **extra)
        c = Case(tag, managed={"permissions": {"allow": ["Bash(touch *)"]}, "hooks": {"PreToolUse": [{"matcher": "Bash", "hooks": [h]}]}})
        ANSWER[tag] = script([("bash", {"command": "touch %s/made" % c.proj, "description": "t"})])
        c.run("-p", "go")
        return c
    a, b = run("mg", {}), run("mgb", {"onFailure": "block"})
    check("M1", os.path.exists(a.proj + "/made") and lines(a, "找不到執行檔"), "找不到執行檔：啟動警告，hook 仍載入、預設放行（permissions 照常）")
    check("M2", not os.path.exists(b.proj + "/made") and lines(b, "找不到執行檔"), "onFailure=block 時執行期阻擋（證明 hook 有載入）")


def brokenjson():
    c = case("json", managed="{ SENTINEL-127J")
    w = [l for l in c.err.splitlines() if c.d + "/managed.json" in l]
    check("FR4c", c.rc == 0 and w and "SENTINEL-127J" not in c.err, "managed 檔 JSON 損毀：不中止啟動、警告含路徑、不含內容：%s" % [x.replace(ROOT, "<R>") for x in w][:3])


def order():
    c = case("dedupe", managed=hooks(UserPromptSubmit=[mark("dedupe"), {"type": "command", "command": 5}, mark("dedupe")]),
             user=hooks(UserPromptSubmit=[mark("dedupe")]))
    check("NFR3a", marks(c) == 1, "中間夾壞 hook 時，內容相同的 hook 仍只執行一次（%d 次）" % marks(c))


def timing():
    def med(tag, m):
        c = Case(tag, managed=m)
        ts = []
        for _ in range(9):
            t = time.time()
            c.run("-p", "go")
            ts.append(time.time() - t)
        return sorted(ts)[4]
    a = med("t-bad", hooks(Stop=[cmd("true"), cmd("/no/such/x"), {"type": "command", "command": 5}]))
    b = med("t-ok", hooks(Stop=[cmd("true")]))
    check("NFR1", a - b < 0.1, "有警告與無警告的 -p 時間中位數差 %.0f ms（上限 100 ms）" % ((a - b) * 1000))


def others():
    for tag, command in (("rel", "./no-such-127.sh"), ("interp", "bash /no/such/script-127.sh")):
        c = case("o-" + tag, managed=hooks(Stop=[cmd(command)]))
        print("INFO 疑點 %r 啟動時的 hook 警告行數：%d" % (command, len(hook_lines(c))), flush=True)


par([missing, mixed, kinds, env_values, once, layers, guard, missing_guard, brokenjson, order, others], 4)
timing()
finish()
PY
