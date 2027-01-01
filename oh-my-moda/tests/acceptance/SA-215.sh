#!/usr/bin/env bash
# 驗收腳本 SA-215（REQ：docs/requirements/sa/REQ-213-agents-file.md，AC-213-01～04）。
# 用法：bash <本檔> <沙盒路徑> <執行檔名，例 ommd>。約 5 秒。
# 2026-12-23 改寫：原腳本沒有模型端點，#1、#4 在送出前就以 no API key configured 結束；改用 qa_lib 的 127.0.0.1 stub＋假 HOME。
# 原 #1、#4 只看 rc=0，旗標完全沒作用也會通過；加驗「代理確實載入」：`agent-prompt --json` 列出的登記清單含該定義，不給 --agents 時不含。
# 定義含 prompt 欄位沿用 PM 2026-12-18 判定；AC 條文的字面範例（缺 prompt／description）列 INFO。C1～C3 為對照。
set -u; SB=${1:?沙盒}; BIN=$(command -v "${2:-ommd}") || { echo "找不到 ${2:-ommd}"; exit 2; }
HERE=$(cd "$(dirname "${BASH_SOURCE[0]}")" && pwd); cd "$SB" || exit 2
SHELL=/bin/bash exec python3 -I - "$SB" "$BIN" "$HERE" SA-215 <<'PY'
import sys
sys.path.insert(0, sys.argv[3])
from qa_lib import *
DEF = {"name": "test-agent", "description": "a test agent", "prompt": "QA-AGENT-PROMPT"}
DIR = {"name": "direct", "description": "direct agent", "prompt": "QA-DIRECT-PROMPT"}
def errs(c): return [l for l in c.err.splitlines() if "rror" in l]
def registry(c, *a):
    c.run(*a, "agent-prompt", "--json")
    try: return {x["name"]: x for x in json.loads(c.out)}
    except ValueError: return {}
def loaded(reg, d): return all(reg.get(d["name"], {}).get(k) == v for k, v in d.items())
def printed(c, *a):
    """--print 正常：rc=0、stdout 是模型回應、恰好一則請求且帶使用者輸入。"""
    c.run(*a, "--print", "QA-TEST"); return c.rc == 0 and c.out.strip() == "STUB-DONE" and len(c.reqs) == 1 and "QA-TEST" in c.reqs[0]["last"]

def ac1():
    c = Case("a"); f = c.d + "/valid.json"; put(f, [DEF]); a = ("--agents-file", "--agents", f)
    p = printed(c, *a); rc = c.rc; reg = registry(c, *a)
    check("1", p and loaded(reg, DEF), "AC-213-01 合法檔案：--print rc=%s、回應正常=%s；登記清單含該定義=%s（%s）" % (rc, p, loaded(reg, DEF), sorted(reg)))
def bad(i, name, body, rx, title):
    c = Case(name); f = c.d + "/f.json"
    if body is not None: put(f, body)
    c.run("--agents-file", "--agents", f, "--print", "QA-TEST")
    check(i, c.rc != 0 and re.search(rx, c.err, re.I) and not c.reqs, "%s：rc=%s、請求 %d 則、%s" % (title, c.rc, len(c.reqs), errs(c)))
def ac4():
    c = Case("d"); a = ("--agents", json.dumps([DIR])); p = printed(c, *a); rc = c.rc; reg = registry(c, *a)
    check("4", p and loaded(reg, DIR), "AC-213-04 JSON 字串：--print rc=%s、回應正常=%s；登記清單含該定義=%s（%s）" % (rc, p, loaded(reg, DIR), sorted(reg)))
def ctl():
    c = Case("e"); reg = registry(c)
    check("C1", bool(reg) and "test-agent" not in reg and "direct" not in reg, "對照（不給 --agents）：登記清單只有內建 %s" % sorted(reg))
    # REQ-035 FR-035-01、AC-035-03：`-p` 的 --agents 直接接受 JSON 檔路徑（不需 --agents-file）。
    c = Case("f"); f = c.d + "/cc.json"; put(f, {"test-agent": {"description": "a test agent", "prompt": "QA-AGENT-PROMPT"}})
    c.run("--agents", f, "--agent", "test-agent", "--print", "x")
    got = "QA-AGENT-PROMPT" in json.dumps([r["req"] for r in c.reqs])
    check("C2", c.rc == 0 and got, "AC-035-03：-p --agents <檔> --agent：rc=%s、請求含代理提示=%s、%s" % (c.rc, got, errs(c)))
    c = Case("g"); c.run("--agents-file", "--agents", json.dumps([DIR]), "--print", "x")
    check("C3", c.rc != 0 and "--agents file not found:" in c.err and not c.reqs, "對照（JSON 字串加 --agents-file）：當成路徑而失敗（FR-213-01、REQ-035 FR-035-01），rc=%s、%s" % (c.rc, errs(c)))
def notes():
    for i, d in (("AC-213-01", {"name": "test-agent", "description": "a test agent"}), ("AC-213-04", {"name": "direct"})):
        c = Case("l" + i[-1]); c.run("--agents", json.dumps([d]), "--print", "x")
        info("L", "%s 條文的字面範例 %s：rc=%s、%s" % (i, json.dumps([d]), c.rc, errs(c)))
    c = Case("u"); a = ("--agents", json.dumps([DEF])); c.run(*a, "--agent", "test-agent", "--print", "x")
    u1 = "QA-AGENT-PROMPT" in json.dumps([r["req"] for r in c.reqs])
    c = Case("v", script([("Agent", {"description": "d", "prompt": "QA-SUB", "subagent_type": "test-agent"})])); c.run(*a, "--permission-mode", "bypassPermissions", "--print", "x")
    info("U", "FR-213-05（非 AC）載入後能否使用：-p --agent test-agent 的請求含該 prompt=%s；Agent 工具 subagent_type=test-agent → %s" % (u1, one([b.get("content") for b in c.results], 220)))

# 錯誤訊息依 REQ-035（FR-035-01／02、AC-035-04／05，CC 格式，取代 REQ-213 AC-213-02／03 的範例字串）。
par([ac1, lambda: bad("2", "b", None, r"Error: --agents file not found: \S*/b/\S*f\.json", "AC-213-02 檔案不存在"),
     lambda: bad("3", "c", "{ invalid", r"Invalid --agents configuration:[\s\S]*invalid JSON:", "AC-213-03 無效 JSON"), ac4, ctl, notes], 4)
finish()
PY
