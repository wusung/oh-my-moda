#!/usr/bin/env bash
# 驗收腳本 SA-311（REQ：/home/ubuntu/Workspace/oh-my-moda/oh-my-moda/docs/requirements/sa/REQ-145-hook-onfailure-block.md 的 FR-145-01、03～08、AC-145-01～05、07～09）。用法：bash <本檔> <沙盒路徑> <執行檔名，例 ommd>
# 做法：127.0.0.1 stub 扮演模型（第一回合呼叫 bash，第二回合回 STUB-DONE），以 -p 實測已部署執行檔。
#       判定依客觀證據：Bash 是否執行（marker 檔）、tool_result 的 is_error 與第一行格式、stderr 警告、hook 是否執行。
#       AC-145-10 為出版單與 changelog 流程條件，非黑箱，以 SKIP 記錄並附原始碼證據指令。
set -u; SB=${1:?沙盒}; BIN=${2:-ommd}; cd "$SB" || exit 2
export HOME="$SB/SA-311-home"; mkdir -p "$HOME"
HERE=$(cd "$(dirname "$0")" && pwd)
python3 -I - "$SB" "$BIN" "$HERE" SA-311 <<'PY'
import sys
sys.dont_write_bytecode = True
sys.path.insert(0, sys.argv[3])
from qa_lib import *
os.environ["OMMD_TRUST_WORKSPACE"] = "1"   # D-114：視同已信任測試資料夾，不出現信任對話框

def hcfg(event, cmd, onf=None, timeout=None, on_group=False):
    h = {"type": "command", "command": cmd}
    if timeout is not None:
        h["timeout"] = timeout
    if onf is not None:
        if on_group:
            pass
        else:
            h["onFailure"] = onf
    grp = {"matcher": "*", "hooks": [h]}
    if on_group and onf is not None:
        grp["onFailure"] = onf          # AC-145-07：寫在 matcher 群組層，應被忽略
    return {event: [grp]}

def bash_case(tag, cmd, onf=None, timeout=None, on_group=False, extra=None, mode="bypassPermissions"):
    user = {"hooks": hcfg("PreToolUse", cmd, onf, timeout, on_group)}
    if extra:
        user.update(extra)
    c = Case(tag, script([("bash", {"command": "echo ran > ran.txt"})]), user=user)
    c.run("--permission-mode", mode, "-p", "hi")
    res = c.results
    return c, os.path.exists(c.proj + "/ran.txt"), res

def first_lines(res, n=2):
    if not res:
        return []
    return text_of(res[0].get("content")).split("\n")[:n]

MARK_ERR = "boom-SA311"
CMD1 = "echo %s >&2; exit 1" % MARK_ERR

# AC-145-01：exit 1 + block → 不執行；is_error；第一行格式；第二行是 stderr；rc 0
c, ran, res = bash_case("1", CMD1, "block")
fl = first_lines(res)
want1 = 'PreToolUse:Bash hook error: [%s]: failed; blocking because onFailure is "block"' % CMD1
check("AC-145-01", (not ran) and res and res[0].get("is_error") and fl[:1] == [want1] and len(fl) > 1 and MARK_ERR in fl[1] and c.rc == 0,
      "exit 1＋block：Bash 執行=%s；is_error=%s；第一行=%s；第二行=%s；rc=%s" % (ran, res[0].get("is_error") if res else None, one(fl[0] if fl else "", 200), one(fl[1] if len(fl) > 1 else "", 120), c.rc))

# AC-145-02：超時 + block → 不執行；第一行含 timed out
c, ran, res = bash_case("2", "sleep 5", "block", timeout=1)
fl = first_lines(res)
check("AC-145-02", (not ran) and res and res[0].get("is_error") and bool(fl) and 'timed out; blocking because onFailure is "block"' in fl[0] and c.rc == 0,
      "超時 1 秒＋block：Bash 執行=%s；第一行=%s；rc=%s" % (ran, one(fl[0] if fl else "", 200), c.rc))

# AC-145-03：指令不存在 + block → 不執行；細節含 not found
c, ran, res = bash_case("3", "/nonexistent-SA311/hook.sh", "block")
fl = first_lines(res)
check("AC-145-03", (not ran) and res and res[0].get("is_error") and any("not found" in x for x in fl),
      "hook 指令不存在＋block：Bash 執行=%s；is_error=%s；細節含 not found=%s；內容=%s" % (ran, res[0].get("is_error") if res else None, any("not found" in x for x in fl), one(" | ".join(fl), 200)))

# AC-145-04：exit 0 + stdout 為不合 schema 的 JSON（permissionDecision maybe）＋block → 不執行；對照：stdout 為純文字 → 執行
bad = 'echo \'{"hookSpecificOutput":{"hookEventName":"PreToolUse","permissionDecision":"maybe"}}\''
c1, ran1, res1 = bash_case("4a", bad, "block")
c2, ran2, res2 = bash_case("4b", "echo '{not json'", "block")
check("AC-145-04", (not ran1) and ran2,
      "exit 0＋permissionDecision=maybe＋block：Bash 執行=%s（應為 False）；對照 stdout={not json：Bash 執行=%s（應為 True）" % (ran1, ran2))

# AC-145-05：exit 2 + continue → 不執行（exit 2 仍阻擋）
c, ran, res = bash_case("5", "echo exit2-SA311 >&2; exit 2", "continue")
check("AC-145-05", (not ran) and bool(res) and bool(res[0].get("is_error")),
      "exit 2＋continue：Bash 執行=%s（應為 False）；tool_result=%s" % (ran, one(text_of(res[0].get("content")) if res else "", 160)))

# AC-145-07：onFailure 寫在 matcher 群組層 → 忽略，hook 失敗照常執行
c, ran, res = bash_case("7", CMD1, "block", on_group=True)
check("AC-145-07", ran, "onFailure 只寫在 matcher 群組層＋exit 1：Bash 執行=%s（應為 True）" % ran)

# AC-145-08：onFailure 非法值 "fail" → 警告含 "continue"|"block"；hook 不執行；同檔 permissions.allow 不生效
# 對照：同檔改為合法 "block" 且 hook exit 0 → hook 執行；permissions.allow 生效（Bash 執行）。
hook_touch = "touch hook-ran-SA311"
bad_extra = {"permissions": {"allow": ["Bash(touch ran8*)"]}}
def allow_case(tag, onf):
    c = Case(tag, script([("bash", {"command": "touch ran8"})]),
             user={"hooks": hcfg("PreToolUse", hook_touch + "; exit 0", onf), "permissions": {"allow": ["Bash(touch ran8*)"]}})
    c.run("--permission-mode", "default", "-p", "hi")
    return c, os.path.exists(c.proj + "/ran8"), os.path.exists(c.proj + "/hook-ran-SA311")
c, ran, hook_ran = allow_case("8", "fail")
warn = ('"continue"' in c.err and '"block"' in c.err) or ('"continue"' in c.out and '"block"' in c.out)
ctl, ctl_ran, ctl_hook = allow_case("8c", "block")
check("AC-145-08", warn and (not hook_ran) and (not ran) and ctl_hook and ctl_ran,
      "onFailure=fail：stderr 警告含允許值=%s；hook 執行=%s（應為 False）；同檔 allow 規則下 touch 執行=%s（應為 False）；對照合法 block：hook 執行=%s、allow 下 touch 執行=%s（應為 True）；err=%s"
      % (warn, hook_ran, ran, ctl_hook, ctl_ran, one(c.err, 160)))

# AC-145-09：Stop hook exit 1 + block → 照常結束；只一次模型請求；stderr 有 warning: Stop hook failed
c = Case("9", script([]), user={"hooks": {"Stop": [{"matcher": "*", "hooks": [{"type": "command", "command": "exit 1", "onFailure": "block"}]}]}})
c.run("-p", "hi")
check("AC-145-09", c.rc == 0 and len(c.reqs) == 1 and "warning: Stop hook failed" in c.err,
      "Stop hook exit 1＋block：rc=%s；模型請求數=%s（應為 1）；stderr 含 warning: Stop hook failed=%s；stdout=%s" % (c.rc, len(c.reqs), "warning: Stop hook failed" in c.err, one(c.out, 80)))

# AC-145-10：出版單與 changelog 為流程條件，非黑箱
print("SKIP AC-145-10 流程條件，未黑箱：rc 出版單 task_in_tag 與 changelog「行為變更」條目；防護 hook 的 onFailure 設定由 lead 於出版單核對。原始碼證據：rg -n 'onFailure' crates/oh-my-moda-hooks/src/hook.rs")
finish()
PY
