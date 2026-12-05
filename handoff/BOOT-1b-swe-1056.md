**Task ID:** BOOT-1b（BOOT-1 補充：moda 模型可選）
**From:** Lead（wD:pT）
**To:** swe-1056
**Assignee:** swe-1056

**Background:**
使用者 2026-12-05 補充（handoff/BOOT-model-pm.md）：「應該是支援 moda 提供的 model，都可以選擇。」BOOT-1（32f77fa，已合入 develop）僅有單一模型（預設 `moda`，可由 settings/env 覆蓋），無模型列表、無切換介面。本任務補齊模型可選能力。**前置條件：必須先完成 INTEGRATE-fix-32f77fa（from_pr 測試修復）並已合入 develop**——若尚未合入，先等整合完成再開工（從最新 develop 開分支）。

**Scope:**
1. **模型列表來源**：`GET {endpoint}/v1/models`（與聊天同一 endpoint 基底與認證），解析 OpenAI 格式 `{"data":[{"id": "..."}]}`；列表**不得寫死在程式碼**。
2. **選取介面**（三者皆要）：
   - CLI：`--model <NAME>`：本次呼叫使用指定模型，優先級最高（--model > settings model.name > ANTHROPIC_MODEL > ~/.claude/settings.json env > 預設 `moda`）。
   - 列出：`--list-models` 旗標：fetch 並逐行印出 model id 後 exit 0。
   - 互動模式 `/model`：`/model` 列出端點提供的模型並標示目前使用的；`/model <name>` 切換本次 session 後續請求使用的模型。
3. **不存在的模型**：顯式指定（`--model` 或 `/model <name>`）且 `/v1/models` 回傳清單不含該名稱 → 印出錯誤，**訊息含可用模型清單**，`--print`/`--model` 情境 exit code 非 0、不 panic、不寫 session 以外的副作用；`/model` 情境印錯誤、不切換。`/v1/models` 取不到時：`--model`／`--list-models` 印明確錯誤 exit 1（訊息含原因）；`/model` 印錯誤不切換。
4. **預設**：未指定時維持現行預設（`moda`）與 BOOT-1 的 fallback 鏈，行為不變。
5. **錯誤處理**：所有路徑不 panic；端點 URL 出現在錯誤訊息僅含 host（不含 token）。

**非範圍**：不改 BOOT-2/3/4；不改 SA-056/SA-047 行為；不新增模型端點支援以外的功能；不改 README（README-2 由 PM 處理，文案含「支援 moda 提供的各種模型，可自由選擇」）。

**Acceptance Criteria（PM 會以已部署執行檔實測）**
1. `ommd --list-models` 輸出內容來自端點 `/v1/models`（非寫死）。
2. `ommd --print --model <清單中任一模型> "請只回答數字：1+1=?"` 輸出含 `2`。
3. 換清單中另一個模型同樣成功。
4. `ommd --print --model <不存在的模型> "hi"` → exit code 非 0，stderr 含可用模型清單。
5. 互動模式 `/model` 可列出、`/model <name>` 可切換且後續回答使用新模型。
6. `cargo test --workspace` 全綠；新測試以假端點（TcpListener mock，含假 `/v1/models`）涵蓋 1、4、5 的邏輯；不得打真實網路。

**Steps**
1. Read `/home/ubuntu/Workspace/oh-my-moda/AGENTS.md`（回覆附 `git log -1 --format=%h` 與 `wc -l`）；Read `handoff/BOOT-model-pm.md`、`crates/oh-my-moda-model/src/anthropic.rs`、`crates/oh-my-moda-cli/src/main.rs`（BOOT-1 部分）、`tests/boot1_model.rs`。
2. 前置檢查：`git -C /home/ubuntu/Workspace/oh-my-moda log --oneline -3 develop` 確認 INTEGRATE-fix 已合入；未合入則回覆等待，不動工。
3. `git -C /home/ubuntu/Workspace/oh-my-moda worktree add -b BOOT-1b-swe-1056 /home/ubuntu/Workspace/oh-my-moda-wt/BOOT-1b-swe-1056 develop`；cd 進去。
4. 實作 Scope 1–5；測試（Scope 6/AC6）。
5. 報告 `docs/test-reports/BOOT-1b.md`、`docs/qa/BOOT-1b.md`（真實輸出，禁佔位符）。
6. commit（訊息含 `BOOT-1b`）→ `git rebase develop` → `git -C /home/ubuntu/Workspace/oh-my-moda-wt/develop merge --ff-only BOOT-1b-swe-1056` → 清理 worktree 與分支。
7. 回覆 wD:pT（附 git log -1、測試摘要、真實 smoke 輸出——僅模型名，不得含 token）。不要 prompt 其他 pane。

**Notes:** 不載入任何 skill；不 prompt 自己；main tree 不提交；develop 只收 ff 合入；禁止 revert/reset。
