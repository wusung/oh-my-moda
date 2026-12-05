# oh-my-moda (ommd)

oh-my-moda（ommd）是數位發展部數位產業署（moda）的 AI 算力平台，提供隨插即用、與 Claude Code 一致的 CLI coding 體驗；支援 moda 提供的各種模型，可自由選擇。

> **現況**：開發階段。CLI 骨架與已驗收功能可用；模型對話能力開發中，尚未開放使用。

## 未來目標

- **各平台桌面版**：提供桌面應用程式版本
- **Web 版**：瀏覽器即用
- **desktop use（電腦操作）**：讓 agent 能操作桌面環境

## 已實作功能

> 以下清單以 backlog（[oh-my-moda/docs/requirements/backlog.md](oh-my-moda/docs/requirements/backlog.md)）為準，僅列出已完成項目；**模型對話能力不在其列，仍在開發中**。

- **內建工具 (Builtin tools)** - SA-001
- **權限模式** - SA-002 (支援 user/manual/auto/deny 模式)
- **斜線指令** - SA-003
- **Hooks 系統** - SA-004
- **MCP (Model Context Protocol)** - SA-005
- **副代理管理** - SA-006
- **技能系統** - SA-007
- **記憶體管理** - SA-008
- **內容壓縮** - SA-009
- **工作階段恢復** - SA-010
- **配置層** - SA-011
- **非互動模式** - SA-012
- **工具白名單** - SA-013
- **自訂代理** - SA-014
- **目錄操作** - SA-015
- **除錯模式** - SA-016
- **工具介紹** - SA-017
- **詳細輸出** - SA-018
- **危險權限跳過** - SA-019
- **螢幕閱讀器支援** - SA-020
- **精簡模式** - SA-021
- **Beta 功能** - SA-022
- **簡報模式** - SA-023
- **Chrome 整合** - SA-024
- **Cloud 整合** - SA-025
- **Desktop 整合** - SA-026
- **停用斜線指令** - SA-027
- **努力等級設定** - SA-028
- **模型選擇** - SA-029
- **Hooks 和系統提示自訂** - SA-030
- **輸入/輸出格式** - SA-031
- **除錯日誌檔案** - SA-032
- **自託管環境** - SA-033
- **最大預算限制** - SA-034
- **代理規格** - SA-035
- **背景模式 (Daemon)** - SA-036
- **分支工作階段** - SA-038
- **從 PR 恢復會話** - SA-040
- **IDE 整合** - SA-041
- **Session ID** - SA-042
- **權限提示** - SA-043
- **外掛目錄** - SA-044
- **外掛 URL** - SA-045
- **提示建議** - SA-046
- **遠端控制前綴** - SA-048
- **安全模式** - SA-051
- **嚴格 MCP 配置** - SA-052
- **Worktree 支援** - SA-055
- **無會話持久化** - SA-057
- **停用斜線指令 (備用)** - SA-075
- **互動模式** - SA-077

## 安裝

尚未發布公開安裝包；從原始碼安裝見 [開發與建置指南](docs/development.md)。

## 基本用法

```bash
# 顯示說明
ommd --help

# 顯示版本
ommd --version
```

## 多角色開發流程

oh-my-moda 採用多角色協作開發流程，詳細規範請參考 [AGENTS.md](AGENTS.md)。主要角色包括：

- **Lead (架構負責人)**：負責技術決策、標準制定、任務分配與驗收
- **SWE (軟體工程師)**：負責功能實作、單元測試、程式碼審查與缺陷修復
- **PM (產品經理)**：負責需求收集、提案撰寫、範圍定義與優先排序
- **Platform (平台/部署/運維)**：負責環境維護、CI/CD 流程、版本基線、部署與回滾
- **SA (系統分析師)**：持續分析 Claude Code 功能並撰寫需求規格
- **Coordinator (協調人)**：作為使用者的主要聯絡人，澄清需求、促進溝通、確保一致性

開發流程採用 Git Worktree 隔離機制，每個 SWE 任務在獨立的工作樹中進行開發、測試與品質保證，完成後透過統一的合併流程入主分支。

## 需求文件位置

所有需求規格儲存在 `oh-my-moda/docs/requirements/sa/` 目錄下，檔案命名格式為 `REQ-NNN-*.md`，其中 NNN 為需求編號。

需求總表與優先排序見 [Backlog](oh-my-moda/docs/requirements/backlog.md)，由 PM 負責維護與排序。

## 貢獻指南

1. Fork 本倉儲
2. 建立功能分支 (`git checkout -b feature/amazing-feature`)
3. 提交變更 (`git commit -m 'Add some amazing-feature'`)
4. 推送到分支 (`git push origin feature/amazing-feature`)
5. 建立 Pull Request

請確保您的程式碼符合專案的程式碼風格並通過所有測試。

## 授權

授權條款待定。
