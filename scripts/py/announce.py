#!/usr/bin/env -S python3 -I
"""送 coordinator【版本更新】（PM 用；只用標準庫）。

用法：announce.py <tag> [--to wD:p12] [--dry-run] [--force] [--repo <路徑>]
同一 tag、同一收件 pane、全文相同 → 不重送（<repo>/docs/coordination/.pump/announced-<tag>-<pane> 記全文 sha256；2026-12-16 v0.6.0 通知送了兩次）；--force 強制重送。

內容全部取自事實來源，不經 shell 組字串（changelog 的反引號、$()、引號原樣送達）：
  - changelog：<repo> 的 main 上 docs/changelog.md 的 `## [oh my jet ]<tag>` 段落（release_notes.notes）
  - 部署：~/.local/state/oh-my-moda/deployed.json，或並行槽 lines/vX.Y.Z/deployed.json
    （rc tag 須 semver 完全相同；正式版 tag 須 X.Y.Z 相同）
  - 教學：main 上 docs/usage.md 中提到本版各任務 ID 的段落標題
  - 任務狀態（正式版）：main 上 oh-my-moda/docs/requirements/backlog.md。Redo 的任務不是本版功能：段落以 release_notes.render
    集中到「### 未通過驗收，待重做」，第一行「任務」只列功能、另列「未通過驗收，待重做」，不查教學段落
  - 下載／安裝（正式版 tag、主執行檔）：部署紀錄 semver＝X.Y.Z → 已換成 GitHub Release 正式版 asset；
    仍是 rc → 列正式版 asset 網址與 --version，說明推進器規則 1g（install_release.py）驗證後換版。rc tag 與並行槽照舊。
送出：subprocess 以陣列參數執行 `herdr agent prompt <pane> <全文>`；--dry-run 只印全文。

送出前自我檢查，任一項不符 → `ANNOUNCE FAIL <原因>`（exit 1），不送：
  找不到該版 changelog 段落／段落內沒有任務行／找不到相符的部署紀錄／段落標題的部署 hash 與部署紀錄不符／
  全文含字面 \\n／引用的 REQ 路徑不存在／使用者可見的任務在 usage.md 沒有教學段落／
  正式版段落把 backlog 為 Redo 的任務寫在功能清單（須由 PM 移到「### 未通過驗收，待重做」下，凍結在 changelog；
  否則任務日後改 Done 時 Release 內文會把它當成本版功能）。
  正式版段落把出版計畫標記「本版不交付」（plan_undeliver.py）的任務寫在功能清單 → 請 PM 移到「### 本版不交付」下並寫理由；
  第一行另列「本版不交付：…」，不查這些任務的教學段落。
  rc 段落把「含前版任務」寫在功能清單：出版報告 main:docs/releases/<tag>.md 的「含前版任務」有、「任務」沒有，
  backlog 為 Redo，且 Redo 判定早於本 rc 部署（判定時間同 promote_gate.verdicts，rc 時間同 promote_gate.rc_epoch；
  無法確認時從嚴）→ 同樣請 PM 移到「### 未通過驗收，待重做」（2026-12-20：v0.8.0-rc.1 誤列 SA-089／093／203；
  本 rc 新合入的任務尚待重新驗收，照舊不依 backlog 判斷。規則見 rc_prior_redo.py）。
最後一行：`ANNOUNCE OK <tag> → <pane>[（dry-run，未送出）|（同內容已送過，不重送；要重送加 --force）]` 或 `ANNOUNCE FAIL <原因>`。
"""
import argparse
import hashlib
import json
import os
import re
import subprocess
import sys

sys.path.append(os.path.dirname(os.path.abspath(__file__)))
import backlog  # noqa: E402
import install_release  # noqa: E402
import ommd_version  # noqa: E402
import plan_undeliver  # noqa: E402
import rc_prior_redo  # noqa: E402
import release_notes  # noqa: E402

ROOT = "/home/ubuntu/Workspace/oh-my-moda"
REF = "main"
TASK_RE = re.compile(r"^\s*-\s+([A-Z][A-Z0-9]*(?:-[A-Za-z0-9]+)+)\s*[:：]", re.M)
REQ_RE = re.compile(r"[\w./-]*REQ-[\w.-]*\.md")
HEAD_RE = re.compile(r"^(#{1,6})\s+(.*?)\s*$")
INTERNAL = "無使用者可見變化"


class Fail(Exception):
    pass


def git(repo, *args):
    return subprocess.run(["git", "-C", repo, *args], capture_output=True, text=True, timeout=30, check=False)


def show(repo, path):
    r = git(repo, "show", f"{REF}:{path}")
    if r.returncode != 0:
        raise Fail(f"讀不到 {REF}:{path}")
    return r.stdout


def task_lines(body):
    """段落中 `- <TaskID>: …` 行，依出現順序 {TaskID: 該行}（同一 ID 取第一行）。"""
    out = {}
    for m in TASK_RE.finditer(body):
        out.setdefault(m.group(1), body[m.start():].split("\n", 1)[0])
    return out


def id_pattern(task):
    return re.compile(r"(?<![A-Za-z0-9-])" + re.escape(task) + r"(?![A-Za-z0-9])")


def usage_titles(usage, task):
    """回傳 usage.md 中標題或內文提到 task 的段落標題（去重、依出現順序）；程式碼區塊內的 # 不算標題。"""
    pat, titles, cur, fence = id_pattern(task), [], None, False
    for line in usage.splitlines():
        if line.lstrip().startswith("```"):
            fence = not fence
        m = None if fence else HEAD_RE.match(line)
        if m:
            cur = m.group(2)
        if cur is not None and pat.search(line) and cur not in titles:
            titles.append(cur)
    return titles


def find_deploy(state, tag):
    (x, y, z), rc = release_notes.parse(tag)
    base = f"{x}.{y}.{z}"
    for path in (os.path.join(state, "deployed.json"), os.path.join(state, "lines", f"v{base}", "deployed.json")):
        try:
            with open(path, encoding="utf-8") as f:
                d = json.load(f)
        except (OSError, ValueError):
            continue
        semver = str(d.get("semver", ""))
        if (semver == tag[1:]) if rc is not None else (semver.split("-")[0] == base):
            return path, d
    raise Fail(f"找不到 {tag} 的部署紀錄（{state}/deployed.json 或 lines/v{base}/deployed.json 的 semver 不符）")


def req_missing(repo, body):
    missing = []
    for p in sorted(set(REQ_RE.findall(body))):
        if p.startswith("/"):
            rel = os.path.relpath(p, repo) if p.startswith(repo.rstrip("/") + "/") else None
            ok = git(repo, "cat-file", "-e", f"{REF}:{rel}").returncode == 0 if rel else os.path.isfile(p)
        else:
            ok = git(repo, "cat-file", "-e", f"{REF}:{p}").returncode == 0
        if not ok:
            missing.append(p)
    return missing


def prior_redo(tag, repo, ids, dpath, dep):
    """rc：功能清單裡「含前版任務」（不在本 rc「任務」行）、backlog Redo 且判定早於部署的任務 → Fail（rc_prior_redo.py）。"""
    r = git(repo, "show", f"{REF}:docs/releases/{tag}.md")
    rep = r.stdout if r.returncode == 0 else None
    if rep is None or not (set(ids) & rc_prior_redo.report_ids(rep)[1]):
        return
    bad = rc_prior_redo.stale(repo, REF, tag, ids, rep, backlog.statuses(show(repo, backlog.PATH)), dpath, dep)
    if bad:
        raise Fail(f"{'；'.join(f'{t}（{why}）' for t, why in bad)}：rc 出版報告「含前版任務」帶入、backlog 已是 Redo，"
                   f"不得列為本版功能：請在 ## {tag} 段落把它移到「### {release_notes.REDO_TITLE}」下")


def undelivered(tag, repo, main):
    """正式版：功能清單列出出版計畫標記「本版不交付」的任務 → Fail（plan_undeliver.py；計畫取 v<版號>-plan.md 與 next.md）。"""
    if release_notes.parse(tag)[1] is not None:
        return
    marked = plan_undeliver.for_version(plan_undeliver.released_plan(repo, REF, tag[1:]), tag[1:])
    bad = [t for t in task_lines(main) if t in marked]
    if bad:
        raise Fail(f"{'；'.join(f'{t}（{marked[t]}）' for t in bad)} 在出版計畫標記本版不交付，不得列為本版功能："
                   f"請在 ## {tag} 段落把它移到「### {release_notes.UNDELIVERED_TITLE}」下並寫理由")


def build(tag, repo, state):
    if release_notes.parse(tag) is None:
        raise Fail(f"tag 格式不符：{tag!r}（須為 vX.Y.Z 或 vX.Y.Z-rc.N）")
    changelog = show(repo, "docs/changelog.md")
    body = release_notes.notes(tag, changelog)
    if body is None:
        raise Fail(f"{REF}:docs/changelog.md 找不到 ## {tag} 段落")
    if "\\n" in body:
        raise Fail(f"## {tag} 段落含字面 \\n（應為真換行）")
    head = release_notes.head_re(tag)
    heading = next(ln for ln in changelog.splitlines() if head.match(ln))
    status = backlog.statuses(show(repo, backlog.PATH)) if release_notes.parse(tag)[1] is None else None
    rest, _, und_ids = release_notes.split_undelivered(body)
    main, _, redo_ids, moved = release_notes.split_redo(rest, status)
    if moved:
        raise Fail(f"{'、'.join(moved)} 在 backlog 是 Redo（驗收未通過），不得列為本版功能："
                   f"請在 ## {tag} 段落把它移到「### {release_notes.REDO_TITLE}」下")
    undelivered(tag, repo, main)
    body = release_notes.render(tag, body, status)
    tlines = task_lines(main)
    ids = list(tlines)
    if not ids and not redo_ids and not und_ids:
        raise Fail(f"## {tag} 段落沒有任務行（- <TaskID>: …）")

    dpath, dep = find_deploy(state, tag)
    dhash = str(dep.get("hash", ""))
    if not dhash:
        raise Fail(f"{dpath} 沒有 hash")
    m = re.search(r"部署\s+([0-9a-f]{7,40})", heading)
    if m and not (m.group(1).startswith(dhash) or dhash.startswith(m.group(1))):
        raise Fail(f"changelog 標題的部署 {m.group(1)} 與部署紀錄 {dhash}（{dpath}）不符")
    if release_notes.parse(tag)[1] is not None:
        prior_redo(tag, repo, ids, dpath, dep)

    missing = req_missing(repo, body)
    if missing:
        raise Fail(f"REQ 路徑不存在：{'、'.join(missing)}")

    usage = show(repo, "docs/usage.md")
    teach, noteach = [], []
    for t in ids:
        if INTERNAL in tlines[t]:
            continue
        titles = usage_titles(usage, t)
        if titles:
            teach.append("、".join(f"「{x}」" for x in titles) + f"（{t}）")
        else:
            noteach.append(t)
    if noteach:
        raise Fail(f"{REF}:docs/usage.md 沒有使用方式教學段落：{'、'.join(noteach)}")

    tags = [tag]
    tr = git(repo, "tag", "--points-at", dhash)
    tags += [x for x in tr.stdout.split() if x.startswith("deploy-")] if tr.returncode == 0 else []
    line_slot = dpath != os.path.join(state, "deployed.json")
    binpath = dep.get("path") or "~/.cargo/bin/ommd"
    rollback = ("並行槽部署不支援 --rollback" if line_slot
                else f"退回上一版：bash {repo}/scripts/deploy-ommd.sh --rollback")
    install = f"本機已更新 {binpath}（{binpath} --version 確認）"
    if not line_slot and release_notes.parse(tag)[1] is None:   # 正式版：主執行檔應是 GitHub Release 的正式版 asset
        asset = f"ommd-{tag}-{install_release.TRIPLE}.tar.gz"
        url = f"https://github.com/{install_release.REPO}/releases/download/{tag}/{asset}"
        want = ommd_version.like(str(dep.get("version") or ""), tag[1:])   # 正式版 asset 與同線 rc 同格式（REBRAND-version-check）
        want = want or ommd_version.expected(tag[1:])
        if str(dep.get("semver", "")) == tag[1:]:
            install = (f"本機主執行檔已換成正式版 {binpath}（{dep.get('version', '?')}；來源 GitHub Release {tag} 的 {asset}，"
                       f"已驗 sha256／attestation）")
        else:
            install = (f"正式版 asset {url}（--version 為 {want}）；本機 {binpath} 目前仍是 {dep.get('version', '?')}，"
                       f"推進器規則 1g（scripts/py/install_release.py）驗證後換成正式版")
    text = (
        f"【版本更新】{release_notes.title(tag)}（部署 {dhash}，執行檔 {dep.get('version', '?')}，tag {'、'.join(tags)}），任務 {'、'.join(ids) or '無'}"
        f"{'；' + release_notes.REDO_TITLE + '：' + '、'.join(redo_ids) if redo_ids else ''}"
        f"{'；' + release_notes.UNDELIVERED_TITLE + '：' + '、'.join(und_ids) if und_ids else ''}。\n"
        f"changelog：\n{heading}\n{body}\n"
        f"使用方式教學：{repo}/docs/usage.md 的 {'；'.join(teach) if teach else '（本版無使用者可見變化，無教學段落）'}。\n"
        f"下載／安裝：{install}；{rollback}"
    )
    if "\\n" in text:
        raise Fail("全文含字面 \\n（changelog 段落應為真換行）")
    return text


class Parser(argparse.ArgumentParser):
    def error(self, message):
        raise Fail(f"用法：announce.py <tag> [--to wD:p12] [--dry-run]（{message}）")


def main(argv):
    ap = Parser(prog="announce.py", add_help=False)
    ap.add_argument("tag")
    ap.add_argument("--to", default="wD:p12")
    ap.add_argument("--dry-run", action="store_true")
    ap.add_argument("--force", action="store_true")
    ap.add_argument("--repo", default=ROOT)
    try:
        a = ap.parse_args(argv)
        if not re.fullmatch(r"[\w-]+:[\w-]+", a.to):
            raise Fail(f"--to 格式不符：{a.to!r}")
        state = os.path.join(os.path.expanduser("~"), ".local", "state", "oh-my-moda")
        text = build(a.tag, os.path.abspath(a.repo), state)
        print(text)
        if a.dry_run:
            print(f"ANNOUNCE OK {a.tag} → {a.to}（dry-run，未送出）")
            return 0
        sent = os.path.join(os.path.abspath(a.repo), "docs", "coordination", ".pump", f"announced-{a.tag}-{a.to.replace(':', '_')}")
        digest = hashlib.sha256(text.encode()).hexdigest()
        try:
            if open(sent, encoding="utf-8").read().strip() == digest and not a.force:
                print(f"ANNOUNCE OK {a.tag} → {a.to}（同內容已送過，不重送；要重送加 --force）")
                return 0
        except OSError:
            pass
        try:
            r = subprocess.run(["herdr", "agent", "prompt", a.to, text], capture_output=True, text=True,
                               timeout=60, check=False)
        except (OSError, subprocess.TimeoutExpired) as e:
            raise Fail(f"herdr 執行失敗：{e}")
        if r.stdout.strip():
            print(r.stdout.strip())
        if r.returncode != 0:
            raise Fail(f"herdr exit {r.returncode}：{r.stderr.strip()[:200]}")
        try:
            os.makedirs(os.path.dirname(sent), exist_ok=True)
            with open(sent, "w", encoding="utf-8") as f:
                f.write(digest + "\n")
        except OSError:
            pass
        print(f"ANNOUNCE OK {a.tag} → {a.to}")
        return 0
    except Fail as e:
        print(f"ANNOUNCE FAIL {e}")
        return 1


if __name__ == "__main__":
    sys.exit(main(sys.argv[1:]))
