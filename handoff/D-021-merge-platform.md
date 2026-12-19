**Task ID:** D-021
**PR:** #412 https://github.com/wusung/oh-my-moda/pull/412
**分支：** D-021-swe-20261870
**Worktree:** /home/ubuntu/Workspace/oh-my-moda-wt/D-021-swe-20261870
**Head：** 9496edeb17994131a36c20612752eed20cf7add4
**標題：** D-021: fallback-model policy exclusion returns settings chain
**開立：** task_pr.py 2026-12-20 01:18:06（取代合併單：不進 platform 批次；推進器開 review tab 審查，pr-merge.sh 以 gh pr merge 合併）

<!-- task_pr.py：以下為 PR 說明 -->
**Task ID:** D-021
**分支:** D-021-swe-20261870
**Worktree:** /home/ubuntu/Workspace/oh-my-moda-wt/D-021-swe-20261870/oh-my-moda
**派工單:** handoff/D-021-swe-20261870.md
**Commits (main..HEAD):**
9496edeb1 D-021: fix --fallback-model policy exclusion to unset with single warning

**改動檔與原因：**
- crates/oh-my-moda-config/src/settings.rs：parse_fallback_model_flag 改為純 parse-stage（逗號分割、trim、空值／非字串捨棄、依序去重、上限 3、"default" 展開），移除 filter-stage 政策過濾與其警告；空值回傳 None，由呼叫端保留 settings 鏈（FR-174-05）。
- crates/oh-my-moda-cli/src/setup.rs：CLI --fallback-model 覆寫改為先純 parse，再於 filter stage 執行單一次 filter_fallback_chain；旗標存在但全部被 availableModels／deniedModels 剔除 → fallback_model = None（視同未設）並僅發單一警告，不再沿 parse 路徑產生兩次相同警告（FR-174-13／FR-175-10）。
- crates/oh-my-moda-config/src/settings/tests.rs：補 parse stage 不查詢模型政策、全空值為 None 的單元測試；調整既有 parse_fallback_model_flag 呼叫簽章。
- crates/oh-my-moda-cli/src/tests.rs：補 d021_fallback_model_all_excluded_is_unset_single_warning 整合測試（collect_startup_warnings：全部剔除 → None + 單一「模型政策移除」警告；parse-stage 空值 → 保留 settings 鏈 ok-b）。

**驗收條件：**
- cargo check --workspace --tests：通過
- cargo test --workspace --no-fail-fast：通過（d018_input_echo 互動 PTY 測試與 plugin install 計時測試於本機沙箱為 flaky／預先存在，單獨執行 pass，與本 diff 無關）
- --fallback-model 全被政策剔除時退回為未設且僅單一警告；parse-stage 空值（--fallback-model ",,,"）退回 settings 鏈

純程式碼任務，非純文件，無大量刪除。
