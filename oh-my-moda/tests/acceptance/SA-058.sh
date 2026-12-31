#!/usr/bin/env bash
# 驗收腳本 SA-058（docs/requirements/sa/REQ-058-no-chrome.md，已併入 REQ-024；PM 2026-12-20：API key 登入下兩旗標都不生效）。
# 用法：bash <本檔> <沙盒路徑> <執行檔名，例 ommd>。--no-chrome 要被接受、不啟動瀏覽器、不改變任何送出內容與輸出。約 5 秒。
# 2026-12-23 改寫：原腳本只看結束碼，沒有 stub，也沒有檢查是否啟動瀏覽器或行為是否改變；
#   改為 PATH 放假瀏覽器（被執行就留記錄）＋逐項比對 stub 收到的請求，並補互動模式。
set -u; SB=${1:?沙盒}; BIN=$(command -v "${2:-ommd}") || { echo "找不到 ${2:-ommd}"; exit 2; }
HERE=$(cd "$(dirname "${BASH_SOURCE[0]}")" && pwd); cd "$SB" || exit 2
SHELL=/bin/bash exec python3 -I - "$SB" "$BIN" "$HERE" SA-058 <<'PY'
import sys
sys.path.insert(0, sys.argv[3])
from qa_lib import *
os.environ["OMMD_TRUST_WORKSPACE"] = "1"   # D-114：視同已信任測試資料夾，不出現信任對話框；沒有 D-114 的版本會忽略
NAMES = ["google-chrome", "google-chrome-stable", "chrome", "chromium", "chromium-browser", "firefox", "microsoft-edge", "brave-browser", "xdg-open", "open", "sensible-browser", "x-www-browser"]
BINS, LOG = ROOT + "/fake", ROOT + "/browser.log"
for n in NAMES:
    put(BINS + "/" + n, '#!/bin/sh\necho "%s $*" >> "%s"\n' % (n, LOG)); os.chmod(BINS + "/" + n, 0o755)
def launched():
    try: return open(LOG).read().split("\n")[:-1]
    except OSError: return []
ENV = {"PATH": BINS + ":" + os.environ["PATH"], "BROWSER": BINS + "/xdg-open", "DISPLAY": ":99"}
def norm(c, s):
    s = s.replace(c.d, "<CASE>").replace(re.sub(r"[^A-Za-z0-9]", "-", c.d), "<SLUG>")
    return re.sub(r"[0-9a-f]{8}-[0-9a-f]{4}-[0-9a-f]{4}-[0-9a-f]{4}-[0-9a-f]{12}", "<UUID>", s)
def go(tag, *flags):
    c = Case(tag, env=ENV).run(*flags, "--print", "test")
    r = dict(c.reqs[0]["req"]) if c.reqs else {}
    r["tools"] = sorted(r.get("tools") or [], key=lambda t: t.get("name", ""))   # 工具順序每次執行都不同
    c.sig = {k: norm(c, json.dumps(v, sort_keys=True, ensure_ascii=False)) for k, v in r.items()}
    c.sig.update(stdout=norm(c, c.out), stderr=norm(c, c.err), rc=c.rc, 請求數=len(c.reqs)); return c
def diff(a, b): return sorted(k for k in set(a.sig) | set(b.sig) if a.sig.get(k) != b.sig.get(k))
def desc(c): return "rc=%s、請求 %d 則、工具 %d 個、stdout=%r" % (c.rc, len(c.reqs), len(c.reqs[0]["tools"]) if c.reqs else 0, c.out.strip())
def good(c): return c.rc == 0 and len(c.reqs) == 1 and c.reqs[0]["last"].strip().endswith("test") and c.out.strip() == "STUB-DONE"
base, no, both, rev, yes = par([lambda: go("base"), lambda: go("no", "--no-chrome"), lambda: go("both", "--chrome", "--no-chrome"), lambda: go("rev", "--no-chrome", "--chrome"), lambda: go("yes", "--chrome")], 4)
b1 = launched()
check("1a", good(no) and not b1, "--no-chrome --print test → %s；啟動的瀏覽器：%s" % (desc(no), b1 or "無"))
def tui():
    c = Case("tui", env=ENV).tui("--no-chrome"); up = c.wait(PROMPT, 25)
    if up: c.key("QA-TUI"); c.wait("STUB-DONE", 15)
    s = c.screen()
    check("1b", up and any("QA-TUI" in r["last"] for r in c.reqs) and "STUB-DONE" in s and not re.search("chrome", s, re.I) and not launched(),
          "互動模式 --no-chrome：出現提示=%s、對話請求 %d 則、畫面提到 Chrome=%s、啟動的瀏覽器：%s" % (up, len(c.reqs), bool(re.search("chrome", s, re.I)), launched() or "無"))
tui()
d2, d2r = diff(no, both), diff(no, rev)
check("2", good(both) and good(rev) and not d2 and not d2r and not b1, "--chrome --no-chrome → %s；與只給 --no-chrome 的差異：%s；順序對調的差異：%s（兩旗標都不生效，PM 2026-12-20）" % (desc(both), d2 or "無", d2r or "無"))
d3 = diff(base, no)
check("3", good(base) and not d3, "不給旗標 → %s；加 --no-chrome 後 system、tools、messages、stdout、stderr、rc 的差異：%s" % (desc(base), d3 or "無"))
info("4", "只給 --chrome → %s；與不給旗標的差異：%s（REQ-024 範圍，不計入本項）" % (desc(yes), diff(base, yes) or "無"))
# 對照：比對與假瀏覽器記錄都測得出差異
alt = go("alt", "--bare", "--max-tokens", "77"); da = diff(base, alt)
c = Case("ctl", env=ENV, answer=script([("bash", {"command": "google-chrome http://127.0.0.1/"})])).run("--permission-mode", "bypassPermissions", "-p", "go")
# --bare 只留 Bash、Edit、Read（REQ-021 FR-021-08 旁的 AC-021-05），所以差異含 tools
bt = sorted(t.get("name", "").lower() for t in (alt.reqs[0]["req"].get("tools") or [])) if alt.reqs else []
check("5", da == ["max_tokens", "system", "tools"] and bt == ["bash", "edit", "read"] and any(l.startswith("google-chrome") for l in launched()), "對照：改給 --bare --max-tokens 77 測得差異=%s、bare 工具=%s；由 bash 工具執行 google-chrome 時記錄=%s" % (da, bt, launched()))
finish()
PY
