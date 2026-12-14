**Task ID:** SA-172
**PR:** #108 https://github.com/wusung/oh-my-moda/pull/108
**分支：** SA-172-swe-20261302
**Worktree:** /home/ubuntu/Workspace/oh-my-moda-wt/SA-172-swe-20261302
**Head：** 520b0e02341cc346f04d96b8ca628de9b8da908e
**標題：** SA-172: blockReads/blockWritesOutsideWorkingDirectories working-directory 圍欄（REQ-172）
**開立：** task_pr.py 2026-12-14 22:48:45（取代合併單：不進 platform 批次；推進器開 review tab 審查，pr-merge.sh 以 gh pr merge 合併）

<!-- task_pr.py：以下為 PR 說明 -->
**Task ID:** SA-172
**分支:** SA-172-swe-20261302
**Worktree:** /home/ubuntu/Workspace/oh-my-moda-wt/SA-172-swe-20261302
**派交接單:** /home/ubuntu/Workspace/oh-my-moda/handoff/SA-172-swe-20261342.md（lead 輪數上限裁決：續做，同分支）

**本次修正與原因：**
PR #108 CI run 49162855919（head defbfe03）`cargo build` 失敗。本機 `cargo check --workspace --tests` 實測 defbfe03 仍有 6 個編譯錯誤，本輪 520b0e02 全數修正：
- `oh-my-moda/crates/oh-my-moda-config/src/block.rs`：`permissions_block_bools(&path)`（原少 `&`）；`serde_json::from_str::<Value>` 取代非法語法 `let Ok(value: Value)`；`cwd_abs`、glob `target` 改 clone 修 move 後借用；settings 檔比對改 `*sf == resolved`。
- `oh-my-moda/crates/oh-my-moda-config/src/block/tests.rs`：`canonicalize_fail_closed_denied` 先解 `Option` 再檢查訊息；移除未用的 `Path` import。
- `oh-my-moda/docs/notes/swe/SA-172.md`：修正筆記。
行為邏輯不變。

**本機驗證（2026-12-14）：**
- `cargo check --workspace --tests`：Finished，0 error（剩餘 warning 皆在既有、非本分支檔案）
- `cargo test --workspace --no-fail-fast`：rc=0，55 組 test result ok、0 FAILED；`block::tests` 11 項全過
- `python3 -I scripts/py/module_lint.py`：MODULE-LINT OK
- `cargo clippy -p oh-my-moda-config`：block.rs 無 error

**`git log --oneline main..HEAD`：**
520b0e02 SA-172: 修正 block.rs／block/tests.rs 剩餘編譯錯誤（本機 cargo check／test 通過）
defbfe03 SA-172: 移除 block.rs 不必要的 &mut cast（lints 相容性修正）
5fb83094 SA-172: 修正 block.rs 與 block/tests.rs 型別缺陷（cargo build --workspace 無法編譯）
cd503747 SA-172: 記錄 swe-20261304 修正筆記（CI build 失敗待 CI 判定）
8a25af1b SA-172: 實作 blockReads/blockWritesOutsideWorkingDirectories working-directory 圍欄（REQ-172）

**改動檔案（main...HEAD）：** crates/oh-my-moda-config/src/block.rs（新）、block/tests.rs（新）、config/src/lib.rs（`pub mod block;`）、crates/oh-my-moda-agent/src/loop_.rs（權限閘門前呼叫 block_decision）、docs/notes/swe/SA-172.md

**驗收條件（REQ-172 AC-172-01～AC-172-14）：**
reads 基本拒絕＋訊息含鍵名；writes 基本＋bypass 不生效；any-true-wins；allow 規則不穿透；settings 檔寫保護；repo additionalDirectories 不放行；symlink 外部拒絕；canonicalize 失敗 fail-closed；mock transport 零新增請求；未設鍵時行為零差異；拒絕訊息無憑證；managed fail-closed；元件邊界（/work/proj2 不屬於 /work/proj）。

**未動（原因）：** FR-172-09 讀取例外的 ommd 使用者層等效路徑待 Lead 盤點定稿，維持 fail-closed 全拒絕；write 例外初版不開放（OQ-7）。
