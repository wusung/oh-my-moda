#!/usr/bin/env -S python3 -I
"""每日 Done 稽核（scripts/done-audit.sh）①②③⑤⑥ 的出版線退路（2026-12-23 DONE-AUDIT-release-lines）。

起因：lead 裁決 2026-12-23 Done 稽核 30 項（docs/coordination/done-audit-decisions-20261223.md）：
  D-122、D-123、D-128、D-164、D-165 的修正經 `RELEASE-v0.8.0-*` 分支的 PR 合入 main（#617、#618、#628、#656），
  PR 紀錄、測試報告、QA 報告的檔名是分支名（RELEASE-v0.8.0-d122-test），不含任務 ID → ②③⑤⑥ 找不到；
  D-160 只修 v0.8.0 線（main 由 SA-203 修正），main 沒有 commit → ①～⑥ 全部 ❌。
done-audit.sh 原有判定不成立時才呼叫本檔，只會把 ❌ 改成 ✅，不會反向。

任務 ↔ 出版分支 PR：handoff/（含 archive/）`RELEASE-v*-merge-platform*.md` 且已合入（merge_record.merged）的 PR 紀錄，
  其「**標題：**」或 PR 內非 merge commit（合併 commit 第一親代..第二親代；找不到合併 commit 時 main..Head）的
  標題開頭列有該 ID（`D-164、D-165: …`、`D-122: …`；標題中段提到的 ID 不算）。紀錄的 slug＝「**Task ID:**」欄（無則檔名去掉 -merge-platform…）。
任務 ↔ 版本線（只修單一線的修正）：版本＝本機分支 `<ID>-backport-v<X.Y.Z>`、backport 登記檔
  （~/.local/state/oh-my-moda/release/backports，第 2 欄 ID、第 3 欄版本）、release 報告 docs/releases/v<X.Y.Z>*.md
  的 cherry-pick 清單（`<ID>-backport-v<X.Y.Z>`）或 commit 清單（`<sha> <ID>: …`）；該線 tag（`v<X.Y.Z>`、`v<X.Y.Z>-rc.*`）
  中不在 main、改到 crates／Cargo.*、標題開頭為該 ID 的 commit＝線上修正。不查 main。
已知部署 hash：deployed.json 的 hash、main 上「deploy: ommd @ <hash>」commit、release 報告「DEPLOY PASS <hash>」、
  該任務驗收檔的「部署 [ommd @] <hash>」。

用法：done_line.py --root R code|test|qa|merged|deployed <ID>   成立 exit 0 並印一行理由；否則 exit 1
  code（①）    出版分支 PR 的合併 commit 對第一親代改到 crates／Cargo.*；或有線上修正
  test（②）    main 有出版分支 PR 的 docs/test-reports/<slug>.md
  qa（③）      main 有出版分支 PR 的 docs/qa/<slug>.md
  merged（⑤）  有已合入的出版分支 PR；或有線上修正（該線 rc tag 已含）
  deployed（⑥）出版分支 PR 的合併／Head／ID 開頭的 commit、backport 登記的 head 或線上修正，是任一已知部署 hash 的祖先
"""
import argparse
import json
import re
import sys
import os
from pathlib import Path

sys.path.append(os.path.dirname(os.path.abspath(__file__)))   # -I 不含腳本目錄
import acc_stale  # noqa: E402
import done_facts  # noqa: E402
import merge_record  # noqa: E402
import pr_lib as L  # noqa: E402

ID = r"[A-Z]+-\d+[a-z]?"
LEAD_RE = re.compile(rf"^\s*((?:{ID})(?:\s*[、,，/&＋+]\s*{ID})*)(?=[\s:：(（-]|$)")
TITLE_RE = re.compile(r"(?m)^\*\*標題[：:]\*\*\s*(.+)$")
VER = r"\d+\.\d+\.\d+"
DEPLOY_PASS_RE = re.compile(r"DEPLOY PASS ([0-9a-f]{7,40})\b")
ACC_DEPLOY_RE = re.compile(r"部署\s*(?:`?ommd`?\s*@\s*)?`?([0-9a-f]{7,40})\b")
BACKPORTS = done_facts.STAMP.parent / "release" / "backports"


def lead_ids(subject):
    """標題開頭列的任務 ID（`D-164、D-165: …` → [D-164, D-165]）。"""
    m = LEAD_RE.match(subject or "")
    return re.findall(ID, m.group(1)) if m else []


def release_records(ctx):
    out = []
    for d in (ctx.handoff, ctx.handoff / "archive"):
        out += sorted(d.glob("RELEASE-v*-merge-platform*.md")) if d.is_dir() else []
    return out


def slug(p):
    m = done_facts.TASK_RE.search(merge_record.read(p))
    return m.group(1) if m else re.sub(r"-merge-platform.*$", "", p.stem)


def pr_commits(ctx, p):
    """→ (合併 commit 或 None, [(sha, 標題)…])：PR 內的非 merge commit。"""
    m = done_facts.merge_commit_of(ctx, p)
    h = done_facts.record_head(p)
    rng = [f"{m}^1..{m}^2"] if m else ([h, "--not", "main"] if h else None)
    if not rng:
        return m, []
    rc, o, _ = ctx.git("log", "--no-merges", "--format=%H %s", *rng)
    return m, [tuple(ln.split(" ", 1)) for ln in o.splitlines() if " " in ln] if rc == 0 else []


def release_prs(ctx, i):
    """該任務已合入的出版分支 PR → [(紀錄, slug, 合併 commit, [ID 開頭的 commit])]。"""
    out = []
    for p in release_records(ctx):
        if not merge_record.merged(ctx.root, p)[0]:
            continue
        m, cs = pr_commits(ctx, p)
        mine = [c for c, s in cs if i in lead_ids(s)]
        t = TITLE_RE.search(merge_record.read(p))
        if mine or (t and i in lead_ids(t.group(1))):
            out.append((p, slug(p), m, mine))
    return out


def on_main(ctx, rel):
    return any(ctx.git("cat-file", "-e", f"main:{d}{rel}")[0] == 0 for d in ("", f"{ctx.rs}/"))


def main_files(ctx, d, pattern):
    """main 上 <d>（兩種前綴）中符合 pattern 的檔 → [(路徑, 內容)]。"""
    out = []
    for pre in ("", f"{ctx.rs}/"):
        rc, o, _ = ctx.git("ls-tree", "--name-only", f"main:{pre}{d}")
        for n in o.split() if rc == 0 else []:
            if re.fullmatch(pattern, n):
                rc2, t, _ = ctx.git("show", f"main:{pre}{d}/{n}")
                out.append((n, t if rc2 == 0 else ""))
    return out


def backport_rows(i):
    try:
        lines = BACKPORTS.read_text(encoding="utf-8").splitlines()
    except OSError:
        return []
    return [f for f in (ln.split() for ln in lines) if len(f) >= 3 and f[1] == i]


def line_versions(ctx, i):
    vs = {f[2] for f in backport_rows(i) if re.fullmatch(VER, f[2])}
    rc, o, _ = ctx.git("branch", "--format=%(refname:short)", "--list", f"{i}-backport-v*")
    vs |= {b.rsplit("-backport-v", 1)[1] for b in o.split() if re.fullmatch(VER, b.rsplit("-backport-v", 1)[1])}
    sub = re.compile(rf"(?m)(?:(?<![\w-]){re.escape(i)}-backport-v{VER}\b|^[0-9a-f]{{7,40}} {re.escape(i)}(?![\w-]))")
    for n, t in main_files(ctx, "docs/releases", rf"v{VER}.*\.md"):
        if sub.search(t):
            vs.add(re.match(rf"v({VER})", n).group(1))
    return sorted(vs)


def line_fixes(ctx, i):
    """→ [(tag, sha)]：該任務所在版本線 tag 中、不在 main、改到 crates、標題開頭為 ID 的 commit。"""
    out, seen = [], set()
    for v in line_versions(ctx, i):
        rc, o, _ = ctx.git("tag", "--list", f"v{v}", f"v{v}-rc.*")
        for t in o.split() if rc == 0 else []:
            rc, lg, _ = ctx.git("log", "--no-merges", "--format=%H %s", t, "--not", "main", "--",
                                f"{ctx.rs}/crates", f"{ctx.rs}/Cargo.toml", f"{ctx.rs}/Cargo.lock")
            for ln in lg.splitlines() if rc == 0 else []:
                c, _, s = ln.partition(" ")
                if c not in seen and i in lead_ids(s):
                    seen.add(c)
                    out.append((t, c))
    return out


def deploy_hashes(ctx, i):
    hs = []
    try:
        h = json.loads(done_facts.STAMP.read_text(encoding="utf-8")).get("hash")
        hs += [h] if isinstance(h, str) and h else []
    except (OSError, ValueError, AttributeError):
        pass
    rc, o, _ = ctx.git("log", "main", "--format=%s", "--grep", "^deploy: ommd @")
    hs += [m.group(1) for m in re.finditer(r"(?m)^deploy: ommd @ ([0-9a-f]{7,40})\b", o if rc == 0 else "")]
    for _, t in main_files(ctx, "docs/releases", rf"v{VER}.*\.md"):
        hs += DEPLOY_PASS_RE.findall(t)
    hs += ACC_DEPLOY_RE.findall(acc_stale.main_text(ctx, i) or "")
    return list(dict.fromkeys(hs))


def is_ancestor(ctx, a, b):
    return ctx.git("merge-base", "--is-ancestor", a, b)[0] == 0


def fact(ctx, cmd, i):
    prs = release_prs(ctx, i)
    if cmd == "code":
        for p, s, m, _ in prs:
            if m and acc_stale.touches_code(ctx, m):
                return f"出版分支 PR {s} 合併 {m[:9]} 改到 crates"
        lf = line_fixes(ctx, i)
        return f"版本線 {lf[0][0]} 含 {lf[0][1][:9]}（標題開頭 {i}）" if lf else None
    if cmd in ("test", "qa"):
        d = "docs/test-reports" if cmd == "test" else "docs/qa"
        for _, s, _, _ in prs:
            if on_main(ctx, f"{d}/{s}.md"):
                return f"main 有 {d}/{s}.md（出版分支 PR）"
        return None
    if cmd == "merged":
        if prs:
            return f"出版分支 PR 紀錄 {prs[0][0].name} 已合入"
        lf = line_fixes(ctx, i)
        return f"版本線 {lf[0][0]} 含 {lf[0][1][:9]}" if lf else None
    cands = []
    for p, _, m, mine in prs:
        cands += ([m] if m else []) + [h for h in [done_facts.record_head(p)] if h] + mine
    cands += [f[3] for f in backport_rows(i) if len(f) >= 4 and re.fullmatch(r"[0-9a-f]{7,40}", f[3])]
    cands += [c for _, c in line_fixes(ctx, i)]
    hs = deploy_hashes(ctx, i)
    for c in dict.fromkeys(cands):
        for h in hs:
            if is_ancestor(ctx, c, h):
                return f"{c[:9]} 在部署 {h[:9]} 內"
    return None


def main(argv):
    ap = argparse.ArgumentParser()
    ap.add_argument("--root", required=True)
    ap.add_argument("cmd", choices=("code", "test", "qa", "merged", "deployed"))
    ap.add_argument("task_id")
    a = ap.parse_args(argv)
    why = fact(L.Ctx(a.root), a.cmd, a.task_id)
    if why:
        print(why)
    return 0 if why else 1


if __name__ == "__main__":
    sys.exit(main(sys.argv[1:]))
