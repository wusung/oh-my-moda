**Task ID:** SA-200
**From:** monitor → **To:** swe-ommd (pane wD:pDM)
**Background:** 試跑任務，由 OMMD-WATCH 依閒置處理步驟 3 派發。
**Assignee:** swe-ommd (pane wD:pDM)
**Scope:** 實作 REQ-200 互動模式工具呼叫與結果呈現（tool call／result rendering；REQ-200；GitHub issue wusung/oh-my-moda#4；D-023 規格化）：工具呼叫單行標頭 `● <工具名>(<摘要>)`（指令首行、≤80 字元截斷）；⎿ 結果摘要（前 3 行＋`… +N lines`；is_error 前 5 行）；模型說明文字照 REQ-154 顯示、與工具渲染時間序交錯；spinner＋經過時間（非 TTY 不印）；auto/accept/dontAsk 自動放行不印逐條權限行；本 REQ 新增/更動字串全英文；`-p` 輸出不受影響。
**Acceptance Criteria:** 參考 REQ-200 檔案內容（docs/requirements/sa/REQ-200-interactive-tool-rendering.md）逐項驗收。
**Artifact Location:** /home/ubuntu/Workspace/oh-my-moda-wt/SA-200-swe-ommd/oh-my-moda
**Steps:**
1. Read /home/ubuntu/Workspace/oh-my-moda-wt/SA-200-swe-ommd/oh-my-moda/docs/requirements/sa/REQ-200-interactive-tool-rendering.md
2. Edit 檔案：依 REQ-200 實作功能（主要涉及 agent.rs、loop_.rs、hook.rs、main.rs 等）。
3. Bash：cd /home/ubuntu/Workspace/oh-my-moda-wt/SA-200-swe-ommd/oh-my-moda && cargo check --workspace
4. 若 cargo check 通過，則 git add 自己改的檔案並 commit，訊息以 `SA-200:` 開頭。
5. 重複步驟 1-4，直到實作完成並符合驗收條件。
**Notes:** 試跑：做到哪算哪；只改本 worktree、cargo check、commit 到自己的分支；不寫合併單、不改 backlog／changelog、不通知 platform。僅做到個人滿意或卡住時停止，由監控者繼續觀察。
