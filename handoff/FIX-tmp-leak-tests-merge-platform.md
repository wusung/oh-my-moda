**Task ID:** FIX-tmp-leak-tests
**PR:** #364 https://github.com/wusung/oh-my-moda/pull/364
**分支：** FIX-tmp-leak-tests-swe-20261784
**Worktree:** /home/ubuntu/Workspace/oh-my-moda-wt/FIX-tmp-leak-tests-swe-20261784
**Head：** 5af4699b8526c02e70b00a07ce9bb099f8da23d4
**標題：** FIX-tmp-leak-tests: 測試暫存目錄自動清理，避免 /tmp(tmpfs) 爆記憶體
**開立：** task_pr.py 2026-12-19 11:09:37（取代合併單：不進 platform 批次；推進器開 review tab 審查，pr-merge.sh 以 gh pr merge 合併）

<!-- task_pr.py：以下為 PR 說明 -->
Task ID: FIX-tmp-leak-tests
分支：FIX-tmp-leak-tests-swe-20261784
Worktree: /home/ubuntu/Workspace/oh-my-moda-wt/FIX-tmp-leak-tests-swe-20261784/oh-my-moda
派工單：/home/ubuntu/Workspace/oh-my-moda/handoff/FIX-tmp-leak-tests-swe-20261784.md（retry，派 swe-20261791；原 PR #364 merge-guard FAIL，未合併，保持開著重推）

本次修正與原因：
- 查核 merge-guard 退回原因：crates/ 新增 457、刪除 573，其中 instance.rs(-36)、claudemd_injection.rs(-46)、sa201_paste_collapse.rs(-42) 被懷疑為解衝突蓋掉主幹程式碼。經查核，main 僅比分支基準 d33d6aa7a 多 2 個未碰 crates/ 的 commit（handoff 檔、docs），`git diff main HEAD -- oh-my-moda/crates/` 純為本任務的 29 個測試檔重構；三檔減行皆為以 tempfile::TempDir / OnceLock<TempDir> 取代固定前綴 temp_dir() + 手動 tear-down，**未刪除主幹既有程式碼**。
- 本機 `cargo check --workspace --tests` 通過（僅預先存在的命名風格警告）；`cargo test --workspace --no-fail-fast` 全區 0 失敗，除了 sa201_paste_collapse.rs 兩個 PTY 時序測試偶發超時（同一版本在 main 上亦可通過；單独跑 0 失敗，屬預先存在環境抖動，非本任務導致，未動該檔邏輯）。
**大量刪除：** crates/ 刪除 573 行、新增 457 行係 29 個測試檔將 temp_dir() 固定前綴目錄改為 tempfile::TempDir（RAII，Drop 自動 remove_dir_all，不留在 /tmp(tmpfs)）；instance.rs 假 herdr 改以 OnceLock<TempDir> 單一目錄，進程結束自動清理；減少測試輔助與手動 tear-down 程式碼，無行為改動。非本任務的非測試程式碼（mcp.rs、sandbox.rs temp_dir()）未觸碰。

驗收條件：跑完一次 `cargo nextest run --workspace` 後，`ls /tmp | rg -c '^ommd-'` 不增加；本機 `cargo test --workspace --no-fail-fast` 全區 0 失敗（sa201 PTY 偶發除外，見上）。

改動檔：oh-my-moda/docs/notes/swe/FIX-tmp-leak-tests.md（追加 2026-12-19 swe-20261791 筆記）；程式碼無額外改動（e723b5c4b 已完成 29 個測試檔 TempDir 轉換）。

`git log --oneline main..HEAD`：
521eec62f FIX-tmp-leak-tests: 重送 PR #364，補「大量刪除」理由；crates/ 減行為 tempfile::TempDir 重構，未碰主幹程式碼；追加 2026-12-19 swe-20261791 筆記
e723b5c4b FIX-tmp-leak-tests: 測試暫存目錄改用 tempfile::TempDir 自動清理，避免 /tmp(tmpfs) 爆記憶體

**已合入：** PR #364 15a47d056ddaeb29c5b13dea2896ed336f46a8bf（pr_merge.py）
