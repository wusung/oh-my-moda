**Task ID:** INTEGRATE-fix-ec1a4f2
**From:** lead
**To:** swe-1085
**Assignee:** swe-1085
**Background:** develop @ ec1a4f2 整合失敗：main 合入 develop 快照時衝突。main 未變動。衝突發生在 docs/qa/SA-204.md 和 docs/test-reports/SA-204.md，這兩個檔案在 develop 中經過批次 BATCH-20261206-1041 驗證後有更詳細的內容，而 main 中的版本較舊。
**Scope:** 從 develop 建立新分支，解決 docs/qa/SA-204.md 和 docs/test-reports/SA-204.md 的合併衝突，保留 develop 的版本（包含批次驗證後的詳細內容），使 main 能快速前進合入 develop。
**Acceptance Criteria:**
- 分支成功從 develop 建立為 INTEGRATE-fix-ec1a4f2-swe-1085
- docs/qa/SA-204.md 和 docs/test-reports/SA-204.md 的衝突得到解決，保留 develop 版本
- 分支可以乾淨合入 develop（fast-forward）
**Artifact Location:** 
- 工作樹路徑: /home/ubuntu/Workspace/oh-my-moda-wt/INTEGRATE-fix-ec1a4f2-swe-1085
- 分支名稱: INTEGRATE-fix-ec1a4f2-swe-1085
**Steps:**
1. 從 develop 建立工作樹和分支：
   ```bash
   git -C /home/ubuntu/Workspace/oh-my-moda worktree add -b INTEGRATE-fix-ec1a4f2-swe-1085 /home/ubuntu/Workspace/oh-my-moda-wt/INTEGRATE-fix-ec1a4f2-swe-1085 develop
   ```
   注意：請確認工作樹路徑正確

2. 進入工作樹：
   ```bash
   cd /home/ubuntu/Workspace/oh-my-moda-wt/INTEGRATE-fix-ec1a4f2-swe-1085/oh-my-moda
   ```

3. 將 main 的變更合入當前分支以解決衝突：
   ```bash
   git merge main
   ```
   此時會發生衝突，需要手動解決

4. 解決 docs/qa/SA-204.md 的衝突：
   - 保留 develop 版本（較詳細的批次驗證後內容）
   - 拒絕 main 版本的變更

5. 解決 docs/test-reports/SA-204.md 的衝突：
   - 保留 develop 版本（較詳細的批次驗證後內容）
   - 拒絕 main 版本的變更

6. 提交解決後的變更：
   ```bash
   git add docs/qa/SA-204.md docs/test-reports/SA-204.md
   git commit -m "Fix merge conflict for INTEGRATE-ec1a4f2: Keep develop version of docs/qa/SA-204.md and docs/test-reports/SA-204.md which contain post-batch validation details from BATCH-20261206-1041"
   ```

7. 驗證可以乾淨合入 develop：
   ```bash
   git fetch origin develop
   git log --oneline develop..HEAD  # 應該顯示我們的修復提交
   git merge-base --is-ancestor develop HEAD && echo "develop is ancestor of HEAD" || echo "Need to rebase"
   # 如需要，先 rebase develop
   git rebase develop
   ```

8. 提交變更：
   ```bash
   git add docs/qa/SA-204.md docs/test-reports/SA-204.md
   git commit -m "Fix merge conflict for INTEGRATE-ec1a4f2: Keep develop version of docs/qa/SA-204.md and docs/test-reports/SA-204.md which contain post-batch validation details from BATCH-20261206-1041"
   ```

9. 合入 develop：
   ```bash
   git -C /home/ubuntu/Workspace/oh-my-moda-wt/develop merge --ff-only INTEGRATE-fix-ec1a4f2-swe-1085
   ```

10. 清理工作樹：
    ```bash
    cd /home/ubuntu/Workspace/oh-my-moda
    git -C /home/ubuntu/Workspace/oh-my-moda worktree remove /home/ubuntu/Workspace/oh-my-moda-wt/INTEGRATE-fix-ec1a4f2-swe-1085
    ```
    develop 有新 commit 後推進器會自動重跑整合

11. 完成回覆：
    - 提供分支名稱和工作樹路徑
    - 提供 `git log -1` 的輸出作為證據
    - 提供 `pwd` 和 `git branch --show-current` 作為驗證
    - 不要 prompt 自己
**Notes:** 不要載入任何 skill；依照 AGENTS.md §8.3，lead 不自己改程式碼；此交接單由 swe-N 執行。