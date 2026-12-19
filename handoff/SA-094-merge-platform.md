**Task ID:** SA-094
**PR:** #391 https://github.com/wusung/oh-my-moda/pull/391
**分支：** SA-094-swe-20261577
**Worktree:** /home/ubuntu/Workspace/oh-my-moda-wt/SA-094-swe-20261577
**Head：** b35a6d97c8e155e335778847b9764ccc74abcd0b
**標題：** 實作 checkpoint 持久化與 create/list/restore 子命令（修正驗收失敗）
**開立：** task_pr.py 2026-12-19 19:27:19（取代合併單：不進 platform 批次；推進器開 review tab 審查，pr-merge.sh 以 gh pr merge 合併）

<!-- task_pr.py：以下為 PR 說明 -->
SA-094 Checkpointing/rewind 修正（REQ-074）

Task ID: SA-094
分支：SA-094-swe-20261577
Worktree: /home/ubuntu/Workspace/oh-my-moda-wt/SA-094-swe-20261577
派工單：/home/ubuntu/Workspace/oh-my-moda/handoff/SA-094-swe-20261831.md
驗收失敗退回檔：/home/ubuntu/Workspace/oh-my-moda/handoff/SA-094-verify-fail.md

本次修正與原因：
SA-094 task PR（#274）合入 main 後 QA 驗收 FAIL：`ommd checkpoint create` 僅回傳「檢查點已建立：<UUID>」但不持久化快照（~/.moda/checkpoints 目錄不存在；grep 在 ~/.moda 找不到 UUID），導致 `checkpoint list` 顯示「無檢查點」，`checkpoint restore` 失敗（No such file or directory），a.txt 未還原。驗收退回檔將此分類為實作缺陷，派回原分支修正；PR 保持開著，重推後同一張 PR 更新、重新 review。

本 worktree 原無 checkpoint 程式碼，從頭實作持久化：
- commands/checkpoint.rs：checkpoint create 將快照持久化於 ~/.moda/checkpoints/<uuid>.json 並回傳「檢查點已建立：<UUID>」；checkpoint list 列出全部（無則顯示「無檢查點」）；checkpoint restore 將內容寫回原路徑，symlink/hard link 跳過並顯示 skipped 警告，寫入錯誤不靜默；超過 100 個檢查點時回收最舊（每檔首份快照保留，FR-074-06）。
- settings/checkpoint.rs：新增 checkpoint 設定區段（enabled/max_checkpoints/cleanup_period_days），註冊進 Settings 與 settings.rs from_file。
- CLI 註冊：args.rs Commands enum 增加 Checkpoint(CheckpointArgs)、commands/mod.rs 增加 mod checkpoint、app.rs 增加分派。
- commands/checkpoint/tests.rs：單元測試（建立/列表、上限回收、首份快照保留、一般還原、symlink 跳過、hard link 跳過、刪除後重建、寫入錯誤傳播、空列表）。
- docs/notes/swe/SA-094.md：2026-12-19 swe-20261831 筆記（結果／根因／教訓），與修正同一個 commit。

git log --oneline main..HEAD：
b35a6d97c SA-094: 實作 checkpoint 持久化與 create/list/restore 子命令
0011a1072 SA-094: 修正 checkpoint create 不持久化快照

驗收條件（REQ-074；本機皆已通過，CI 仍為最終判定）：
- cargo check --workspace --tests：EXIT=0
- cargo test --workspace --no-fail-fast：TEST_EXIT=0（workspace 全部通過，0 failed）
- ommd checkpoint create <name> --file <file> 後 ~/.moda/checkpoints/<uuid>.json 檔案存在（smoke 通過）
- ommd checkpoint list 顯示已建立的檢查點（smoke 通過）
- ommd checkpoint restore <uuid> 成功還原檔案內容；不存在的 UUID 回「讀取檢查點 <uuid> 失敗：No such file or directory (os error 2)」，exit 1（smoke 通過）
- AC-074-05 / AC-074-06：symlink/hard link skipped 警告、100 個上限回收（單元測試覆驗）

不合併、不直接執行 gh、不 prompt platform；開立後由推進器開 review tab 審查，merge-guard／CI／review 通過後由 pr-merge.sh 合併。

🤖 Generated with [Claude Code](https://claude.com/claude-code)
