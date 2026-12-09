# Claude Code System Prompt Study

## Overview
Claude Code 的 system prompt 決定了語氣、簡潔度、工具使用政策、任務管理、安全界線、git 提交流程、環境資訊注入等行為。ommd 目前的基底 system prompt 幾乎是空的，導致行為與 Claude Code 差異巨大。

本研究基於公开的 Claude Code 文件與實際觀察，整理出可觀察的行為規格，並轉換為 ommd 的需求文件（REQ-237～REQ-239）。

## 主要組成段落
1. **身分與語氣** – 簡潔、直接、專業的技術語氣，避免多餘的客套。
2. **回應長度與格式** – 預設簡潔，僅在使用者要求時提供詳細解釋。
3. **主動性界線** – 除非使用者明確要求，否則不要主動做超出範圍的修改。
4. **工具使用政策**：
   - 讀檔案前必須先讀取現有內容，否則拒絕寫入。
   - 平行工具呼叫允許（read、search、list 可平行）。
   - 專用工具優先於 shell（Read、Write、Edit、Glob、Grep）。
5. **任務管理（todo）** – 使用內建的 `todo` 工具或 `/todo` 斜線指令來追蹤子任務。
6. **程式碼慣例遵循** – 遵守目標專案的 lint／format 設定；若不確定，詢問。
7. **git／PR 流程** – 提交前必須檢查 `git diff --staged`，不允許 force push，PR 必須說明變更理由。
8. **安全與拒絕界線** – 不得產生會造成系統破壞的指令（例如 `rm -rf /`）；拒絕執行不安全的請求。
9. **環境資訊注入** – 包括當前工作目錄、平台資訊、當前日期、git 狀態（分支、未提交的變更）。
10. **memory／CLAUDE.md 注入** – 如果專案根目錄存在 `CLAUDE.md` 或 `.claude.md`，其內容應被納入 system prompt。
11. **輸出風格切換** – 可透過 `/output-style` 或設定切換簡潔／詳細模式。
12. **子代理（subagent）差異** – 子代理的 system prompt 應與主代理相同，但會明確標示為子代理，且不繼承使用者的記憶體上下文（除非另行傳遞）。

## ommd 現況
- 基底 system prompt 只有 "You are a helpful assistant."（見 `oh-my-moda/crates/oh-my-moda-agent/src/loop_.rs`）
- 缺少上述所有段落，導致行為不一致。

## 差距
omchất需要在 ommd 中實作上述所有段落，並以 REQ-237～REQ-239 定義。

## 相關 REQ
- REQ-237: Core system prompt specification
- REQ-238: Environment and memory injection
- REQ-239: Subagent system prompt differences

## 參考來源
- Claude Code 官方文件（公開資訊）
- 實際使用 Claude Code 的觀察結果
