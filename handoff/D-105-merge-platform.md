**Task ID:** D-105
**PR:** #539 https://github.com/wusung/oh-my-moda/pull/539
**分支：** D-105-swe-20262081
**Worktree:** /home/ubuntu/Workspace/oh-my-moda-wt/D-105-swe-20262081
**Head：** f8b2972dfc7919751e82bb2c5fc1bbb256edaff8
**標題：** D-105: 修正 auto mode 權限分類器攔截所有檔案操作（擋部署）
**開立：** task_pr.py 2026-12-21 04:00:06（取代合併單：不進 platform 批次；推進器開 review tab 審查，pr-merge.sh 以 gh pr merge 合併）

<!-- task_pr.py：以下為 PR 說明 -->
## D-105：PR 檢查沒過，修正（swe-20262088）

Task ID：D-105
分支：D-105-swe-20262081
Worktree：/home/ubuntu/Workspace/oh-my-moda-wt/D-105-swe-20262081
HEAD：f8b2972df

## 本次修正與原因

CI 失敗為 `job=lint`（run 50668236889，head 6b83cc055）：`scripts/py/module_lint.py` 回報 `oh-my-moda/crates/oh-my-moda-agent/src/loop_/tests.rs` 980 行 > 基準 971、`invoke` 226 > 基準 217。根因是上一輪 6b83cc055 在 `loop_with_mode` 加入分類器端點設定、在 `test_permission_checking` 改為 `ClassifierFailed` 斷言，使 baseline 內兩項皆成長 9 行；lint 棘輪規定基準內項目變大即 FAIL，基準只能下修不能調高。

本輪僅收線（不改測試行為）：
- `loop_/tests.rs` 980->970（<= 基準 971）：壓縮 `loop_with_mode` 與 Auto mode 斷言的註解為單行，移除兩處多餘空行。
- `scripts/module-baseline.json`：以 `--write-baseline` 下修 `loop_/tests.rs` 971->970（僅下修，未調高）。
- `docs/notes/swe/D-105.md`：補上本輪筆記（結果、根因、教訓）。

## main..HEAD

f8b2972df D-105: 修正 lint 回歸，將 loop_/tests.rs 收線回基準內
6b83cc055 D-105: 修正 auto mode 分類器失敗時非互動應拒絕而非放行，修復 SA-133 回歸
38b8ab022 D-105: 修正 auto mode 權限分類器不攔截所有檔案操作，確保 D-017 試跑可異動檔案並 commit

## 驗收條件（clean env 本機驗證）

- `cargo check --workspace --tests`：通過。
- `cargo test --workspace --no-fail-fast`：
  - `loop_::auto_gate::tests`（d070）：5/5 通過
  - `loop_::tests::test_permission_checking`：通過
  - `sa133_unchecked_action`：7/7 通過（CI 失敗的兩個現已通過）
  - `module-lint`：MODULE-LINT OK
- 殘餘失敗 `sa201_paste_collapse` 2 個時序測試：既有失敗，與本任務（auto mode 權限分類器）無關，不在本 diff 內，不實作（依退回檔範圍規則，在 PR 說明註明）。

PR 保持開著，重推後同一張 PR 更新、重新 review；不合併、不移除 worktree。

**已合入：** PR #539 85643a3fb34a44a3ab1355f52c1213047c52d9c3（pr_merge.py）
