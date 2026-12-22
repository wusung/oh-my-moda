#!/usr/bin/env -S python3 -I
"""rc 段落的「含前版任務」Redo 檢查（announce.py 呼叫；只用標準庫、唯讀）。

起因（2026-12-20，v0.8.0-rc.1）：changelog 的 rc.1 段落把 SA-089、SA-093、SA-203 列成本版功能；它們是出版報告
「含前版任務」帶進來的，backlog 早已是 Redo（驗收 FAIL 在 12-18／12-19，早於 rc.1 部署），PM 到 rc.3 才手動移走。
release_notes.render 對 rc 不依 backlog 移動，是因為本 rc 新合入的任務（報告「任務」行）尚待對本 rc 重新驗收；
但「含前版任務」不在「任務」行的任務，若 Redo 判定早於本 rc 部署，就是寫 changelog 時已知的未通過，不得列成功能。

規則：
  1. 出版報告＝<ref>:docs/releases/<tag>.md（release.sh 寫入並 commit）；取 `- 任務：…` 與 `- 含前版任務：…` 兩行。
     報告不存在 → 不檢查（回空清單）。
  2. 候選＝功能清單（`### 未通過驗收，待重做` 小節以外）中的任務 ∩ 含前版任務 − 任務，且 <ref>:backlog 狀態為 Redo。
  3. 判定時間＝promote_gate.verdicts（第一父鏈上狀態變成目前值的 commit 時間）；rc 時間＝promote_gate.rc_epoch
     （max(部署紀錄 time, rc tag 建立時間)）。判定時間 < rc 時間 → 違規。判定晚於部署＝對本 rc 的新判定，
     寫 changelog 時尚不知道，不算 changelog 錯誤（舊 rc 段落事後重跑仍穩定）。
  4. 判定時間或 rc 時間無法確認（git 失敗、tag 與部署紀錄 time 皆缺）→ 從嚴，候選一律算違規。
"""
import os
import re
import sys
import time

sys.path.append(os.path.dirname(os.path.abspath(__file__)))   # -I 不含腳本目錄
import backlog  # noqa: E402
import promote_gate  # noqa: E402

LINE_RE = {"new": re.compile(r"^-\s+任務[:：](.*)$", re.M), "prior": re.compile(r"^-\s+含前版任務[:：](.*)$", re.M)}


def report_ids(text):
    """→ (任務 ID 集合, 含前版任務 ID 集合)；「無」或缺行 → 空集合。"""
    out = []
    for k in ("new", "prior"):
        m = LINE_RE[k].search(text)
        out.append({x for x in re.split(r"[\s,，、]+", m.group(1).strip()) if x and x != "無"} if m else set())
    return tuple(out)


def rc_time(repo, tag, stamp, dep):
    """rc 時間 epoch；無法確認 → None。"""
    try:
        return promote_gate.rc_epoch(repo, tag, stamp)
    except promote_gate.GateError:
        try:
            return int(time.mktime(time.strptime(str(dep.get("time", "")), "%Y-%m-%d %H:%M:%S")))
        except ValueError:
            return None


def stale(repo, ref, tag, feature_ids, report, status, stamp, dep):
    """→ [(任務, 說明)]：功能清單中、只在含前版任務、backlog Redo 且判定早於 rc 部署的任務（依 feature_ids 順序）。"""
    if report is None:
        return []
    new, prior = report_ids(report)
    cand = [t for t in feature_ids if t in prior and t not in new and status.get(t) == "Redo"]
    if not cand:
        return []
    r = rc_time(repo, tag, stamp, dep)
    try:
        v = promote_gate.verdicts(repo, ref, backlog.PATH, cand)
    except promote_gate.GateError:
        v = None
    if r is None or v is None:
        return [(t, "判定時間無法確認") for t in cand]
    return [(t, f"Redo 判定 {promote_gate.fmt(v[t][2])} {v[t][1][:8]} 早於 {tag} 部署 {promote_gate.fmt(r)}")
            for t in cand if v[t][2] < r]
