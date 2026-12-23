#!/usr/bin/env -S python3 -I
"""驗收回歸「非產品回歸」登錄（REGRESS-verdict-gate 第 1 點，2026-12-23）。

起因：v0.8.0-rc.18 回歸唯一新失敗 SA-095，rel-triage 判定不是產品回歸（handoff/REGRESS-6dda6cdcc-triage.md），
但 release.sh 正式版檢查只看報告最後一行（`REGRESS PASS` 或結尾「新出現：無）」），判定沒有地方登錄，只能等下一個 rc 重跑。

登錄檔：oh-my-moda/docs/bootstrap/regress-waivers.md（main，git 追蹤；Markdown 表格一行一筆，只追加）
  | rc | 項目 | 登錄時間 | 登錄者 | 交接單 | 理由 |

用法：
  regress_waive.py [--root R] add <vX.Y.Z-rc.N> <項目> <理由> <交接單路徑> [--by <角色>]
    triage 或 PM 執行；只在 R 目前分支為 main 時寫入，追加一行並只 commit 登錄檔。
    檢查：rc tag 存在；main 上該 rc 的回歸報告（regress-<rc commit 前綴>.md）存在，且最後一行「新出現：」列有此項目；
      交接單檔案存在；理由非空（「|」換成「／」，不得換行）。同一 rc＋項目已登錄 → `WAIVE SKIP`。
    輸出 `WAIVE OK <rc> <項目>`（exit 0）｜`WAIVE SKIP <rc> <項目> 已登錄`（exit 0）｜`WAIVE FAIL <原因>`（exit 1）。
  regress_waive.py [--root R] list [<rc>]
    印 main 上的登錄（每筆 `WAIVER <rc> <項目> <交接單> <理由>`）。
  regress_waive.py [--root R] verdict <vX.Y.Z-rc.N> <回歸報告最後一行>
    release.sh promote_check 一行呼叫。只讀 main 上的登錄檔。最後一行為 `REGRESS FAIL <n>（新出現：<項目…>）` 時，
      扣除 rc 與項目都相符的登錄：全部扣完 → `REGRESS FAIL <n>（已登錄非產品回歸：<項目…>；新出現：無）`（release.sh 放行）；
      仍有剩 → `REGRESS FAIL <n>（已登錄非產品回歸：<項目…>；新出現：<其餘…> ）`（照擋）；
      沒有可扣的、格式不符（含 HOME-GUARD 中止）、讀檔失敗 → 原樣印出（照擋）。一律 exit 0。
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
HEADER = ("# 驗收回歸：已登錄的非產品回歸\n\n"
          "由 `scripts/py/regress_waive.py add` 追加（triage／PM）；release.sh 正式版檢查只扣除 rc 與項目都相符的新失敗。"
          "只追加，不改舊列。\n\n"
          "| rc | 項目 | 登錄時間 | 登錄者 | 交接單 | 理由 |\n|---|---|---|---|---|---|\n")
RE_RC = re.compile(r"v?(\d+\.\d+\.\d+-rc\.\d+)")
RE_ITEM = re.compile(r"[A-Za-z][A-Za-z0-9_.-]{0,63}")
RE_BY = re.compile(r"[a-z0-9-]{1,32}")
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
    """登錄檔內容 → [(rc, 項目, 交接單, 理由)]。"""
    out = []
    for ln in text.splitlines():
        cells = [c.strip() for c in ln.strip().strip("|").split("|")]
        if len(cells) >= 6 and norm_rc(cells[0]) and RE_ITEM.fullmatch(cells[1]):
            out.append((norm_rc(cells[0]), cells[1], cells[4], cells[5]))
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


def add(a, root):
    rc = norm_rc(a.rc)
    if not rc:
        return fail(f"rc 格式不符：{a.rc}（例 v0.8.0-rc.18）")
    if not RE_ITEM.fullmatch(a.item):
        return fail(f"項目格式不符：{a.item}")
    reason = " ".join(a.reason.replace("|", "／").split())
    if not reason:
        return fail("理由不得為空")
    if not RE_BY.fullmatch(a.by):
        return fail(f"--by 格式不符：{a.by}")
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
    path = root / WAIVERS
    old = path.read_text(encoding="utf-8") if path.is_file() else None
    if any(w[0] == rc and w[1] == a.item for w in parse(old or "")):
        print(f"WAIVE SKIP {rc} {a.item} 已登錄")
        return 0
    row = f"| {rc} | {a.item} | {time.strftime('%F %T')} | {a.by} | {ho_rel} | {reason} |\n"
    body = (old if old is not None else HEADER)
    if body and not body.endswith("\n"):
        body += "\n"
    path.parent.mkdir(parents=True, exist_ok=True)
    path.write_text(body + row, encoding="utf-8")
    try:
        git(root, "add", "--", WAIVERS, check=True)
        git(root, "commit", "-q", "-m", f"regress-waive: {rc} {a.item} 非產品回歸（{Path(ho_rel).name}）", "--", WAIVERS,
            check=True)
    except RuntimeError as e:
        if old is None:
            path.unlink(missing_ok=True)
        else:
            path.write_text(old, encoding="utf-8")
        git(root, "restore", "--staged", "--", WAIVERS)
        return fail(f"commit 失敗：{e}")
    print(f"WAIVE OK {rc} {a.item}")
    return 0


def verdict(a, root):
    line = a.line.strip()
    try:
        rc = norm_rc(a.rc)
        n, items = new_items(line)
        if not rc or n is None or not items:
            print(line)
            return 0
        waived = {w[1] for w in main_waivers(root) if w[0] == rc}
        hit = [i for i in items if i in waived]
        rest = [i for i in items if i not in waived]
        if not hit:
            print(line)
            return 0
        print(f"REGRESS FAIL {n}（已登錄非產品回歸：{' '.join(hit)}；新出現：{(' '.join(rest) + ' ') if rest else '無'}）")
    except Exception:   # noqa: BLE001 — 任何錯誤一律原樣（照擋）
        print(line)
    return 0


def do_list(a, root):
    for rc, item, ho, reason in main_waivers(root):
        if not a.rc or norm_rc(a.rc) == rc:
            print(f"WAIVER {rc} {item} {ho} {reason}")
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
    v = sub.add_parser("verdict")
    v.add_argument("rc")
    v.add_argument("line")
    li = sub.add_parser("list")
    li.add_argument("rc", nargs="?", default="")
    a = ap.parse_args(argv)
    root = Path(a.root)
    return {"add": add, "verdict": verdict, "list": do_list}[a.cmd](a, root)


if __name__ == "__main__":
    sys.exit(main())
