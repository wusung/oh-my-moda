#!/usr/bin/env -S python3 -I
"""正式版門檻（promote_gate.py）的 v0.8.0／v0.9.0／v0.10.0 規則：沿用原判定、只含文件的合併不算交付（2026-12-23 PROMOTE-GATE-not-delivered）。

只對 CARRY_LINES 的主線生效（第一個 PR 只開 v0.8.0）。hotfix 一律不套用。
v0.9.0 開放（coordinator 2026-12-23，依 rel-triage 11:00 第 3 點核對，handoff/RELEASE-backport-ids-coordinator.md）：
  rc.9 報告「任務」漏列 D-164、D-165、D-123、D-128、D-122、D-075，均已有 PM 判定、回歸 PASS 或只改測試，
  以人工核對代替「先補門檻」。
v0.10.0 開放（coordinator 2026-12-24，handoff/RELEASE-backport-ids-coordinator.md）：PM 同意「#705 合入後即可開」；
  「缺陷＠版號」標記已上線（D-065、D-084、D-094、D-105 標 @0.10.0 本版不交付，3ba622b84），D-105 不再靠舊判定擋版；
  #705 起門檻依本線 PM 判定（line_verdict.py）放行回移任務。rel-triage 以 main ddb60f41a 試算 OK 0.10.0-rc.6 c840e208b、picks=0 reverts=0。

一、沿用原判定（carry）
  rc 鏈＝本線 v<X.Y.Z>-rc.N（N ≤ 本 rc），時間＝tag 建立時間（tag 在部署 PASS 後才建）。
  1. tree 相同：本 rc 與前一個 rc 的 tree 相同（例 v0.8.0-rc.18＝rc.17，tree 3a43d4d7f）→ 一路往前併到最早的同 tree rc（有效 rc），
     判定只需晚於有效 rc（PM 2026-12-23 V080RC18-carryover：tree 相同一律沿用前一個 rc 的判定，含通過與未通過）。
  2. 判定早於有效 rc 時：判定當時的 rc＝本線 tag 時間 ≤ 判定時間的最新 rc（R_k）。沿用條件：
     - 有 R_k：判定早於本線 rc.1（當時部署的是他線 rc 或舊正式版）→ 不沿用（coordinator 裁決：保守，不沿用他線的判定）；
     - R_k 是有效 rc 的祖先（release 分支線性）；
     - R_k..有效 rc 之間沒有任何提交訊息提到該任務（cherry-pick 帶入、revert 撤回、backport 都會帶 Task ID）。
     其他任務的改動造成的退步由既有的回歸條件把關。
二、只含文件的合併不算交付（doc-only）
  本 rc 合併清單（<state>/release/manifest/<rc>.txt，release.sh 寫；沒有清單 → 不套用，從嚴）中屬於該任務的 main 合併
  （分支名經 main_merges／task_ids 解析出的 Task ID）全部沒動到產品程式碼（oh-my-moda/ 下 docs/、handoff/、tests/acceptance/、頂層 *.md 以外），
  且清單中動到產品程式碼的合併訊息、本 rc 內不在任何正式版 tag 的非 merge、非 revert 產品程式提交（含 release 分支上的 cherry-pick／backport、
  舊流程直接提交到 main 的實作）的訊息都沒有提到它 → 門檻不列它（例 SA-070：只有 PR #161 文件合併）。
  出版報告「- 任務：」不改（release.sh own／OWNER 歸線用），只在門檻過濾。
"""
import os
import re
import subprocess
import sys

sys.path.append(os.path.dirname(os.path.abspath(__file__)))   # -I 不含腳本目錄
import main_merges  # noqa: E402
import task_ids  # noqa: E402

CARRY_LINES = frozenset({"0.8.0", "0.9.0", "0.10.0"})
NON_PRODUCT = ("oh-my-moda/docs/", "oh-my-moda/handoff/", "oh-my-moda/tests/acceptance/")   # 驗收腳本是 qa 產物，不是產品程式
PRODUCT_SPEC = ("oh-my-moda/", ":(exclude)oh-my-moda/docs/", ":(exclude)oh-my-moda/handoff/", ":(exclude)oh-my-moda/tests/acceptance/",
                ":(exclude,glob)oh-my-moda/*.md")


def run(repo, *args, timeout=120):
    """→ (returncode, stdout)；啟動失敗或逾時 → (-1, "")。"""
    try:
        p = subprocess.run(["git", "-C", repo, *args], capture_output=True, text=True, errors="replace", timeout=timeout, check=False)
    except (OSError, subprocess.TimeoutExpired):
        return -1, ""
    return p.returncode, p.stdout


def is_product(path):
    if not path.startswith("oh-my-moda/") or path.startswith(NON_PRODUCT):
        return False
    return not (path.count("/") == 1 and path.endswith(".md"))


def id_regex(backlog_text):
    ids = {m.group(1) for m in map(task_ids.RE_ROW.match, backlog_text.splitlines()) if m and task_ids.RE_ID.match(m.group(1))}
    return ids, re.compile(task_ids.pattern(ids))


def rc_chain(repo, line, rc):
    """本線 rc（N ≤ 本 rc）→ [(tag, epoch, commit, tree)]，依 N 遞增；讀不到 → []。"""
    m = re.match(r"^v(\d+\.\d+\.\d+)-rc\.(\d+)$", rc)
    if not m or m.group(1) != line:
        return []
    rc_n, out = int(m.group(2)), []
    _, refs = run(repo, "for-each-ref", "--format=%(refname:short) %(creatordate:unix)", f"refs/tags/v{line}-rc.*")
    for ln in refs.splitlines():
        tag, _, ep = ln.partition(" ")
        n = re.match(rf"^v{re.escape(line)}-rc\.(\d+)$", tag)
        if n and int(n.group(1)) <= rc_n and ep.isdigit():
            out.append((int(n.group(1)), tag, int(ep)))
    out.sort()
    if not out or out[-1][1] != rc:
        return []
    rc_, revs = run(repo, "rev-parse", *[f"{t}^{{commit}}" for _, t, _ in out], *[f"{t}^{{tree}}" for _, t, _ in out])
    revs = revs.split()
    if rc_ != 0 or len(revs) != 2 * len(out):
        return []
    return [(t, ep, revs[i], revs[len(out) + i]) for i, (_, t, ep) in enumerate(out)]


def effective(chain):
    """tree 與前一個 rc 相同就往前併 → 有效 rc 的索引。"""
    i = len(chain) - 1
    while i > 0 and chain[i - 1][3] == chain[i][3]:
        i -= 1
    return i


class Carry:
    """判定早於有效 rc 的任務能否沿用原判定。"""

    def __init__(self, repo, chain, eff, rx):
        self.repo, self.chain, self.eff, self.rx, self._touch = repo, chain, eff, rx, {}

    def touched(self, k):
        """R_k..有效 rc 的提交訊息提到的 Task ID → {ID: commit}。"""
        if k not in self._touch:
            a, b = self.chain[k][2], self.chain[self.eff][2]
            rc, out = run(self.repo, "log", "--format=%x00%H%x01%B", f"{a}..{b}")
            got = {}
            for chunk in out.split("\x00")[1:] if rc == 0 else []:
                h, _, msg = chunk.partition("\x01")
                for t in self.rx.findall(msg):
                    got.setdefault(t, h)
            self._touch[k] = got if rc == 0 else None
        return self._touch[k]

    def why_not(self, task, when):
        """→ None（沿用）或不沿用的原因。"""
        ks = [i for i in range(self.eff) if self.chain[i][1] <= when]
        if not ks:
            return f"判定早於本線第一個 rc {self.chain[0][0]}，不沿用他線或舊版的判定"
        k = ks[-1]
        src, dst = self.chain[k][0], self.chain[self.eff][0]
        if run(self.repo, "merge-base", "--is-ancestor", self.chain[k][2], self.chain[self.eff][2])[0] != 0:
            return f"{src} 不是 {dst} 的祖先"
        got = self.touched(k)
        if got is None:
            return f"讀不到 {src}..{dst} 的提交"
        if task in got:
            return f"{src} 之後 {got[task][:9]} 帶入或撤回 {task}"
        return None


def _manifest(state, rc):
    try:
        with open(os.path.join(state, "release", "manifest", f"{rc}.txt"), encoding="utf-8") as f:
            return [ln.split()[0] for ln in f if ln.strip()]
    except OSError:
        return None


def doc_only(repo, rc, tasks, state, ids, rx):
    """→ ({任務: 說明}, 註記)：本 rc 內該任務的合併都沒動到產品程式碼的任務。"""
    merges = _manifest(state, rc)
    if merges is None:
        return {}, f"沒有 {rc} 的合併清單，不套用「只含文件的合併」"
    rc_, out = run(repo, "log", "--no-walk=unsorted", "--diff-merges=first-parent", "--name-only",
                   "--format=%x00%H%x01%s%x01%B%x02", *merges, timeout=300) if merges else (0, "")
    if rc_ != 0:
        return {}, f"讀不到 {rc} 合併的改動檔案，不套用「只含文件的合併」"
    own, delivered = {}, set()
    for chunk in out.split("\x00")[1:]:
        head, _, files = chunk.partition("\x02")
        h, subj, msg = (head.split("\x01") + ["", ""])[:3]
        b = main_merges.branch_of(subj)
        c = main_merges.classify(b) if b else None
        t = task_ids.resolve(c[1], ids) if c and c[0] == "task" else ""
        if t:
            own.setdefault(t, []).append(h)
        if any(is_product(f) for f in files.split()):
            delivered.update([t] if t else [])
            delivered.update(rx.findall(msg))
    _, tags = run(repo, "tag", "-l", "v*")
    finals = [t for t in tags.split() if re.match(r"^v\d+\.\d+\.\d+$", t)]
    rc_, out = run(repo, "log", "--no-merges", "--format=%x00%s%x01%B", rc, "--not", *finals, "--", *PRODUCT_SPEC, timeout=300)
    if rc_ != 0:
        return {}, f"讀不到 {rc} 的程式提交，不套用「只含文件的合併」"
    for chunk in out.split("\x00")[1:]:
        subj, _, msg = chunk.partition("\x01")
        if not subj.startswith('Revert "'):
            delivered.update(rx.findall(msg))
    res = {t: f"{rc} 內的合併只含文件（{' '.join(h[:9] for h in own[t])}）" for t in tasks if t in own and t not in delivered}
    return res, ""
