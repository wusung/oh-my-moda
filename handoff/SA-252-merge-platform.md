**Task ID:** SA-252
**PR:** #563 https://github.com/wusung/oh-my-moda/pull/563
**分支：** SA-252-swe-20262131
**Worktree:** /home/ubuntu/Workspace/oh-my-moda-wt/SA-252-swe-20262131
**Head：** 6bb976b76a124938f011579884742988b33fb574
**標題：** Redo：接入 code_conventions 系統提示片段，修復 AC-242-01／02
**開立：** task_pr.py 2026-12-21 10:53:29（取代合併單：不進 platform 批次；推進器開 review tab 審查，pr-merge.sh 以 gh pr merge 合併）

<!-- task_pr.py：以下為 PR 說明 -->
**Task ID:** SA-252（Redo：驗收失敗退回，修正後重推）
**分支：** SA-252-swe-20262131
**Worktree:** /home/ubuntu/Workspace/oh-my-moda-wt/SA-252-swe-20262131
**交接單：** /home/ubuntu/Workspace/oh-my-moda/handoff/SA-252-swe-20262131.md
**提交：** `git -C /home/ubuntu/Workspace/oh-my-moda-wt/SA-252-swe-20262131 log --oneline main..HEAD`
9e2218bbe SA-252: Redo 接入 code_conventions 系統提示片段（REQ-242）
6bb976b76 SA-252: 修復 code_conventions 偵測測試夾具與實作契約不符並編入測試模組

**本次修正與原因：**
review agent FAIL 指出測試 `segment_contains_detected_conventions_and_fixed_instructions`
（code_conventions/prompt/tests.rs）以 JS `function add_numbers(...)` 當 snake_case 對照組，
但 `detect_function_naming` 僅比對 Rust `fn <name>(`，兩檔皆命中不上，naming 偵測為
`unclear`，斷言 `segment.contains("snake_case")` 失敗，使 `cargo test --workspace` 非全綠，
違反 REQ-242 NFR-242-03。

修正：
- 測試夾具改為 Rust `fn add` / `fn add_numbers`，與 `detect_function_naming` 僅比對 `fn`
  的文件化契約一致；naming 偵測為 `snake_case`、縮排偵測為 2 空格，斷言通過。
- `prompt.rs` 補上 `#[cfg(test)] mod tests;`：測試檔此前未編入建置，CI 抓不到。
- 修同檔編譯錯誤：`tempfile::temp_dir()` → `tempfile::tempdir()`、`&dir` → `dir.path()`、
  `Vec<(String, &str)>` 轉為 `&[(&str, &str)]` 傳入 `write_git_repo_with_files`。
- 未動實作邏輯：agent.rs 接入（--bare 時略過）與 prompt.rs 片段內容不變，AC-242-01/02/03
  維持。

**本機驗證：** `cargo check --workspace --tests` 通過；`cargo test --workspace --no-fail-fast`
code_conventions 全綠（含原失敗項）。僅餘 6 個 auth 環境變數測試失敗（`OMMD_AUTH_TOKEN`/
`OMMD_API_KEY` 預期差異），與 main 預期差異相同、預先存在，與本改動無關，不在此
任務範圍修改。

**驗收條件：** AC-242-01／02 以 stub 記錄的 system prompt 含偵測結果為準（P2 與 P4
對照組排除泛用文字）；AC-242-03 不自動修改既有檔案格式。分類：實作缺陷，不屬其他
任務，無阻塞條件，全部實作。

**已合入：** PR #563 ff7ad12b547f6aaf9b15e57ebc85342a5f70cc1a（pr_merge.py）
