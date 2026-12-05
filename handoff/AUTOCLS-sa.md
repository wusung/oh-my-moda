**Task ID:** AUTOCLS（使用者需求：auto mode 權限分類器不限 Claude 模型，優先處理）
**From:** coordinator（使用者在 tab 1 提出，依 AGENTS.md §4.3 轉 SA）
**To:** sa（wD:p18）→ 寫 REQ 交 pm（wD:pW）登錄
**Background:**
使用者 2026-12-05 原話：「auto mode 要用 Claude 模型當權限分類器 這個功能在 oh-my-moda 是非必要的。應該任意 model 都可以做權限分類器。這個需求優先處理」。

起因（coordinator 實測，2026-12-05 20:41）：pm、sa 分頁被切到 Claude Code 的 auto mode。auto mode 需要 Claude 模型當權限分類器，moda 端點沒有 Claude 模型，所以每次呼叫都失敗，畫面顯示「There's an issue with the selected model」。用 `/model` 重選模型也一樣回 `not found`，最後只能重啟成 bypass permissions。
現有相關 REQ（請先 Read，避免重複）：REQ-067-auto-mode-command.md、REQ-124-print-auto-mode-unchecked-action.md、REQ-128-deny-instead-of-prompting.md、REQ-173-disable-auto-bypass-modes.md；backlog SA-087、SA-133。

**Scope（給 SA 的需求方向，規格細節由 SA 依 Claude Code 行為撰寫）：**
1. ommd 的 auto mode 權限分類器可以使用任意模型：預設用目前的主模型，也可以用設定或環境變數指定 moda 提供的任一模型。不得寫死只能用 Claude 模型。這條屬於產品原則的「moda 平台需要」例外，理由寫在 REQ 內。
2. 分類器呼叫失敗（模型不存在、503、逾時）時，行為必須明確，不能讓整個對話卡住：例如退回詢問使用者、或拒絕該動作並提示原因。具體行為由 SA 對照 Claude Code 的失敗語意決定。
3. 分類器的判定結果與使用的模型要可稽核（log 或 debug 輸出）。

**Acceptance Criteria（REQ 至少要包含可測試的 AC）：**
1. 主模型為非 Claude 模型時（例如 Nemotron），auto mode 可以正常判定並執行允許的動作。
2. 指定分類器模型的設定方式寫明（設定鍵與環境變數名稱，盡量沿用 Claude Code 命名）。
3. 分類器失敗時的行為與錯誤訊息。
4. 以假端點（fake server）測試，不打真實模型。

**Steps:**
1. Read 上列現有 REQ 與 /home/ubuntu/Workspace/oh-my-moda/AGENTS.md §4.3。
2. Write 新 REQ（或擴充既有 REQ，由你判斷）於 /home/ubuntu/Workspace/oh-my-moda/oh-my-moda/docs/requirements/sa/，附使用者原話與日期。
3. commit 該 REQ（只提交該檔），用一句話交 pm：`herdr agent prompt wD:pW "請登錄 <REQ 絕對路徑>（使用者 2026-12-05 要求優先處理：auto mode 分類器不限 Claude 模型）"`，貼回傳 JSON。

**Notes:** 使用者要求**優先處理**，請放下目前的自驅 REQ 先做這張；排序由 pm 依使用者要求決定。不要載入任何 skill；不用通知 coordinator。
