#!/usr/bin/env bash
# 驗收腳本 SA-081（REQ：docs/requirements/sa/REQ-061-fork-session.md，AC-061-01～03）。
# 用法：bash <本檔> <沙盒路徑> <執行檔名，例 ommd>。約 10 秒。
# 2026-12-23 改寫：原 #1、#2 因真實端點 HTTP 402 而 SKIP、以讀原始碼代替；改用 qa_lib 的 127.0.0.1 stub＋假 HOME 實測，
# 「歷史」以 stub 實收的請求內容判定，「原會話不變」以檔案位元組比對。#3 另驗沒有分叉、既有會話不變。
# 4 為 FR-061-02／NFR-061-02「原會話的歷史記錄、狀態與檔案不得被修改」的檢查；使用紀錄 runs、last_used_unix 的更新可接受（PM 裁決 2026-12-23），其他欄位或歷史檔有變就 FAIL。
# C 為對照：同樣流程但不加 --fork-session，#1、#2 用的判定必須轉為不成立。
set -u; SB=${1:?沙盒}; BIN=$(command -v "${2:-ommd}") || { echo "找不到 ${2:-ommd}"; exit 2; }
HERE=$(cd "$(dirname "${BASH_SOURCE[0]}")" && pwd); cd "$SB" || exit 2
SHELL=/bin/bash exec python3 -I - "$SB" "$BIN" "$HERE" SA-081 <<'PY'
import glob, hashlib, sys
sys.path.insert(0, sys.argv[3])
from qa_lib import *
os.environ["OMMD_TRUST_WORKSPACE"] = "1"   # D-114：視同已信任測試資料夾，不出現信任對話框；沒有 D-114 的版本會忽略
def ids(c): return {os.path.basename(f)[:-5] for f in glob.glob(c.home + "/.moda/sessions/*.json")}
def meta(c, i):
    try: return json.load(open("%s/.moda/sessions/%s.json" % (c.home, i)))
    except (OSError, ValueError): return {}
def snap(c, i): return {os.path.basename(f)[36:]: hashlib.sha256(open(f, "rb").read()).hexdigest()[:12] for f in glob.glob("%s/.moda/sessions/%s*" % (c.home, i))}
def sent(c, n):
    """第 n 次之後的請求內容；沒有請求為空字串。"""
    return json.dumps([r["req"]["messages"] for r in c.reqs[n:]], ensure_ascii=False) if len(c.reqs) > n else ""
def has(s, *m): return [x for x in m if x in s]

def flow(c, sel, fork=True):
    """A → 分叉送 B → 接續原會話送 AGAIN → 接續新會話送 MORE；回傳各步觀察值。"""
    o = {}
    c.run("-p", "QA-PROMPT-A"); o["rcA"] = c.rc; a = ids(c); o["orig"] = orig = next(iter(a), ""); o["one"] = len(a) == 1
    before, m0 = snap(c, orig), meta(c, orig); time.sleep(1.2)      # 跨秒，時間戳若被改寫會看得出來
    n = len(c.reqs); c.run(*([sel, orig] if sel == "--resume" else [sel]), *(["--fork-session"] if fork else []), "-p", "QA-PROMPT-B")
    o["rcB"], o["msg"], o["sentB"] = c.rc, re.findall("Forked session:.*", c.err), sent(c, n)
    new = ids(c) - a; o["new"] = next(iter(new), ""); o["nnew"] = len(new)
    after, m1 = snap(c, orig), meta(c, orig)
    o["hist"] = bool(before.get(".messages.jsonl")) and before.get(".messages.jsonl") == after.get(".messages.jsonl")
    o["bytes"] = len(before) == 2 and before == after
    o["diff"] = {k: (m0.get(k), m1.get(k)) for k in sorted(set(m0) | set(m1)) if m0.get(k) != m1.get(k)}
    o["ids"] = ids(c)
    return o
def ok1(o): return o["rcA"] == 0 and o["one"] and o["rcB"] == 0 and o["nnew"] == 1 and o["hist"] and has(o["sentB"], "QA-PROMPT-A", "QA-PROMPT-B") == ["QA-PROMPT-A", "QA-PROMPT-B"]
def desc(o): return "原=%s 新=%s（新增 %d 筆）；%s；分叉請求含 %s；原會話歷史檔位元組不變=%s" % (o["orig"][:8], o["new"][:8], o["nnew"], o["msg"], has(o["sentB"], "QA-PROMPT-A", "QA-PROMPT-B"), o["hist"])

def main():
    c = Case("r"); o = flow(c, "--resume"); check("1a", ok1(o), "AC-061-01 --resume <id> --fork-session：" + desc(o))
    check("4", o["hist"] and set(o["diff"] or {}) <= {"runs", "last_used_unix"}, "FR-061-02 除使用紀錄（runs、last_used_unix）外，原會話沒有被修改；檔案完全相同=%s；歷史檔不變=%s；記錄檔（<id>.json）被改的欄位：%s" % (o["bytes"], o["hist"], o["diff"] or "無"))
    # 清單：互動 --resume（非互動不列清單，FR-010-11）
    c.tui("--resume"); c.wait("Enter number"); time.sleep(0.5); s = c.screen()
    li = [l.strip() for l in s.splitlines() if re.match(r"\s*\[\d+\]", l)]
    both = all(any(x and x[:8] in l for l in li) for x in (o["orig"], o["new"]))
    check("1b", both, "AC-061-01 `--resume` 清單同時有原 ID 與新 ID：%s" % li)
    c.tm("send-keys", "-t", c.tag, "C-c")
    # 新會話含 A、B
    n = len(c.reqs); c.run("--resume", o["new"] or "none", "-p", "QA-MORE"); s = sent(c, n)
    check("1c", c.rc == 0 and len(has(s, "QA-PROMPT-A", "QA-PROMPT-B", "QA-MORE")) == 3, "AC-061-01 接續新會話時送出的歷史含 %s" % has(s, "QA-PROMPT-A", "QA-PROMPT-B", "QA-MORE"))
    n = len(c.reqs); c.run("--resume", o["orig"], "-p", "QA-AGAIN"); s = sent(c, n)
    check("2", c.rc == 0 and "Session: %s (loaded)" % o["orig"] in c.err and has(s, "QA-PROMPT-A", "QA-AGAIN", "QA-PROMPT-B", "QA-MORE") == ["QA-PROMPT-A", "QA-AGAIN"] and ids(c) == o["ids"],
          "AC-061-02 接續原會話：%s；送出的歷史含 %s（不得含 B、MORE）；會話數未增加=%s" % (re.findall("Session:.*", c.err), has(s, "QA-PROMPT-A", "QA-AGAIN", "QA-PROMPT-B", "QA-MORE"), ids(c) == o["ids"]))

def cont():
    o = flow(Case("c"), "--continue"); check("1d", ok1(o), "FR-061-01 --continue --fork-session：" + desc(o))

def warn():
    c = Case("w"); c.run("-p", "QA-PROMPT-A"); a = ids(c); before = {i: snap(c, i) for i in a}
    n = len(c.reqs); c.run("--fork-session", "-p", "QA-LONE"); s = sent(c, n); add = len(ids(c) - a)
    w = "Warning: --fork-session has no effect without --resume or --continue" in c.err
    c2 = Case("w2"); c2.run("-p", "QA-PROMPT-A"); b = ids(c2); c2.run("-p", "QA-LONE"); base = len(ids(c2) - b)
    check("3", c.rc == 0 and w and "Forked session" not in c.err and len(a) == 1 and before == {i: snap(c, i) for i in a} and add == base and has(s, "QA-LONE", "QA-PROMPT-A") == ["QA-LONE"],
          "AC-061-03 單獨 --fork-session：rc=%s、警告=%s、無 Forked 訊息=%s、既有會話不變、請求只含 %s；新增記錄 %d 筆，與不加旗標的一般 -p（%d 筆）相同" % (c.rc, w, "Forked session" not in c.err, has(s, "QA-LONE", "QA-PROMPT-A"), add, base))

def ctl():
    o = flow(Case("x"), "--resume", fork=False)
    check("C", o["rcB"] == 0 and not ok1(o) and o["nnew"] == 0 and not o["hist"], "對照（不加 --fork-session）：新增 %d 筆、原會話歷史檔不變=%s，#1 判定不成立=%s" % (o["nnew"], o["hist"], not ok1(o)))

par([main, cont, warn, ctl], 4)
finish()
PY
