#!/usr/bin/env bash
# 驗收腳本 D-022（defect；依據 docs/requirements/backlog.md D-022 列、handoff/D-022-swe-*.md、REQ-010-session-resume.md AC-010-02／FR-010-10）。
# 用法：bash <本檔> <沙盒路徑> <執行檔名，例 ommd>。約 10 秒。
# 2026-12-23 改寫：原腳本沒有模型端點，D-064 起 #1、#2 在送出前就以 no API key configured 結束；改用 qa_lib 的 127.0.0.1 stub＋假 HOME。
# 原 4 條斷言保留並加嚴：#2 原本連 (created) 也會通過，改為先有舊的佔位記錄再載入，且歷史要送達模型；
# 另補 backlog 列的兩個症狀：1b 具名 session 不互相覆寫、1c 互動路徑、5 `-c` 選得到具名 session。
set -u; SB=${1:?沙盒}; BIN=$(command -v "${2:-ommd}") || { echo "找不到 ${2:-ommd}"; exit 2; }
HERE=$(cd "$(dirname "${BASH_SOURCE[0]}")" && pwd); cd "$SB" || exit 2
SHELL=/bin/bash exec python3 -I - "$SB" "$BIN" "$HERE" D-022 <<'PY'
import glob, sys
sys.path.insert(0, sys.argv[3])
from qa_lib import *
os.environ["OMMD_TRUST_WORKSPACE"] = "1"   # D-114：視同已信任測試資料夾，不出現信任對話框；沒有 D-114 的版本會忽略
HOLD = "00000000-0000-0000-0000-000000000001"
def recs(c):
    return {r["id"]: r for r in (json.load(open(f)) for f in glob.glob(c.home + "/.moda/sessions/*.json"))}
def hist(c, i):
    try: return open("%s/.moda/sessions/%s.messages.jsonl" % (c.home, i)).read()
    except OSError: return ""
def sent(c): return json.dumps(c.reqs[-1]["req"]["messages"], ensure_ascii=False) if c.reqs else ""
def named(c, n): return [i for i, r in recs(c).items() if r.get("name") == n]

def names():
    c = Case("n")
    c.run("--name", "alpha", "--print", "QA-ALPHA"); rc1 = c.rc; a = named(c, "alpha")
    c.run("--name", "beta", "--print", "QA-BETA"); rc2 = c.rc; b = named(c, "beta")
    check("1", rc1 == 0 and len(a) == 1 and a[0] != HOLD and len(c.reqs) >= 1, "--name alpha --print：rc=%s、name=alpha 的記錄 id=%s（非佔位 UUID）" % (rc1, a))
    ok = rc2 == 0 and named(c, "alpha") == a and len(b) == 1 and a and b[0] not in (HOLD, a[0]) and HOLD not in recs(c)
    ha, hb = (hist(c, a[0]) if a else ""), (hist(c, b[0]) if b else "")
    check("1b", ok and "QA-ALPHA" in ha and "QA-BETA" not in ha and "QA-BETA" in hb and "QA-ALPHA" not in hb,
          "再以 --name beta 執行：alpha=%s、beta=%s，兩筆並存；對話各寫各檔（alpha 檔含 ALPHA=%s、含 BETA=%s；beta 檔含 BETA=%s、含 ALPHA=%s）" % (named(c, "alpha"), b, "QA-ALPHA" in ha, "QA-BETA" in ha, "QA-BETA" in hb, "QA-ALPHA" in hb))
    # 5：-c 選得到具名 session，且是最近一個（last_used_unix 以秒計，間隔 1.2 秒）
    time.sleep(1.2); c.run("--resume", "alpha", "--print", "QA-A2"); time.sleep(1.2); c.run("--continue", "--print", "QA-CONT")
    s = sent(c); m = re.search(r"Session: (\S+) \(loaded\)", c.err)
    check("5", c.rc == 0 and a and m and m.group(1) == a[0] and "QA-ALPHA" in s and "QA-A2" in s and "QA-BETA" not in s,
          "先接續 alpha 再 --continue：載入 %s（alpha=%s）；送給模型的歷史含 ALPHA=%s、含 BETA=%s" % (m and m.group(1), a, "QA-ALPHA" in s, "QA-BETA" in s))

def tui():
    c = Case("t").tui("--name", "gamma")
    # D-195 自 v0.11.0 起：名稱在上分隔線右端、輸入列只有「❯ 」；v0.10.x 以前是「[gamma] ❯ 」。未出版的建置（0.1.0）視為新版。
    old = re.search(r"\b0\.([2-9]|10)\.\d", VERSION)
    if not c.wait(r"^\[gamma\] [>❯]" if old else r"^─+ gamma ─\n❯"):
        return check("1c", False, "互動模式未出現具名會話的輸入提示（預期名稱在%s）：%s" % ("提示符前" if old else "上分隔線", c.screen()[-300:]))
    c.key("QA-GAMMA"); got = c.wait("STUB-DONE"); time.sleep(1); g = named(c, "gamma")
    check("1c", got and len(g) == 1 and g[0] != HOLD and HOLD not in recs(c) and "QA-GAMMA" in hist(c, g[0]),
          "互動 --name gamma：收到回應=%s、記錄 id=%s、全部記錄=%s、對話寫入該檔=%s" % (got, g, list(recs(c)), bool(g) and "QA-GAMMA" in hist(c, g[0])))

def hold():
    c = Case("h"); c.run("--session-id", HOLD, "--print", "QA-OLD"); pre = HOLD in recs(c)
    c.run("--resume", HOLD, "--print", "QA-NEW"); s = sent(c)
    check("2", pre and c.rc == 0 and "Session: %s (loaded)" % HOLD in c.err and "QA-OLD" in s and "QA-NEW" in s,
          "既有佔位記錄（前提=%s）以 --resume 載入：rc=%s、%s、歷史送達模型=%s" % (pre, c.rc, one(re.findall("Session:.*", c.err)), "QA-OLD" in s))

def neg():
    c = Case("x"); c.run("--resume", "foo", "--print", "x")
    check("3", c.rc == 2 and "invalid session id format" in c.err.lower() and not c.reqs, "--resume foo：rc=%s、請求 %d 則、%s" % (c.rc, len(c.reqs), re.findall("Error:.*", c.err)))
    c = Case("y"); c.run("--continue", "--print", "x")
    check("4", c.rc == 1 and "no recent session to continue" in c.err.lower() and not c.reqs and not recs(c),
          "無任何 session 時 --continue：rc=%s、請求 %d 則、記錄 %d 筆、%s" % (c.rc, len(c.reqs), len(recs(c)), re.findall("Error:.*", c.err)))

par([names, tui, hold, neg], 4)
finish()
PY
