#!/usr/bin/env bash
# 驗收腳本 D-263（REQ：/home/ubuntu/Workspace/oh-my-moda/oh-my-moda/docs/requirements/sa/REQ-331-plugin-eval.md 的 FR-331-01、FR-331-02、AC-331-01、AC-331-14；backlog D-263 Notes 的 (1)(2)(3) 範圍）。用法：bash <本檔> <沙盒路徑> <執行檔名，例 ommd>
# 黑箱：每個子命令分別以不存在的名稱、已安裝的外掛、網址（或已安裝的 git 來源外掛）執行，判定結束碼、stderr 說明、輸出是否含假實作文字。
# 沙盒內產生：外掛原始碼（ommd plugin init）、本機裸庫（git insteadOf 把 https://github.com/qa/ 改寫到本機，比照 tests/acceptance 既有作法）、已安裝的 git 來源外掛（ommd plugin install qa/qaplug）、
#   非 git 來源的已安裝外掛（直接寫入沙盒內的 registry.json 一筆，source 為本機路徑）。全部在 $SB/D-263-home 內，不碰真實家目錄。約 1 分鐘。
set -u; SB=${1:?沙盒}; BIN=$(command -v "${2:-ommd}") || { echo "找不到 ${2:-ommd}"; exit 2; }; HERE=$(cd "$(dirname "$0")" && pwd); cd "$SB" || exit 2
export HOME="$SB/D-263-home"; [ "${HOME#"$SB"/}" != "$HOME" ] && rm -rf -- "$HOME"; mkdir -p "$HOME"   # 每次從乾淨的沙盒家目錄開始（只刪 $SB 之下的本腳本家目錄）
SHELL=/bin/bash exec python3 -I - "$SB" "$BIN" "$HERE" D-263 <<'PY'
import sys, json, shutil, glob
sys.dont_write_bytecode = True
sys.path.insert(0, sys.argv[3])
from qa_lib import *

HOME = os.environ["HOME"]
W = ROOT + "/d263"            # 工作目錄（外掛原始碼、裸庫、非 git 外掛）
GE = {"GIT_AUTHOR_NAME": "qa", "GIT_AUTHOR_EMAIL": "qa@example.invalid", "GIT_COMMITTER_NAME": "qa", "GIT_COMMITTER_EMAIL": "qa@example.invalid"}
ENV = dict(os.environ, HOME=HOME)
FULL = re.compile(r"full implementation", re.I)
NOTFOUND = re.compile(r"找不到|not found|No such|不存在", re.I)


def ommd(*args, cwd=None):
    """執行 ommd；回傳 (結束碼, stdout+stderr)。輸出上限 200 行。"""
    p = subprocess.run([BIN, *args, "--trust-workspace"], cwd=cwd or W, env=ENV, stdin=subprocess.DEVNULL,
                       stdout=subprocess.PIPE, stderr=subprocess.STDOUT, timeout=90)
    return p.returncode, "\n".join(p.stdout.decode("utf-8", "replace").split("\n")[:200])


def sh(cmd, cwd=None):
    return subprocess.run(["bash", "-c", cmd], cwd=cwd, env=ENV, stdout=subprocess.PIPE, stderr=subprocess.STDOUT).stdout.decode("utf-8", "replace")


# ---- 沙盒內的固定夾具 ----
os.makedirs(W, exist_ok=True)
rc, out = ommd("plugin", "init", "qaplug", cwd=HOME)
SRC = HOME + "/.claude/skills/qaplug"
if rc != 0 or not os.path.isdir(SRC):
    check("0-fixture", False, "產生外掛原始碼失敗 rc=%s：%s" % (rc, one(out, 300)))
    finish()
shutil.copytree(SRC, W + "/src/qaplug")
sh("cd %s && git init -q -b main . && git add -A && git -c user.name=qa -c user.email=qa@example.invalid commit -q -m init" % (W + "/src/qaplug"))
sh("git clone -q --bare %s %s" % (W + "/src/qaplug", W + "/remote/qaplug.git"))
open(HOME + "/.gitconfig", "w").write('[url "file://%s/remote/"]\n\tinsteadOf = https://github.com/qa/\n' % W)
rc, out = ommd("plugin", "install", "qa/qaplug")
installed_git = rc == 0 and "已安裝並啟用" in out
check("0-install-git", installed_git, "已安裝 git 來源外掛 qa/qaplug（夾具）：rc=%s；%s" % (rc, one(out, 160)))
if not installed_git:
    finish()
shutil.copytree(W + "/src/qaplug", W + "/localplug", ignore=shutil.ignore_patterns(".git"))
reg = HOME + "/.ommd/plugins/registry.json"
d = json.load(open(reg))
d["plugins"].append({"name": "qalocal", "version": "0.1.0", "enabled": True, "source": "/local/qalocal", "installed_at": "1798221900", "options": None, "path": W + "/localplug"})
json.dump(d, open(reg, "w"), indent=2)
SRC_URL = "https://github.com/qa/qaplug.git"

# ---- AC-331-01（FR-331-01、02）：eval、test：不存在的路徑、已安裝的外掛、網址 → exit 1、stderr 說明尚未支援、無假實作文字 ----
cases = [("eval", "./nope"), ("eval", "qaplug"), ("eval", "nope"), ("eval", SRC_URL), ("eval", W + "/src/qaplug"),
         ("test", "./nope"), ("test", "qaplug"), ("test", "nope"), ("test", SRC_URL), ("test", W + "/src/qaplug")]
res = {}
for sub, arg in cases:
    res[(sub, arg)] = ommd("plugin", sub, arg)
ok_rows = []
bad_rows = []
for (sub, arg), (rc, out) in res.items():
    ok = rc == 1 and ("尚未支援" in out or "NOT_SUPPORTED" in out) and not FULL.search(out) and "validate" in out
    (ok_rows if ok else bad_rows).append("%s %s rc=%s %s" % (sub, arg, rc, one(out, 120)))
check("1-eval-test", not bad_rows, "plugin eval／test 的 %d 種輸入（不存在、已安裝名稱、不存在名稱、網址、本機外掛路徑）：exit 1＋stderr 說明尚未支援並建議 validate＋無 full implementation：%d/%d；不符：%s" % (
    len(cases), len(ok_rows), len(cases), bad_rows[:3]))

# FR-331-01：--help 同步加註
h1 = ommd("plugin", "eval", "--help")[1]
h2 = ommd("plugin", "test", "--help")[1]
check("1-help", "not supported yet" in h1 and "not supported yet" in h2, "plugin eval／test --help 加註尚未支援：eval=%s、test=%s" % ("not supported yet" in h1, "not supported yet" in h2))

# ---- AC-331-01 延伸（backlog D-263 Notes）：configure、restore-set-aside、tag：一律 exit 1，說明尚未支援，不得說找不到外掛 ----
extra = [("configure", ["nope"]), ("configure", ["qaplug"]), ("restore-set-aside", ["nope"]), ("restore-set-aside", ["qaplug"]),
         ("tag", ["--name", "v1", "nope"]), ("tag", ["--name", "v1", "qaplug"])]
rows, bad = [], []
for sub, args in extra:
    rc, out = ommd("plugin", sub, *args)
    ok = rc == 1 and "尚未支援" in out and not NOTFOUND.search(out) and not FULL.search(out)
    rows.append("%s %s rc=%s" % (sub, " ".join(args), rc))
    if not ok:
        bad.append("%s %s rc=%s %s" % (sub, " ".join(args), rc, one(out, 140)))
check("2-configure-tag-restore", not bad, "configure／restore-set-aside／tag 的已安裝與未安裝各一例：exit 1、說明尚未支援、不說找不到外掛：%s；不符：%s" % ("；".join(rows), bad[:3]))

# ---- backlog (2)：prune：exit 0，不得宣稱已清理 ----
rc, out = ommd("plugin", "prune")
ok = rc == 0 and "沒有可移除的項目" in out and not re.search(r"Pruning completed|已清理|完成清理", out, re.I)
check("3-prune", ok, "plugin prune（已安裝外掛存在時）：rc=%s；輸出「%s」；不宣稱已清理=%s" % (rc, one(out, 140), not re.search(r"Pruning completed|已清理|完成清理", out, re.I)))

# ---- backlog (3)：update：不存在 exit 1；git 來源更新；非 git 來源已安裝 exit 1 且版本不變；不帶名稱時列出沒有更新的外掛 ----
rc, out = ommd("plugin", "update", "nope")
check("4-update-notinstalled", rc == 1 and "沒有安裝" in out, "plugin update nope（未安裝）：rc=%s；%s" % (rc, one(out, 140)))
rc, out = ommd("plugin", "update", "qaplug")
check("4-update-git", rc == 0 and "已更新" in out, "plugin update qaplug（已安裝 git 來源）：rc=%s；%s" % (rc, one(out, 140)))
rc, out = ommd("plugin", "update", "qalocal")
rc_list, out_list = ommd("plugin", "list")
ver_same = "qalocal (v0.1.0)" in out_list
check("4-update-nongit", rc == 1 and "尚未支援更新" in out and ver_same, "plugin update qalocal（已安裝、非 git 來源）：rc=%s；%s；版本不變=%s" % (rc, one(out, 160), ver_same))
rc, out = ommd("plugin", "update")
check("4-update-all", rc == 0 and "沒有更新的外掛" in out and "qalocal" in out and "qaplug" in out, "plugin update（不帶名稱）：rc=%s；列出沒有更新的外掛與原因：%s" % (rc, one(out, 220)))

# ---- AC-331-14：各命令的輸出都沒有 full implementation（上列所有命令的 stdout+stderr）----
allout = [o for (_, o) in res.values()]
rc_all, out_all = ommd("plugin", "tag", "--name", "v1", "qaplug")
allout.append(out_all)
allout += [ommd("plugin", "prune")[1], ommd("plugin", "update")[1], ommd("plugin", "configure", "qaplug")[1], ommd("plugin", "restore-set-aside", "qaplug")[1]]
hit = [o for o in allout if FULL.search(o)]
check("5-AC-331-14-scope", not hit, "D-263 範圍內命令（backlog Notes 列出的 %d 筆輸出）都沒有 full implementation：命中 %d 筆" % (len(allout), len(hit)))
# plugin marketplace 不在 REQ-331 FR-331-20 的範圍（REQ 原文：marketplace 的假實作由 SA-083 處理）；此處只記錄實測輸出，不計入判定
mk = [ommd("plugin", "marketplace", "search", "qa"), ommd("plugin", "marketplace", "info", "qaplug")]
mk_hit = [(rc, one(out, 160)) for rc, out in mk if FULL.search(out)]
info("5-marketplace", "範圍外（REQ-331 FR-331-20：marketplace 由 SA-083 處理），不計入判定：search／info 的輸出含 full implementation＝%d/%d（rc %s）" % (
    len(mk_hit), len(mk), [rc for rc, _ in mk]))

# AC-331-14（FR-20）：prune 沒有外掛時也須 exit 0、說明沒有可移除的項目、不宣稱已清理（另一個空的家目錄）
EMPTY = W + "/empty-home"
os.makedirs(EMPTY, exist_ok=True)
p = subprocess.run([BIN, "plugin", "prune", "--trust-workspace"], cwd=W, env=dict(ENV, HOME=EMPTY), stdin=subprocess.DEVNULL, stdout=subprocess.PIPE, stderr=subprocess.STDOUT, timeout=90)
out = p.stdout.decode("utf-8", "replace")
check("3-prune-empty", p.returncode == 0 and "沒有可移除的項目" in out and not re.search(r"Pruning completed|已清理|完成清理", out, re.I),
      "plugin prune（沒有安裝任何外掛）：rc=%s；輸出「%s」" % (p.returncode, one(out, 140)))

finish()
PY
