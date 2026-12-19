**Task ID:** SA-094
**PR:** #391 https://github.com/wusung/oh-my-moda/pull/391
**分支：** SA-094-swe-20261577
**Worktree:** /home/ubuntu/Workspace/oh-my-moda-wt/SA-094-swe-20261577
**Head：** 8c6636eebd99d5c79353073ebf01ce294c4918a1
**標題：** 實作 checkpoint 持久化與 create/list/restore 子命令（修正驗收失敗）
**開立：** task_pr.py 2026-12-19 20:42:58（取代合併單：不進 platform 批次；推進器開 review tab 審查，pr-merge.sh 以 gh pr merge 合併）

<!-- task_pr.py：以下為 PR 說明 -->
SA-094 Checkpointing/rewind 修正（REQ-074）

Task ID: SA-094
分支：SA-094-swe-20261577
Worktree: /home/ubuntu/Workspace/oh-my-moda-wt/SA-094-swe-20261577
派工單：/home/ubuntu/Workspace/oh-my-moda/handoff/SA-094-swe-20261841.md
驗收失敗退回檔：/home/ubuntu/Workspace/oh-my-moda/handoff/SA-094-verify-fail.md

本次修正與原因：
QA 驗收 FAIL：`ommd checkpoint create` 僅回傳「檢查點已建立：<UUID>」但不持久化快照（~/.moda/checkpoints 目錄不存在），導致 `checkpoint list` 顯示「無檢查點」，`checkpoint restore <uuid>` 失敗（No such file or directory (os error 2)），違反 REQ-074 AC-074-01／AC-074-04。退回檔分類為實作缺陷，派回原分支修正；PR 保持開著，重推同一張 PR 更新、重新 review。

根因：main 的 commands/checkpoint.rs 僅以記憶體 CheckpointStore 建立檢查點，create 不寫入 ~/.moda/checkpoints/<uuid>.json；list 讀取空目錄、restore 找不到檔案。本分支改為磁碟持久化（create 寫入 ~/.moda/checkpoints/<uuid>.json，list/restore 讀取同一目錄；symlink/hard link 跳過並印出 skipped 警告，寫入錯誤不靜默；超過 100 個時回收最舊，首份快照保留 FR-074-06），CLI 介面與驗收腳本一致（create <name> --file <file>、list、restore <uuid>）。與 main 合併時誤蓋了非本任務主幹程式碼（git_pr_flow.rs、git_pr_flow/tests.rs、lib.rs、agent.rs、args.rs 註解），已以 `git checkout main -- <檔案>` 恢復；args.rs 與 main 對齊。

**大量刪除：** `crates/oh-my-moda-cli/src/commands/checkpoint.rs` 將 main 的記憶體 CheckpointStore 版改寫為磁碟持久化版（本任務核心修改；main 版不持久化，無法通過 AC-074-01／04）；前述 git_pr_flow 等非本任務程式碼已恢復，不列為本任務刪除。

本次修正：
- crates/oh-my-moda-cli/src/commands/checkpoint.rs：持久化版 create/list/restore（本分支既有，合併後以本分支為準）。
- crates/oh-my-moda-cli/src/commands/checkpoint/tests.rs：9 個單元測試，以 tempdir 做為儲存目錄、不碰 HOME（create/list 往返、上限回收、首份快照保護、restore 寫入、symlink/hard link skipped、重建已刪除檔案、寫入錯誤回傳）。
- crates/oh-my-moda-agent/src/git_pr_flow.rs / git_pr_flow/tests.rs / lib.rs / agent.rs：恢復與 main 合併時誤刪的非本任務程式碼。
- crates/oh-my-moda-cli/src/args.rs：與 main 對齊。
- docs/notes/swe/SA-094.md：補 2026-12-19 swe-20261841 筆記（結果／根因／教訓）。

已 `git merge main` 兩次，目前 `HEAD..main` 為空，分支與 main 無衝突。

git log --oneline main..HEAD：
8c6636eeb Merge branch 'main' into SA-094-swe-20261577
85c5744da Merge branch 'main' into SA-094-swe-20261577
b94fdb772 SA-094: 恢復與 main 合併時誤刪的非本任務程式碼（git_pr_flow、args 註解），並補寫 2026-12-19 修正筆記
935e14fdc SA-094: 修正 checkpoint 不持久化快照並解決與 main 合併衝突
b35a6d97c SA-094: 實作 checkpoint 持久化與 create/list/restore 子命令
0011a1072 SA-094: 修正 checkpoint create 不持久化快照

驗收條件（REQ-074；本機皆已通過，CI 仍為最終判定）：
- cargo check --workspace --tests：EXIT=0
- cargo test --workspace --no-fail-fast：TEST_EXIT=0（workspace 全部通過，0 failed；commands::checkpoint 9/9 通過）
- ommd checkpoint create <name> --file <file> 後 ~/.moda/checkpoints/<uuid>.json 檔案存在（smoke 通過）
- ommd checkpoint list 顯示已建立的檢查點（smoke 通過）
- ommd checkpoint restore <uuid> 成功還原檔案內容；不存在的 UUID 回「讀取檢查點 <uuid> 失敗：No such file or directory (os error 2)」，exit 1（smoke 通過）
- AC-074-05 / AC-074-06：symlink/hard link skipped 警告、100 個上限回收（單元測試覆驗）

不合併、不直接執行 gh、不 prompt platform；由推進器開 review tab 審查，merge-guard／CI／review 通過後由 pr-merge.sh 合併。

🤖 Generated with [Claude Code](https://claude.com/claude-code)

**已合入：** PR #391 142e19ccf5d7a93c702483e94162d1bc33c3ce1c（pr_merge.py）
