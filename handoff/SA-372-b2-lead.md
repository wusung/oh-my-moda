**Task ID:** SA-372（第 2 批）
**From:** lead（triage 擬稿）　**To:** swe-<n>
**優先度：** Medium，v0.13.0
**前置：D-411 與 SA-372 第 1 批都合入 main**（目前都未合入，第 1 批尚無分支）。改 `provider/{definition,parse}.rs` 的單（SA-369、370）不並派。
**Worktree：** `/home/ubuntu/Workspace/oh-my-moda-wt/SA-372-swe-<n>`（`<wt>`，分支 `SA-372-swe-<n>`，從 main 建）

# Chat Completions 快取標記與快取寫入用量（REQ-398 FR-398-08、09；AC-398-07、08）

不在本批：FR-398-10～14（等 SA-371 第 2 批、型錄）、`opencode-go` 預設、REQ-326 供應商。

## 插入點（讀碼；開工時重核行號）

`cfg/`＝`<wt>/oh-my-moda/crates/oh-my-moda-config/src/settings/provider/`，`cc/`＝`<wt>/oh-my-moda/crates/oh-my-moda-model/src/chat_completions/`
- `cfg/definition.rs`（約 83）：`Compatibility` 加 `cacheControl: Option<bool>`。
- `cfg/parse.rs`（約 36、217-231）：認得 `cacheControl`。
- `oh-my-moda-agent/src/model_access/custom.rs`（約 33、103）：模型層優先於供應商層，預設 false。
- `cc/config.rs`（約 56、74）：`ChatConfig.cache_control` 與 Debug。
- 新檔 `cc/cache_control.rs`（`cc/mod.rs` 依字母序登記）；`cc/request.rs`（約 24）轉換訊息後呼叫，更新第 16 行附近註解。
- `cc/events.rs`（約 371-388）`build_usage`：讀快取寫入量。

## 裁決

1. 只在 `cacheControl: true` 標記：system 最後一個文字區塊、最後一則 `user` 或 `tool` 訊息（之後可能還有 `assistant`）的最後一個文字區塊。只有這兩則改成區塊陣列。
2. 沒有 system 只標一處。目標訊息沒有非空文字區塊（只有圖片、空工具結果）時不標，不往前找。
3. `cacheControl` 非布林：供應商停用並警告（比照 `maxTokensField`）。
4. `api: responses` 不加標記；其用量已讀 `cache_write_tokens`（`cc/responses/events.rs` 約 577），不改。
5. 寫入量只取一個，依序：`prompt_tokens_details.cache_write_tokens`、同層 `cache_creation_input_tokens`、`usage.cache_creation_input_tokens`，不相加。
6. 輸入＝`prompt_tokens − cached − write`（最小 0）；write > 0 才輸出 `cache_creation_input_tokens`。解析不受開關影響。
7. LiteLLM 的寫入量欄位位置、是否接受 `tool` 訊息上的標記：未實測，文件標「未實測」。

## 安全與隱私

- 新增送出的內容只有固定字串 `{"type":"ephemeral"}`，不加任何識別資料；預設關閉。
- 開啟後端點會快取 system 與最後一則訊息（可能含檔案內容），文件要寫明。
- 解析用量只取數字，不記錄回應本體。

## 行數與既有測試

`request.rs` 309、`events.rs` 410、`config.rs` 80、`parse.rs` 420、`definition.rs` 164、`custom.rs` 138，皆不在 module-baseline。
`cc/request/tests.rs`（約 64）斷言沒有 `cache_control`，預設關閉下仍成立。

## 測試（先寫，確認修正前失敗）

`cli/tests/it/sa372_cache_markers.rs`（依字母序登記），前綴 `sa372_`，每個反例配只差一個條件的對照：
- `true` → 恰兩個標記且位置正確；`false`／不設 → 本體無該鍵。
- 供應商 true、模型 false → 無；拿掉模型鍵 → 兩個。
- 最後為 `tool` 與 `user` 各一；無 system → 一個、有 → 兩個。
- 空工具結果不標；非空 → 標。
- `"yes"` → 停用、stub 零請求；`true` → 有請求。
- `api: responses` → 無標記；改 `chat-completions` → 有。
- usage 1000／cached 100／write 50 → 輸入 850、寫 50、讀 100；無 write → 900、無寫入欄位。
- 兩種寫入欄位並存只扣一次；只有頂層欄位也讀得到。
- `modelPricing` 寫入單價：成本按寫入價；write 0 → 無寫入費用。（能否套到自訂供應商模型未核對；做不到就回報，不放寬斷言。）

## 限制與步驟

- 在 `<wt>/oh-my-moda` 執行 `bash /home/ubuntu/Workspace/oh-my-moda/scripts/cargo-limit.sh check -p oh-my-moda-config -p oh-my-moda-model -p oh-my-moda-agent -p oh-my-moda-cli --tests` 與 `python3 -I <wt>/scripts/py/module_lint.py`，都通過才 commit（`SA-372:`）。
- 本機不跑 `cargo test`／`cargo build`。commit 後：`python3 -I /home/ubuntu/Workspace/oh-my-moda/scripts/py/quick_test.py test oh-my-moda-cli sa372_`（項數大於 0），另跑 `d411_`。隔離 HOME、127.0.0.1 stub、假金鑰。
- 不執行 `task_pr.py`、不合併、不移除 worktree；不用 `git add -A`、`git stash`、`git reset --hard`；不放寬既有斷言。
- `<wt>/docs/usage.md`（`compatibility.maxTokensField` 列附近，約 6604 行）加 `compatibility.cacheControl`（標「v0.13.0 起，尚未出版」）；做法記在 `<wt>/docs/notes/swe/SA-372.md`。
- 結果寫在 `## Reply` 之後（`###` 標題），通知 lead，停下等審查。

## 派工前確認（lead）

1. 裁決 2、3、5 是 REQ 未寫的提案。
2. 本批程式上不依賴第 1 批邏輯，重疊只有 `parse.rs`、`definition.rs`、`custom.rs`、`usage.md`、測試 `main.rs`、筆記；要提前派可行。
3. 剩餘未排：FR-398-10～14、`opencode-go` 預設（FR-398-03）、REQ-326 供應商會話標頭。第 2 批合入後 backlog SA-372 仍不可標完成。
4. 重疊：D-411（`custom.rs`）、SA-370 PR1（`cc/mod.rs` 一行）。

## Reply

### Lead（2027-01-01 09:20）

仍未派：前置 D-411（PR #1176）與 main 衝突，已啟動放行腳本併 main 重推。

### Lead 定案（2027-01-01）

裁決 2、3、5 採用，請 pm 補進 REQ。等 D-411 合入後再派，不提前：兩者都改 `custom.rs`，提前只會多一次解衝突。

### lead 稽核（2027-01-01）

未派。等 D-411（PR #1176）合入。

### PM 補進 REQ（2027-01-01）

裁決 2、3、5 已補進 `/home/ubuntu/Workspace/oh-my-moda/oh-my-moda/docs/requirements/sa/REQ-398-gateway-support.md` FR-398-09 下方「第 2 批補充（lead 採用，PM 2027-01-01）」：
- 裁決 2（沒有 system 只標一處；目標訊息沒有非空文字區塊時不標，不往前找）→ 第 47 行
- 裁決 3（`cacheControl` 非布林：供應商停用並警告，比照 `maxTokensField`）→ 第 48 行
- 裁決 5（寫入量只取一個，依序 `prompt_tokens_details.cache_write_tokens`、同層 `cache_creation_input_tokens`、`usage.cache_creation_input_tokens`，不相加）→ 第 49 行

與 SA-372-b2-lead.md 裁決內容一致，REQ 已補完，無需再改。等 D-411（PR #1176）合入後再派，不提前（兩者都改 `custom.rs`）。
