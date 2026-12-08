# 從需求到 Done

## 1. 需求進 backlog
1. SA 寫 REQ／Lead 判定缺陷／使用者直接提出 → **PM** 登錄 `oh-my-moda/docs/requirements/backlog.md`（Source 欄必填）。
2. 變更既有範圍、跨 crate、推翻 Done：PM 登 `Pending-Impact` → lead 寫 `handoff/<ID>-impact.md`（`rg -c` 實測受影響檔數、衝突、回滾）→ PM 改 `Pending`。
3. lead 只派 backlog 裡存在的任務。

## 2. 派工（lead）
```bash
git -C /home/ubuntu/Workspace/oh-my-moda worktree add -b <TaskID>-swe-N /home/ubuntu/Workspace/oh-my-moda-wt/<TaskID>-swe-N main
herdr tab create --workspace wD --label swe-N --cwd /home/ubuntu/Workspace/oh-my-moda-wt/<TaskID>-swe-N/oh-my-moda
herdr pane run <pane_id> moda
```
交接單 `handoff/<TaskID>-swe-N.md`（寫法見 handoff.md），`herdr agent prompt <pane> "請執行 <絕對路徑>"`。

## 3. 實作（swe-N）
- 程式碼在 `oh-my-moda/crates/…`（CLI：`crates/oh-my-moda-cli/src/main.rs`）；`oh-my-moda/main.rs` 不會被編譯（被擋）。
- `cargo check --workspace` 通過 → commit（含 Task ID）→ 合併單 `handoff/<TaskID>-merge-platform.md`：Task ID、分支、worktree、原交接單、check 最後 5 行、`git log --oneline main..HEAD`、改了哪些檔與原因、驗收條件。純文件任務加 `**純文件：** 是`；淨刪 >150 行加 `**大量刪除：** <理由>`。
- 交單即關 tab（不等批次）。

## 4. 批次（推進器規則 10 → platform）
- 開一輪：無進行中批次，且（最舊合併單等滿 10 分鐘 或 沒有 swe 在工作）。
- platform：`batch-merge.sh <id> --empty`（批次 worktree 設為 main）→ 先測一次記**基準失敗** → `batch-merge.sh <id>`（腳本逐一 merge-guard＋標準訊息合併；衝突／guard FAIL 自動 abort、寫 verify-fail）→ build＋`test --no-fail-fast`＋逐項驗收；排除失敗任務重建用 `batch-merge.sh <id> --exclude <TaskID…>`。platform 不自己 git merge、不解衝突、不在批次分支改程式碼（git hook commit-msg 與 batch-done.sh 檢查）。
- 新失敗歸因到任務 → `handoff/<TaskID>-verify-fail.md`（含 `**分類：** 實作缺陷|需求待釐清`）→ 排除該任務重建批次。無法歸因 → `BATCH-<id>-test-fail-triage.md`。
- 通過 → 測試報告 `docs/test-reports/<TaskID>.md`、QA `docs/qa/<TaskID>.md` → `batch-done.sh <id>`：開 GitHub PR，回 WAIT。
- review（規則 10b／10c）：`review-start.sh` 開只讀 review tab 審查 PR head。PASS 或使用者按 Merge → 推進器背景重跑 batch-done.sh（merge commit 合併、main fast-forward、背景觸發 release.sh）並通知 platform → 清 worktree／分支 → `docs/batches/<id>.md`。review FAIL 逐任務 → pr-merge.sh 寫 verify-fail、batch-abandon.sh 撤下批次。使用者 Close／Request changes／label → PM 裁決單，`**裁決完成：**` 後撤下。

## 5. 退回
| 來源 | 分類 | 推進器動作 |
|---|---|---|
| review agent FAIL（逐任務清單） | 照清單 | pr-merge.sh 寫／追加 verify-fail（下兩列處理），batch-abandon.sh 撤下批次 |
| 使用者退回 PR／清單無法採用 | — | 推 PM 執行 `PR-<n>-review-fail-pm.md`，`**裁決完成：**` 後撤下批次 |
| verify-fail／驗收 FAIL | 實作缺陷 | `swe-fix-start.sh`／`swe-redo-start.sh` 開 dev-N |
| 同上 | 需求待釐清 | 推 PM 執行 `CLARIFY-procedure-pm.md`，出現 `**釐清完成：**` 後才派 |
| verify-fail 有 `**暫停：** <理由>` | — | 不派（刪該行恢復） |
| 合併單無法判定 30 分鐘 | — | 推 lead `MERGE-UNKNOWN-procedure-lead.md` |

## 6. 出版與部署
見 [release.md](release.md)。候選版部署後 lead 標 `Deployed`。

## 7. 驗收（規則 6）
1. 已部署但沒驗收檔（或驗收後有新程式碼 commit）→ 一批最多 5 項，`qa-start.sh ACCEPT-procedure-qa.md` 開 qa。
2. qa 寫驗收檔＋驗收腳本 → 推 PM 判定：檔尾 `## PM 判定` 與 `ACCEPTANCE PASS|FAIL`。
3. PASS → Done；FAIL → Redo（退回 lead／Redo dev）。**未經 PM 判定不得標 Done。**
4. 回歸（規則 6b）：每個部署 hash 跑一次 `regress-acceptance.sh`，報告 `oh-my-moda/docs/bootstrap/regress-<hash>.md`；新失敗 → `REGRESS-<hash>-triage.md`。

## 8. 稽核
- 每日 `done-audit.sh` 核對 Done 任務的事實（main commit、報告、部署、驗收判定），抽 1 項交 lead QA 抽審（`docs/qa/audit/<TaskID>.md`，`AUDIT PASS|FAIL`）。
