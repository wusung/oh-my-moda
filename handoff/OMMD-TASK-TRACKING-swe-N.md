**Task ID:** OMMD-TASK-TRACKING
**From:** Lead (wD:pT)
**To:** swe-N
**Assignee:** swe-N (pane wD:pV for swe-1, or appropriate pane for other swe-N instances)
**Background:** ommd 任務追蹤不一致：session 中記錄的任務與實際工作的任務不符，導致 ommd-watch 監控顯示錯誤的任務資訊。例如，ommd 宣稱處理 SA-204 但實際處理 SA-208（見 docs/bootstrap/ommd-watch.md 09:07:00、09:07:37 等）。
**Root Cause:** ommd 在啟動時未將 --name 參數傳遞給 CLI，導致 session.name 保持為 None 或預設值。具體來說：
1. swe-ommd-start.sh 中的 ommd 呼叫缺少 --name 參數
2. swe-ommd-reload.sh 中的 ommd 呼叫缺少 --name 參數
**Scope:** 修正 swe-ommd-start.sh 和 swe-ommd-reload.sh，使其在啟動 ommd-moda 時傳遞正確的 --name 參數。
**Acceptance Criteria:**
1. 當 ommd 開始處理一個任務時，session 的 name 欄位必須設定為該任務的 ID（例如 SA-204-swe-ommd）。
2. 當任務切換時，session 的 name 欄位必須隨之更新。
3. ommd-watch 監控所讀取的 session task 與實際工作的任務必須一致。
**Artifact Location:** /home/ubuntu/Workspace/oh-my-moda-hwt/<TaskID>-swe-ommd/oh-my-moda (where <TaskID> is the current task ID from the worktree)
**Steps:**
1. Read /home/ubuntu/Workspace/oh-my-moda/scripts/swe-ommd-start.sh
2. Edit 同檔：在命令 `command herdr pane run "$pane" "cd $cwd && OMD_MAX_ITERATIONS=${OMD_MAX_ITERATIONS:-100} ommd-moda --session-id $SID --permission-prompts $PERM"` 中，加入 `--name "$(basename "$WT")"` 參數
3. Read /home/ubuntu/Workspace/oh-my-moda/scripts/swe-ommd-reload.sh
4. Edit 同檔：在命令 `command herdr pane run "$P" "cd $C && OMD_MAX_ITERATIONS=${OMD_MAX_ITERATIONS:-100} ommd-moda --session-id $S --permission-prompts $M"` 中，加入 `--name "$(get task)"` 參數（注意：需要先從 $COORD/.swe-ommd-session 檔案中讀取 task 欄位）
5. Bash：cd /home/ubuntu/Workspace/oh-my-moda/oh-my-moda && cargo check --workspace
6. 若 cargo check 通過，則 git add 自己改的檔案並 commit，訊息以 `OMMD-TASK-TRACKING:` 開頭。
**Notes:** 
- 在 swe-ommd-start.sh 中，工作樹的基名即為任務 ID（basename "$WT"）
- 在 swe-ommd-reload.sh 中，需要從 $COORD/.swe-ommd-session 檔案中讀取 task 欄位，格式為 `task=<value>`
- 修改後應該重新載入 .swe-ommd-session 檔案以確保 task 欄位存在（如果不存在則使用工作樹基名）