# 功能說明
Claude Code 2.1.337 起，終端機內的 `/plugin install` 接受 git 位址作為安裝來源：使用者可以直接輸入或貼上 `git@`、`https://` 或 `owner/repo` 形式的位址來安裝插件，安裝後即可在當前會話立即使用，不必先加入 marketplace 或手動 clone。本 REQ 規範 ommd 對應的行為，作為 `/plugin install`（ommd 之插件安裝入口，見 REQ-063-plugin-command）的一種安裝來源。

# Claude Code 行為（來源）
Claude Code 2.1.337（2026-12-04）changelog，Added 節，逐字原文：

> Added `/plugin install <git address>` in the terminal: type or paste a `git@`, `https://` or `owner/repo` address to install a plugin and use it right away

【來源: https://code.claude.com/docs/en/changelog（2.1.337, 2026-12-04）】

補充脈絡（不改寫來源語意）：
- `owner/repo` 為 GitHub 風格的簡寫；來源未說明 預設 host 是否可設定、是否支援 `#ref` 之類的版本指定（見「開放問題」）。
- 本條目為「Added」（新增能力），不改變 REQ-063 所列 `install` 由 marketplace 安裝的既有語意；git 位址是新增的來源形式。
- 同版 Changed 節有「`claude plugin configure`、`claude plugin install --config`、`/plugin install` 拒絕受組織封鎖之插件的選項」——ommd 目前無組織／marketplace 封鎖概念，該條不納入本 REQ（見「不適用範圍」）。

# 使用者故事
作為以 ommd 終端機工作的開發者，我希望直接輸入 `git@github.com:org/repo.git`、`https://…` 或 `owner/repo` 就能安裝一個插件並馬上使用，以便不必先手動 clone 再搬路徑、也不必等下一次會話。

# 功能需求 (FR)
- FR-125-01：互動式 `/plugin install <address>` 必須接受三種位址形式：(a) SSH 形式 `git@<host>:<owner>/<repo>[.git]`；(b) HTTPS git URL（`https://…/<owner>/<repo>[.git]`）；(c) `owner/repo` 簡寫。無法解析為上述任一形式時，必須以明確錯誤訊息拒絕，不得猜測或靜默改裝成其他來源。
- FR-125-02：安裝流程必須從該位址取得插件原始碼（fetch/clone），並註冊為已安裝插件（等同 `ommd plugin install` 的持久安裝，見 REQ-063），**同一會話內立即可用**，不需重啟、不需先註冊 marketplace。
- FR-125-03：安裝失敗（網路不可達、權限不足、位址不存在、缺少必要的插件 manifest）時，必須輸出可辨識原因的錯誤訊息，且不得留下半安裝狀態（未完成安裝不得出現在已安裝清單中，也不得影響既有插件）。
- FR-125-04：安裝前必須顯示將要取得的來源位址；若插件含需建置／執行的安裝腳本，其執行與否的預設行為與 REQ-063 之既有安裝語意一致（不得因來源為 git 位址而放寬或收緊既有安全語意）。
- FR-125-05：成功安裝後，`/plugin` 列表（及對應 CLI `plugin list`）必須可見該插件且標明其來源為該 git 位址；`plugin update` 對該插件的行為依 REQ-063 之 update 語意辦理（若該來源支援更新；否則明確回報不可更新，不得靜默失敗）。
- FR-125-06（若 ommd 提供非互動等價介面，例如 `ommd plugin install <address>`）：行為須與互動式一致；`--json` 模式（REQ-121）的輸出須含安裝結果，便於腳本消費。

# 不適用範圍
- 組織層級的插件封鎖／requiredByOrganization（2.1.335/2.1.337 之組織條目）：ommd 無組織概念，不納入。
- git 位址來源掛載的治理（信任清單、簽章驗證）：來源未定義，列為開放問題，不自行發明強制機制。

# 非功能需求
- NFR-125-01：位址解析失敗必須在發出任何網路請求之前完成；錯誤訊息須指出期望的格式範例。
- NFR-125-02：安裝過程不得破壞既有會話狀態；失敗時會話可繼續使用。
- NFR-125-03：安裝的插件檔案不得寫入 repository 工作目錄；僅寫入 ommd 既有的插件安裝路徑（與 `plugin install` 既有行為一致）。
- NFR-125-04：不得在輸出中回顯私有儲存庫的認證資訊（token、SSH key 路徑等）。

# 驗收條件（可測試）
- AC-125-01：在乾淨環境執行 `/plugin install owner/repo`（以測試用公開 fixture repo），指令成功結束；`plugin list`（或 `/plugin` 列表）顯示該插件且來源為該位址；同一會話內其指令／技能可立即觸發。
- AC-125-02：同一 fixture 以 `https://github.com/owner/repo.git` 與 `git@github.com:owner/repo.git` 兩種形式安裝，結果與 AC-125-01 相同。
- AC-125-03：以不存在的位址（`owner/definitely-not-exist-<random>`）執行 → 非零結束／錯誤訊息含原因；`plugin list` 不出現該插件；既有插件不受影響。
- AC-125-04：網路不可達（例如以無效 proxy 模擬）→ 明確錯誤，會話仍可繼續操作。
- AC-125-05（PM 裁決 2026-12-20，D-093，對標 CC）：
  - (a) 單段名稱（例 `ommd plugin install repo`）不是 git 位址，改走 marketplace 名稱查找，不發出 git 網路請求。
    - 已註冊的 marketplace 都找不到這個名稱時：非零結束，錯誤訊息須點名該名稱並說明找不到，不寫入 registry；之後 `plugin list` 不出現 `repo`。
    - CC 2.1.353 實測（2026-12-20，隔離的 `CLAUDE_CONFIG_DIR`）：`claude plugin install repo` exit 1，輸出 `✘ Failed to install plugin "repo": Plugin "repo" not found in any configured marketplace.`；之後 `claude plugin list` 只有內建 plugin。
    - marketplace 找得到該名稱時，依 REQ-063 由 marketplace 安裝。
  - (b) 含空白等不符三種 git 格式的字串（例 `owner/re po`）：不發網路請求，直接回報格式錯誤並列出支援格式（SA-134 已 ✅）。
- AC-125-06：安裝成功後重啟 ommd，該插件仍在已安裝清單（持久化）。

# 開放問題（待確認，不自行決定）
- `owner/repo` 的預設 host 是否固定為 github.com，或可由設定覆寫（例如自架 GitHub Enterprise／GitLab）？
- 是否支援版本／分支指定語法（如 `owner/repo#v1.2.0`、`@tag`）？來源未提及。
- 私有儲存庫的認證鏈（SSH agent、HTTPS token、`gh` CLI 憑證）何者優先？失敗時的錯誤訊息邊界。
- 安裝來源為 git 時，與 marketplace 安裝的信任語意是否一致（例如首次安裝的信任確認文案、是否寫入不同的 provenance 記錄）？
- 是否適用 REQ-123 的「Marketplace auto-update」列出的不自動更新理由，或來源為 git 的插件一律不自動更新？
- 與 REQ-121（`plugin install --json` 的 `commandPrinted`／`commandFailed`）的欄位對應：git 位址安裝失敗是否走同一失敗路徑。

# 相依
- REQ-063-plugin-command.md（`plugin` 子命令與安裝生命週期語意，本 REQ 為其 git-address 來源擴充）
- REQ-044-plugin-dir.md、REQ-045-plugin-url.md（單次會話載入，語意不同，勿混用）
- REQ-121-plugin-install-json-status.md（安裝結果 JSON 欄位）
- REQ-123-marketplace-auto-update-status.md（更新策略的顯示層）
- REQ-052-strict-mcp-config.md（無直接依賴；僅列參考，避免與設定面混淆）

# 建議里程碑
M2 — 依附 REQ-063 插件安裝面落地；ommd 目前無插件管理子命令，本 REQ 不得單獨先行。若插件管理面整體延後，本 REQ 隨同延後。

# 變更紀錄
- 2026-12-20：依 PM 裁決（D-093，對標 CC）修訂 AC-125-05。
  - (a) 單段名稱改走 marketplace 查找，找不到時非零結束、不寫 registry，附 CC 2.1.353 實測原文。
  - (b) 保留含空白等格式錯誤的情況。
