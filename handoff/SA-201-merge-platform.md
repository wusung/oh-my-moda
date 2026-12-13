**Task ID:** SA-201
**PR:** #97 https://github.com/wusung/oh-my-moda/pull/97
**分支：** SA-201-swe-20261286
**Worktree:** /home/ubuntu/Workspace/oh-my-moda-wt/SA-201-swe-20261286
**Head：** 5fc5753719a5557d253d7d9cb2c17f2f505a32b4
**標題：** SA-201: 修正貼上輸入被拆分為多次提交（CI build 與模組化 lint 修正）
**開立：** task_pr.py 2026-12-13 22:11:08（取代合併單：不進 platform 批次；推進器開 review tab 審查，pr-merge.sh 以 gh pr merge 合併）

<!-- task_pr.py：以下為 PR 說明 -->
**Task ID:** SA-201
**分支：** SA-201-swe-20261286
**Worktree:** /home/ubuntu/Workspace/oh-my-moda-wt/SA-201-swe-20261286
**派工單：** /home/ubuntu/Workspace/oh-my-moda/handoff/SA-201-swe-20261295.md

本次修正：PR #97 CI `cargo build` 失敗（head 727b695a）與模組化 lint 新違規（interactive_loop 358 > 基準 313；paste.rs 內嵌測試 62 > 30），已在原分支修正並將分支同步至最新 main；重推同一張 PR #97，重新 review。

修正內容：
- oh-my-moda/crates/oh-my-moda-cli/src/paste.rs：補入 `std::os::unix::fs::PermissionsExt` 匯入，使 `fs::Permissions::from_mode` 能編譯（修正 `cargo build` 失敗）；修正 `expand_placeholders` 的位元組索引（`abs + rel` 重複計算導致佔位符內容擷取錯誤，paste 單元測試會失敗）。
- oh-my-moda/crates/oh-my-moda-cli/src/interactive.rs：移除 `process_stdin_line` 尾端多餘的 `None` 運算式（傳回型別應為 `()`）；將 `/model` 區塊提取為獨立 `async fn handle_model_command`，使 `interactive_loop` 行數回到基準內（313→291 行）。
- oh-my-moda/crates/oh-my-moda-cli/src/paste/tests.rs：新檔，將 paste.rs 內嵌 `#[cfg(test)] mod tests` 搬移至此（inline 測試區塊上限 30 行）；行為不變。

Commits (main..HEAD):
5fc57537 Merge branch 'main' into SA-201-swe-20261286
e8214941 SA-201: 修正 paste 模組編譯錯誤與模組化 lint 違規
727b695a SA-201: 修正貼上輸入被拆分為多次提交
84f4e5de Merge branch 'main' into SA-201-swe-20261286
936a5a06 SA-201: 合併 main 解 PR #97 衝突（--paste-cache-dir 與 main 端 --max-turns 並存），重推同一張 PR
1cda0506 SA-201: 實作 paste collapsing（REQ-201，bracketed paste 偵測＋800 字元／3 行折疊＋paste cache＋零寬字元移除）

驗收條件（REQ-201）：AC-201-01～AC-201-09 維持；AC-201-05 非 bracketed 貼上 5 行僅提交一次且內容含全部 5 行；AC-201-03 佔位符後加文字僅提交一次、模型收到「完整貼上內容＋該文字」；AC-201-10 cargo test --workspace 全綠（由 GitHub Actions 判定；本機 cargo 閘門擋本機編譯，未執行）。

與 main 衝突：已在 worktree 內執行 `git merge main` 解決（不 rebase、不 force）。

不屬本任務的退回檔條件（屬其他任務／阻塞於其他 REQ／等其他任務部署後補驗）：無。
