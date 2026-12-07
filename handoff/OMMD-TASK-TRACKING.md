**Task ID:** OMMD-TASK-TRACKING
**From:** triage (wD:pF8)
**To:** PM (wD:pW)
**Assignee:** PM
**Background:** ommd 任務追蹤不一致：session 中記錄的任務與實際工作的任務不符，導致 ommd-watch 監控顯示錯誤的任務資訊。例如，ommd 宣稱處理 SA-204 但實際處理 SA-208（見 docs/bootstrap/ommd-watch.md 09:07:00、09:07:37 等）。
**Scope:** 修正 ommd 的 session 管理，使得在執行任務時，session 的 name 欄位正確反映當前工作的任務 ID。
**Acceptance Criteria:**
1. 當 ommd 開始處理一個任務時，session 的 name 欄位必須設定為該任務的 ID（例如 SA-204-swe-ommd）。
2. 當任務切換時，session 的 name 欄位必須隨之更新。
3. ommd-watch 監控所讀取的 session task 與實際工作的任務必須一致。
**Artifact Location:** /home/ubuntu/Workspace/oh-my-moda/handoff/OMMD-TASK-TRACKING.md
**Steps:**
1. Read /home/ubuntu/Workspace/oh-my-moda/oh-my-moda/crates/oh-my-moda-cli/src/main.rs
2. Edit 同檔：在 solve_active_session 函式中，當建立或載入 session 時，如果有提供 --name 參數，則設定 session.record.name 為該值。（注意：目前的 code 已經有處理 --name 參數，但我們需要確認在 ommd-moda 的啟動過程中是否正確傳遞了 --name 參數。）
3. Edit /home/ubuntu/Workspace/oh-my-moda/scripts/swe-ommd-start.sh：在啟動 ommd-moda 的命令中加入 --name 參數，值為工作樹的基名（basename "$WT"）。
4. Edit /home/ubuntu/Workspace/oh-my-moda/scripts/swe-ommd-reload.sh：在重新啟動 ommd-moda 的命令中加入 --name 參數，值從 $COORD/.swe-ommd-session 檔案中讀取的 task 欄位。
5. Bash：cd /home/ubuntu/Workspace/oh-my-moda/oh-my-moda && cargo check --workspace
6. 若 cargo check 通過，則 git add 自己改的檔案並 commit，訊息以 `OMMD-TASK-TRACKING:` 開頭。
**Notes:** 此缺陷導致 ommd-watch 監控顯示錯誤的任務資訊，影響除錯和監控的準確性.
## Reply
**AGENTS.md:** hash=95e5ca9, 行數=418
**Decision:** ommd 任務追蹤不一致確實存在，根因是 ommd 在啟動時未將 --name 參數傳遞給 CLI，導致 session.name 保持為 None 或預設值。經事實核對，swe-ommd-start.sh 和 swe-ommd-reload.sh 中的 ommd 呼叫缺少 --name 參數，而 session 系統依賴此參數來設定顯示名稱。修正方法是在這兩個腳本中加入 --name <task_id> 參數，其中 task_id 來自工作樹名稱或 .swe-ommd-session 檔案。
**派給誰:** Lead（wD:pT）
**交接單路徑:** /home/ubuntu/Workspace/oh-my-moda/handoff/OMMD-TASK-TRACKING-swe-N.md (由 Lead 建立)
**預計驗證方式:** 重新啟動 swe-ommd 後，ommd-watch 監控顯示的 session task 與實際工作的任務 ID 一致；測試方式：在 SA-208 worktree 上執行 swe-ommd，檢查 ommd-watch 是否顯示 task=SA-208-swe-ommd 而非其他任務。