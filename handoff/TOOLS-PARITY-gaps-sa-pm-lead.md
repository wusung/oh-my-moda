# TOOLS-PARITY gaps handoff

**報告路徑**：`/home/ubuntu/Workspace/oh-my-moda/docs/bootstrap/tools-parity-8a95f74.md`  
**產出時間**：2026-12-06  
**測試版本**：ommd 0.1.0 (hash 8a95f74)  

## 缺口清單（可併入 CC-ALLTOOLS）

1. Read 工具缺少 offset/limit/Pages 支援，無法做分頁讀取或指定行號範圍（**高優先**：影響大量讀取場景）。
2. Edit 工具缺少 replace_all 旗標，且未執行 read-before-edit 安全檢查（**高優先**：避免誤寫）。
3. Write 工具未執行 read-before-overwrite 檢查（**中優先**：新模型可安全覆寫未讀過的檔案，但 ommd 一律允許）。
4. Bash 工具缺少 timeout、run_in_background、description 參數，timeout 僅由環境變數控制（**中優先**：需要更細緻的程式控制）。
5. Glob 工具缺少 path、sort（依 mtime）、limit 參數，且未遵照 gitignore（**中優先**：尋檔功能不完整）。
6. Grep 工具缺少幾乎所有旗標（-A/-B/-C/-i/--glob/--type/output_mode/head_limit/offset/multiline），且未顯示行號（**高優先**：搜尋實用性大幅下降）。
7. WebFetch 工具在 -p 模式下未註冊，互動模式下缺少 prompt、快取、網域允封列等功能（**中優先**：網頁擷取受限）。
8. Agent tool 僅為 placeholder，不會實際產生子代理（**高優先**：多步驟任務無法委派）。
9. 完全缺少 TodoWrite、NotebookEdit、WebSearch、AskUserQuestion、Skill、ToolSearch、PlanMode、Cron*、LSP、Monitor、Workflow 等工具（**低至中優先視需求而定**：此類工具在 Claude Code 中提供任務追蹤、筆記本編輯、網路搜尋、互動提示、技能調用、工具探索、規劃模式、排程、LSP 監控、工作流程等進階功能）。
10. multi_tool_parallel 為模型幻覺，實際不存在（**低優先**：僅影響模型幻覺，非實際缺口）。

## 下一步指派（由使用者裁決，不需詢問）

- **SA（wD:p18）**：寫／補需求（REQ），對照 REQ-001、REQ-016、REQ-013、REQ-070。
- **PM（wD:pW）**：登錄排序。
- **Lead（wD:pT）**：派工。

> 注意：上述缺口清單可併入 CC-ALLTOOLS 需求清單，請在交辦時註明此點。  
> 需求／技術細節由 SA/PM/Lead 決定，本 QA 不會再詢問使用者，也不會送交 Coordinator。  
> 完成後請由 Lead 發出完成通知（僅 Lead 能收到一次）。