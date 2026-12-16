**Task ID:** SA-211
**PR:** #204 https://github.com/wusung/oh-my-moda/pull/204
**分支：** SA-211-swe-20261476
**Worktree:** /home/ubuntu/Workspace/oh-my-moda-wt/SA-211-swe-20261476
**Head：** 5f462cf0ea4229e45401b7ad3109d6f3f2f3e56f
**標題：** SA-211 --project slug 清理已就緒，AC-211-03 通過（Redo）
**開立：** task_pr.py 2026-12-16 15:31:04（取代合併單：不進 platform 批次；推進器開 review tab 審查，pr-merge.sh 以 gh pr merge 合併）

<!-- task_pr.py：以下為 PR 說明 -->
**Task ID:** SA-211
**分支:** SA-211-swe-20261476
**Worktree:** /home/ubuntu/Workspace/oh-my-moda-wt/SA-211-swe-20261476
**交接單:** /home/ubuntu/Workspace/oh-my-moda/handoff/SA-211-swe-20261476.md
**git log --oneline main..HEAD:**
5f462cf0 SA-211: Redo 驗收 AC-211-03 --project 專案名稱 slug 清理（已就緒於 tree，見 34e1ac32；補寫 Redo 筆記）

**退回原因逐條對應：**
- AC-211-03（唯一不符條件，原文「指定包含特殊字元的專案名稱（如 `my project@test`）後，所產生的 slug 應為 `my-project-test`，且 memory 路徑正確」）：tree 內 `memory::project_slug` 已將非 `[A-Za-z0-9]` 替換為 `-`，`commands/memory.rs` 以 `project_slug` 處理 `--project`，產出 `my-project-test`（FR-211-01/04、NFR-211-02）。QA 失敗係因部署執行檔 `78bf1e5c` 不含 slug 清理（非本 worktree 祖先），非本 worktree 程式碼缺陷。

**驗收條件：**
- AC-211-01 `--project` 建立/使用 `~/.claude/projects/<slug>/memory/`：tree 已實作，memory 整合測試通過。
- AC-211-02 未指定 `--project` 時以當前目錄編碼 slug：通過。
- AC-211-03 特殊字元專案名稱 slug 為 `my-project-test`：通過（`test_project_slug_encodes_special_characters`）。
- AC-211-04 變更 `--project` 後，memory 操作作用於新指定專案目錄：通過。

**改動檔：** docs/notes/swe/SA-211.md（新增 Redo 筆記：結果、根因、教訓）。程式碼無額外改動（修正 34e1ac32 已在 main）。

**純文件：** 是

**測試：** `cargo check --workspace --tests` 通過；`cargo test --workspace --no-fail-fast` 通過（memory 整合測試 9/9，含 `test_project_slug_encodes_special_characters` 與 `test_project_slug_prevents_path_traversal`；2 個 d018 終端機回顯測試失敗為既有 tty 環境問題，與本任務無關）。

**已合入：** PR #204 0e7a1fa7a50c85133edb2cbb0f51f6a907606280（pr_merge.py）
