#!/usr/bin/env -S python3 -I
"""rc 報告的 build／test 行（release.sh 寫 docs/releases/v<rc>.md 時呼叫；只用標準庫，gh 只讀 GET）。

背景（2026-12-20，handoff/RELEASE-CI-WORDING-coordinator.md）：v0.8.0-rc.3 報告寫「build／test：CI PASS（GitHub Actions run 50526669532…）」，
但該 run 整體 conclusion＝failure（windows-build failure）；release.sh 只以 build-test 判定出版，措辭讓 qa／PM 以為整個 run 通過。
出版只以 build-test（cargo build＋nextest＋doc test）判定；windows-build 等其他 job 失敗只在報告列出、不擋出版（release.md「候選版」第 3 點）。

用法：ci_summary.py --run <id> --url <連結> --ref "<分支> @ <hash>" [--repo <owner/name>] [--job build-test]
輸出（一行，exit 一律 0；release.sh 只在本腳本無輸出時退回舊的 $BT）：
  - build／test：build-test PASS（判定；GitHub Actions run <id>，<連結>；<分支> @ <hash>）；run 整體 success
  - build／test：build-test PASS（判定；…）；run 整體 failure：windows-build failure（不擋出版）
  - build／test：build-test PASS（判定；…）；run 尚未完成（in_progress）：windows-build in_progress（不擋出版）
  - build／test：build-test PASS（判定；…）；run 整體結論查不到（<原因>）
判定 job 的結果取自 GitHub（success → PASS）；查不到時寫「PASS（判定，依 ci-result.sh；…）」（release.sh 只在 ci-result.sh 判 CI PASS 後呼叫）。
"""
import argparse
import re
import sys
from pathlib import Path

sys.path.append(str(Path(__file__).resolve().parent))   # -I 不含腳本目錄
import pr_lib as L  # noqa: E402

OK_CONCL = ("success", "skipped", "neutral")


def _clean(s, k=120):
    return re.sub(r"[`\s]+", " ", L.safe_text(str(s or ""), k)).strip()


def render(run, url, ref, decide, info, jobs, why=""):
    """info＝runs/<id> 的 {status, conclusion}｜None；jobs＝[{name, status, conclusion}]｜None；why＝查不到的原因。"""
    st = {j.get("name"): (j.get("conclusion") or j.get("status") or "") for j in (jobs or []) if isinstance(j, dict)}
    dc = st.get(decide)
    verdict, by = ("PASS", "判定，依 ci-result.sh") if dc is None else ("PASS" if dc == "success" else _clean(dc, 40), "判定")
    head = f"- build／test：{decide} {verdict}（{by}；GitHub Actions run {run}，{url}；{ref}）"
    if not isinstance(info, dict) or jobs is None:
        return f"{head}；run 整體結論查不到（{_clean(why) or 'gh 查詢失敗'}）"
    others = [f"{_clean(n, 60)} {_clean(c, 30)}" for n, c in st.items() if n != decide and c not in OK_CONCL]
    tail = f"：{'、'.join(others)}（不擋出版）" if others else ""
    if info.get("status") != "completed":
        return f"{head}；run 尚未完成（{_clean(info.get('status'), 30)}）{tail}"
    return f"{head}；run 整體 {_clean(info.get('conclusion') or '-', 30)}{tail}"


def fetch(repo, run):
    """→ (info, jobs, why)；gh 失敗 → (None, None, 原因)。"""
    if not re.fullmatch(r"[A-Za-z0-9_.-]+/[A-Za-z0-9_.-]+", repo or ""):
        return None, None, "沒有 repo 名稱"
    info = L.run_json(["gh", "api", f"repos/{repo}/actions/runs/{run}"], timeout=30)
    j = L.run_json(["gh", "api", f"repos/{repo}/actions/runs/{run}/jobs?per_page=100"], timeout=30)
    jobs = j.get("jobs") if isinstance(j, dict) else None
    if not isinstance(info, dict) or not isinstance(jobs, list):
        return None, None, "gh api 查詢失敗"
    return info, jobs, ""


def main(argv=None):
    ap = argparse.ArgumentParser(description="rc 報告的 build／test 行")
    ap.add_argument("--run", required=True)
    ap.add_argument("--url", required=True)
    ap.add_argument("--ref", required=True)
    ap.add_argument("--repo", default="")
    ap.add_argument("--job", default="build-test")
    a = ap.parse_args(argv)
    if not re.fullmatch(r"[0-9]+", a.run):
        return 0   # 無輸出 → release.sh 用舊的 $BT
    info, jobs, why = fetch(a.repo, a.run)
    print(render(a.run, _clean(a.url, 200), _clean(a.ref, 120), a.job, info, jobs, why))
    return 0


if __name__ == "__main__":
    sys.exit(main())
