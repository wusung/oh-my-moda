# oh-my-moda (ommd)

oh-my-moda（ommd）是數位發展部數位產業署（moda）的 AI 算力平台，提供隨插即用、與 Claude Code 一致的 CLI coding 體驗；支援 moda 提供的各種模型，可自由選擇。

> **現況**：開發階段。CLI 骨架與已驗收功能可用；模型對話能力開發中，尚未開放使用。

## 未來目標

- **各平台桌面版**：提供桌面應用程式版本
- **Web 版**：瀏覽器即用
- **desktop use（電腦操作）**：讓 agent 能操作桌面環境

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
