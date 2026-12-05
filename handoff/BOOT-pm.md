**Task ID:** BOOT（使用者需求：調整開發順序，ommd 先能回答問題，再到自舉）
**From:** coordinator（使用者需求）
**To:** pm
**Assignee:** pm（wD:pW）登錄並重排 backlog → lead（wD:pT）拆任務、派 swe-N
**Background:**
使用者 2026-12-05 原話：「調整開發順序。讓 ommd 先可以回答問題到自舉」。
coordinator 2026-12-05 用已部署的 ommd（deployed.json：df0bdb1）實測，指令從 /tmp 執行：
- `ommd --print "用一句話回答：1+1=?"` → 原樣印出問題，沒有呼叫模型。
- `printf '請只回答數字：1+1=?\n' | ommd --interactive` → 只輸出 `Non-slash input: 請只回答數字：1+1=?` 和建議清單，然後 Goodbye，沒有呼叫模型。
- backlog D-002 的遺留項已寫明：「CLI 無路徑觸發 Agent::run（E2E 無法經 ommd CLI 驗證），如需 CLI→Agent 接線另案處理」，但至今未登錄成任務。
結論：backlog 有 75 項 Done，但執行檔沒有接上 agent loop，所以無法取代 moda。
**Scope:**
1. 依使用者指示**重排優先序**：下列 BOOT-1～BOOT-4 依序排在 backlog 最前面（High）。其他 Pending 項目排在後面。
   - 已在 In Progress 的任務（例：D-004）要做完或暫停，由 lead 決定。
2. 拆成 4 列，**依序**做，前一列 PM 驗收 PASS 後才派下一列：
   - **BOOT-1 回答問題：** `ommd --print "<問題>"` 與 `ommd --interactive` 把輸入送到模型，並印出模型的回答。端點和認證沿用 moda 目前的設定（ANTHROPIC_BASE_URL=http://127.0.0.1:4000／~/.claude/settings.json），模型名稱可設定。
   - **BOOT-2 工具迴圈：** CLI 對話中模型可以實際呼叫 Read、Edit、Write、Bash，工具結果回饋給模型，多輪直到完成。
     - Edit 找不到 old_string 時，要把錯誤回給模型，不能宣稱成功。
   - **BOOT-3 hooks 相容：** 讀取 ~/.claude/settings.json 的 PreToolUse／Stop hooks 並遵守 deny。現有的 git-guard、edit-guard、herdr-prompt-guard、unexecuted-cmd-guard 必須生效。
   - **BOOT-4 自舉：** 用已部署的 ommd 執行一張小型 swe 交接單，在自己的 worktree 完成 Read → Edit → `cargo test --workspace` → commit → ff 合入 develop。
     - 通過後才由使用者決定哪些 tab 改用 ommd（AGENTS.md「Status」節）。
**Acceptance Criteria**（每列都要在部署後由 PM 用已部署的執行檔 `jq -r .bin ~/.local/state/oh-my-moda/deployed.json` 實測，寫 docs/acceptance/<ID>.md）：
1. BOOT-1：
   - `ommd --print "請只回答數字：1+1=?"` 的輸出含 `2`，不是原樣印回問題。
   - `--interactive` 在終端輸入同一題會得到模型回答，`/exit` 正常結束。
   - 端點無法連線時印出明確錯誤，exit code 非 0，不 panic。
2. BOOT-2：
   - `ommd --print` 請模型「讀 <暫存檔> 並把 foo 改成 bar」後，檔案確實被改。
   - 請模型執行 `echo ok`，結果出現在輸出中。
   - 給不存在的 old_string 時，模型收到錯誤訊息。
3. BOOT-3：在 moda 環境變數下，請 ommd 執行 `git stash` 會被 git-guard 擋下，輸出含「已攔截」。
4. BOOT-4：交接單任務的 commit 出現在 develop，並附 ommd 執行過程的真實輸出。
5. 每列：`cargo test --workspace` 通過；整合 INTEGRATE PASS；PM 驗收 ACCEPTANCE PASS。
6. 安全：
   - 程式碼、測試、log 中不得寫入任何金鑰。
   - 不得讀取或使用 ~/.config/litellm-moda/master_key（這把金鑰會送往外部 api.moda.ai）。
   - 測試用假端點（fake server），不打真實模型。
**Artifact Location:** `/home/ubuntu/Workspace/oh-my-moda/oh-my-moda/docs/requirements/backlog.md`
**Steps:**
1. Read `/home/ubuntu/Workspace/oh-my-moda/oh-my-moda/docs/requirements/backlog.md`。
2. Edit 同檔：加 4 列，Source=`user`，狀態 Pending，優先 High，Owner lead，說明欄註明「使用者 2026-12-05；見 handoff/BOOT-pm.md；依序 BOOT-1→4」。
   - 依你的排序方式，把這 4 列排到所有其他 Pending 之前。
   - old_string 從 Read 輸出逐字複製。
3. Bash：`git -C /home/ubuntu/Workspace/oh-my-moda commit -m "Backlog: 登錄 BOOT-1～4 並調為最優先（使用者 2026-12-05）" -- oh-my-moda/docs/requirements/backlog.md && git -C /home/ubuntu/Workspace/oh-my-moda log -1 --stat`，貼真實輸出。
4. Bash：`herdr agent prompt wD:pT "請執行 /home/ubuntu/Workspace/oh-my-moda/handoff/BOOT-pm.md（BOOT-1～4 已登錄為最優先；請先派 BOOT-1，依 AGENTS.md §4.1 寫交接單）"`，貼回傳 JSON。
**Notes:** 不要載入任何 skill；不 prompt 自己；所有指令用 Bash tool 實際執行並貼真實輸出；完成後不用通知 coordinator。
