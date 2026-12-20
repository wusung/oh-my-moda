#!/usr/bin/env -S python3 -I
"""release-plan.sh --include 的 sha 納入生效檢查（一行呼叫；2026-12-20 RELEASE-sha-include-silent）。

背景：PM 以 `release-plan.sh --include 79276fb91d32@0.8.0` 納入 PR #460（MAIN-CI-fail-cd682be20296），回 PLAN OK；
  release.sh 卻只對非任務合併看 MLINE，該合併被分類為 task → `--plan-picks 0.8.0` 仍 SKIP（靜默失效）。
  release.sh 已改為 MLINE（sha 納入）優先於任務歸線；本檢查保證 PLAN OK 時 sha 納入真的生效，否則 PLAN FAIL。

用法：release_include.py --root <repo> --plan <計畫檔> [<納入 token>…]
  token＝release-plan.sh 正規化後的「<sha12>@<X.Y.Z>」或「<TaskID>[@<X.Y.Z>]」（TaskID 不在此檢查）。
  以「計畫檔的 **納入：** 欄換成這些 token」的暫存計畫跑 `PLAN=<暫存> release.sh --plan-picks`（唯讀），逐一判定 sha 納入：
    - 同一 sha 給了兩個版號                                    → FAIL
    - 不是 main 上的批次合併（main_merges.py；release.sh 只挑這些）→ FAIL
    - 待正式線 v：該線 PICK 此合併、或已登記的 backport（MERGE … 取代）含此合併 → OK；
                  該線 SKIP 此合併（計畫略過、main 上已 revert …）             → FAIL（附 release.sh 的原因）；
                  都沒列出 → 已在本線基底（rc 或切點已含）→ OK（附註）
    - v 是開放線（尚未切分支）或大於所有既有版號               → OK（附註：切分支時從 main 切，已含此合併）
    - 其他（已是正式版、放棄的線、hotfix 線、不存在的舊版號）  → FAIL（sha 納入只對待正式線生效）
輸出：FAIL 時印一行「PLAN FAIL 納入 <sha>@<X.Y.Z> 不會生效：<原因>」、exit 1；OK 時每個 sha 印一行「（納入 <sha>@<X.Y.Z>：<結果>）」、exit 0。
"""
import argparse
import os
import re
import subprocess
import sys
import tempfile
from pathlib import Path

sys.path.append(str(Path(__file__).resolve().parent))
import main_merges as MM  # noqa: E402
import pr_lib as L  # noqa: E402

RE_SHA_TOK = re.compile(r"^([0-9a-f]{7,40})@([0-9]+\.[0-9]+\.[0-9]+)$")
RE_FIELD = re.compile(r"^\s*(?:[-*]\s*)?\*\*納入(?:：\*\*|:\*\*|\*\*\s*[：:])")
RE_VER = re.compile(r"^v?(\d+)\.(\d+)\.(\d+)")


def vkey(v):
    m = RE_VER.match(v)
    return tuple(int(x) for x in m.groups()) if m else (0, 0, 0)


def plan_with(plan_path, tokens):
    """計畫全文，**納入：** 欄換成 tokens（空＝刪除該欄）。"""
    try:
        lines = Path(plan_path).read_text(encoding="utf-8").splitlines()
    except OSError:
        lines = []
    out = [x for x in lines if not RE_FIELD.match(x)]
    if tokens:
        out.append("**納入：** " + " ".join(tokens))
    return "\n".join(out) + "\n"


def sections(text):
    """--plan-picks 輸出 → {版號: (種類, [項目行])}；種類 pending｜open｜hotfix。"""
    res, cur = {}, None
    for line in text.splitlines():
        m = re.match(r"^PLAN-PICKS v(\d+\.\d+\.\d+)-rc\.\d+ (\S+)", line)
        if m:
            v, rest = m.group(1), m.group(2)
            kind = "open" if rest.startswith("開放線") else "hotfix" if rest == "hotfix" else "pending"
            cur = v
            res[v] = (kind, [])
            continue
        if re.match(r"^PLAN-PICKS ", line):
            cur = None
            continue
        if cur and line.startswith("  "):
            res[cur][1].append(line.strip())
    return res


def judge(sha, v, secs, tag_vers):
    """→ (ok, 說明)。"""
    s7 = sha[:7]
    if v in secs:
        kind, items = secs[v]
        if kind == "hotfix":
            return False, f"v{v} 是 hotfix 線（hotfix 只挑計畫 **Hotfix：** 的任務，sha 納入不適用）"
        if kind == "open":
            return True, f"v{v} 是開放線，rc.1 從 main 切、已含此合併"
        for it in items:
            if it.startswith(f"PICK   {s7}") or it.startswith(f"PICK {s7}"):
                return True, f"v{v} 下一個 rc 挑此合併"
            if it.startswith("MERGE") and s7 in it.split("取代", 1)[-1]:
                return True, f"v{v} 由 backport {it.split()[1]} 帶入"
        for it in items:
            if it.startswith("SKIP") and it.split()[1:2] == [s7]:
                why = it.split("｜")[1] if "｜" in it else it
                return False, f"v{v} 仍不挑此合併（{why}）"
        return True, f"已在 v{v} 基底"
    known = set(tag_vers) | set(secs)
    if all(vkey(v) > vkey(k) for k in known):
        return True, f"v{v} 尚未切分支；切分支時從 main 切、已含此合併"
    if v in tag_vers:
        return False, f"v{v} 已是正式版或 hotfix 版（不再出 rc）"
    return False, f"v{v} 不是待正式線（release.sh --plan-picks 沒有此線：放棄的線、或不存在的版號）"


def tag_versions(root):
    r = subprocess.run(["git", "-C", root, "tag", "-l", "v*"], capture_output=True, text=True, stdin=subprocess.DEVNULL)
    return {m.group(0).lstrip("v") for t in r.stdout.split() if (m := re.match(r"^v\d+\.\d+\.\d+$", t))}


class PlanPicksError(Exception):
    """release.sh --plan-picks 失敗、逾時或輸出不完整。"""


def run_plan_picks(root, plan_text):
    rel = Path(__file__).resolve().parent.parent / "release.sh"
    with tempfile.TemporaryDirectory(prefix="release-include-") as d:
        p = os.path.join(d, "next.md")
        Path(p).write_text(plan_text, encoding="utf-8")
        try:
            r = subprocess.run(["bash", str(rel), "--plan-picks"], cwd=root, env=dict(os.environ, PLAN=p),
                               capture_output=True, text=True, errors="replace", stdin=subprocess.DEVNULL, timeout=900)
        except subprocess.TimeoutExpired:
            raise PlanPicksError("逾時（900 秒）")
        except OSError as e:
            raise PlanPicksError(f"無法執行（{e}）")
    # 結束碼非 0 或輸出不完整（沒有 PLAN-SOURCE 行）→ 不能用來判定，否則缺線會被誤判「已含」而靜默 OK（review PR-496）
    if r.returncode != 0:
        raise PlanPicksError(f"exit {r.returncode}")
    if not any(l.startswith("PLAN-SOURCE ") for l in r.stdout.splitlines()):
        raise PlanPicksError("輸出不完整（沒有 PLAN-SOURCE 行）")
    return r.stdout


def main(argv=None):
    ap = argparse.ArgumentParser(description=__doc__.splitlines()[0])
    ap.add_argument("--root", required=True)
    ap.add_argument("--plan", required=True)
    ap.add_argument("tokens", nargs="*")
    a = ap.parse_args(argv)
    shas = []
    for t in a.tokens:
        m = RE_SHA_TOK.match(t)
        if m:
            shas.append((m.group(1), m.group(2)))
    if not shas:
        return 0
    seen = {}
    for sha, v in shas:
        if seen.get(sha, v) != v:
            print(f"PLAN FAIL 納入 {sha}@{v} 不會生效：同一合併同時納入 v{seen[sha]} 與 v{v}（release.sh 只採用最後一個）")
            return 1
        seen[sha] = v
    bm = {h for h, _c, _k in MM.merges(L.Ctx(a.root))}
    for sha, v in shas:
        if not any(h.startswith(sha) for h in bm):
            print(f"PLAN FAIL 納入 {sha}@{v} 不會生效：不是 main 上的任務／回歸／出版修正或其他分支的 PR／批次合併（release.sh 只挑這些）")
            return 1
    try:
        out = run_plan_picks(a.root, plan_with(a.plan, a.tokens))
    except PlanPicksError as e:
        sha, v = shas[0]
        print(f"PLAN FAIL 納入 {sha}@{v} 不會生效：無法確認納入生效：release.sh --plan-picks 失敗（{e}）")
        return 1
    secs = sections(out)
    tags = tag_versions(a.root)
    for sha, v in shas:
        ok, why = judge(sha, v, secs, tags)
        if not ok:
            print(f"PLAN FAIL 納入 {sha}@{v} 不會生效：{why}")
            return 1
        print(f"（納入 {sha}@{v}：{why}）")
    return 0


if __name__ == "__main__":
    sys.exit(main())
