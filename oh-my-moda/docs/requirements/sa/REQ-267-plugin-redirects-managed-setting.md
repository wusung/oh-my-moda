# REQ-267：pluginRedirects 受管理設定

**狀態：** 草案（2026-12-18，SA）

## 功能描述
Claude Code 2.1.352 新增 `pluginRedirects` 受管理設定，組織可將使用者從某個外掛導向市集中經審核的副本，保持其啟用狀態與非機密選項。

## Claude Code 行為（來源）
- Claude Code 2.1.352 changelog：「Added `pluginRedirects` managed setting: organizations can move users from a plugin to a vetted copy in a marketplace they manage, keeping its enabled state and non-secret options」【來源: https://code.claude.com/docs/en/changelog】

## 使用者故事
作為組織管理員，我希望能將使用者從某個外掛導向經審核的副本，同時保留其啟用狀態與非機密選項，以便統一管理外掛供應來源。

## 功能需求 (FR)
FR-267-01：系統必須支援 `pluginRedirects` 受管理設定。
FR-267-02：受管理設定必須能將使用者從某個外掛導向市集中經審核的副本。
FR-267-03：導向後必須保持外掛的啟用狀態與非機密選項。

## 非功能需求 (NFR)
NFR-267-01：受管理設定不得影響使用者個人設定中未受管理的外掛。
NFR-267-02：現有測試（`cargo test --workspace`）必須全綠。

## 驗收條件（可測試）
AC-267-01：設定 `pluginRedirects` 後，使用者從指定外掛被導向經審核的副本。
AC-267-02：導向後外掛的啟用狀態與非機密選項得以保留。

## 相依
- REQ-006 skills（外掛／技能系統）
- REQ-063 plugin 命令（外掛管理）

## 建議里程碑
M3 —— 實際排程由 PM 決定。

## 優先序與規模
- 優先序：P3
- 規模：M

## 依賴關係圖（Mermaid）
```mermaid
graph TD
    REQ-006[REQ-006 skills] --> REQ-267[REQ-267 pluginRedirects 受管理設定]
    REQ-063[REQ-063 plugin 命令] --> REQ-267
```

## 開放問題（待裁決）
- OQ-1：ommd 是否有受管理設定層級，由 lead 裁決；若無，本 REQ 可標不適用。

## 變更紀錄
- 2026-12-18：新建，根據 Claude Code 2.1.352 changelog，定義 pluginRedirects 受管理設定需求。
