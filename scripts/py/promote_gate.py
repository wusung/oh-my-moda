#!/usr/bin/env -S python3 -I
"""正式版條件「任務判定」（release.sh promote_check 唯一呼叫；只用標準庫、唯讀）。

用法：promote_gate.py --repo <repo> --line <X.Y.Z> --rc <vX.Y.Z-rc.N> --hash <部署 hash> --stamp <deployed.json>
                      --kind mainline|hotfix --ids "<本 rc 任務…>" [--backlog <相對路徑>] [--ref main]
                      [--plan <計畫檔|ref:路徑>] [--state <~/.local/state/oh-my-moda>] [--acceptance <目錄>] [--explain]

規則（2026-12-09，handoff/PROMOTE-STALE-VERDICT-lead.md：v0.4.0-rc.1 部署 9 分鐘就打正式版，SA-200 的 Redo 是兩天前對舊程式碼的判定）：
  1. 狀態取 <ref>:<backlog>（已 commit 的 backlog；工作樹未 commit 的改動不算）。主線須 Done 或 Redo，hotfix 須 Done。
  2. 判定時間＝<ref> 第一父鏈上，該列狀態「變成目前值」的 commit 的 committer 時間：從最新往回走改過 backlog 的 commit，
     狀態一直等於目前值的最舊那一個。只改備註、不改狀態（例：coordinator 修復斷行的列）不算新判定；
     流程上 rc 部署後 lead 先標 Deployed、PM 再標 Done／Redo（lifecycle.md 原 §4.2 C），所以對新 rc 的判定一定有一次狀態變更。
  3. rc 時間＝max(部署紀錄 time, rc tag 建立時間)。部署紀錄＝stamp_for 已驗證的 deployed.json（主執行檔或並行槽；semver 須＝本 rc）：
     它就是條件①「已部署」用的那份紀錄、結構化欄位、重新部署只會更晚；patrol.log 是自由文字、措辭會變、可被任何角色追加。
     rc tag 由 release.sh 在部署 PASS 後才建，時間在 git 裡，作為下限：部署紀錄 time 缺漏或被改早都不會讓舊判定過關。
  4. 判定時間 >= rc 時間才算數；早於 rc 的一律視為未判定。
  5. 主線「本版不交付」（2026-12-23 PROMOTE-GATE-not-delivered）：出版計畫 `**本版不交付：** <TaskID>@<X.Y.0> <理由>`
     （plan_undeliver.py；release-plan.sh --not-deliver 寫入）指定本線版號的任務視同已判定、不需晚於 rc；目前狀態是 Deployed 時標記不生效。
     計畫來源：--plan <檔案或 <ref>:<路徑>>（release.sh 傳 PLANSRC），預設 main:docs/releases/next.md。hotfix 不套用。
  5b. 主線「本線 PM 判定 PASS」（2026-12-23 RELEASE-backport-ids Scope 2）：驗收檔最後一個標題寫到本線 rc 的段落是「## PM 判定」、
     判定 PASS、該 rc 與受檢 rc 的 tree 相同 → 視同已判定，不看 backlog 狀態（例 D-180：backlog In Progress 等 v0.11.0，
     v0.10.0-rc.6 已判 PASS）；細節見 line_verdict.py。驗收檔取 <ref>:<backlog 上兩層>/acceptance/<ID>.md，--acceptance <目錄> 改讀檔案（測試用）。hotfix 不套用。
     --ids 由 release.sh 以 backport_ids.py gate 產生（本 rc「任務」＋本線只由回移帶入的任務）。
  6. 只對 promote_carry.CARRY_LINES（目前 0.8.0、0.9.0；0.9.0 依據見 promote_carry.py 檔頭，0.10.0 未開放）的主線：沿用原判定（含 tree 與前一個 rc 相同）、只含文件的合併不列入
     （細節見 promote_carry.py）。其他線的輸出與修改前完全相同。
效能：判定時間以一次 `git log -p -U0`（backlog 每個 commit 改到哪些列）找出可能改狀態的 commit，只讀那些 commit 的 backlog 全文
  （舊做法每個任務逐一讀每個 commit 的全文，69 個任務在負載高時超過 120 秒）。
最後一行（唯一一行）：`OK <X.Y.Z-rc.N> <hash>`｜`WAIT v<X.Y.Z> 任務尚未驗收判定：…`（hotfix：`任務尚未 Done：…`）｜
  `WAIT <任務> 判定早於 rc（判定 <時間> <commit7>，<rc> 部署 <時間>[；不沿用：<原因>]）[；<任務> …]`｜`WAIT v<X.Y.Z> 無法確認判定時間：<原因>`。exit 0。
  --explain：每個略過／沿用的任務另印一行到 stderr（人工核對用；release.sh 不加）。
"""
import argparse
import json
import os
import subprocess
import sys
import time

sys.path.append(os.path.dirname(os.path.abspath(__file__)))   # -I 不含腳本目錄
import backlog  # noqa: E402
import line_verdict  # noqa: E402
import plan_undeliver  # noqa: E402
import promote_carry  # noqa: E402


class GateError(Exception):
    pass


def git(repo, *args, timeout=60):
    try:
        p = subprocess.run(["git", "-C", repo, *args], capture_output=True, text=True, errors="replace", timeout=timeout, check=False)
    except (OSError, subprocess.TimeoutExpired) as e:
        raise GateError(f"git {args[0]}：{e}") from e
    if p.returncode != 0:
        raise GateError(f"git {' '.join(args[:2])} 失敗：{(p.stderr.strip().splitlines() or ['?'])[-1]}")
    return p.stdout


class Blobs:
    """git cat-file --batch：逐一讀 <commit>:<path>（不存在回 None）。"""
    def __init__(self, repo):
        self.p = subprocess.Popen(["git", "-C", repo, "cat-file", "--batch"], stdin=subprocess.PIPE, stdout=subprocess.PIPE)

    def get(self, spec):
        self.p.stdin.write(spec.encode() + b"\n")
        self.p.stdin.flush()
        head = self.p.stdout.readline().split()
        if len(head) != 3:
            return None
        data = self.p.stdout.read(int(head[2]) + 1)[:-1]
        return data.decode("utf-8", "replace")

    def close(self):
        self.p.stdin.close()
        self.p.stdout.close()
        self.p.wait(timeout=30)


def _history(repo, ref, path):
    """<ref> 第一父鏈上改過 <path> 的 commit（新→舊）→ [(commit, epoch, 該 commit 改到的列 ID 集合)]。"""
    out = git(repo, "log", "--first-parent", "--diff-merges=first-parent", "-p", "-U0", "--no-color", "--no-ext-diff",
              "--format=%x00%H %ct", ref, "--", path, timeout=300)
    log = []
    for chunk in out.split("\x00")[1:]:
        head, _, diff = chunk.partition("\n")
        c, ct = head.split()
        ids = set()
        for ln in diff.splitlines():
            if ln[:1] in "+-" and not ln.startswith(("+++ ", "--- ")):
                m = backlog.ID_RE.match(ln[1:])
                if m:
                    ids.add(m.group(1))
        log.append((c, int(ct), ids))
    return log


def verdicts(repo, ref, path, tasks):
    """{任務: (狀態, commit, 判定時間 epoch)}；狀態取 <ref>:<path>，時間見檔頭規則 2。
    commit c 之前（第一父）的 backlog＝下一個較舊 commit 的 backlog；c 沒改到該任務的列 → 狀態不變，不必讀全文。"""
    log = _history(repo, ref, path)
    if not log:
        raise GateError(f"{ref} 沒有 {path} 的 commit")
    out, texts = {}, {}
    blobs = Blobs(repo)
    try:
        def st(c, t):
            if c not in texts:
                texts[c] = blobs.get(f"{c}:{path}") or ""
            line = backlog.row(texts[c], t)
            # backlog.STATUSES 不含「作廢」（其他腳本沿用）；gate 另認狀態欄「作廢」（2026-12-20 PROMOTE-GATE-voided）
            return backlog.row_status(line) or ("作廢" if line and any(x.strip() == "作廢" for x in line.split("|")[1:-1]) else None)
        for t in tasks:
            cur = st(log[0][0], t)
            found = log[0]
            for i, (c, ct, ids) in enumerate(log):
                found = (c, ct)
                if t in ids and (i + 1 == len(log) or st(log[i + 1][0], t) != cur):
                    break
            out[t] = (cur, found[0], int(found[1]))
    finally:
        blobs.close()
    return out


def rc_epoch(repo, rc, stamp):
    """(epoch, 說明)：max(部署紀錄 time, rc tag 建立時間)。"""
    tag = git(repo, "for-each-ref", "--format=%(creatordate:unix)", f"refs/tags/{rc}").strip()
    if not tag.isdigit():
        raise GateError(f"找不到 tag {rc}")
    best = int(tag)
    try:
        with open(stamp, encoding="utf-8") as f:
            d = json.load(f)
    except (OSError, ValueError) as e:
        raise GateError(f"讀不到部署紀錄 {stamp}：{e}") from e
    if str(d.get("semver", "")) != rc[1:]:
        raise GateError(f"部署紀錄 {stamp} 的 semver {d.get('semver')!r} 不是 {rc[1:]}")
    try:
        best = max(best, int(time.mktime(time.strptime(str(d.get("time", "")), "%Y-%m-%d %H:%M:%S"))))
    except ValueError:
        pass   # 沒有或格式不符：只用 tag 時間（下限仍成立）
    return best


def fmt(t):
    return time.strftime("%Y-%m-%d %H:%M:%S", time.localtime(t))


def load_plan(repo, plan, ref="main"):
    """計畫全文：plan＝檔案路徑或 <ref>:<路徑>；None → <ref>:docs/releases/next.md；讀不到 → ""。"""
    if plan and os.path.isfile(plan):
        with open(plan, encoding="utf-8", errors="replace") as f:
            return f.read()
    return plan_undeliver.show(repo, plan or f"{ref}:{plan_undeliver.PLAN_REF}")


def _skips(repo, line, rc, ids, path, ref, plan, state, note):
    """主線：{任務: 說明}（只含文件的合併，限 CARRY_LINES）與本版不交付標記 {任務: 理由}。"""
    nd = {}
    if line in promote_carry.CARRY_LINES:
        bl_ids, rx = promote_carry.id_regex(plan_undeliver.show(repo, f"{ref}:{path}"))
        nd, why = promote_carry.doc_only(repo, rc, ids, state, bl_ids, rx)
        if why:
            note(why)
        for t, w in nd.items():
            note(f"{t} 不列入：{w}")
    return nd, plan_undeliver.for_version(load_plan(repo, plan, ref), line)


def _carry(repo, line, rc, r, stale, v, path, ref, note):
    """CARRY_LINES：→ (仍判定早於 rc 的 [(任務, 不沿用原因)], 有效 rc 時間, 說明)；判定早於有效 rc 的任務試沿用原判定。"""
    chain = promote_carry.rc_chain(repo, line, rc)
    if not chain:
        return [(t, f"找不到 v{line} 的 rc 鏈") for t in stale], r, ""
    eff = promote_carry.effective(chain)
    r_eff, label = (r, "") if eff == len(chain) - 1 else (chain[eff][1], f"（tree 同 {chain[eff][0]}）")
    _, rx = promote_carry.id_regex(plan_undeliver.show(repo, f"{ref}:{path}"))
    c = promote_carry.Carry(repo, chain, eff, rx)
    left = []
    for t in stale:
        if v[t][2] >= r_eff:
            note(f"{t} 沿用 {chain[eff][0]} 的判定 {v[t][0]}（{rc} tree 相同）")
            continue
        why = c.why_not(t, v[t][2])
        if why:
            left.append((t, why))
        else:
            note(f"{t} 沿用原判定 {v[t][0]}（判定 {fmt(v[t][2])} {v[t][1][:8]}）")
    return left, r_eff, label


def check(repo, line, rc, hsh, stamp, kind, ids, path=backlog.PATH, ref="main", plan=None, state=None, explain=None, acc=None):
    ids = list(dict.fromkeys(ids))
    if not ids:
        return f"OK {rc[1:]} {hsh}"
    note = explain or (lambda _s: None)
    state = state or os.path.join(os.path.expanduser("~"), ".local", "state", "oh-my-moda")
    carry = kind != "hotfix" and line in promote_carry.CARRY_LINES
    try:
        nd, marked = _skips(repo, line, rc, ids, path, ref, plan, state, note) if kind != "hotfix" else ({}, {})
        want = [t for t in ids if t not in nd]
        v = verdicts(repo, ref, path, want)
        # 本版不交付：PM 對本線版號的決定，視同已判定；狀態又回到 Deployed（已部署、等驗收）時不生效
        mk = {t for t in want if t in marked and v[t][0] != "Deployed"}
        for t in sorted(mk):
            note(f"{t} 本版不交付（{marked[t]}）")
        lp = line_verdict.passed(repo, line, rc, hsh, [t for t in want if t not in mk], path, ref, acc) if kind != "hotfix" else {}
        for t in sorted(lp):
            note(f"{t} {lp[t]}（backlog {v[t][0]}）")
        mk |= set(lp)
        ok = ("Done",) if kind == "hotfix" else ("Done", "Redo")
        # 主線「作廢」＝PM 已判定不交付（2026-12-20 PROMOTE-GATE-voided，coordinator 裁決 A）：視同已判定，且不需晚於 rc 部署再判一次
        void = () if kind == "hotfix" else ("作廢",)
        open_ = [t for t in want if t not in mk and v[t][0] not in ok + void]
        if open_:
            return f"WAIT v{line} 任務尚未{' Done' if kind == 'hotfix' else '驗收判定'}：{' '.join(open_)}"
        r = rc_epoch(repo, rc, stamp)
    except GateError as e:
        return f"WAIT v{line} 無法確認判定時間：{e}"
    stale = [t for t in want if t not in mk and v[t][0] not in void and v[t][2] < r]
    if carry and stale:
        left, r_eff, label = _carry(repo, line, rc, r, stale, v, path, ref, note)
        if left:
            return "WAIT " + "；".join(f"{t} 判定早於 rc（判定 {fmt(v[t][2])} {v[t][1][:8]}，{rc}{label} 部署 {fmt(r_eff)}；不沿用：{why}）"
                                      for t, why in left)
        return f"OK {rc[1:]} {hsh}"
    if stale:
        return "WAIT " + "；".join(f"{t} 判定早於 rc（判定 {fmt(v[t][2])} {v[t][1][:8]}，{rc} 部署 {fmt(r)}）" for t in stale)
    return f"OK {rc[1:]} {hsh}"


def main(argv):
    ap = argparse.ArgumentParser(prog="promote_gate.py")
    for k in ("--repo", "--line", "--rc", "--hash", "--stamp"):
        ap.add_argument(k, required=True)
    ap.add_argument("--kind", choices=("mainline", "hotfix"), required=True)
    ap.add_argument("--ids", default="")
    ap.add_argument("--backlog", default=backlog.PATH)
    ap.add_argument("--ref", default="main")
    ap.add_argument("--plan", default=None)
    ap.add_argument("--state", default=None)
    ap.add_argument("--acceptance", default=None)
    ap.add_argument("--explain", action="store_true")
    a = ap.parse_args(argv)
    say = (lambda m: print(f"EXPLAIN {m}", file=sys.stderr)) if a.explain else None
    print(check(a.repo, a.line, a.rc, a.hash, a.stamp, a.kind, a.ids.split(), a.backlog, a.ref, a.plan, a.state, say, a.acceptance))
    return 0


if __name__ == "__main__":
    sys.exit(main(sys.argv[1:]))
