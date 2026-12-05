# 功能描述
新增 `PreSkillShellCommand` hook 事件：在 skill 或 slash command 的「inline shell 指令」被載入／執行前觸發，hook 可拒絕該指令。此事件用於在技能執行前把關嵌在 skill 內文中的 shell 指令（如 `` !`npm test` `` 這類 inline shell），避免「安裝 skill 即等於授權其內嵌指令執行」。

# Claude Code 行為（含來源）
- Claude Code 2.1.332（2026-11-25）changelog：Added a `PreSkillShellCommand` hook event that can refuse a skill or command's inline shell commands as it loads; on 2.1.331 and older, a settings file naming it opens a dialog at start。
- 來源：`https://code.claude.com/docs/en/changelog`（2026-12-05 取得）。
- 既有 hook 架構（command/prompt 型 hook、設定檔註冊、事件觸發、以結果阻擋或放行）見 REQ-004-hooks、REQ-109-interrupt-hook（Interrupt 事件為前例：新事件須有明確 payload 與阻擋語義）。
- 向後相容語義（changelog 明示）：2.1.331 以前的版本在啟動時若 settings 檔案列出此事件，會開啟一個 dialog（提示使用者此設定需要的版本／無法識別），而非靜默忽略或直接執行。

# 使用者故事
作為團隊管理者，我想在受管制的機器上安裝第三方 skill 時，不必逐一人工審核其內嵌的 shell 指令，而是用 hook 統一政策（例如禁止網路指令、禁止寫入家目錄以外路徑），並在 skill 載入當下即被拒絕執行，而不是等它跑起來才發現。

# 功能需求 (FR)
- FR-113-01：系統必須新增 `PreSkillShellCommand` hook 事件，於 skill／command 的 inline shell 指令被載入（執行前）時觸發；每條 inline shell 指令各觸發一次。
- FR-113-02：hook 的輸入（stdin JSON）必須包含：skill/command 名稱、來源（本機／plugin／MCP）、該 inline shell 指令原文、所在檔案路徑與行號（若可得）。
- FR-113-03：hook 必須能以既有 hook 決策語義回傳「拒絕」：拒絕時該 inline 指令不得執行，且 skill/command 載入流程必須帶著明確錯誤訊息繼續（單一指令被拒不得使整個 CLI 崩潰）。
- FR-113-04：hook 回傳「放行」或無輸出時，指令依原行為執行。
- FR-113-05：hook 執行失敗（非零結束、逾時、輸出無法解析）時，預設行為必須為「拒絕該指令並記錄」（fail-closed）；若要 fail-open，必須為明確的 opt-in 設定。
- FR-113-06：hook 決策必須寫入 debug log（事件、skill 名、指令、決策、耗時），以利稽核。
- FR-113-07：版本相容性：在 2.1.331 以前的版本，settings 檔案列出 `PreSkillShellCommand` 時，啟動必須開啟 dialog 告知使用者此事件不被支援，不得靜默忽略，也不得照常執行 inline shell 指令。
- FR-113-08：拒絕 inline 指令時，必須在 skill 展開內容中留下可見標記（例如 `[refused by PreSkillShellCommand hook]`），讓模型與使用者知道該步驟被擋下，而非誤以為指令輸出為空。

# 非功能需求
- NFR-113-01：hook 呼叫開銷不得顯著拖慢 skill 載入；每條 inline 指令的 hook 逾時預設應有上限（與其他 hook 一致），逾時視為拒絕並記錄。
- NFR-113-02：hook 不得取得超出其宣告需求的上下文（僅該指令與 skill 中繼資料，不含完整會話逐字稿，除非另外授權）。
- NFR-113-03：hook 執行必須沿用現有 hook 的沙盒與信任模型（workspace trust、managed settings 優先序）。
- NFR-113-04：事件名稱必須為穩定識別字 `PreSkillShellCommand`（大小寫一致），settings 中拼錯時啟動必須警告而非靜默忽略。

# 驗收條件（可測試）
- AC-113-01：註冊一個一律拒絕的 `PreSkillShellCommand` hook，載入含 inline shell 指令的測試 skill，該指令不執行，skill 內容中出現拒絕標記，hook 收到的 JSON 含 skill 名稱、指令原文與來源。
- AC-113-02：註冊一個放行的 hook，同一 skill 的 inline shell 指令正常執行，行為與無 hook 時一致。
- AC-113-03：hook 以 exit code 2（或設定檔約定的 blocking 路徑）拒絕時，skill 載入不中斷整體 CLI；錯誤訊息包含觸發的指令與 hook 名稱。
- AC-113-04：hook 腳本本身崩潰（如 `exit 1` 且無 decision 輸出）時，該 inline 指令不執行，debug log 記錄 fail-closed 決策。
- AC-113-05：在 2.1.331 的建置上以含 `PreSkillShellCommand` 的 settings 啟動，出現告知 dialog；不出現該 dialog 即為失敗。
- AC-113-06：settings 中事件名拼錯（如 `PreSkillShellComand`）時，啟動印出未知 hook 事件警告，且不靜默成功。
- AC-113-07：plugin 提供的 skill 內嵌指令同樣觸發該 hook，輸入 JSON 的來源欄位標示為 plugin。

# 相依
- REQ-004-hooks（hook 註冊、決策語義、逾時與信任模型）
- REQ-007-skills（skill 內容載入與 inline shell 執行點）
- REQ-109-interrupt-hook（新 hook 事件的前例：payload 明確化與 fail-closed 取捨）

# 建議里程碑
M2 — 與 hooks 系統同批；屬安全把關能力，建議優先於 MCP skills（REQ-111）落地前完成。

# 開放問題
- changelog 未記載 payload 的確切欄位名與 decision 協定（exit code 與 JSON 欄位）；實作前需對照官方 hooks 文件或實測 2.1.332 行為確認。
- 「inline shell commands as it loads」的確切時點（skill 檔解析時 vs 展開進 prompt 前）未明示；本 REQ 以「執行前、展開時」為準。
- 被拒絕後 skill 本體是否仍注入模型上下文（帶標記）或整個 skill 被捨棄，changelog 未述明；本 REQ 假設「標記後繼續」。
- managed settings 對此事件的優先序與是否允許使用者層覆寫，未述明。
