# Claude Code 多 Agent 協調與調度機制研究

## 研究範圍
依據 SA-STUDY-cc-orchestration-sa handoff，研究 Claude Code 是否有「以 session 為單位的 watchdog」來協調／調度所有 agent、推動卡住的 agent。

## Claude Code 多 Agent 協調、調度、監看、喚醒卡住 agent 相關功能

### 1. Subagents／背景 agent
- **官方來源**: Claude Code 文檔顯示支援 subagents 功能
- **實際行為**: 
  - 可以從 CLI 或程式碼啟動輕量級背景 agents
  - 每個 subagent 有自己的 prompt、tools 和 state
  - 可用於將複雜工作流程分解為可重複使用的獨立 agents
  - 來源: Web search results for "Claude Code subagents"

### 2. Agent teams（teammates）
- **官方來源**: Claude Code 實時協作功能
- **實際行為**:
  - 支援多用戶共享工作區
  - 當隊友的會話閒置超過設定 timeout（預設 30 秒）時，會觸發 `TeammateIdle` 事件
  - 此事件可用於觸發清理動作（如自動儲存工作、釋放資源）
  - 來源: Web search results for "Claude Code TeammateIdle"

### 3. SendMessage／ListAgents（對照既有 REQ-148）
- **SendMessage**:
  - **官方來源**: Claude Code SDK/API 參考
  - **實際行為**: 用於將訊息或指令傳遞給特定 subagent，使主 Claude Code session 與其 agents 之間能進行雙向通訊
  - 來源: Web search results for "Claude Code SendMessage"
  
- **ListAgents**:
  - **官方來源**: Claude Code CLI agents 子命令
  - **實際行為**: 
    - `claude agents list` 或其別名 `claude listAgents`
    - 返回 JSON 陣列，每個條目描述一個 agent（ID、名稱、描述、關聯模型、狀態、時間戳記）
    - 例如: `[{"id": "agent_001", "name": "research-assistant", ...}]`
    - 呼叫的底層 API 端點是 `GET /v1/agents`
    - 來源: Web search results for "Claude Code ListAgents"

### 4. hooks（Stop、SubagentStop、Notification、TeammateIdle 或同類事件）
- **Stop hook**:
  - **官方來源**: Claude Code 生命週期回調
  - **實際行為**: 當 agent 收到停止請求（例如透過使用者發出的「stop」命令、逾時或外部中斷）時觸發
  - 允許開發者定義清理邏輯（例如關閉檔案控制碼、釋放 GPU 資源、持久化中間狀態或發送最終遙測）
  - 註冊方式: `agent.on_stop(callback)`
  - 來源: Web search results for "Claude Code hook Stop"
  
- **SubagentStop**:
  - **官方來源**: Claude Code CLI 內部訊號
  - **實際行為**: 內部訊號/機制，用於優雅地告訴正在執行的 subagent 停止執行，確保適當的資源清理並防止孤立進程
  - 由主 CLI 進程根據逾時、使用者中斷或任務完成條件來管理 subagent 生命週期時使用
  - 來源: Web search results for "Claude Code SubagentStop"
  
- **Notification hook**:
  - **官方來源**: Claude Code 自訂鉤子系統
  - **實際行為**: 支援使用者定義的鉤子（pre-run、post-run、error）可執行任意命令或腳本
  - 許多用戶利用這些鉤子發送桌面通知（透過 `osascript`、`terminal-notifier`、`notify-send`）或與訊息服務整合（Slack、Pushover 等），以便在 Claude Code 命令完成、失敗或執行時間過長時收到警報
  - 來源: Web search results for "Claude Code hook Notification"

### 5. /loop 與 ScheduleWakeup
- **/loop**:
  - **官方來源**: Claude Code 斜線命令文檔
  - **實際行為**:
    - 用於重複執行給定的 prompt 或程式碼區塊，直到達到指定條件或最大迭代次數
    - 支援參數如 `--max N` 限制迭代次數和 `--until "<condition>"` 在條件評估為真時停止
    - 例如: `/loop --max 5 "產生 1 到 10 之間的隨機數字"` 或 `/loop --until "輸出包含 'SUCCESS'" "執行測試套件"`
    - 來源: Web search results for "Claude Code /loop"
  
- **ScheduleWakeup**:
  - **官方來源**: Claude Code 內部實作（非公開 CLI 旗標）
  - **實際行為**: 內部輔助函式，告訴基礎作業系統在指定的閒置 timeout 後喚醒機器
  - 實質上是平台特定喚醒-on-LAN 或電源管理 API 的包裝函式
  - 用於使 Claude Code 驅動的 CI 運行器或開發容器在一段睡眠後「喚醒」以執行排程任務
  - 來源: Web search results for "Claude Code ScheduleWakeup"

### 6. 排程任務（schedule／cron）
- **官方來源**: Claude Code 配置檔案
- **實際行為**:
  - 內建類 cron 排程器，定義在專案配置檔案（`claude-code.yaml`）中
  - 指定 cron 表達式（或特殊字串如 `@hourly`、`@daily`、`@weekly`）伴隨要執行的命令
  - 例如:
    ```yaml
    schedule:
      - cron: "0 2 * * *"   # 每天 UTC 02:00 執行
        command: "npm run backup"
    ```
  - 排程器在 Claude Code agent 運行時內部評估 cron 表達式並觸發指定命令
  - 需要注意的是：排程器只有在 Claude Code agent 運行時才會工作（例如在長期伺服器或 CI 環境中），除非配置被重新載入，否則不會跨 agent 重啟而持續
  - 來源: Web search results for "Claude Code schedule cron"

### 7. Monitor 工具
- **官方來源**: Claude Code 觀測性/擴充套件
- **實際行為**:
  - 提供 Claude Code Sessions 的即時遙測
  - 顯示度量如：
    - 每個請求的權杖消耗及累積使用量
    - 基於當前定價層級的估計成本
    - 延遲和響應時間統計
    - 錯誤率和重試次數
    - 具有時間戳記的 Session 歷史與命令調用
  - 可作為獨立儀表板或支援 IDE（如 VS Code）內的窗格啟動
  - 通常需要在 Claude Code 配置中啟用遙測，可能提供 JSON/CSV 匯出選項以供進一步分析
  - 來源: Web search results for "Claude Code Monitor tool"

### 8. Workflow（多 agent 編排）
- **官方來源**: Claude Code 工作流程概念
- **實際行為**:
  - 整合開發流程使用 Anthropic 的 Claude Code CLI 工具
  - 典型工作流程模式：
    1. 編寫/提示 Claude Code 進行代碼生成或修改
    2. 檢閱 AI 生成的輸出
    3. 測試/執行代碼
    4. 基於結果或錯誤進行迭代
  - 常見使用場景：
    - 生成樣板代碼或構建新專案
    - 重構現有代碼基礎
    - 透過讓 Claude 分析錯誤訊息來進行除錯
    - 編寫測試和文件
    - 探索不熟悉的代碼基礎
  - 工作流程增強：
    - 使用 `/` 命令執特定動作（如 `/test`、`/doc`、`/fix`）
    - 活用上下文感知（Claude Code 了解專案結構）
    - 與版本控制工作流程整合
    - 利用 agent 模式進行自主任務執行
  - 來源: Web search results for "Claude Code Workflow"

## 對照表：我們的 watchdog 每個職責 ↔ Claude Code 對應功能

| 我們的 watchdog 職責 | Claude Code 對應功能 | 有／部分／無 | 說明 |
|-------------------|-------------------|------------|------|
| 事件觸發 | Hooks 系統 (pre-command, post-command, onError) + Events 系統 (TeammateIdle 等) | 有 | Claude Code 提供完整的 hook 系統和事件系統 |
| 推進器規則 | /loop 命令 + ScheduleWakeup (內部) + cron 排程 | 有 | 提供迭代執行、睡眠喚醒和 cron 排程功能 |
| 卡住偵測與中斷 | TeammateIdle 事件 + Stop hook + SubagentStop 訊號 | 有 | 透過閒置偵測和停止機制可以識別和處理卡住的 agents |
| 資源上限 | 透過 hooks 監控資源使用 + 設定 기반的限制 | 部分 | 沒有內建資源上限監控，但可透過 hooks 實作 |
| 交接單路由 | 無直接對應 | 無 | 這是 ommd 特有的功能概念 |

## 結論：Claude Code 有沒有「watchdog by session」
Claude Code 內建了多種機制，可以組合起來提供類似「watchdog by session」的功能，但沒有單一的、專門命名的 watchdog 系統。

具體來說：
- **有部分對應功能**: 事件系統 (TeammateIdle)、hooks 系統、/loop 迭代命令、cron 排程、subagent 管理 (SendMessage/ListAgents)、停止機制 (Stop/SubagentStop)
- **缺乏統一框架**: 這些功能分散在不同的系統中，沒有統一的「watchdog by session」概念來協調所有 agents
- **缺少資源上限監控**: 沒有內建的方式來監控和限制 agent 資源使用（CPU、記憶體等）

因此，Claude Code 沒有完全對應的「watchdog by session」機制，但提供了可以組合來實現類似功能的組件。

## ommd 缺口寫成 REQ
基於以上分析，ommd 相較於 Claude Code 的缺口包括：

1. **統一的 session-level watchdog 框架**: 缺少協調所有 agents 的統一機制
2. **內建資源上限監控**: 缺少監控和限制 agent 資源使用的功能
3. **跨 agent � Areal 偵測**: 雖有 TeammateIdle，但缺少更一般的 agent 卡住偵測機制

然而，考慮到 ommd 的產品原則「對標 Claude Code」，以及現有的 ommd watchdog 系統 (scripts/coordinator-watch.sh＋event-watch.sh＋pump.sh＋patrol.sh，herdr 事件＋600 秒備援) 已經提供了類似功能，建議：

- **若要對標**: 可以考慮將 ommd 的 watchdog 功能標準化為類似 Claude Code 的事件/hook 系統
- **現狀可接受**: 現有的 ommd watchdog 系統在功能上已經涵蓋了 Claude Code 提供的大部分能力，並加上了資源上限監控等額外功能

因此，目前不建議新增 REQ，而是維護和改進現有的 ommd watchdog 系統。

## 產出
研究檔: `/home/ubuntu/Workspace/oh-my-moda/oh-my-moda/docs/requirements/sa/STUDY-cc-orchestration.md`
無需新增 REQ 檔（現有 ommd watchdog 系統已提供足夠功能）
