**Task ID:** D-066
**PR:** #556 https://github.com/wusung/oh-my-moda/pull/556
**分支：** D-066-swe-20262112
**Worktree:** /home/ubuntu/Workspace/oh-my-moda-wt/D-066-swe-20262112
**Head：** ea6c3f0690840549a477238bea80b00c0fdb47c0
**標題：** Redo acceptEdits permissions.additionalDirectories 視同工作目錄（修正讀錯設定鍵）
**開立：** task_pr.py 2026-12-21 07:32:35（取代合併單：不進 platform 批次；推進器開 review tab 審查，pr-merge.sh 以 gh pr merge 合併）

<!-- task_pr.py：以下為 PR 說明 -->
D-066 Redo：acceptEdits `permissions.additionalDirectories` 內的 write/edit 應自動放行（驗收 #4 修正）

Task ID: D-066
分支: D-066-swe-20262112
Worktree: /home/ubuntu/Workspace/oh-my-moda-wt/D-066-swe-20262112
交接單: /home/ubuntu/Workspace/oh-my-moda/handoff/D-066-swe-20262112.md
提交: ea6c3f069
git -C /home/ubuntu/Workspace/oh-my-moda-wt/D-066-swe-20262112 log --oneline main..HEAD:
ea6c3f069 D-066: Redo 修正 extra_working_dirs 讀取 permissions.additionalDirectories（CC 格式）

退回原因與逐條修正（驗收檔 /home/ubuntu/Workspace/oh-my-moda/oh-my-moda/docs/acceptance/D-066.md，PM 判定 2026-12-20；REQ：無，Source=defect）：

- #4 ❌ `permissions.additionalDirectories` 內的 write/edit 在 acceptEdits 應自動放行；實測全部被拒，訊息 `ommd requested permissions to write to <run>/outside/w-ad.txt, but you haven't granted it yet.`；對照頂層 `additionalDirectories` 反而放行。
  根因：`crates/oh-my-moda-config/src/block.rs` `extra_working_dirs()` 讀設定檔 **頂層** `additionalDirectories`，未讀 `permissions.additionalDirectories`（CC 格式鍵不生效）。單元測試 `additional_directories_allowed` 直接傳 `within_dirs` 目錄，未經 settings 解析，故 CI 未攔到。
  修正：`collect_extra_dirs()` 改讀 `permissions.additionalDirectories`（user/managed/custom 層；project 層不匯入，FR-172-05），不再讀頂層鍵。`blockReads`/`blockWrites` 與 acceptEdits FileEdit 共用 `block::working_directories`，同一修正同時受益；`scope/classify_file_edit` 與 `accept_edits_decision` 已正確，無須改動。
  測試：`block/tests.rs` 新增 4 項經 settings 解析的測試（CC 格式生效、頂層鍵忽略、project 層不匯入、異常值與錯誤類型忽略）。
  筆記：`docs/notes/swe/D-066.md` 附 `## 2026-12-21 swe-20262112 Redo` 節（結果／根因／教訓）。

驗收條件對照（D-066.md）：
- #1 acceptEdits cwd 內 Write/Edit 自動放行 ✅ 維持通過
- #2 cwd 外 Write/Edit 回 Prompt，訊息對標 CC ✅ 維持通過
- #3 `../` 逃逸與 symlink 指向 cwd 外 → 拒絕 ✅ 維持通過
- #4 `permissions.additionalDirectories` 內自動放行 ❌ → 經此修正預期通過
- #5 其他模式與 acceptEdits 其他工具類別行為不變 ✅ 維持通過
- #6 單元測試於部署版 CI 通過 ✅ `cargo test --workspace`：oh-my-moda_config 334 pass（含新增 4 測試）

驗證：
- `cargo check --workspace --tests` 通過
- `cargo test --workspace --no-fail-fast`：oh-my-moda_config 全通過；oh-my-moda-agent auth 6 項與 oh-my-moda-cli auth_status 3 項因沙盒環境變數（`OMMD_AUTH_TOKEN` 等）預既失敗，與本改動（block.rs）無共享程式碼路徑，非本改動造成
- `python3 -I scripts/py/module_lint.py --base $(git merge-base main HEAD)`：MODULE-LINT OK 498

未列入本項（由 lead 裁決或歸其他案，已在交接單 Reply 區說明，不列「待使用者裁決」）：
- `--add-dir`：ommd 無此旗標，交接單已明定另案
- project 層 `permissions.additionalDirectories`：FR-172-05 設計，交 SA 評估
- 頂層 `additionalDirectories` 過渡相容：是否保留由 lead 裁決；本次不保留，對標 Claude Code

不合併、不移除 worktree、不直接執行 gh、不 prompt platform；推進器之後會關本 tab。

**已合入：** PR #556 45d87b4ded9516df68c81dbb5a0c84616b94d5c8（pr_merge.py）
