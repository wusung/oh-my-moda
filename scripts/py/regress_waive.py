#!/usr/bin/env -S python3 -I
"""驗收回歸登錄：非產品回歸／已知產品退步（REGRESS-verdict-gate 第 1 點，2026-12-23；類別：rel-triage 2026-12-23 10:17）。

起因：v0.8.0-rc.18 回歸唯一新失敗 SA-095，rel-triage 判定不是產品回歸（handoff/REGRESS-6dda6cdcc-triage.md），
但 release.sh 正式版檢查只看報告最後一行（`REGRESS PASS` 或結尾「新出現：無）」），判定沒有地方登錄，只能等下一個 rc 重跑。
v0.10.0-rc.6 的 D-020 #1a 是產品退步，PM 裁決不擋版、另立 D-185，要求照實登錄為「已知產品退步」（不得列為非產品回歸）。

登錄檔：oh-my-moda/docs/bootstrap/regress-waivers.md（main，git 追蹤；Markdown 表格一行一筆，只追加）
  | rc | 項目 | 登錄時間 | 登錄者 | 交接單 | 理由 | 類別 | 追蹤 |
  只有 6 欄的舊列＝非產品回歸。舊表頭（6 欄）於下次 add 時換成 8 欄表頭，資料列不改。

類別（--kind）：non-product（非產品回歸，預設）｜known-regression（已知產品退步，須 --defect <D-N>，且 main 的 backlog 有該列）。
登錄以任務為單位（同一支腳本的其他失敗條也一併扣除）：理由必須寫失敗條號（例 `#1a`），verdict／note 明細印出條號供核對。

用法：
  regress_waive.py [--root R] add <vX.Y.Z-rc.N> <項目> <理由> <交接單路徑> [--by <角色>] [--kind K] [--defect D-N]
    triage 或 PM 執行；只在 R 目前分支為 main 時寫入，追加一行並只 commit 登錄檔。
    檢查：rc tag 存在；main 上該 rc 的回歸報告（regress-<rc commit 前綴>.md）存在，且最後一行「新出現：」列有此項目；
      交接單檔案存在；理由非空且含失敗條號 `#<數字>[英數]`（「|」換成「／」，不得換行）；
      known-regression：--defect 格式 `D-<數字>`、main 的 oh-my-moda/docs/requirements/backlog.md 有 `| <D-N> |` 列。
      non-product 不得帶 --defect。同一 rc＋項目已登錄 → `WAIVE SKIP`。
    輸出 `WAIVE OK <rc> <項目> <類別>[→<D-N>]`（exit 0）｜`WAIVE SKIP <rc> <項目> 已登錄`（exit 0）｜`WAIVE FAIL <原因>`（exit 1）。
  regress_waive.py [--root R] list [<rc>]
    印 main 上的登錄（每筆 `WAIVER <rc> <項目> <類別>[→<D-N>] <交接單> <理由>`）。
  regress_waive.py [--root R] verdict <vX.Y.Z-rc.N> <回歸報告最後一行>
    release.sh promote_check 一行呼叫。只讀 main 上的登錄檔。最後一行為 `REGRESS FAIL <n>（新出現：<項目…>）` 時，
      扣除 rc 與項目都相符的登錄，兩類分開列（只列有項目的類別；項目後附理由中的條號）：
      全部扣完 → `REGRESS FAIL <n>（已登錄非產品回歸：SA-095（#3）；已知產品退步：D-020（#1a）→D-185；新出現：無）`（release.sh 放行）；
      仍有剩 → `…；新出現：<其餘…> ）`（照擋）；
      沒有可扣的、格式不符（含 HOME-GUARD 中止）、讀檔失敗 → 原樣印出（照擋）。一律 exit 0。
  regress_waive.py [--root R] note <vX.Y.Z-rc.N> <回歸報告最後一行>
    release.sh do_promote 一行呼叫（正式版紀錄與給 lead 的通知）：沒有扣除 → `沒有新失敗`；
      有扣除 → `新失敗 <k> 項皆已登錄扣除（非產品回歸：…；已知產品退步：…）`；讀檔失敗 → `結果見回歸報告`。exit 0。
"""
import argparse
import re
import subprocess
import sys
import time
from pathlib import Path

RS = "oh-my-moda"
WAIVERS = f"{RS}/docs/bootstrap/regress-waivers.md"
BOOT = f"{RS}/docs/bootstrap"
BACKLOG = f"{RS}/docs/requirements/backlog.md"
NONPROD, KNOWN = "非產品回歸", "已知產品退步"
KINDS = {"non-product": NONPROD, "known-regression": KNOWN, NONPROD: NONPROD, KNOWN: KNOWN}
OLD_TITLE = "# 驗收回歸：已登錄的非產品回歸\n"
OLD_COLS = "| rc | 項目 | 登錄時間 | 登錄者 | 交接單 | 理由 |\n|---|---|---|---|---|---|\n"
TITLE = "# 驗收回歸：已登錄的扣除項（非產品回歸／已知產品退步）\n"
COLS = "| rc | 項目 | 登錄時間 | 登錄者 | 交接單 | 理由 | 類別 | 追蹤 |\n|---|---|---|---|---|---|---|---|\n"
HEADER = (TITLE + "\n由 `scripts/py/regress_waive.py add` 追加（triage／PM）；release.sh 正式版檢查只扣除 rc 與項目都相符的新失敗。"
          "類別：非產品回歸（6 欄舊列同此）、已知產品退步（追蹤欄為 defect ID）。只追加，不改舊列。\n\n" + COLS)
RE_RC = re.compile(r"v?(\d+\.\d+\.\d+-rc\.\d+)")
RE_ITEM = re.compile(r"[A-Za-z][A-Za-z0-9_.-]{0,63}")
RE_BY = re.compile(r"[a-z0-9-]{1,32}")
RE_DEFECT = re.compile(r"D-\d{1,5}")
RE_COND = re.compile(r"#(?:\d+|[A-Za-z]+\d+)[A-Za-z0-9]*")   # #1a、#2；字母開頭 #e1（D-057）
RE_FAIL = re.compile(r"REGRESS FAIL (\d+)（新出現：(.*)）")


def git(root, *args, check=False):
    p = subprocess.run(["git", "-C", str(root), *args], capture_output=True, text=True, errors="replace",
                       timeout=60, check=False)
    if check and p.returncode != 0:
        raise RuntimeError((p.stderr.strip().splitlines() or [f"git {args[0]} 失敗"])[-1])
    return p


def norm_rc(s):
    m = RE_RC.fullmatch(s.strip())
    return f"v{m.group(1)}" if m else None


def parse(text):
    """登錄檔內容 → [(rc, 項目, 交接單, 理由, 類別, 追蹤)]；6 欄舊列＝非產品回歸、追蹤空。"""
    out = []
    for ln in text.splitlines():
        cells = [c.strip() for c in ln.strip().strip("|").split("|")]
        if len(cells) >= 6 and norm_rc(cells[0]) and RE_ITEM.fullmatch(cells[1]):
            kind = KNOWN if len(cells) >= 8 and cells[6] == KNOWN and RE_DEFECT.fullmatch(cells[7]) else NONPROD
            out.append((norm_rc(cells[0]), cells[1], cells[4], cells[5], kind, cells[7] if kind == KNOWN else ""))
    return out


def main_waivers(root):
    p = git(root, "show", f"main:{WAIVERS}")
    return parse(p.stdout) if p.returncode == 0 else []


def new_items(line):
    m = RE_FAIL.fullmatch(line.strip())
    if not m:
        return None, []
    tail = m.group(2).split("；")[-1]   # 已扣過一次的行：取最後一段
    items = [] if tail.strip() == "無" else tail.split()
    return m.group(1), items


def report_last_line(root, rc):
    """main 上 rc commit 對應的回歸報告最後一行；找不到回 None。"""
    full = git(root, "rev-parse", "-q", "--verify", f"refs/tags/{rc}^{{commit}}").stdout.strip()
    if not full:
        return None, None
    ls = git(root, "ls-tree", "--name-only", "main", f"{BOOT}/").stdout.split()
    for f in ls:
        m = re.fullmatch(rf"{re.escape(BOOT)}/regress-([0-9a-f]{{7,40}})\.md", f)
        if m and full.startswith(m.group(1)):
            text = git(root, "show", f"main:{f}").stdout
            lines = [x for x in text.splitlines() if x.strip()]
            return f, (lines[-1] if lines else "")
    return None, full


def in_backlog(root, defect):
    text = git(root, "show", f"main:{BACKLOG}").stdout
    return any(re.match(rf"\|\s*{re.escape(defect)}\s*\|", ln) for ln in text.splitlines())


def check_args(a, root):
    """格式與類別檢查 → (錯誤訊息或 None, 類別, 追蹤, 理由)。"""
    kind = KINDS.get(a.kind)
    reason = " ".join(a.reason.replace("|", "／").split())
    defect = (a.defect or "").strip()
    if not kind:
        return f"--kind 只能是 non-product 或 known-regression：{a.kind}", None, None, None
    if not reason:
        return "理由不得為空", None, None, None
    if not RE_COND.search(reason):
        return f"理由須寫失敗條號（例 #1a；登錄以任務為單位，條號供核對）：{reason}", None, None, None
    if not RE_BY.fullmatch(a.by):
        return f"--by 格式不符：{a.by}", None, None, None
    if kind == NONPROD and defect:
        return "非產品回歸不帶 --defect；產品退步請用 --kind known-regression", None, None, None
    if kind == KNOWN:
        if not RE_DEFECT.fullmatch(defect):
            return f"已知產品退步須以 --defect 指定追蹤的 defect ID（例 D-185）：{defect or '（未填）'}", None, None, None
        if not in_backlog(root, defect):
            return f"main 的 {BACKLOG} 沒有 {defect} 這一列", None, None, None
    return None, kind, defect, reason


def write_row(root, rc, item, row, msg):
    path = root / WAIVERS
    old = path.read_text(encoding="utf-8") if path.is_file() else None
    if any(w[0] == rc and w[1] == item for w in parse(old or "")):
        return "skip"
    body = old.replace(OLD_TITLE, TITLE, 1).replace(OLD_COLS, COLS, 1) if old is not None else HEADER
    if body and not body.endswith("\n"):
        body += "\n"
    path.parent.mkdir(parents=True, exist_ok=True)
    path.write_text(body + row, encoding="utf-8")
    try:
        git(root, "add", "--", WAIVERS, check=True)
        git(root, "commit", "-q", "-m", msg, "--", WAIVERS, check=True)
    except RuntimeError as e:
        if old is None:
            path.unlink(missing_ok=True)
        else:
            path.write_text(old, encoding="utf-8")
        git(root, "restore", "--staged", "--", WAIVERS)
        return f"commit 失敗：{e}"
    return None


def add(a, root):
    rc = norm_rc(a.rc)
    if not rc:
        return fail(f"rc 格式不符：{a.rc}（例 v0.8.0-rc.18）")
    if not RE_ITEM.fullmatch(a.item):
        return fail(f"項目格式不符：{a.item}")
    err, kind, defect, reason = check_args(a, root)
    if err:
        return fail(err)
    ho = Path(a.handoff)
    if not ho.is_absolute():
        ho = root / ho
    if not ho.is_file():
        return fail(f"交接單不存在：{a.handoff}")
    try:
        ho_rel = str(ho.resolve().relative_to(root.resolve()))
    except ValueError:
        ho_rel = str(ho)
    br = git(root, "symbolic-ref", "-q", "--short", "HEAD").stdout.strip()
    if br != "main":
        return fail(f"{root} 目前分支為 {br or '（detached）'}，登錄只寫在 main")
    rep, last = report_last_line(root, rc)
    if rep is None:
        return fail(f"{rc} 沒有 tag" if last is None else f"main 上沒有 {rc}（{last[:9]}）的回歸報告")
    _, items = new_items(last)
    if a.item not in items:
        return fail(f"{a.item} 不在 {rep} 的新失敗（{last}）")
    tag = f"{kind}→{defect}" if defect else kind
    row = f"| {rc} | {a.item} | {time.strftime('%F %T')} | {a.by} | {ho_rel} | {reason} | {kind} | {defect or '-'} |\n"
    r = write_row(root, rc, a.item, row, f"regress-waive: {rc} {a.item} {tag}（{Path(ho_rel).name}）")
    if r == "skip":
        print(f"WAIVE SKIP {rc} {a.item} 已登錄")
        return 0
    if r:
        return fail(r)
    print(f"WAIVE OK {rc} {a.item} {tag}")
    return 0


def split(root, rc, line):
    """→ (n, 非產品回歸明細, 已知產品退步明細, 其餘新失敗)；不適用 → None。"""
    rc = norm_rc(rc)
    n, items = new_items(line)
    if not rc or n is None or not items:
        return None
    ws = {w[1]: w for w in main_waivers(root) if w[0] == rc}
    nonprod, known, rest = [], [], []
    for i in items:
        w = ws.get(i)
        if not w:
            rest.append(i)
            continue
        conds = "、".join(dict.fromkeys(RE_COND.findall(w[3])))
        label = f"{i}（{conds}）" if conds else i
        if w[4] == KNOWN:
            known.append(f"{label}→{w[5]}")
        else:
            nonprod.append(label)
    return (n, nonprod, known, rest) if nonprod or known else None


def segs(nonprod, known, prefix="已登錄"):
    return ([f"{prefix}{NONPROD}：{' '.join(nonprod)}"] if nonprod else []) + ([f"{KNOWN}：{' '.join(known)}"] if known else [])


def verdict(a, root):
    line = a.line.strip()
    try:
        s = split(root, a.rc, line)
        if s is None:
            print(line)
            return 0
        n, nonprod, known, rest = s
        tail = f"新出現：{(' '.join(rest) + ' ') if rest else '無'}"
        print(f"REGRESS FAIL {n}（{'；'.join(segs(nonprod, known) + [tail])}）")
    except Exception:   # noqa: BLE001 — 任何錯誤一律原樣（照擋）
        print(line)
    return 0


def note(a, root):
    try:
        s = split(root, a.rc, a.line.strip())
        if s is None:
            print("沒有新失敗")
            return 0
        _, nonprod, known, rest = s
        k = len(nonprod) + len(known)
        head = f"新失敗 {k} 項皆已登錄扣除" if not rest else f"新失敗 {k} 項已登錄扣除、仍有 {' '.join(rest)}"
        print(f"{head}（{'；'.join(segs(nonprod, known, ''))}）")
    except Exception:   # noqa: BLE001 — 紀錄用途，不擋
        print("結果見回歸報告")
    return 0


def do_list(a, root):
    for rc, item, ho, reason, kind, defect in main_waivers(root):
        if not a.rc or norm_rc(a.rc) == rc:
            print(f"WAIVER {rc} {item} {kind}{'→' + defect if defect else ''} {ho} {reason}")
    return 0


def fail(msg):
    print(f"WAIVE FAIL {msg}")
    return 1


def main(argv=None):
    ap = argparse.ArgumentParser(prog="regress_waive.py")
    ap.add_argument("--root", default=str(Path(__file__).resolve().parents[2]))
    sub = ap.add_subparsers(dest="cmd", required=True)
    p = sub.add_parser("add")
    p.add_argument("rc")
    p.add_argument("item")
    p.add_argument("reason")
    p.add_argument("handoff")
    p.add_argument("--by", default="-")
    p.add_argument("--kind", default="non-product")
    p.add_argument("--defect", default="")
    for name in ("verdict", "note"):
        v = sub.add_parser(name)
        v.add_argument("rc")
        v.add_argument("line")
    li = sub.add_parser("list")
    li.add_argument("rc", nargs="?", default="")
    a = ap.parse_args(argv)
    root = Path(a.root)
    return {"add": add, "verdict": verdict, "note": note, "list": do_list}[a.cmd](a, root)


if __name__ == "__main__":
    sys.exit(main())
