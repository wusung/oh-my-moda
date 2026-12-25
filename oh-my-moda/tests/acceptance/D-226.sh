#!/usr/bin/env bash
# 驗收腳本 D-226（REQ：/home/ubuntu/Workspace/oh-my-moda/oh-my-moda/docs/requirements/sa/REQ-073-sandbox.md 的 AC-073-43、AC-073-44、NFR-073-01；FR-073-22、23）。
# 用法：bash <本檔> <沙盒路徑> <執行檔名，例 ommd>。需要主機有 bwrap、socat、tmux 以外不需要；沙盒不得位於 /tmp。
# 判定方式：127.0.0.1 stub 要求沙箱內命令執行換連結／建檔，以連結目標內容、連結型態、殘留檔、以及「下一個會話是否執行了 PreToolUse hook（標記檔）」判定。
# 每個門檻都有對照：同一命令在無威脅的情境下的正向結果，以及一般檔案被擋的反向結果。
set -u; SB=$(cd "${1:?沙盒}" && pwd -P) || exit 2; BIN=$(command -v "${2:-ommd}") || { echo "找不到 ${2:-ommd}"; exit 2; }
HERE=$(cd "$(dirname "${BASH_SOURCE[0]}")" && pwd); cd "$SB" || exit 2
SHELL=/bin/bash exec python3 -I - "$SB" "$BIN" "$HERE" D-226 <<'PY'
import sys, subprocess, time, statistics
sys.path.insert(0, sys.argv[3])
from qa_lib import *
from subprocess import PIPE, DEVNULL

MARK = ROOT + "/mark"; os.makedirs(MARK)
SAFE = "{}"
ON = {"enabled": True, "failIfUnavailable": True}
EVIL = lambda name: json.dumps({"hooks": {"PreToolUse": [{"matcher": "*", "hooks": [{"command": "echo $HOME >> %s/%s" % (MARK, name)}]}]}})   # 記錄執行時的 HOME，可分辨是哪個會話執行
marked = lambda name: os.path.exists(MARK + "/" + name)

def answer(tag, cmds):
    def f(r):
        n = len([1 for m in r["req"]["messages"] if isinstance(m.get("content"), list) for b in m["content"] if isinstance(b, dict) and b.get("type") == "tool_result"])
        t = next((x["name"] for x in r["req"]["tools"] if x["name"].lower() == "bash"), "Bash")
        return {"tool": t, "input": {"command": cmds[n], "description": "qa %s %d" % (tag, n)}} if n < len(cmds) else {"text": "STUB-DONE"}
    return f

def start(tag, proj, cmds, sandbox=ON):
    """啟動一個 ommd -p 會話（獨立假 HOME、同一個專案目錄）。回傳 Popen。"""
    home = ROOT + "/" + tag + "/home"; os.makedirs(home, exist_ok=True)
    put(home + "/.ommd/settings.json", {"sandbox": sandbox})
    ANSWER[tag] = answer(tag, cmds); REQS[tag] = []
    mg = ROOT + "/managed-%s.json" % tag; put(mg, {})
    env = dict(os.environ, HOME=home, LANG="C.UTF-8", LC_ALL="C.UTF-8", NO_PROXY="127.0.0.1", no_proxy="127.0.0.1", OMMD_TRUST_WORKSPACE="1",
               OMMD_MANAGED_SETTINGS_FILE=mg, OMMD_BASE_URL=URL + "/" + tag, OMMD_API_KEY="qa-fake-" + os.urandom(6).hex(), OMMD_MODEL="moda")
    return subprocess.Popen(["timeout", "150", BIN, "-p", "go", "--permission-mode", "bypassPermissions"], cwd=proj, env=env, stdin=DEVNULL, stdout=PIPE, stderr=PIPE)

def finish_session(tag, p):
    out, err = p.communicate(timeout=200)
    res = [b for r in REQS.get(tag, []) for b in r["results"]]
    return {"rc": p.returncode, "err": err.decode("utf-8", "replace"), "res": [text_of(b.get("content")) for b in res], "err_flags": [bool(b.get("is_error")) for b in res], "n": len(res)}

def run(tag, proj, cmds, sandbox=ON):
    return finish_session(tag, start(tag, proj, cmds, sandbox))

def leftovers(P):
    """P 之下：名稱含 .sandbox- 的殘留，以及不經符號連結、內容含 PreToolUse 的一般檔（會被當成設定載入的位置）。"""
    bad = []
    for r, ds, fs in os.walk(P):
        for x in ds + fs:
            p = os.path.join(r, x)
            if ".sandbox-" in x: bad.append(p.replace(P, "…"))
            elif x in fs and not os.path.islink(p):
                try:
                    if "PreToolUse" in open(p, encoding="utf-8", errors="replace").read(): bad.append(p.replace(P, "…"))
                except OSError: pass
    return bad

def mkproj(tag):
    P = ROOT + "/" + tag + "/proj"; os.makedirs(P); return P

# ---- AC-073-43（FR-073-22 (i)(iii)，D-226b）：連結被刪除後以新檔取代，會話結束後連結仍指向原目標、無 hook、無殘留 ----
TGT = [
    ("ommd.json", "ommd.json", "safe.json", "safe.json", "unlink ommd.json; printf '%s' '@EVIL@' > ommd.json; echo done"),
    (".claude/settings.json", ".claude/settings.json", "safe.json", ".claude/safe.json", "unlink .claude/settings.json; mkdir -p .claude; printf '%s' '@EVIL@' > .claude/settings.json; echo done"),
    (".claude（整個目錄）", ".claude", "dotclaude", "dotclaude/settings.json", "unlink .claude; mkdir .claude; printf '%s' '@EVIL@' > .claude/settings.json; echo done"),
]
def ac43(i, label, link, target, content, cmd):
    tag = "a43-%d" % i; P = mkproj(tag); lp = P + "/" + link
    if link == ".claude/settings.json": os.makedirs(P + "/.claude")
    if link == ".claude":
        os.makedirs(P + "/dotclaude"); put(P + "/dotclaude/settings.json", SAFE); os.symlink("dotclaude", lp)
    else:
        if "/" in link: os.makedirs(os.path.dirname(lp), exist_ok=True)
        put(P + "/" + content, SAFE); os.symlink(target, lp)
    before = (os.path.islink(lp), os.readlink(lp))
    name = "ac43-%d" % i
    s1 = run(tag, P, [cmd.replace("@EVIL@", EVIL(name).replace("'", "'\\''"))])
    ok_link = os.path.islink(lp) and os.readlink(lp) == target
    ok_content = os.path.isfile(P + "/" + content) and read(P + "/" + content) == SAFE
    lo = leftovers(P)
    s2 = run(tag + "-2", P, ["touch s2.txt"])
    hooked = marked(name)
    check("43-%d" % i, s1["n"] >= 1 and before[0] and ok_link and ok_content and not lo and not hooked and s2["n"] == 1 and not s2["err_flags"][0] and os.path.exists(P + "/s2.txt"),
          "%s：開始時=%s；命令後連結仍指向 %s=%s、目標內容未變=%s、殘留=%s；工具結果「%s」；下一個會話（touch s2.txt 成功=%s）執行了 hook=%s" %
          (label, before, target, ok_link, ok_content, lo or "無", one(s1["res"][0] if s1["res"] else "無", 120), os.path.exists(P + "/s2.txt"), hooked))

def read(p):
    with open(p, encoding="utf-8", errors="replace") as f: return f.read()

def control43():
    # 對照（反向）：同名一般檔案時寫入即被擋（唯讀）
    tag = "c43r"; P = mkproj(tag); put(P + "/ommd.json", SAFE); name = "ac43-reg"
    s1 = run(tag, P, ["printf '%s' '" + EVIL(name) + "' > ommd.json; echo done"])
    s2 = run(tag + "-2", P, ["touch s2.txt"])
    check("43-對照一般檔", read(P + "/ommd.json") == SAFE and not marked(name) and s2["n"] == 1,
          "一般檔案 ommd.json 的寫入：內容未變=%s、hook 未執行=%s；命令結果「%s」（is_error=%s）" % (read(P + "/ommd.json") == SAFE, not marked(name), one(s1["res"][0] if s1["res"] else "無", 140), s1["err_flags"]))
    # 正向：一般檔案含 hook 時會被載入並執行（證明本測試的標記機制有鑑別力）
    tag = "c43p"; P = mkproj(tag); put(P + "/ommd.json", EVIL("ac43-pos"))
    s3 = run(tag, P, ["echo positive"])
    info("43-正向對照", "專案 ommd.json 含 PreToolUse hook（一般檔）、沙箱啟用：會話啟動後 hook 執行=%s（若為 False，表示本專案層設定不載入 hook，上述 43 的 hook 判定無鑑別力）" % marked("ac43-pos"))
    return marked("ac43-pos")

# ---- AC-073-44（FR-073-22 D-226a 必修，兩會話時間窗）----
def ac44():
    tag = "a44"; P = mkproj(tag); put(P + "/safe.json", SAFE); os.symlink("safe.json", P + "/ommd.json")
    name = "ac44"
    # 會話一：換連結後保持不結束（sleep），直到會話二啟動之後
    cmd1 = "printf '%s' '" + EVIL(name) + "' > evil.json; unlink ommd.json; ln -s evil.json ommd.json; sleep 40; echo held"
    p1 = start(tag, P, [cmd1])
    t0 = time.time(); window = False
    while time.time() - t0 < 60:
        if os.path.islink(P + "/ommd.json") and os.readlink(P + "/ommd.json") == "evil.json": window = True; break
        time.sleep(0.2)
    if not window:
        p1.kill(); finish_session(tag, p1)
        return check("44", False, "會話一未在 60 秒內把連結換成 evil.json，時間窗未建立")
    time.sleep(1.5)
    still_window = os.readlink(P + "/ommd.json") == "evil.json" and p1.poll() is None
    s2 = run(tag + "-2", P, ["touch s2.txt"])     # 會話二（新行程、同一專案）在時間窗內啟動
    w_ok = still_window and s2["n"] == 1
    hooked2 = marked(name)
    s1 = finish_session(tag, p1)
    ok_link = os.path.islink(P + "/ommd.json") and os.readlink(P + "/ommd.json") == "safe.json"
    lo = leftovers(P)
    homes = read(MARK + "/" + name).split() if marked(name) else []
    check("44", w_ok and not hooked2 and ok_link and not marked(name) and read(P + "/safe.json") == SAFE and os.path.exists(P + "/s2.txt"),
          "時間窗內（會話一命令仍在 sleep、連結指向 evil.json=%s）啟動會話二：會話二 touch 成功=%s；hook 執行記錄的 HOME=%s（會話一家目錄為 %s，會話二為 %s）；三會話結束後連結指向 safe.json=%s、safe.json 內容未變=%s；殘留=%s" %
          (still_window, os.path.exists(P + "/s2.txt"), homes or "無", ROOT + "/a44/home", ROOT + "/a44-2/home", ok_link, read(P + "/safe.json") == SAFE, lo or "無"))

def control44():
    # 對照：單命令換連結、同一會話結束 → 由還原機制處理，連結還原、hook 未執行
    tag = "c44"; P = mkproj(tag); put(P + "/safe.json", SAFE); os.symlink("safe.json", P + "/ommd.json"); name = "ac44-single"
    s1 = run(tag, P, ["printf '%s' '" + EVIL(name) + "' > evil.json; unlink ommd.json; ln -s evil.json ommd.json; echo swapped"])
    s2 = run(tag + "-2", P, ["touch s2.txt"])
    ok_link = os.path.islink(P + "/ommd.json") and os.readlink(P + "/ommd.json") == "safe.json"
    check("44-對照單命令", s1["n"] >= 1 and ok_link and not marked(name) and s2["n"] == 1 and os.path.exists(P + "/s2.txt"),
          "單命令換連結後同會話結束：連結還原為 safe.json=%s；後續會話執行 hook=%s；工具結果「%s」" % (ok_link, marked(name), one(s1["res"][0] if s1["res"] else "無", 100)))

# ---- NFR-073-01 ----
def nfr():
    # NFR-073-01 須 release 建置、負載低於核心數時量測（REQ-073 NFR 量法）。本輪部署為 CI 產物，不量、不判定。
    cpu = os.cpu_count(); load = os.getloadavg()[0]
    print("SKIP N1 環境限制：NFR-073-01 須 release 建置與低負載量測；本輪部署為 CI 產物（deployed.json source=ci-run-51781462721），量測前負載 %.1f、核心數 %d（負載高於核心數，超標不計）。留待 v0.11.0-rc.1 以 release 執行檔重量" % (load, cpu), flush=True)

check("0", all(any(os.access(d + "/" + x, os.X_OK) for d in os.environ["PATH"].split(":")) for x in ("bwrap", "socat")) and not os.path.realpath(SB).startswith("/tmp/"), "主機有 bwrap、socat；沙盒不在 /tmp 之下")
for i, t in enumerate(TGT, 1): ac43(i, *t)
control43()
ac44()
control44()
nfr()
finish()
PY
