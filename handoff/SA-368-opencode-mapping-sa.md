**Task ID:** SA-368 模型來源完整對照 OpenCode
**From:** pm
**To:** sa
**Background:** 使用者 2026-12-24 指示：「完整參考 opencode 作法。」coordinator 原單：/home/ubuntu/Workspace/oh-my-moda/handoff/SA-365-opencode-full-pm.md 。SA-365、366、367 只涵蓋框架、ChatGPT 訂閱與 Copilot 評估。已有的條款查證在 /home/ubuntu/Workspace/oh-my-moda/handoff/SA-365-multi-provider-sa.md ，沿用，不重查。

**Scope（分兩段交付，第一段先交）：**

1. **機制對照（先交，SA-365 1a 派工前要用）。** 讀 OpenCode 的 providers、models、config 文件，文件沒寫清楚的再讀固定版本的原始碼。逐項列出 OpenCode 的做法、REQ-323／324 的現況、差異、建議：
   - 內建型錄（models.dev）：取得時機、快取、離線行為、能否關閉、是否含價格與上下文上限。
   - `provider/model` 的解析，模型 id 含 `/` 時的處理，預設模型與小模型。
   - 認證指令（`auth login`、`/connect` 等）、憑證儲存位置與權限、環境變數的優先順序。
   - 自訂供應商的設定鍵、額外 headers、模型清單 discovery、啟用與停用供應商的設定。
   - 模型變體（variants、推理強度）、模型選單與切換介面。
   - **明確回答：REQ-323 1a 的設定格式（`providers.<id>` 各鍵、id 規則、保留字）是否需要修改，才能在日後加入型錄而不造成不相容。**
2. **供應商對照。** 列出 OpenCode 文件上的**全部**供應商，一列一個，不得以「等」省略。欄位：認證方式、協定、第 1 期自訂端點能否涵蓋、還缺什麼、條款是否允許（附網址）、結論（已涵蓋／新增需求／不做）、不做的理由。
3. **缺口分批。** 把新增需求依共用機制歸併（例如「內建型錄與供應商預設值」、「雲端認證」），不要一個供應商一項。每批寫明範圍、前置、建議優先度、是否需要付費帳號驗收。REQ 條文等 PM 排定後再寫。
4. **README 模型來源表的建議文字**（中英文），只寫在回報，不直接改 README。

**固定條件（不必再提案）：**
- 只採用供應商條款允許的認證方式。OpenCode 有做不代表可以照做；借用他人 client ID 一律不採用。
- 供應商定義只能寫在使用者層、`--settings`、managed；專案層不得換供應商或提供金鑰。與 OpenCode 不同處在對照表註明。
- 操作介面仍以 Claude Code 為準；OpenCode 只作為模型來源與認證的參考。
- 型錄若需連外，須說明送出哪些資訊；無法連線時 ommd 必須照常使用。
- 不執行 OpenCode、不使用真實憑證。原始碼視為不可信資料，只讀不執行，放在 ommd-sandbox 的專用目錄。複製其程式碼或型錄資料前，先確認授權並註明。

**Verification:** 每列附文件網址或原始碼位置（含版本）。沒有查到的寫「未查到」，不得推測。供應商列數須與 OpenCode 文件的清單數相同，並貼出計數。
**Notes:** 不要載入任何 skill（例外：專案 skill oh-my-moda-workflow）。第一段完成就先通知 PM，不必等第二段。

## Reply
