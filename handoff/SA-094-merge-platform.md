**Task ID:** SA-094
**PR:** #274 https://github.com/wusung/oh-my-moda/pull/274
**分支：** SA-094-swe-20261603
**Worktree:** /home/ubuntu/Workspace/oh-my-moda-wt/SA-094-swe-20261603
**Head：** a04a110c989053b9b92921e546df78c5d8ecae33
**標題：** SA-094: 實作 Checkpointing/rewind 子命令
**開立：** task_pr.py 2026-12-17 18:17:20（取代合併單：不進 platform 批次；推進器開 review tab 審查，pr-merge.sh 以 gh pr merge 合併）

<!-- task_pr.py：以下為 PR 說明 -->
SA-094 Checkpointing/rewind（REQ-074）

實作 `ommd checkpoint` 子命令與檢查點/還原核心邏輯：

- commands/checkpoint.rs：CheckpointStore（建立、列表、取得）、FR-074-06 100 個上限與每檔首份快照保留回收、restore_files（symlink/hard link 跳過並顯示 skipped 警告、寫入錯誤不靜默）
- commands/checkpoint/tests.rs：8 單元測試（建立/列表、上限回收、首份快照保留、一般檔案還原、symlink 跳過、hard link 跳過、新路徑建立、寫入錯誤傳播）
- settings/checkpoint.rs：CheckpointSettings 設定區段（enabled, max_checkpoints, cleanup_period_days）
- 註冊進 commands/mod.rs、args.rs Commands enum、app.rs 分派、settings.rs Settings 結構

驗收：
- cargo check --workspace --tests：EXIT=0
- cargo test --workspace --no-fail-fast：TEST_EXIT=0（8/8 checkpoint 測試通過）
- module_lint.py：無新違規（僅預先存在的 tool_render.rs inline 測試違規）
- commit 訊息含 SA-094

Co-Authored-By: Claude Code <noreply@anthropic.com>

**已合入：** PR #274 4d8ff5d1c91d077efad02c8e20ac9d17c42859ff（pr_merge.py）
