**Task ID:** FIX-CI-MAIN-002
**PR:** #39 https://github.com/wusung/oh-my-moda/pull/39
**分支：** FIX-CI-MAIN-002-coord
**Worktree:** /home/ubuntu/Workspace/oh-my-moda-wt/FIX-CI-MAIN-002-coord
**Head：** 0a10121eec9ad05cd3cef3c65d00d63036545121
**標題：** 修復 main 編譯失敗（zip 9 API、render.rs 多餘括號、plugin init 型別）
**開立：** task_pr.py 2026-12-10 12:15:14（取代合併單：不進 platform 批次；推進器開 review tab 審查，pr-merge.sh 以 gh pr merge 合併）

<!-- task_pr.py：以下為 PR 說明 -->
**Task ID:** FIX-CI-MAIN-002
**分支：** FIX-CI-MAIN-002-coord
**Worktree:** /home/ubuntu/Workspace/oh-my-moda-wt/FIX-CI-MAIN-002-coord

## 問題
origin/main 編譯失敗（全新 clone `cargo check -p oh-my-moda-agent` 即失敗），所有 task PR 的 build-test／lint／windows-build 都 FAIL（#35、#37、#38）。main 的 CI 沒抓到：這些改動直接進 main，對應的 push 沒有觸發含 build 的 CI run。

## 修正（只修編譯，不改行為）
1. `crates/oh-my-moda-agent/src/plugin.rs`：f580ed21 把 zip 2 升到 9，`ZipFile::name()` 改回傳 `Result<Cow<str>>`；名稱無法解碼的項目略過（同逃出目錄的處理）。
2. `crates/oh-my-moda-cli/src/render.rs`：239b1151（SA-207）刪 `interactive()`／`prompt()` 時多留一個 `}`，且 `prompt()` 仍有呼叫端 → 還原成 7815a675 的內容（diff 為空）。SA-207 FR-207-09 的意圖由原任務重做。
3. `crates/oh-my-moda-cli/src/main.rs`：60f5100e（SA-063）match 兩支型別不同 → `Some(dir)` 改 `PathBuf::from(dir)`。

## 驗證
`cargo check --workspace --all-targets`：Finished。fmt：三檔既有的 rustfmt 差異非本次引入。
