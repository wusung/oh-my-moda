**Task ID:** D-100
**PR:** #542 https://github.com/wusung/oh-my-moda/pull/542
**分支：** D-100-swe-20262085
**Worktree:** /home/ubuntu/Workspace/oh-my-moda-wt/D-100-swe-20262085
**Head：** bff47c488f8a8afb8011ca3a49c4df11550a70f9
**標題：** D-100: 修正 managed settings 一般純量在 file 層存在時不生效
**開立：** task_pr.py 2026-12-21 03:29:52（取代合併單：不進 platform 批次；推進器開 review tab 審查，pr-merge.sh 以 gh pr merge 合併）

<!-- task_pr.py：以下為 PR 說明 -->
根因分析：
`crates/oh-my-moda-config/src/settings.rs` `merge_and_validate` 在 file 層與 managed 層都存在時以 `let mut s = f.clone()` 為底，只將 managed 的 `permissions.allow/deny/ask` 三組陣列併入，其餘 managed 欄位（model 等一般純量與物件）被靜默丟棄。組織用 managed settings 強制的設定，只要使用者或專案有自己的設定檔就靜默失效，屬政策繞過。

修正檔案:行號：
- crates/oh-my-moda-config/src/settings.rs：merge_and_validate managed 分支（約 line 1060）新增 `layer_merge::overlay_managed(&mut s, m)`；ModelSettings/PermissionsSettings/SkillsSettings/KeybindingsSettings/HooksSettings 補 derive PartialEq。
- crates/oh-my-moda-config/src/settings/layer_merge.rs：新增 `overlay_managed`，以 file 層為底，僅將 managed 欄位「與預設值不同」者覆蓋，故 managed 未設的鍵仍取 file 層；純量以 managed 為準。
- settings/context.rs / settings/sandbox.rs / settings/worktree.rs / settings/vim.rs / settings/checkpoint.rs：補 derive PartialEq。

驗收條件：
- managed 設 model、使用者層也設 model -> 取 managed。
- managed 未設的鍵仍取 file 層。
- `cargo check --workspace --tests` 通過。
- `cargo test --workspace --no-fail-fast`：oh-my-moda-config 345 測試全通過；其餘 crate 失敗為預先存在（auth source resolution 與 permission checking loop 與本次修正無關）。
- 產生 commit bff47c488。
