**Task ID:** PUMP-check
**From:** coordinator（轉達使用者要求：「請 lead 看推進器紀錄，確認新模型下流程有在推進」）
**To:** lead
**Assignee:** lead（wD:pT）
**Background:** 2026-12-04 21:09 使用者把 moda 模型從 Mistral-Large-3 換成 NVIDIA-Nemotron-3-Super-120B-A12B，21:1x 所有角色 tab 以 `moda --resume` 重啟。推進器（scripts/pump.sh，每 120 秒）把每次推送寫進 `/home/ubuntu/Workspace/oh-my-moda/docs/coordination/patrol.log`（標記 `[pump]`）。要確認：被推的角色在新模型下是否真的做了事（有 commit／檔案產出），還是只被推、沒有進展。
**Scope:** 只讀紀錄與 git 做判斷，不改檔案、不派新任務（若發現卡住，照你平常的權責處理）。
**Acceptance Criteria:** 以 `【回覆 coordinator】` 開頭回覆 wD:p12 一次，內容含下表與結論（流程在推進／卡在哪個角色＋原因）。
**Artifact Location:** 回覆內容（不用寫檔）
**Steps:**
1. Bash：`grep '\[pump\]' /home/ubuntu/Workspace/oh-my-moda/docs/coordination/patrol.log | awk '$2>="21:10"' | tail -40`，列出 21:10 之後的推送。
2. Bash：`git -C /home/ubuntu/Workspace/oh-my-moda log --since='2026-12-04 21:10' --format='%h %ad %s' --date=format:%H:%M main`，列出 21:10 之後 main 的 commit。
3. Bash：`git -C /home/ubuntu/Workspace/oh-my-moda worktree list` 與 `herdr tab list --workspace wD`，對照進行中的 swe。
4. 對每個被推過的角色／任務，判斷「推送之後是否有對應 commit 或檔案產出」；同一 key 被重複推 ≥3 次且無產出＝卡住，用 `herdr agent read <pane> --source recent-unwrapped --lines 40` 看原因。
5. Bash：`herdr agent prompt wD:p12 "【回覆 coordinator】PUMP-check：<表格：角色｜被推次數｜推送後產出（commit hash／檔案）｜判定>；結論：<…>"`，貼回傳 JSON。只送這一次。
**Notes:** 不要載入任何 skill；不 prompt 自己；所有指令用 Bash tool 實際執行並貼真實輸出。
