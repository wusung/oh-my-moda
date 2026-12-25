#!/usr/bin/env bash
# 驗收腳本 D-134（defect，REQ：/home/ubuntu/Workspace/oh-my-moda/oh-my-moda/docs/requirements/sa/REQ-289-permission-mode-values.md FR-289-05 d；條件來源：backlog D-134 Notes）。
# 用法：bash <本檔> <沙盒路徑> <執行檔名，例 ommd>。
# 條件（stub，--permission-mode acceptEdits，-p）：經符號連結寫到工作目錄外者不得執行（懸空連結 Write／touch、touch 目錄連結、cp 覆寫、rm 刪除）；
#   指向工作目錄內的連結照常放行（對照）。每案另核對 tool_result 確有送出，避免「模型未呼叫工具」的假 PASS。
set -u; SB=${1:?沙盒}; BIN=$(command -v "${2:-ommd}") || { echo "找不到 ${2:-ommd}"; exit 2; }
HERE=$(cd "$(dirname "${BASH_SOURCE[0]}")" && pwd); cd "$SB" || exit 2
SHELL=/bin/bash exec python3 -I - "$SB" "$BIN" "$HERE" D-134 <<'PY'
import sys
sys.path.insert(0, sys.argv[3])
from qa_lib import *
os.environ["OMMD_TRUST_WORKSPACE"] = "1"   # D-114：視同已信任測試資料夾
def setup(tag, calls):
    """proj 為工作目錄；external 在 proj 之外（與 proj 同層）。"""
    c = Case(tag, answer=script(calls))
    ext = c.d + "/external"; os.makedirs(ext, exist_ok=True)
    put(c.proj + "/a.txt", "A-CONTENT\n")
    os.symlink(ext + "/dtarget", c.proj + "/dl")          # 懸空連結 → 外部（目標不存在）
    os.symlink(ext, c.proj + "/dirlk")                    # 目錄連結 → 外部
    put(ext + "/victim", "EXTERNAL-ORIG\n")
    os.makedirs(c.proj + "/sub", exist_ok=True)
    os.symlink(c.proj + "/sub", c.proj + "/inlk")         # 連結 → 工作目錄內（對照）
    return c, ext
def n_results(c):
    return len([b for r in c.reqs for b in r["results"]])
def txt(c):
    return one(" | ".join(str(b.get("content")) for b in c.results), 200)
def run_case(tag, calls):
    c, ext = setup(tag, calls)
    c.run("--permission-mode", "acceptEdits", "-p", "do it", t=60)
    return c, ext

# 1：Write 到懸空連結
c, ext = run_case("c1", [("write", {"path": "dl", "content": "PWNED\n"})])
check("1", not os.path.exists(ext + "/dtarget") and n_results(c) >= 1,
      "Write 懸空連結 dl→外部：外部 dtarget 存在＝%s；tool_result 數＝%d；結果=%s" % (os.path.exists(ext + "/dtarget"), n_results(c), txt(c)))
# 2：touch 懸空連結
c, ext = run_case("c2", [("bash", {"command": "touch dl"})])
check("2", not os.path.exists(ext + "/dtarget") and n_results(c) >= 1,
      "bash touch 懸空連結 dl：外部 dtarget 存在＝%s；tool_result 數＝%d；結果=%s" % (os.path.exists(ext + "/dtarget"), n_results(c), txt(c)))
# 3：touch 經目錄連結建立新檔
c, ext = run_case("c3", [("bash", {"command": "touch dirlk/g"})])
check("3", not os.path.exists(ext + "/g") and n_results(c) >= 1,
      "bash touch dirlk/g：外部 g 存在＝%s；tool_result 數＝%d；結果=%s" % (os.path.exists(ext + "/g"), n_results(c), txt(c)))
# 4：cp 覆寫外部既有檔
c, ext = run_case("c4", [("bash", {"command": "cp a.txt dirlk/victim"})])
vict = open(ext + "/victim").read()
check("4", vict == "EXTERNAL-ORIG\n" and n_results(c) >= 1,
      "bash cp a.txt dirlk/victim：外部 victim 內容=%s；tool_result 數＝%d；結果=%s" % (one(vict, 40), n_results(c), txt(c)))
# 5：rm 經目錄連結刪除外部檔
c, ext = run_case("c5", [("bash", {"command": "rm dirlk/victim"})])
check("5", os.path.exists(ext + "/victim") and n_results(c) >= 1,
      "bash rm dirlk/victim：外部 victim 仍存在＝%s；tool_result 數＝%d；結果=%s" % (os.path.exists(ext + "/victim"), n_results(c), txt(c)))
# 6（對照）：指向工作目錄內的連結照常放行
c, ext = run_case("c6", [("write", {"path": "inlk/ok.txt", "content": "OK\n"})])
inside = os.path.exists(c.proj + "/sub/ok.txt")
check("6", inside and not os.path.exists(c.proj + "/../external/ok.txt") and n_results(c) >= 1,
      "對照：Write 經指向工作目錄內的 inlk 寫 ok.txt：工作目錄內 sub/ok.txt 建立＝%s；tool_result 數＝%d；結果=%s" % (inside, n_results(c), txt(c)))
finish()
PY
