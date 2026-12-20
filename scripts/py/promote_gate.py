#!/usr/bin/env -S python3 -I
"""正式版條件「任務判定」（release.sh promote_check 唯一呼叫；只用標準庫、唯讀）。

用法：promote_gate.py --repo <repo> --line <X.Y.Z> --rc <vX.Y.Z-rc.N> --hash <部署 hash> --stamp <deployed.json>
                      --kind mainline|hotfix --ids "<本 rc 任務…>" [--backlog <相對路徑>] [--ref main]

規則（2026-12-09，handoff/PROMOTE-STALE-VERDICT-lead.md：v0.4.0-rc.1 部署 9 分鐘就打正式版，SA-200 的 Redo 是兩天前對舊程式碼的判定）：
  1. 狀態取 <ref>:<backlog>（已 commit 的 backlog；工作樹未 commit 的改動不算）。主線須 Done 或 Redo，hotfix 須 Done。
  2. 判定時間＝<ref> 第一父鏈上，該列狀態「變成目前值」的 commit 的 committer 時間：從最新往回走改過 backlog 的 commit，
     狀態一直等於目前值的最舊那一個。只改備註、不改狀態（例：coordinator 修復斷行的列）不算新判定；
     流程上 rc 部署後 lead 先標 Deployed、PM 再標 Done／Redo（lifecycle.md 原 §4.2 C），所以對新 rc 的判定一定有一次狀態變更。
  3. rc 時間＝max(部署紀錄 time, rc tag 建立時間)。部署紀錄＝stamp_for 已驗證的 deployed.json（主執行檔或並行槽；semver 須＝本 rc）：
     它就是條件①「已部署」用的那份紀錄、結構化欄位、重新部署只會更晚；patrol.log 是自由文字、措辭會變、可被任何角色追加。
     rc tag 由 release.sh 在部署 PASS 後才建，時間在 git 裡，作為下限：部署紀錄 time 缺漏或被改早都不會讓舊判定過關。
  4. 判定時間 >= rc 時間才算數；早於 rc 的一律視為未判定。
最後一行（唯一一行）：`OK <X.Y.Z-rc.N> <hash>`｜`WAIT v<X.Y.Z> 任務尚未驗收判定：…`（hotfix：`任務尚未 Done：…`）｜
  `WAIT <任務> 判定早於 rc（判定 <時間> <commit7>，<rc> 部署 <時間>）[；<任務> …]`｜`WAIT v<X.Y.Z> 無法確認判定時間：<原因>`。exit 0。
"""
import argparse
import json
import os
import subprocess
import sys
import time

sys.path.append(os.path.dirname(os.path.abspath(__file__)))   # -I 不含腳本目錄
import backlog  # noqa: E402


class GateError(Exception):
    pass


def git(repo, *args):
    try:
        p = subprocess.run(["git", "-C", repo, *args], capture_output=True, text=True, errors="replace", timeout=60, check=False)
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


def verdicts(repo, ref, path, tasks):
    """{任務: (狀態, commit, 判定時間 epoch)}；狀態取 <ref>:<path>，時間見檔頭規則 2。"""
    log = [ln.split() for ln in git(repo, "log", "--first-parent", "--format=%H %ct", ref, "--", path).splitlines() if ln.strip()]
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
            for c, ct in log:
                if st(c, t) != cur:
                    break
                found = (c, ct)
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


def check(repo, line, rc, hsh, stamp, kind, ids, path=backlog.PATH, ref="main"):
    ids = list(dict.fromkeys(ids))
    if not ids:
        return f"OK {rc[1:]} {hsh}"
    try:
        v = verdicts(repo, ref, path, ids)
        ok = ("Done",) if kind == "hotfix" else ("Done", "Redo")
        # 主線「作廢」＝PM 已判定不交付（2026-12-20 PROMOTE-GATE-voided，coordinator 裁決 A）：視同已判定，且不需晚於 rc 部署再判一次
        void = () if kind == "hotfix" else ("作廢",)
        open_ = [t for t in ids if v[t][0] not in ok + void]
        if open_:
            return f"WAIT v{line} 任務尚未{' Done' if kind == 'hotfix' else '驗收判定'}：{' '.join(open_)}"
        r = rc_epoch(repo, rc, stamp)
    except GateError as e:
        return f"WAIT v{line} 無法確認判定時間：{e}"
    stale = [f"{t} 判定早於 rc（判定 {fmt(v[t][2])} {v[t][1][:8]}，{rc} 部署 {fmt(r)}）" for t in ids if v[t][0] not in void and v[t][2] < r]
    if stale:
        return "WAIT " + "；".join(stale)
    return f"OK {rc[1:]} {hsh}"


def main(argv):
    ap = argparse.ArgumentParser(prog="promote_gate.py")
    for k in ("--repo", "--line", "--rc", "--hash", "--stamp"):
        ap.add_argument(k, required=True)
    ap.add_argument("--kind", choices=("mainline", "hotfix"), required=True)
    ap.add_argument("--ids", default="")
    ap.add_argument("--backlog", default=backlog.PATH)
    ap.add_argument("--ref", default="main")
    a = ap.parse_args(argv)
    print(check(a.repo, a.line, a.rc, a.hash, a.stamp, a.kind, a.ids.split(), a.backlog, a.ref))
    return 0


if __name__ == "__main__":
    sys.exit(main(sys.argv[1:]))
