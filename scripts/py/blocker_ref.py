#!/usr/bin/env -S python3 -I
"""推進器規則 3e：交接單是否「引用出版阻斷」、swe 名額是否可搶佔（lib-roles.sh 一行呼叫；2026-12-23 PUMP-3e-negated-blocker）。

起因：lib-roles.sh 舊的 BLOCKER_REF_RE（grep -P）含「擋出版」，沒有排除否定寫法；D-193 標題「不擋出版」被當成出版阻斷修正單，
  推進器還建議搶佔 swe-20262317（D-151，v0.11.0 正式版條件），preempt_pick 只看優先序與 commit 數。

用法：
  blocker_ref.py match [-q] <交接單…>
      印出內文引用出版阻斷的單（每行一個路徑；-q 不印）；任一命中 exit 0，否則 exit 1。
      lib-roles.sh blocker_fix_tickets（xargs 多檔）與 swe_slots 呼叫。
  blocker_ref.py --backlog <backlog.md> [--root <repo>] slot <Task ID> <最新派工單|-> <出版阻斷 ID 清單（空白分隔）>
      印 swe_slots 第 7 欄：1＝出版阻斷（Task ID 在清單內或派工單 match 命中）；2＝開放線正式版條件（見下）；0＝一般任務。
      preempt_pick 只選第 7 欄為 0 者，因此正式版條件任務不被建議搶佔；blocker_idle_msg 的 swe 清單標註「開放線正式版條件」。

出版阻斷判定（match）：全文先刪去否定片語（NEG_RE），剩下的文字仍符合 REF_RE 才算命中；同一張單有肯定也有否定時，以刪去後仍命中為準。
  REF_RE：出版阻斷單名（RELEASE-fail-、INTEGRATE-fail-、DEVELOP-TEST-fail-、-test-fail-triage、-deploy-fail）、
          出版阻斷／卡出版／擋出版／阻斷出版、publication|release (is) blocked、block(s) (the) publication|release（英文不分大小寫）。
  NEG_RE：不／非／不是／不屬／不會 接 擋／阻擋／卡／阻斷（「不擋出版」「不阻擋出版」「不卡出版」「不阻斷出版」「非擋出版」）、
          非／不是／不屬（於） 接 出版阻斷（「非出版阻斷」）、not blocking、non-blocking、not／n't／never block… the release|publication、
          release|publication is not blocked（不分大小寫）。

開放線正式版條件（slot 的 2）：資料來源＝backlog（--backlog）該 Task ID 列的 Notes 欄（依表頭找；修正單 ID 如 D-151-swe-1 找不到時
  退回 `[A-Z]+-[0-9]+[a-z]?` 前綴，同 lib-roles.sh backlog_prio）。出版計畫檔（docs/releases/next.md，release-plan.sh 產生）只有
  排除／納入／略過／本版不交付等欄，沒有正式版條件清單；PM 把正式版條件寫在 backlog Notes（例「v0.11.0 正式版條件」「列為正式版條件」）。
  判定：Notes 刪去否定（「不列入 v0.11.0 正式版條件」「不列為正式版條件」「不是正式版條件」「非正式版條件」）後仍含「正式版條件」；
  寫明版號（`v<X.Y.Z>` 緊接「正式版條件」、或同列「歸線…v<X.Y.Z>」）且該版正式 tag `v<X.Y.Z>` 已存在（--root 的 git）→ 已出版、不算。
"""
import re
import subprocess
import sys

REF_RE = re.compile(
    r"RELEASE-fail-|INTEGRATE-fail-|DEVELOP-TEST-fail-|-test-fail-triage|-deploy-fail|出版阻斷|卡出版|擋出版|阻斷出版"
    r"|(?i:(publication|release) (is )?blocked|blocks? (the )?(publication|release))")
NEG_RE = re.compile(
    r"(?:不是|不屬於?|不會|不|非)\s*(?:阻擋|擋|卡|阻斷)"
    r"|(?:不是|不屬於?|非)\s*出版阻斷"
    r"|(?i:\bnot[ -]blocking\b|\bnon-?blocking\b"
    r"|(?:\bnot|n't|\bnever)\s+block(?:s|ing)?\s+(?:the\s+)?(?:publication|release)"
    r"|\b(?:publication|release)\s+(?:is\s+)?not\s+blocked)")
FORMAL_NEG_RE = re.compile(r"(?:不|非|未)(?:列入|列為|是|屬於?|算|作為|當作?)?\s*(?:v?\d+\.\d+\.\d+\s*(?:的)?\s*)?正式版條件")
FORMAL_RE = re.compile(r"(?:v(\d+\.\d+\.\d+)\s*(?:的)?\s*)?正式版條件")
LINE_RE = re.compile(r"歸線[^。；|]*?v?(\d+\.\d+\.\d+)")
BASE_ID_RE = re.compile(r"^[A-Z]+-[0-9]+[a-z]?")


def read(path):
    try:
        with open(path, encoding="utf-8", errors="replace") as f:
            return f.read()
    except OSError:
        return ""


def refs_blocker(text):
    return bool(REF_RE.search(NEG_RE.sub(" ", text)))


def backlog_notes(backlog, tid):
    """Task ID（或其前綴 ID）在 backlog 表中的 Notes 欄；找不到回 None。"""
    col, exact, base = None, None, None
    b = BASE_ID_RE.match(tid)
    b = b.group(0) if b else ""
    for line in read(backlog).splitlines():
        if not line.startswith("|"):
            continue
        cells = [c.strip() for c in line.split("|")]
        if col is None:
            if "Notes" in cells:
                col = cells.index("Notes")
            continue
        if len(cells) < 2:
            continue
        note = cells[col] if col < len(cells) else ""
        if cells[1] == tid:
            exact = note
            break
        if b and cells[1] == b and base is None:
            base = note
    return exact if exact is not None else base


def tag_exists(root, ver):
    if not root:
        return False
    p = subprocess.run(["git", "-C", root, "rev-parse", "-q", "--verify", f"refs/tags/v{ver}"],
                       capture_output=True, text=True, check=False)
    return p.returncode == 0


def formal_condition(notes, root):
    """回傳註記（例「v0.11.0 正式版條件」）或 None。"""
    if not notes:
        return None
    rest = FORMAL_NEG_RE.sub(" ", notes)
    hits = list(FORMAL_RE.finditer(rest))
    if not hits:
        return None
    vers = {m.group(1) for m in hits if m.group(1)} or set(LINE_RE.findall(rest)[:1])
    if vers and all(tag_exists(root, v) for v in vers):
        return None
    return "、".join(f"v{v} 正式版條件" for v in sorted(vers)) or "正式版條件"


def main(argv):
    backlog = root = None
    args = list(argv[1:])
    while args and args[0] in ("--backlog", "--root") and len(args) >= 2:
        if args[0] == "--backlog":
            backlog = args[1]
        else:
            root = args[1]
        args = args[2:]
    if args and args[0] == "match":
        quiet = len(args) > 1 and args[1] == "-q"
        hit = False
        for f in args[2 if quiet else 1:]:
            if refs_blocker(read(f)):
                hit = True
                if not quiet:
                    print(f)
        return 0 if hit else 1
    if args and args[0] == "slot" and len(args) == 4 and backlog:
        tid, ticket, blk = args[1], args[2], args[3]
        if tid in blk.split() or (ticket not in ("", "-") and refs_blocker(read(ticket))):
            print(1)
        elif formal_condition(backlog_notes(backlog, tid), root):
            print(2)
        else:
            print(0)
        return 0
    print("用法：blocker_ref.py match [-q] <交接單…> | --backlog <backlog.md> [--root <repo>] slot <TaskID> <派工單|-> <ID 清單>",
          file=sys.stderr)
    return 2


if __name__ == "__main__":
    sys.exit(main(sys.argv))
