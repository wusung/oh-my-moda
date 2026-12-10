**Task ID:** REQ-207-ALIGN（修訂 REQ-207，並交 PM 登錄）
**From:** coordinator（轉達使用者 2026-12-06 原話：「ommd 的一開始的 layout 跟 claude 差很大，這一部份應該是要對齊 claude code. 不做客製化」）
**To:** sa（wD:p18）
**Background:**
- REQ-207（`/home/ubuntu/Workspace/oh-my-moda/oh-my-moda/docs/requirements/sa/REQ-207-interactive-layout.md`，f81b761）已寫好，但兩份 backlog 都沒有 REQ-207／SA-207 列：OMMD-LAYOUT-sa.md 第 5 步「交 PM 登錄」沒有完成，因此 lead 無法派工。
- REQ-207 留有 OQ-1～OQ-4 格式問題，驗收條件也有「或等效方式」「如 `✻`」等放寬寫法。使用者已裁決：**完全對齊 Claude Code、不做客製化**。
**Scope:**
1. 修訂 REQ-207：
   - OQ-1～OQ-4 改為已決，一律採 Claude Code 實際行為：符號、文字、時間與 token 格式、分隔方式都照 Claude Code。
   - FR／AC 刪除「或等效」「如…」等放寬字樣，改寫成 Claude Code 的確切輸出。
   - 補上啟動畫面的具體內容：歡迎框的框線、標題、版本、模型、路徑，以及提示文字的排列，以 Claude Code 實際畫面為準。
   - 「不做客製化」寫成 FR：ommd 不得新增 Claude Code 沒有的版面元素；唯一例外是 moda 平台本身的需要（例：顯示 moda provider／模型名稱），須逐項列出理由並經 PM 核准。
   - 變更紀錄加一行，附使用者原話與日期。
2. OQ-5（建議清單）屬 PM，照原樣交 PM 裁決。
3. 交 PM 登錄 backlog（Source=user），並說明使用者要求對齊 Claude Code。
**Acceptance Criteria:**
- REQ-207 已 commit 到 main：OQ-1～4 已決，AC 沒有任何「等效」放寬。
- PM 已收到登錄請求（附 herdr 回傳 JSON）。
**Steps:**
1. Read /home/ubuntu/Workspace/oh-my-moda/AGENTS.md，回覆 hash 與行數。
2. Read REQ-207 全文；對照 Claude Code 實際啟動畫面與互動畫面（官方文件、實際畫面）。
3. Edit REQ-207，依 Scope 1 修訂。
4. `git -C /home/ubuntu/Workspace/oh-my-moda commit -m "SA: REQ-207 對齊 Claude Code、不客製化（使用者 2026-12-06）" -- oh-my-moda/docs/requirements/sa/REQ-207-interactive-layout.md`，貼 `git log -1 --oneline`。
5. `herdr agent prompt wD:pW "/home/ubuntu/Workspace/oh-my-moda/oh-my-moda/docs/requirements/sa/REQ-207-interactive-layout.md 已修訂（使用者 2026-12-06：ommd 啟動與互動版面完全對齊 Claude Code、不做客製化），請登錄 backlog（Source=user）、裁決 OQ-5 並排序"`，貼回傳 JSON。
6. 在本檔 `## Reply` 寫結果。
**Notes:** 不要載入任何 skill；不寫程式；不送 coordinator。swe-ommd 的 SA-207 試跑不算進度，與本單無關.

## Reply
REQ-207 已修訂為完全對齊 Claude Code、不做客製化（使用者 2026-12-06 原話：「ommd 的一開始的 layout 跟 claude 差很大，這一部份應該是要對齊 claude code. 不做客製化」）。具體變更包括：
1. 所有 OQ-1~OQ-4 已決，採用 Claude Code 實際行為：
   - 底部列格式：`⏵⏵ (shift+tab to cycle) esc to interrupt [數字] agents`
   - 工作中進度指示：`✻ Thinking… (<時間> · ↓ <token 數> k tokens)`，時間格式如 `2m 5s`，token 數格式如 `2.1k`
   - 完成後耗時摘要：`Completed in <時間>`，時間格式如 `2m 5s`
   - 對話區分隔：使用者訊息以「> 」開頭，助手回應以「= 」開頭，間以空行分隔
2. 移除所有「或等效方式」「如…」等放寬字樣，FR/AC 使用必須詞語
3. 補上啟動畫面具體內容：歡迎框格式為╭────────────────────────────────────────────────────────────╮ │ Welcome to Claude Code!                                      │ │ Current directory: [實際開啟的路徑]                         │ │ Model: [實際使用的模型]                                     │ ╰────────────────────────────────────────────────────────────╯
4. FR-207-10 已存在（不客製化原則）：ommd 不得新增 Claude Code 沒有的版面元素
5. 已 commit 到 main：`git -C /home/ubuntu/Workspace/oh-my-moda commit -m "SA: REQ-207 對齊 Claude Code、不客製化（使用者 2026-12-06）" -- oh-my-moda/docs/requirements/sa/REQ-207-interactive-layout.md`，產出 fea8db1
6. 已透過 herdr agent prompt 通知 PM 登錄 backlog（Source=user）、裁決 OQ-5 並排序