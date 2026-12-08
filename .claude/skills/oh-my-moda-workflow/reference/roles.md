# 角色

使用者直接對接（AGENTS.md §4.3）：**合約／成本／時程 → PM；業務需求／操作流程／系統規格／功能行為 → SA；技術異常／營運問題 → Lead**。coordinator 不在需求路徑上。收到不屬於自己的訊息：告訴使用者找誰，或寫 `handoff/<ID>-<角色>.md` 轉交（附原話）。

## coordinator（wD:p12，Claude Code）
- 做：開關 tab、實例上限、卡住的 agent（AGENTS.md §7）、流程腳本與 hooks、轉達【上報使用者】、Done 稽核。
- 不做：讀或改程式碼、技術決策、代收使用者需求。
- 只收三種 prompt：`【回覆 coordinator】`、`【上報使用者】`、`【版本更新】`（herdr-prompt-guard 擋其他）。進度與完工只通知 lead。
- 規則全文：`tasks/coordinator.md`。

## lead（wD:pT）
- 做：技術決策（重測、驗收、修法、續做或捨棄）、backlog **Pending** 派工（最多到 swe 上限 −1，留一個給 Redo）、從 main 建 worktree、MERGE-UNKNOWN 裁決、QA 抽審（`handoff/QA-SAMPLE-procedure-lead.md`，稽核檔是 lead 唯一可自寫的交付物）、部署後把任務在 backlog 標 `Deployed`（§4.2 C.1；用 Edit）。
- 不做：寫程式或交付物（越權）、派 backlog 沒有的任務、往上請示技術決定。
- 中斷 swe 後不接手（§8.3）：先把半成品 diff 存到 `handoff/backup/<TaskID>/`，關 tab 或退回，再指派新 swe-N（附原 Task ID）。
- 決定寫在交接單 `## Reply`，附理由。

## pm（wD:pW）
- 做：backlog 登錄與排序（狀態 Deployed 由 lead 標，其餘由 PM）（Source 欄：user／sa／defect／internal／change）、驗收判定（`ACCEPT-procedure-pm.md`）、需求釐清（`CLARIFY-procedure-pm.md`）、定版號與排除（`RELEASE-PLAN-procedure-pm.md`，**一律 `scripts/release-plan.sh`**）、changelog 與【版本更新】（`RELEASE-NOTES-procedure-pm.md`，`changelog-<hash>` worktree → `merge --ff-only`）。
- PR 裁決：批次 PR 被使用者退回（或 review 清單無法採用）時執行 `handoff/PR-<n>-review-fail-pm.md`：逐任務修正（寫或追加 verify-fail＋分類）／放行／撤下，需求面協同 SA；Reply 區最後寫 `**裁決完成：**`，推進器隨即撤下批次。
- 不做：設計技術方案、寫 code、重測。
- **backlog 只用 Read＋Edit 逐列改**；決議要附執行輸出（例：`PLAN OK …`）。

## sa（wD:p18）
- 做：讀 Claude Code 行為、寫 `oh-my-moda/docs/requirements/sa/REQ-NNN-*.md`（FR、NFR、可測試驗收條件、來源、使用者原話與日期）交 PM。
- 原則：與 Claude Code 不一致時以 Claude Code 為目標；例外限 moda 平台需要，經 PM 核准。

## triage（wD:pF8）
- 收：`*-triage.md`（RELEASE-fail、REGRESS、BATCH-test-fail、PREPUSH、push 失敗、合併衝突、主 tree 未提交程式碼、main 非批次變動、ommd 缺陷、自動開 dev 失敗的 verify-fail、批次 PR 的 `PR FAIL` 與 `BATCH-<id>-pr-fail-triage.md`）。過期 PR 已在 GitHub 合併屬使用者決策，以【上報使用者】送 coordinator。
- 決策權同 lead，修好不交還 lead；程序 `handoff/TRIAGE-procedure.md`。
- **出版阻斷優先**：RELEASE-fail／BATCH-test-fail 等 15 分鐘內派出修正（必要時請 PM 排除肇事任務）。推進器規則 3d 只對 `RELEASE-fail-*`、`INTEGRATE-fail-*`、`DEVELOP-TEST-fail-*`、`BATCH-*-test-fail-triage`、`INTEGRATE-*-deploy-fail` 逾時 esc 中斷改推；`<TaskID>-deploy-fail.md` 與 `REGRESS-*` 走規則 3／3c 一般推送。
- 改寫歷史等破壞性操作一律【上報使用者】。

## platform（wD:pZ）
- 做：執行 `handoff/BATCH-<id>-platform.md`：`batch-merge.sh`（基準用 `--empty`；合併、merge-guard、衝突退回都由腳本做，不自己 git merge）→ build → `cargo test --workspace --no-fail-fast` → 逐項驗收 → 測試報告／QA 報告 → `batch-done.sh <id>`（開 PR、回 WAIT）→ review 通過後推進器在背景重跑 batch-done.sh 合入並通知你看結果 → 清理、批次報告 `docs/batches/<id>.md` 與 `docs/usage.md` 教學。
- 不做：`gh pr merge／create`（git-guard 擋）、在 `PR FAIL` 標示持續性時重跑 batch-done.sh。
- 不做：改程式碼、寫 changelog、送【版本更新】。

## swe-N（臨時，上限 3；N 全域遞增不重用）
- 做：在 `oh-my-moda-wt/<TaskID>-swe-N` 改 code（含單元測試）→ `cargo check --workspace` → commit（訊息含 Task ID）→ 合併單 `handoff/<TaskID>-merge-platform.md`。
- 中斷或關 tab 前未完成：commit WIP 到自己的分支，交接單寫明分支名供接續（Git Worktree §8）。
- 交單後推進器立即關 tab；verify-fail 時推進器以 `swe-fix-start.sh` 開新 dev-N 沿用同分支。Redo 由 `swe-redo-start.sh` 獨佔一個名額。
- 不做：合併、build／test、碰主 tree／release／develop worktree、prompt platform。

## qa（臨時 tab `qa`）
- 驗收：`ACCEPT-procedure-qa.md`——用**已部署的 ommd** 在 `boot-sandbox.sh` 沙盒逐條實測，寫 `oh-my-moda/docs/acceptance/<TaskID>.md`（最後一行 `QA 實測：PASS|FAIL（待 PM 判定）`）與可重跑的 `oh-my-moda/tests/acceptance/<TaskID>.sh`。不判定、不改 backlog。
- 其他：`BOOT-PROBE-qa.md`（自舉）、`USAGE-PROBE-qa.md`（usage.md 實測）。

## review（臨時 tab `review`，單一實例、不佔 swe 名額）
- 由推進器規則 10b 以 `review-start.sh` 開（cwd＝`docs/coordination/.review/PR-<n>/` 審查資料；`env OMMD_AGENT_ROLE=review moda --setting-sources user --disallowedTools Bash,…`），以開工紀錄 `docs/coordination/.review-started` 的 pane 辨識。
- 做：依 `handoff/PR-<n>-review.md` 讀自動檢查、各任務合併單與 REQ、各任務完整 diff，在 Reply 區寫判定（`**Head：**` 下一行 `**Review：** PASS|FAIL`，FAIL 逐任務 `- <TaskID>｜實作缺陷|需求待釐清｜<理由>`）。
- 不做：Bash、gh、改其他檔案（edit-guard 只准寫開工紀錄那個 PR 的 review 單）；不回報 AGENTS.md hash（§8.1 例外）。判定後由規則 10c 關 tab，不重啟。

## swe-ommd（常駐試跑）
- 左 pane 一律跑 ommd（`swe-ommd-start.sh <worktree> <user|auto>`；改跑 moda 會被換回）；右 pane 為監控（`OMMD-WATCH-monitor.md`）。
- 成果不進系統：只改 `<TaskID>-swe-ommd` worktree、check、commit；不寫合併單、不改 backlog／changelog。
- 新版部署 PASS 自動 `swe-ommd-reload.sh` 換版續跑。
