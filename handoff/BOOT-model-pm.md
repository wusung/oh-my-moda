**Task ID:** BOOT-1／README-2 補充（使用者澄清：模型可選）
**From:** coordinator（使用者需求補充）
**To:** pm
**Assignee:** pm（wD:pW）更新 backlog → lead（wD:pT）更新已派出的交接單
**Background:**
使用者 2026-12-05 補充原話：「應該是支援 moda 提供的 model ，都可以選擇。」
這句話補充的是：
- handoff/BOOT-pm.md（BOOT-1 回答問題）。lead 已派 `handoff/BOOT-1-swe-1056.md`。
- handoff/README-2-pm.md（README 專案目標）。

**Scope:**
1. **BOOT-1：** ommd 要支援 moda 提供的所有模型，使用者可以選擇。
   - 可用模型清單從 moda 端點取得（例：OpenAI 相容的 `GET /v1/models`），不要寫死在程式碼。
   - 選擇方式至少要有 CLI 參數（例：`--model <名稱>`）與設定檔預設值；互動模式能列出、切換模型（例：`/model`）。具體介面由 lead 決定。
   - 未指定時使用預設模型；指定不存在的模型時印出明確錯誤並列出可用模型，不 panic。
2. **README-2：** 簡介寫明「支援 moda 提供的各種模型，可自由選擇」。不列舉特定模型名稱，也不提 Mistral。

**Acceptance Criteria（追加到原驗收條件）：**
1. BOOT-1：
   - 有列出可用模型的指令或斜線命令，輸出內容來自端點，不是寫死的清單。
   - `ommd --print --model <清單中任一模型> "請只回答數字：1+1=?"` 輸出含 `2`。
   - 換成另一個清單中的模型同樣成功。
   - 指定不存在的模型 → exit code 非 0，訊息含可用模型清單。
   - 測試用假端點（含假的 `/v1/models`），不打真實模型。
2. README-2：簡介含「moda 提供的模型」與「可選擇」的描述，`rg -n -i mistral README.md` 無輸出。

**Steps:**
1. Read `/home/ubuntu/Workspace/oh-my-moda/oh-my-moda/docs/requirements/backlog.md`。
2. Edit 同檔：在 BOOT-1 與 README-2 兩列的說明欄末尾各加「；2026-12-05 補充：支援 moda 所有模型可選，見 handoff/BOOT-model-pm.md」。old_string 從 Read 輸出逐字複製。
3. Bash：`git -C /home/ubuntu/Workspace/oh-my-moda commit -m "Backlog: BOOT-1／README-2 補充模型可選（使用者 2026-12-05）" -- oh-my-moda/docs/requirements/backlog.md && git -C /home/ubuntu/Workspace/oh-my-moda log -1 --stat`，貼真實輸出。
4. Bash：`herdr agent prompt wD:pT "請執行 /home/ubuntu/Workspace/oh-my-moda/handoff/BOOT-model-pm.md（BOOT-1 與 README-2 需求補充：支援 moda 所有模型可選；BOOT-1 已派 swe-1056，請由你決定更新其交接單或另派）"`，貼回傳 JSON。

**Notes:** 不要載入任何 skill；不 prompt 自己；所有指令用 Bash tool 實際執行並貼真實輸出；完成後不用通知 coordinator。
