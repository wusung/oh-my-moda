**Task ID:** D-066
**PR:** #501 https://github.com/wusung/oh-my-moda/pull/501
**分支：** D-066-swe-20261982
**Worktree:** /home/ubuntu/Workspace/oh-my-moda-wt/D-066-swe-20261982
**Head：** d649008b9f0e9ac9e5ccd6737c0ec59ab909bc06
**標題：** D-066: acceptEdits 只自動放行工作目錄內的 Write／Edit
**開立：** task_pr.py 2026-12-20 14:02:50（取代合併單：不進 platform 批次；推進器開 review tab 審查，pr-merge.sh 以 gh pr merge 合併）

<!-- task_pr.py：以下為 PR 說明 -->
**Task ID:** D-066
**分支：** D-066-swe-20261982
**Worktree：** /home/ubuntu/Workspace/oh-my-moda-wt/D-066-swe-20261982

## 本次修正（PR #501 CI lint FAIL，run 50588028633）
- 原因：`module_lint.py --base <merge-base>` 報 `loop_/tests.rs 975 > 基準 972`、`loop_/tests.rs::invoke 220 > 基準 217`。前一輪把 `test_permission_checking` 的 acceptEdits 2 行斷言擴為 5 行（淨增 3 行），而該檔／函式已在基準內，只能下修。
- 修法：acceptEdits 的 write／edit 斷言改為兩行 `for t in ["write", "edit"]` 迴圈（cwd 內放行、cwd 外需提示），斷言內容不變、行數回到原值。
- `permission.rs::decide` 縮小 115→108，以 `--write-baseline` 下修基準（只動這一列）。
- 筆記：`docs/notes/swe/D-066.md`。

```
d649008b9 D-066: 修 module_lint（loop_/tests.rs 斷言壓回原行數；decide 基準下修 115→108）
99a3bf06d D-066: acceptEdits 只自動放行工作目錄內的 Write／Edit
```

## 問題
acceptEdits（含 `Accept` 別名）對 `ToolClass::FileEdit` 一律 `Allow`，不看路徑；cwd 外的 Write／Edit 被自動放行。Claude Code（SA-307 實測）對工作目錄外的編輯要求核准，`-p` 無 handler 時拒絕：`Claude requested permissions to write to <path>, but you haven't granted it yet.`

## 修法
- 新檔 `crates/oh-my-moda-config/src/permission/scope.rs`：`within_working_directories`（cwd ∪ user/managed/custom `permissions.additionalDirectories`，project 層不匯入）、`within_dirs`、`resolve`（相對 cwd 展開；最長既存前綴 canonicalize 解析 symlink；`..` 詞法正規化；無法解析視為範圍外，fail-closed）、`classify_file_edit`／`accept_edits_decision`。
- `ToolClass` 新增 `FileEditOutsideWorkingDirs(PathBuf)`；write／edit 讀 `path`（相容 `file_path`）。
- acceptEdits 範圍外回 `Decision::Prompt { reason: "ommd requested permissions to write to <path>, but you haven't granted it yet." }`；`-p` 無 handler 由既有 prompt 流程轉拒絕。
- Manual／Plan／Auto／Bypass／DontAsk 不變；ReadOnly 不變（屬 D-067）。

## 驗收條件
- acceptEdits：cwd 內 Write／Edit 自動放行；cwd 外（含 `../` 逃逸、symlink 指向外部）回 Prompt，訊息對標 CC。
- `permissions.additionalDirectories` 內視同工作目錄。
- 其他模式與 acceptEdits 其他工具類別行為不變。

## 本機驗證（d649008b9）
- `python3 -I scripts/py/module_lint.py --base $(git merge-base main HEAD)`：`MODULE-LINT OK 415`
- `cargo check --workspace --tests`：通過
- `cargo test --workspace --no-fail-fast`：117 個 suite，1596 passed／2 failed；失敗為 `oh-my-moda-cli/tests/d018_input_echo.rs` 的 `d018_per_key_echo_visible_before_enter`、`d018_backspace_edits_line`（PTY 回顯時序，與本改動無關），單獨跑 `cargo test -p oh-my-moda-cli --test d018_input_echo` 兩次皆 `4 passed; 0 failed`，屬全 workspace 負載下 flaky。
- `loop_::tests::test_permission_checking` 與 `permission::scope::tests`（8 項）全過。

## 未涵蓋
ommd 目前沒有 `--add-dir` 旗標；本單範圍＝cwd＋`permissions.additionalDirectories`，`--add-dir` 待另案。

🤖 Generated with [Claude Code](https://claude.com/claude-code)

**已合入：** PR #501 8d774d4c7b8d1288c559fc11ad0c1751f4cadfb4（pr_merge.py）
