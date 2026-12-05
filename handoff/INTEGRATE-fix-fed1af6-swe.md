**Task ID:** INTEGRATE-fix-fed1af6
**From:** lead
**To:** swe-N
**Assignee:** swe-N (to be determined)
**Background:** develop @ fed1af6 整合失敗：main 合入 develop 快照時衝突。main 未變動。需要將 main 的工作流程更新合入 develop 以解決衝突。
**Scope:** 從 develop 建立新分支，解決 AGENTS.md 和 scripts/lib-roles.sh 的合併衝突，保留 develop 的 SA-104 相關變更，同時納入 main 的工作流程更新（2026-12-05）。
**Acceptance Criteria:**
- 分支成功從 develop 建立
- AGENTS.md 和 scripts/lib-roles.sh 的衝突得到解決
- 保留 develop 的 SA-104 相關提交 (fed1af6, 0eeca15, fc6d584, 699295c)
- 整合 main 的工作流程更新 (ceb0a15 等)
- 分支可以乾淨合入 develop（fast-forward 或無衝突合併）
**Artifact Location:** 
- 工作樹路徑: 由 swe-N 自行決定（依照 AGENTS.md Git Worktree §2）
- 分支名稱: <TaskID>-swe-N
**Steps:**
1. 從 develop 建立工作樹和分支：
   ```bash
   git -C /home/ubuntu/Workspace/oh-my-moda worktree add -b INTEGRATE-fix-fed1af6-swe-N /home/ubuntu/Workspace/oh-my-moda-wt/INTEGRATE-fix-fed1af6-swe-N develop
   ```
   注意：請將 N 替換為實際的 swe 編號（例如 swe-1, swe-2 等）

2. 進入工作樹：
   ```bash
   cd /home/ubuntu/Workspace/oh-my-moda-wt/INTEGRATE-fix-fed1af6-swe-N/oh-my-moda
   ```

3. 將 main 的變更合入當前分支以解決衝突：
   ```bash
   git merge main
   ```
   此時會發生衝突，需要手動解決

4. 解決 AGENTS.md 的衝突：
   - 保留 develop 的 SA-104 相關內容
   - 接受 main 的工作流程更新（2026-12-05 開始的變更）
   - 具體來說，接受 main 版本中關於 swe-N 建立流程的更新（先建 worktree、再開 tab 在 worktree 裡、不使用 main tree 作為 cwd）

5. 解決 scripts/lib-roles.sh 的衝突：
   - 同樣保留 develop 的相關內容（若有）
   - 接受 main 的更新版本（包含固定的建 swe-N 順序：先建 worktree、再 tab 開在 worktree 裡）

6. 提交解決後的變更：
   ```bash
   git add AGENTS.md scripts/lib-roles.sh
   git commit -m "Fix merge conflict for INTEGRATE-fed1af6: Resolve AGENTS.md and lib-roles.sh conflicts by incorporating main's workflow updates while preserving develop's SA-104 changes"
   ```

7. 驗證可以乾淨合入 develop：
   ```bash
   git fetch origin develop
   git log --oneline develop..HEAD  # 應該顯示我們的修復提交
   git merge-base --is-ancestor develop HEAD && echo "develop is ancestor of HEAD" || echo "Need to rebase"
   # 如需要，先 rebase develop
   git rebase develop
   ```

8. 清理工作樹並報告完成：
   ```bash
   cd /home/ubuntu/Workspace/oh-my-moda
   git -C /home/ubuntu/Workspace/oh-my-moda worktree remove /home/ubuntu/Workspace/oh-my-moda-wt/INTEGRATE-fix-fed1af6-swe-N
   ```
   然後使用 herdr 關閉 tab

9. 完成回覆：
   - 提供分支名稱和工作樹路徑
   - 提供 `git log -1` 的輸出作為證據
   - 提供 `pwd` 和 `git branch --show-current` 作為驗證
   - 不要 prompt 自己
**Notes:** 不要載入任何 skill；依照 AGENTS.md §8.3，lead 不自己改程式碼；此交接單由 swe-N 執行。