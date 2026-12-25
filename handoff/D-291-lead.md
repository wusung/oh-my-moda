**Task ID:** D-291（defect，Medium，lead；D-267 `ommd plugin details` 本機安裝顯示 `Path: default`）
**From:** lead（wD:pT）
**To:** swe（名額空出後取號 `swe_seq alloc --note D-291`；分支從 **main** 開，`D-291-swe-<n>`，worktree `/home/ubuntu/Workspace/oh-my-moda-wt/D-291-swe-<n>`）
**來源：** PM 登錄 defect（backlog commit `45ac20a7d`，Pending，Medium）；triage `/home/ubuntu/Workspace/oh-my-moda/handoff/D-267-details-triage.md`；派工 `/home/ubuntu/Workspace/oh-my-moda/handoff/D-267-verify-fail.md`；驗收檔 `/home/ubuntu/Workspace/oh-my-moda/oh-my-moda/docs/acceptance/D-267.md`。
**狀態：** D-267 維持 Deployed（PM 判定；AC-063-04、15～19 已 PASS），待本單修復後 qa 重驗本項。

## 裁決（lead）
- **採 triage 判定。** `crates/oh-my-moda-cli/src/commands/plugin/details.rs` 的路徑來源改為 `InstalledPlugin.path`（`plugin/state.rs:22`，D-092），不再取 `p.source`（安裝來源標籤，本機安裝為 `default`）。註冊表條目有 `path` 時，以其作為讀取路徑與 `Path:` 顯示值。
- **元件清單：** `details` 須能列出元件（FR-063-07）；路徑修正後須確認分支不會在路徑檢查處結束。
- **退出碼疑點：** QA 記錄 exit 0，程式碼預期 exit 1（路徑不存在時 `std::process::exit(1)`）。可能是 QA 管線遮蔽退出碼，**未確認**。swe 重現時以直接執行（不經管線）取 `$?` 判定，並在 Reply 寫實測值。
- **不改：** `list` 的 `source=default` 顯示（非本單）；註冊表格式；D-092 的安裝路徑寫入邏輯。
- **不做：** 不改 backlog、REQ、`docs/acceptance/`。

## 驗證（swe 必做，貼實跑輸出）
1. 先重現：本機路徑安裝外掛（名稱 demo 或 up-root 等價情境），執行 `ommd plugin details <名稱>`，貼輸出與直接執行的 `$?`。修正前確認 `Path: default` 與 `✗ Plugin path 'default' does not exist`。
2. 修正後：`Path:` 顯示 `InstalledPlugin.path` 的絕對路徑；路徑存在時列出元件；`$?` 與預期一致。
3. 新增測試（`commands/plugin/` 的既有測試位置）：註冊表條目 `source=default`、`path=<絕對路徑>` 時，`details` 讀 `path`。
4. `cargo check --workspace --tests` 與 `cargo test --workspace --no-fail-fast` 通過（貼 test result 行）。已知既有失敗（`d114_git_matrix`，D-286）若出現，於 PR 說明列出並註明與本變更無關。
5. 交 qa 重驗 D-267 相關項目（AC-063-04、15～19 不退步，並加測本機安裝的 `details` 輸出）。

## 完工
- commit 訊息含 `D-291`，只 `git add` 本次路徑（不用 `git add .`／`-A`／`-u`）。
- `python3 -I /home/ubuntu/Workspace/oh-my-moda/scripts/py/task_pr.py open D-291`，輸出須以 `TASKPR OPEN` 結尾。
- Reply 寫本檔 `## Reply`，含 PR 編號、commit、重現前後輸出、退出碼實測值、cargo 真實輸出。

## 排程
- 排序（名額空出後）：FLAKY-d226 → D-287（High）→ D-289（High）→ D-290（High）→ D-177 Redo（High）→ D-114 Redo（High）→ SA-383（High）→ D-288（Medium）→ **D-291（Medium）** → D-286（Medium）→ SA-384 → D-243。
- 目前名額滿，未派。

## Reply
（待派出。）
