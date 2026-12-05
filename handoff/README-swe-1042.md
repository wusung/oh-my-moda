**Task ID:** README
**From:** lead
**To:** swe-1042
**Assignee:** swe-1042 (wD:pAV)
**Background:** 需要創建 repo 根目錄的 README.md 檔案，作為 GitHub 首頁。使用者要求：「讓 lead 幫忙協調寫 README.md」。repo 根目錄 `/home/ubuntu/Workspace/oh-my-moda/README.md` 目前不存在。
**Scope:** 創建 `/home/ubuntu/Workspace/oh-my-moda/README.md` 檔案，內容應包括：
- 專案是什麼（oh-my-moda，簡稱 ommd：以 Rust 實作、接 moda 模型的 Claude Code 類 CLI）
- 安裝與建置（`cargo build --workspace`、部署腳本 `scripts/deploy-ommd.sh`）
- 基本用法與目前已實作功能（依 backlog Done 項目，實際執行 `--help` 取得）
- 目錄結構
- 多角色開發流程簡介（連到 AGENTS.md，不複製全文）
- 需求文件位置（REQ 總表連結）
**Acceptance Criteria:**
1. `/home/ubuntu/Workspace/oh-my-moda/README.md` 存在並 commit 到 main（只提交該檔，依 AGENTS.md §4.1 B.7）
2. `rg -i -w 'o[mn]da|o[m]d' /home/ubuntu/Workspace/oh-my-moda/README.md` 無輸出
3. README 中每個指令都實際執行過（撰寫者在回覆貼輸出），列出的功能皆可在 backlog 找到對應 Done 項目
**Artifact Location:** `/home/ubuntu/Workspace/oh-my-moda/README.md`
**Steps:**
1. Bash：git -C /home/ubuntu/Workspace/oh-my-moda worktree add -b README-swe-1042 /home/ubuntu/Workspace/oh-my-moda-wt/README-swe-1042/oh-my-moda main && cd /home/ubuntu/Workspace/oh-my-moda-wt/README-swe-1042/oh-my-moda && pwd
   Evidence: prints "/home/ubuntu/Workspace/oh-my-moda-wt/README-swe-1042/oh-my-moda"
2. Read：/home/ubuntu/Workspace/oh-my-moda/oh-my-moda/docs/requirements/backlog.md
   Evidence: first 10 lines showing backlog structure
3. Read：/home/ubuntu/Workspace/oh-my-moda/oh-my-moda/AGENTS.md
   Evidence: first 10 lines showing AGENTS.md structure
4. Bash：cd /home/ubuntu/Workspace/oh-my-moda && cargo build --workspace 2>&1 | tail -5
   Evidence: build successful output
5. Bash：./oh-my-moda/target/debug/ommd --help
   Evidence: help output showing available commands
6. Write：/home/ubuntu/Workspace/oh-my-moda/README.md with appropriate content based on gathered information
   Evidence: file created with correct content
7. Bash：cd /home/ubuntu/Workspace/oh-my-moda && git add README.md && git commit -m "Add README.md"
   Evidence: git commit showing only README.md added
8. Bash：cd /home/ubuntu/Workspace/oh-my-moda && git merge --ff-only README-swe-1042 && git -C /home/ubuntu/Workspace/oh-my-moda worktree remove /home/ubuntu/Workspace/oh-my-moda-wt/README-swe-1042 && git -C /home/ubuntu/Workspace/oh-my-moda branch -d README-swe-1042
   Evidence: git log -1 shows merge commit; worktree list does not contain README-swe-1042
**Notes:**
- 每個 Bash 指令前先 pwd 確認在 worktree（除非在 main tree）
- Edit 前必先 Read：old_string 只能從同一輪 Read 輸出逐字複製（不含行號），取 1～3 行唯一片段。
- 宣稱「已完成」時，同一回覆必須附對應 tool 的真實輸出（git log -1、git diff --stat、herdr agent prompt 回傳的 JSON、ls）。