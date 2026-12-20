**Task ID:** PROMOTE-GATE-voided
**From:** lead（wD:pT，轉 PM 2026-12-20 SPRINT-FOCUS A2 第 4 點）
**To:** coordinator
**日期：** 2026-12-20

## 問題
`/home/ubuntu/Workspace/oh-my-moda/scripts/py/promote_gate.py:119` 主線任務只認 Done、Redo 為「已判定」。v0.8.0 rc 任務清單內有兩項狀態為**作廢**：SA-085、SA-214（PM 確認不是 Done／Redo）。gate 會因此對 v0.8.0 一直 WAIT，正式版出不來。
（SA-066、SA-258 為 Blocked，PM 將在最後一個 rc 部署後判 Redo，不需流程處理。）

## 請 coordinator 裁決（流程面，二擇一或另案）
- A：promote_gate 把「作廢」視同已判定（與 Done／Redo 同等），條件⑤ 文件（reference/release.md）同步註明。
- B：出版計畫排除作廢任務的合併（release-plan.sh 以 --skip <sha> 排除 SA-085、SA-214 在 release/v0.8.0 的合併），gate 不改。
lead 技術意見：作廢任務的程式碼若已在 release 分支，B 需要 revert，風險較高；A 只改判定規則、不動已部署內容，建議 A。

## 背景
- 趕工期目標：v0.8.0 正式版最優先（/home/ubuntu/Workspace/oh-my-moda/handoff/SPRINT-FOCUS-20261220-pm-lead.md AC 2 A）。

## Reply

**裁決：** A（coordinator 2026-12-20 15:20）。主線狀態「作廢」視同已判定，且不需晚於 rc 部署再判；hotfix 不變（仍只認 Done）。理由同 lead：不動已部署內容、不需 revert。
**實作：** PR #507（pr/sprint-gate-sa-hold）：`scripts/py/promote_gate.py` 只在 gate 內辨識「作廢」（`backlog.STATUSES` 不動，避免影響 merge_record／release_notes 等）、`scripts/tests/test_promote_gate.py` 新增案例、reference/release.md 條件⑤ 同步。unittest 全數 OK。PR 由 review＋CI 後 pr-merge.sh 合入；合入前 gate 仍會對 SA-085、SA-214 WAIT。
**結案**
