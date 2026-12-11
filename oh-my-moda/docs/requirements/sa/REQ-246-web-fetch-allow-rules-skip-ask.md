# REQ-246：permissions.webFetchAllowRulesSkipAsk 設定

**狀態：** 草案（2026-12-12，SA）

## 功能描述
ommd 必須支援 `permissions.webFetchAllowRulesSkipAsk` 設定。當此設定為 true 時，對使用者允許清單（allow rules）內的網站，WebFetch 擷取應直接進行，無需詢問使用者；即使其他規則要求對所有網站詢問，允許清單內的站點仍應跳過提示。

這是權限模型的延伸：允許清單內的網站獲得預先核准，避免重複詢問。

## Claude Code 行為（來源）
Claude Code 2.1.345 新增：「Added `permissions.webFetchAllowRulesSkipAsk` to managed settings: Claude then fetches the sites that you allow without asking, even if a rule makes it ask about all others」。

來源：https://code.claude.com/docs/en/changelog（2.1.345 段落）

## 使用者故事
作為在受控環境中使用 ommd 的開發者，我希望將常用文件網站加入 WebFetch 允許清單，使 ommd 擷取這些站點時不需每次彈出權限提示，同時對未列入清單的網站仍維持詢問機制。

## 功能需求 (FR)
FR-246-01：ommd 設定檔必須支援 `permissions.webFetchAllowRulesSkipAsk` 布林鍵（預設 false）。
FR-246-02：當 `permissions.webFetchAllowRulesSkipAsk` 為 true 且目標網站符合 WebFetch 允許規則時，WebFetch 擷取應直接執行，不觸發權限提示。
FR-246-03：當目標網站不符合任何允許規則時，應依既有權限模式（manual/auto/bypass 等）決定是否詢問或拒絕。
FR-246-04：此設定應受管理設定（managed settings）層級約束，使用者不可單方覆寫管理者設定。

## 非功能需求 (NFR)
NFR-246-01：允許清單比對必須使用網域/路徑 glob 匹配，與既有 WebFetch 權限規則語義一致。
NFR-246-02：設定變更應在下次 WebFetch 請求時生效，不需重新啟動 ommd。

## 驗收條件（可測試）
AC-246-01：設定 `permissions.webFetchAllowRulesSkipAsk: true` 並將 `example.org` 加入允許清單後，對 `example.org` 的 WebFetch 請求不應彈出權限提示。
AC-246-02：對未列入允許清單的 `other-site.org`，WebFetch 請求應仍依權限模式詢問或拒絕。

## 相依
- REQ-004-hooks／REQ-030-hooks（Hooks 系統與權限事件）
- REQ-152-permission-model（權限模型對齊）
- WebFetch 工具實作（REQ-193-web-tools.md）

## 建議里程碑
M2

## 開放問題
- OQ-1: 此設定應放在設定檔的哪個層級（使用者／專案／管理）？
- OQ-2: 允許清單是否與 `--allowedTools` 中的 WebFetch 條目共用？
