**Task ID:** README
**From:** lead
**To:** swe-1048
**Assignee:** swe-1048 (wD:pBM)
**Background:** 使用者要求：「讓 lead 幫忙協調寫 README.md」。repo 根目錄 `/home/ubuntu/Workspace/oh-my-moda/README.md` 目前不存在；現有的只有 `oh-my-moda/docs/requirements/sa/README.md`（REQ 總表）與 `scripts/README.md`（腳本說明），都不是專案入口。repo 已推到 GitHub 私有 repo wusung/oh-my-moda，README 會是 GitHub 首頁。
**Scope:** 寫 repo 根目錄 `/home/ubuntu/Workspace/oh-my-moda/README.md`，對象是第一次打開 repo 的人。內容應包括：專案是什麼（oh-my-moda，簡稱 ommd：以 Rust 實作、接 moda 模型的 Claude Code 類 CLI）；安裝與建置（`cargo build --workspace`、部署腳本 `scripts/deploy-ommd.sh`）；基本用法與目前已實作功能（依 backlog Done 項目，實際執行 `--help` 取得，不憑記憶）；目錄結構；多角色開發流程簡介（連到 AGENTS.md，不複製全文）；需求文件位置（REQ 總表連結）。內容一律以實際檔案與指令輸出為準：功能清單從 backlog 與 `--help` 輸出整理，不寫未實作的功能。
**Acceptance Criteria:**
1. `/home/ubuntu/Workspace/oh-my-moda/README.md` 存在並 commit 到 main（只提交該檔，依 AGENTS.md §4.1 B.7）
2. `rg -i -w 'o[mn]da|o[m]d' /home/ubuntu/Workspace/oh-my-moda/README.md` 無輸出（確認不使用舊稱）
3. README 中每個指令都實際執行過（撰寫者在回覆貼輸出），列出的功能皆可在 backlog 找到對應 Done 項目
**Artifact Location:** `/home/ubuntu/Workspace/oh-my-moda/README.md`
**Steps:**
1. Ensure you are in your worktree: Bash: pwd (should show /home/ubuntu/Workspace/oh-my-moda-wt/README-swe-1048/oh-my-moda). If not, switch worktree: git -C /home/ubuntu/Workspace/oh-my-moda worktree prune; git -C /home/ubuntu/Workspace/oh-my-moda worktree add -b README-swe-1048 /home/ubuntu/Workspace/oh-my-moda-wt/README-swe-1048/oh-my-moda main && cd /home/ubuntu/Workspace/oh-my-moda-wt/README-swe-1048/oh-my-moda.
2. Check if README.md already exists in root: `ls /home/ubuntu/Workspace/oh-my-moda-wt/README-swe-1048/oh-my-moda/README.md` or `ls /home/ubuntu/Workspace/oh-my-moda/README.md` (in main tree)
3. Create or update README.md with appropriate content based on the scope above. (Read existing content if any, then Edit or Write)
4. Verify content meets acceptance criteria: check for old names, verify commands actually work
5. Run validation: `bash /home/ubuntu/Workspace/oh-my-moda/scripts/deploy-ommd.sh --status` to ensure ommd is built and working
6. Write test: Actually verify commands mentioned in README work by running them and capturing output
7. Once satisfied, commit only the README.md file: `git add /home/ubuntu/Workspace/oh-my-moda-wt/README-swe-1048/oh-my-moda/README.md` and `git commit -m "docs: add README.md"`
8. Evidence: `git log -1` shows commit with README update
9. ls: confirm file exists after commit
10. Notify lead to merge and deploy: After platform deployment, clean worktree.
**Notes:**
- 每個 Bash 指令前先 pwd 確認在 worktree（除非在 main tree）
- Edit 前必先 Read：old_string 只能從同一輪 Read 輸出逐字複製（不含行號），取 1～3 行唯一片段。
- 宣稱「已完成」時，同一回覆必須附對應 tool 的真實輸出（git log -1、git diff --stat、herdr agent prompt 回傳的 JSON、ls）。
- 只提交 README.md 檔案，依 AGENTS.md §4.1 B.7