**Task ID:** SA-211
**PR:** #142 https://github.com/wusung/oh-my-moda/pull/142
**分支：** SA-211-swe-20261354
**Worktree:** /home/ubuntu/Workspace/oh-my-moda-wt/SA-211-swe-20261354
**Head：** 34e1ac3249c461ea1bd2fc048ca89d4b47e0d529
**標題：** SA-211 實作 --project 選項，隔離 auto-memory 專案目錄
**開立：** task_pr.py 2026-12-15 04:30:25（取代合併單：不進 platform 批次；推進器開 review tab 審查，pr-merge.sh 以 gh pr merge 合併）

<!-- task_pr.py：以下為 PR 說明 -->
Task ID: SA-211
分支: SA-211-swe-20261354
worktree: /home/ubuntu/Workspace/oh-my-moda-wt/SA-211-swe-20261354
派工單: /home/ubuntu/Workspace/oh-my-moda/handoff/SA-211-swe-20261354.md

`git log --oneline main..HEAD`:
34e1ac32 feat(cli): 實作 --project 選項，隔離 auto-memory 專案目錄（REQ-211 / SA-211）

改了哪些檔與原因：
- oh-my-moda/crates/oh-my-moda-cli/src/memory.rs：新增 `project_slug()`，將 `--project` 值編碼為路徑安全 slug（非 [A-Za-z0-9] 皆換成 `-`），防止路徑遍歷（FR-211-01/04、NFR-211-02）。
- oh-my-moda/crates/oh-my-moda-cli/src/commands/memory.rs：`ommd memory` 子命令在使用 `--project` 前以 `project_slug()` 清理，建立/使用 `~/.claude/projects/<slug>/memory/`；未指定 `--project` 時預設用當前目錄的編碼 slug（FR-211-02）。選項僅影響 memory 相關操作，不改變其他功能的工作目錄或專案偵測（FR-211-03）。專案名稱解析僅做字元替換，開銷遠低於 5ms（NFR-211-01）。
- oh-my-moda/crates/oh-my-moda-cli/tests/memory.rs：重寫為以 slug 與 temp HOME 驗證；新增 `test_project_slug_encodes_special_characters`（`my project@test` → `my-project-test`，AC-211-03）與 `test_project_slug_prevents_path_traversal`（`../../etc` → `------etc`，限於 `~/.claude/projects` 內，NFR-211-02）。

驗收條件：
- AC-211-01：`ommd --project my-project --print "test"` 後，`ommd memory list --project my-project` 使用 `~/.claude/projects/my-project/memory/`。
- AC-211-02：未指定 `--project` 時，memory 目錄依當前目錄名稱編碼後產生。
- AC-211-03：特殊字元專案名稱編碼為 slug，memory 路徑正確。
- AC-211-04：變更 `--project` 後，後續 `ommd memory` 操作作用於新指定的專案目錄。

驗證：
- `cargo check --workspace --tests` 通過。
- `cargo test --workspace --no-fail-fast` 全部通過。
- `python3 -I scripts/py/module_lint.py --repo .` → MODULE-LINT OK 126。

Co-Authored-By: Claude Code <noreply@anthropic.com>

**已合入：** PR #142 01d7a8fd12422e4d9f419b7859b33579b22e4e3c（pr_merge.py）
