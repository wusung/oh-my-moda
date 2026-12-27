**Task ID:** SA-119
**PR:** #814 https://github.com/wusung/oh-my-moda/pull/814
**分支：** SA-119-swe-20262421
**Worktree:** /home/ubuntu/Workspace/oh-my-moda-wt/SA-119-swe-20262421
**Head：** ebd06848f67a557efdfb862fa1ce448f39840070
**標題：** /code-review 載入並套用 REVIEW.md 規則（FR-110-01～08）
**開立：** task_pr.py 2026-12-25 07:29:53（取代合併單：不進 platform 批次；推進器開 review tab 審查，pr-merge.sh 以 gh pr merge 合併）

<!-- task_pr.py：以下為 PR 說明 -->
**Task ID:** SA-119（REQ-110）
**分支：** SA-119-swe-20261653
**Worktree:** /home/ubuntu/Workspace/oh-my-moda-wt/SA-119-swe-20261653
**派工單：** /home/ubuntu/Workspace/oh-my-moda/handoff/SA-119-swe-20262196.md

`git log --oneline main..HEAD`：
311d755f5 SA-119: /code-review 載入並套用 REVIEW.md 規則（FR-110-01～08）
348224a8c SA-119: 併入 main，handoff/ 取 main 版本
228c52c53 SA-119: 補寫 swe-20262196 筆記節（verify-fail 退回結果、根因、教訓），程式碼樹維持與 main 一致
852ad9e36 SA-119: 解決與 main 的衝突，以 main code_review 模組為正本
9a9cc6713 SA-119: 移除 code_review 未讀欄位與 /code-review 未使用 doc 註解，消除 cargo check 新增 dead_code 警告

## 本次修正與原因

- merge-guard 退回（head 228c52c53 改到 handoff/）：併入最新 main，handoff/ 全部取 main 版本，PR 不再改 handoff/。
- review 退回（head 852ad9e36 無 code_review 變更、夾帶 SA-138）：先前解衝突時丟掉了 REQ-110 實作。本次以 PR #593（173a88f16）的架構為基礎重新實作，夾帶內容已消失。
- PR #593 退回的 `RuleMock.fix_patch` 未讀欄位：測試已重寫，沒有該欄位。

前一版 PR 說明「程式碼樹與 main 一致、功能已在 main」不正確：main 只有 ultra 讀根目錄 REVIEW.md。

## 改動

- `code_review/review_rules.rs`（新）：蒐集規則檔。根目錄讀預設分支版本；資料夾讀工作樹，沿變更路徑逐級向上；支援括號、空白與 git 引號路徑。
- `engine.rs`：規則送入 combined／claude-md 審查代理與驗證輪，違規標 `REVIEW.md`。ultra 傳 `None`，行為不變。
- `command.rs`：輸出尾端列出規則來源與套用狀態。
- `docs/usage.md`、`docs/notes/swe/SA-119.md`。

## 與 PR #593 的行為差異

- 根目錄規則改讀預設分支（#593 讀工作樹，不符 FR-110-01）。
- 超過 150,000 bytes 改為截斷並標示，不中止審查（NFR-110-02）；合計上限 400,000 bytes，超過者逐項列出（FR-110-05）。
- 補上 debug log（NFR-110-03、AC-110-06）。

## 設計取捨

- FR-110-08 與 NFR-110-04：repo 完全沒有 REVIEW.md 時，輸出維持 AC-276-06 的固定訊息，「無適用規則檔」只寫入 debug log；有規則檔但都不適用時，輸出明確列出。
- 根目錄 REVIEW.md 只存在於目前分支時不套用，列為不適用。

## 驗收條件

- AC-110-01～05、NFR-110-04 與驗證輪：`tests/code_review_review_md_test.rs` 7 項。AC-110-06 的 debug log 已實作，沒有自動測試斷言。AC-110-01 以假模型驗證規則傳遞與呈現，未以真實模型實測。
- `cargo check --workspace --tests`：無 error，code_review 相關檔案無警告。
- `cargo test --workspace --no-fail-fast`：2009 passed、0 failed（移除本機 session 的 `OMMD_BASE_URL` 後執行）。
- `module_lint.py`：MODULE-LINT OK。

**已合入：** PR #595 2cec7da1e2e48fcc051924217241c11dcdbe9228（pr_merge.py）

## lead 裁決（2026-12-26，STALE 稽核回覆）
- PR #814 state: CLOSED，未合併。但 SA-119 實作 commit `311d755f5` 已在 main（transit 經 PR #595 `2cec7da1e`，部署 00c66170a 的祖先，已核對 `git merge-base --is-ancestor 311d755f5 main` PASS）。
- PR #814 僅為 docs/notes/swe/SA-119.md 的 task PR，實作已在 main，**不重開 PR #814**，不續做 swe。
- backlog SA-119 已從 Done 改為 Deployed（PM 2026-12-26 核對）。PR #814 已關閉，PR 紀錄保留於本單，不移 handoff/archive/（實作已合入，非撤下案）。
- **Done：** SA-119 結案，無 lead 待辦。

### lead 稽核回覆（2026-12-26，本輪）
- 確認 PR #814 CLOSED，SA-119 實作 `311d755f5` 已在 main（經 PR #595），backlog SA-119 為 Deployed。本單無 lead 待辦。**Done：** STALE 稽核確認完成，SA-119-merge-platform 結案。

### lead 最終確認（2026-12-27，回覆 propagator 7 項稽核）
- 確認 PR #814 CLOSED（未合併），SA-119 實作 commit `311d755f5` 已在 main（經 PR #595 `2cec7da1e`，`git merge-base --is-ancestor 311d755f5 main` PASS）。不重開 PR #814，不續做 swe。
- backlog SA-119 已為 Deployed（PM 2026-12-26 核對）。
- 本單無 lead 待辦。**Done：** STALE 稽核最終確認完成，SA-119-merge-platform 結案。
