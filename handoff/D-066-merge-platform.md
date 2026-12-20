**Task ID:** D-066
**PR:** #501 https://github.com/wusung/oh-my-moda/pull/501
**分支：** D-066-swe-20261982
**Worktree:** /home/ubuntu/Workspace/oh-my-moda-wt/D-066-swe-20261982
**Head：** 99a3bf06da732848c65d29b9af831277b9e31a61
**標題：** D-066: acceptEdits 只自動放行工作目錄內的 Write／Edit
**開立：** task_pr.py 2026-12-20 13:51:16（取代合併單：不進 platform 批次；推進器開 review tab 審查，pr-merge.sh 以 gh pr merge 合併）

<!-- task_pr.py：以下為 PR 說明 -->
## 問題
acceptEdits（含 `Accept` 別名）對 `ToolClass::FileEdit` 一律 `Allow`，不看路徑；cwd 外的 Write／Edit 被自動放行。Claude Code（SA-307 實測）對工作目錄外的編輯要求核准，`-p` 無 handler 時拒絕：`Claude requested permissions to write to <path>, but you haven't granted it yet.`

## 修法
- 新檔 `crates/oh-my-moda-config/src/permission/scope.rs`：
  - `pub fn within_working_directories(path: &Path, cwd: &Path) -> bool`：工作目錄＝`block::working_directories(cwd)`（改為 `pub(crate)` 重用；canonicalize(cwd) ∪ user/managed/custom `permissions.additionalDirectories`，project 層不匯入，FR-172-05）。
  - `pub fn within_dirs(path, cwd, dirs) -> bool`：同上但目錄集合由呼叫端提供（供 SA-307 `auto`、D-067 讀取與測試重用）。
  - `pub fn resolve(path, cwd) -> Option<PathBuf>`：相對 cwd 展開；最長既存前綴 canonicalize（解析 symlink），其餘元件詞法正規化（處理 `..`）；無法 canonicalize → 視為範圍外（fail-closed）。
  - `classify_file_edit`／`accept_edits_decision`：permission.rs 只留呼叫。
- `ToolClass` 新增 `FileEditOutsideWorkingDirs(PathBuf)`（因帶路徑，移除 `Copy` derive）；`classify_tool` 的 write／edit 讀 `path`（相容 `file_path`）判斷。
- acceptEdits 範圍外回 `Decision::Prompt { reason: "ommd requested permissions to write to <path>, but you haven't granted it yet." }`；`-p` 無 handler 由既有 prompt 流程轉拒絕，tool_result 含此文字。
- Manual／Plan／Auto／Bypass／DontAsk 行為不變；ReadOnly 不變（屬 D-067）。
- permission.rs 427 → 425 行；`decide` 函式行數下降（基準 115）。

## 測試
`permission/scope/tests.rs`（8 項）：cwd 內 write／edit 放行、cwd 外回 Prompt 且訊息對標 CC、`file_path` 鍵、`additionalDirectories` 內放行、`../` 逃逸、symlink（目錄與檔案）指向 cwd 外回 Prompt、acceptEdits 其他類別不變、其他模式對 cwd 外編輯行為不變。
`loop_::tests::test_permission_checking`：原斷言 acceptEdits 放行 `/tmp/x`（即本缺陷），改為 cwd 內放行、cwd 外需提示。

本機：`cargo check --workspace --tests` 通過；`cargo test --workspace --no-fail-fast` 1597 passed／1 failed——失敗為 `commands::plugin::install::tests::run_install_commands_aggregates_any_failure`（`sh -c` stderr 偵測，與本改動無關；單獨跑該 crate 257/257 兩次通過，屬全 workspace 負載下的 flaky）。module_lint：`MODULE-LINT OK 413`。

## 未涵蓋
ommd 目前沒有 `--add-dir` 旗標（main 上 `git grep add-dir` 零命中）；本單範圍＝cwd＋`permissions.additionalDirectories`，`--add-dir` 待另案。

🤖 Generated with [Claude Code](https://claude.com/claude-code)
