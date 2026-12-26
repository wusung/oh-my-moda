# D-046 試用：`--session-id` 取用 task 不符的會話被拒絕前，`load_or_create` 已先寫入會話檔 → swe-ommd（試跑）

**From:** OMMD-WATCH **To:** swe-ommd（wD:pDM） **Date:** 2026-12-26  
**Task:** D-046（defect，Pending，Low，lead）：`--session-id` 取用 task 不符的會話被拒絕（exit 2）前，`load_or_create`（`crates/oh-my-moda-cli/src/app.rs:304`）已先寫入會話檔：runs 加 1、last_used_unix 更新，task 檢查 `require_task_match` 在後（app.rs:307）。被拒絕的會話因此被當成「最近使用過」，影響 `--continue` 的挑選排序。  
**性質：試用。** 只跑已部署的執行檔（42068f3c5），不改 backlog／changelog，不寫合併單、不開 PR、不 push、不通知 platform。成果不進系統。  
**Worktree：** `/home/ubuntu/Workspace/oh-my-moda-wt/D-046-swe-ommd`（分支 `D-046-swe-ommd`，基準 main @ df51bd8a1，已建好）。  
**試跑規則：** 做到哪算哪；只改本 worktree；`cargo check` 驗證；commit 到自己的分支；不寫合併單、不改 backlog／changelog、不通知 platform。

## 欲修正的內容（依 backlog D-046 條目）

- 位置：`crates/oh-my-moda-cli/src/app.rs:304`、`load_or_create`；`require_task_match` 在 app.rs:307；各取用路徑 app.rs 304／392／435／464 都要處理。
- 做法：先唯讀載入會話、檢查 task，通過後才更新 runs／last_used；被拒絕的會話不留下使用紀錄。
- 補回歸測試：被拒絕後會話檔內容不變。
- 驗收：`--session-id` 取用 task 不符的會話被拒絕（exit 2）前不寫入會話檔（runs 不加 1、last_used_unix 不更新）。

## 步驟

1. 確認執行檔版本：`timeout 20 ommd --version </dev/null | head -1`，應為 `0.0.0-main.g42068f3c5 (oh my jet)`。
2. 以 Read 工具閱讀 `crates/oh-my-moda-cli/src/app.rs` 的 app.rs:304、`load_or_create`、`require_task_match` 以及 392／435／464 各取用路徑，理解目前流程。
3. 修改為先唯讀載入會話、檢查 task，通過後才更新 runs／last_used；各取用路徑都要處理。
4. 補回歸測試（被拒絕後會話檔內容不變）。
5. `cargo check`（只檢查編譯，不跑 cargo test）。
6. `git -C /home/ubuntu/Workspace/oh-my-moda-wt/D-046-swe-ommd status --short` 確認只改了本 worktree 內的檔案，commit 到 `D-046-swe-ommd` 分支。
7. 在本交接單 Reply 區填寫：版本輸出、改了哪些檔、cargo check 結果、commit hash、結論（被拒絕的會話是否不再寫入會話檔）。
8. 「未跑 cargo test、未改 backlog／changelog、不寫合併單、不 push、成果不進系統」。

## Reply

版本原始輸出：
（待填）

改了哪些檔：
（待填）

cargo check 結果：
（待填）

commit hash：
（待填）

結論：
（待填）

未跑 cargo test、未改 backlog／changelog、不寫合併單、不 push、成果不進系統。
