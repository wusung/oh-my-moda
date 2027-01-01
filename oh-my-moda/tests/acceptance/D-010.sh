#!/usr/bin/env bash
# 驗收腳本 D-010（Bash 工具須經 shell 執行；驗收要點抄自 /home/ubuntu/Workspace/oh-my-moda/handoff/D-010-swe-1073.md）。
# 用法：bash <本檔> <沙盒路徑> [執行檔，預設 ommd]
# 127.0.0.1 stub（qa_lib.py）；所有檔案寫在各情境目錄內。要點 5 的自動核准提示旗標不執行（改用 bypassPermissions 驗要點 1～3）；要點 6 是 cargo test，不跑。
set -u; SB=${1:?沙盒}; BIN=${2:-ommd}; HERE=$(cd "$(dirname "${BASH_SOURCE[0]}")" && pwd)
exec python3 -I - "$SB" "$(command -v "$BIN")" "$HERE" D-010 <<'PY'
import sys; sys.path.insert(0, sys.argv[3]); from qa_lib import *

def run(tag, cmd, mode="bypassPermissions", args=()):
    c = Case(tag, None, env={"OMMD_TRUST_WORKSPACE": "1"})
    c.cmd = cmd.replace("{P}", c.proj)
    ANSWER[tag] = script([("bash", {"command": c.cmd})])
    c.run("--permission-mode", mode, *args, "-p", "go")
    r = c.results
    c.blocked = bool(r) and bool(r[0].get("is_error"))
    c.text = text_of(r[0].get("content")) if r else "(no tool_result)"
    try: c.json = json.loads(c.text)
    except ValueError: c.json = {}
    c.stdout = c.json.get("stdout", "")
    return c

# 要點 1
c = run("p1", "mkdir -p {P}/work && cd {P}/work && touch a.txt && echo OK | tee out.txt && cat out.txt")
w = c.proj + "/work"
check("1", not c.blocked and sorted(os.listdir(w) if os.path.isdir(w) else []) == ["a.txt", "out.txt"] and c.stdout == "OK\nOK\n" and sorted(os.listdir(c.proj)) == ["work"],
      "&&、管線、cd 後相對路徑一次完成：work 內容=%s 專案目錄=%s stdout=%r" % (sorted(os.listdir(w)) if os.path.isdir(w) else None, sorted(os.listdir(c.proj)), c.stdout))
# 原始重現：2>&1; 與 && 不得變成目錄名
c = run("p0", "mkdir -p {P}/work 2>&1; touch {P}/work/f && echo OK")
check("1-repro", os.path.isfile(c.proj + "/work/f") and sorted(os.listdir(c.proj)) == ["work"] and c.stdout == "OK\n",
      "backlog 重現命令：目標檔存在=%s 專案目錄=%s（無 &&、2>&1; 等雜目錄） stdout=%r" % (os.path.isfile(c.proj + "/work/f"), sorted(os.listdir(c.proj)), c.stdout))
# 要點 2
c = run("p2", 'mkdir -p "{P}/a b"')
check("2", os.path.isdir(c.proj + "/a b") and os.listdir(c.proj) == ["a b"], "引號參數：專案目錄=%s" % os.listdir(c.proj))
# 要點 3
c = run("p3", "echo $HOME | wc -c; echo $((1+1)); echo $(echo SUB)-`echo BT`")
want = "%d\n2\nSUB-BT\n" % (len(c.home) + 1)
check("3", c.stdout.replace(" ", "") == want, "變數、算術、命令替換：stdout=%r 預期=%r" % (c.stdout, want))
# 要點 4、7：預設模式 -p，含 shell 語法的寫入命令被擋，訊息含命令原文
c = run("p4", "touch d010_a && echo x > d010_b", mode="default")
left = os.listdir(c.proj)
in_msg = c.cmd in c.text + c.err
check("4-denied", c.blocked and left == [], "default -p：被擋=%s 專案目錄=%s" % (c.blocked, left))
check("4-original", in_msg, "拒絕訊息或 stderr 含命令原文=%s；tool_result=%s" % (in_msg, one(c.text, 200)))
info("7", "default -p 的 stderr：%s" % one(c.err, 300))
# 對照：同一命令在 bypassPermissions 兩個檔都建立
c = run("p4c", "touch d010_a && echo x > d010_b")
check("4-ctl", sorted(os.listdir(c.proj)) == ["d010_a", "d010_b"], "對照 bypassPermissions：專案目錄=%s" % sorted(os.listdir(c.proj)))
# 權限判定以原始命令字串為準：deny 規則命中複合命令的後段
c = Case("p4d", script([("bash", {"command": "touch d010_c; echo y"})]), env={"OMMD_TRUST_WORKSPACE": "1"}, user={"permissions": {"deny": ["Bash(touch *)"]}})
c.run("--permission-mode", "bypassPermissions", "-p", "go")
check("4-deny-rule", bool(c.results) and bool(c.results[0].get("is_error")) and os.listdir(c.proj) == [], "deny Bash(touch *)：複合命令被擋，專案目錄=%s" % os.listdir(c.proj))
print("SKIP 5 要點 5 指定的自動核准提示旗標本輪限制不執行；要點 1～3 以 bypassPermissions 驗")
print("SKIP 6 要點 6 為 cargo test，本輪限制不跑 cargo")
finish()
PY
