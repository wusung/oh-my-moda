#!/usr/bin/env bash
# 驗收腳本 D-168（REQ：/home/ubuntu/Workspace/oh-my-moda/oh-my-moda/docs/requirements/sa/REQ-175-model-allowlist.md 的 FR-175-02、AC-175-16、OQ-9；
# docs/usage.md「enforceAvailableModels 的層級裁決」）。用法：bash <本檔> <沙盒路徑> <執行檔名，例 ommd>。本機 stub、隔離 HOME。
set -u; SB=${1:?沙盒}; BIN=$(command -v "${2:-ommd}") || { echo "找不到 ${2:-ommd}"; exit 2; }
[ -e /etc/oh-my-moda/managed-settings.json ] && { echo "本機有 managed settings，無法測「無 managed」情境"; exit 2; }
HERE=$(cd "$(dirname "$0")" && pwd); cd "$SB" || exit 2
export HOME="$SB/D-168-home"; mkdir -p "$HOME"
exec python3 -I - "$SB" "$BIN" "$HERE" D-168 <<'PY'
import sys
sys.path.insert(0, sys.argv[3])
from qa_lib import *
MODELS[:] = ["moda", "haiku", "claude-haiku-5"]

FILE = {"availableModels": ["haiku"], "enforceAvailableModels": True}
NEWW = "managed settings 存在但未設 enforceAvailableModels，視為 false"


def go(tag, managed="absent", args=(), **layers):
    if managed != "absent":
        layers["managed"] = managed
    c = Case(tag, env={"OMMD_TRUST_WORKSPACE": "1"}, **layers)
    if managed == "absent":
        os.remove(c.d + "/managed.json")
    if "custom" in layers:
        args = ("--settings", c.d + "/custom.json", *args)
    c.run(*args, "-p", "hi")
    c.wire = [r["model"] for r in c.reqs]
    c.w = [x for x in c.err.splitlines() if "enforceAvailableModels" in x]
    return c


def show(c):
    return "rc=%s 送出=%s 警告 %d 行：%s" % (c.rc, c.wire, len(c.w), one(" / ".join(c.w), 300))


def used(c, m):
    return c.rc == 0 and c.wire == [m] and "STUB-DONE" in c.out


OTHER = {"cleanupPeriodDays": 30}
for tag, layer in (("p", "project"), ("u", "user"), ("l", "local"), ("s", "custom")):
    a = go("1" + tag, OTHER, **{layer: FILE})
    check("1-AC16-" + layer, used(a, "moda") and len(a.w) == 1 and NEWW in a.w[0], "managed 有其他鍵、enforce 在 %s：%s" % (layer, show(a)))
    b = go("2" + tag, {}, **{layer: FILE})
    check("2-AC16-%s-managed{}" % layer, used(b, "haiku") and not any("忽略" in x for x in b.w), show(b))
    n = go("3" + tag, "absent", **{layer: FILE})
    check("3-AC16-%s-無managed" % layer, used(n, "haiku") and not any("忽略" in x for x in n.w), show(n))
two = go("4", OTHER, project=FILE, user=FILE)
info("4", "兩層 file 都設：" + show(two))
check("4-多層", used(two, "moda") and len(two.w) == 1, "project＋user 都設，仍送 moda、恰一條：" + show(two))
c = go("5", OTHER, project={"availableModels": ["haiku"]})
check("5-file未設enforce", used(c, "moda") and not c.w, "file 層沒設 enforce 時不警告：" + show(c))
c = go("6", {"enforceAvailableModels": True, "cleanupPeriodDays": 30}, project={"availableModels": ["haiku"], "enforceAvailableModels": False})
check("6-managed=true", used(c, "haiku") and len([x for x in c.w if "忽略" in x]) == 1 and NEWW not in c.err, "managed 明設 true、file false：" + show(c))
c = go("7", {"enforceAvailableModels": False}, project=FILE)
check("7-managed=false", used(c, "moda") and len([x for x in c.w if "忽略" in x]) == 1 and NEWW not in c.err, "managed 明設 false、file true：" + show(c))
c = go("8", {"enforceAvailableModels": True}, project={"availableModels": ["haiku"]})
check("8-OQ9", used(c, "haiku"), "managed 只設 enforce、清單在 file：" + show(c))
finish()
PY
