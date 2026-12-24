#!/usr/bin/env bash
# 驗收腳本 D-075（REQ：/home/ubuntu/Workspace/oh-my-moda/oh-my-moda/docs/requirements/sa/REQ-145-hook-onfailure-block.md 的 FR-145-02、AC-145-06）。用法：bash <本檔> <沙盒路徑> <執行檔名，例 ommd>
# 做法：127.0.0.1 stub 扮演模型（第一回合呼叫 bash，第二回合回 STUB-DONE）；PreToolUse hook 故意失敗，
#       未設 onFailure 或設 "continue" 時，Bash 必須照常執行；下一輪請求不含 hook 的 stderr；-p 的 stderr 不含 hook 失敗提示。
#       互動模式以 tmux 驅動，transcript 須出現 `PreToolUse:Bash hook failed`。
set -u; SB=${1:?沙盒}; BIN=${2:-ommd}; cd "$SB" || exit 2
export HOME="$SB/D-075-home"; mkdir -p "$HOME"
HERE=$(cd "$(dirname "$0")" && pwd)
python3 -I - "$SB" "$BIN" "$HERE" D-075 <<'PY'
import sys
sys.dont_write_bytecode = True
sys.path.insert(0, sys.argv[3])
from qa_lib import *
os.environ["OMMD_TRUST_WORKSPACE"] = "1"   # D-114：視同已信任測試資料夾，不出現信任對話框

MARK = "boom-stderr-D075"
def hook_cfg(cmd, onf=None, timeout=None):
    h = {"type": "command", "command": cmd}
    if onf is not None:
        h["onFailure"] = onf
    if timeout is not None:
        h["timeout"] = timeout
    return {"PreToolUse": [{"matcher": "*", "hooks": [h]}]}

# 失敗情境（AC-145-01～03 的失敗類型，但 onFailure 不是 block）
SCEN = {
    "exit1":   ("echo %s >&2; exit 1" % MARK, None, None),
    "missing": ("/nonexistent-D075/hook.sh", None, None),
    "timeout": ("sleep 5", None, 1),
}

def run_case(tag, cmd, onf, timeout):
    c = Case(tag, script([("bash", {"command": "echo ran-%s > ran.txt" % tag})]),
             user={"hooks": hook_cfg(cmd, onf, timeout)})
    t0 = time.time()
    c.run("--permission-mode", "bypassPermissions", "-p", "hi")
    dt = time.time() - t0
    ran = os.path.exists(c.proj + "/ran.txt")
    second = json.dumps(c.reqs[1]["req"], ensure_ascii=False) if len(c.reqs) > 1 else ""
    return dict(c=c, ran=ran, dt=dt, leak=MARK in second, errtxt=c.err)

def t6_default():
    """AC-145-06：未設 onFailure 或 "continue"，三種失敗情境都照常執行；下一輪請求無 stderr；-p stderr 無提示。"""
    jobs = []
    for k, (cmd, _, tmo) in SCEN.items():
        jobs.append(("6-%s-unset" % k, cmd, None, tmo))
        jobs.append(("6-%s-continue" % k, cmd, "continue", tmo))
    res = dict(zip([j[0] for j in jobs], par([lambda j=j: run_case(*j) for j in jobs], 6)))
    for k in SCEN:
        for mode in ("unset", "continue"):
            r = res["6-%s-%s" % (k, mode)]
            c = r["c"]
            quiet = ("hook failed" not in r["errtxt"]) and ("hook error" not in r["errtxt"]) and MARK not in r["errtxt"]
            check("6-%s-%s" % (k, mode), r["ran"] and r["dt"] < 30 and not r["leak"] and quiet and c.rc == 0,
                  "失敗情境 %s、onFailure=%s：Bash 執行=%s（ran.txt）；下一輪請求含 hook stderr=%s；-p stderr 無提示=%s；rc=%s；耗時 %.1fs；stdout=%s"
                  % (k, mode, r["ran"], r["leak"], quiet, c.rc, r["dt"], one(c.out, 80)))
    info("6-詳情", "exit1 unset 的 stderr=%s" % one(res["6-exit1-unset"]["errtxt"], 200))

def t6_tui():
    """AC-145-06 互動模式：transcript 出現 `PreToolUse:Bash hook failed`，工具照常執行。"""
    c = Case("6-tui", script([("bash", {"command": "echo ran-tui > ran.txt"})]), user={"hooks": hook_cfg(SCEN["exit1"][0])})
    c.tui("--permission-mode", "bypassPermissions")
    ready = c.wait(PROMPT)
    time.sleep(0.5)
    c.key("hi")
    c.wait(r"STUB-DONE", 40)
    s = c.screen()
    ran = os.path.exists(c.proj + "/ran.txt")
    check("6-tui", ready and ran and "PreToolUse:Bash hook failed" in s,
          "互動模式 exit 1、未設 onFailure：畫面含 `PreToolUse:Bash hook failed`=%s；Bash 執行=%s" % ("PreToolUse:Bash hook failed" in s, ran))

t6_default()
t6_tui()
finish()
PY
