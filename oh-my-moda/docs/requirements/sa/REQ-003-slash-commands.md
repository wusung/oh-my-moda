# REQ-003: Slash Commands Implementation

## 功能描述
實現原生斜線命令（slash commands）功能，使 oh-my-moda 能夠識別和處理以 `/` 開頭的命令，類似於 Claude Code 原生的 slash command 系統。

## 功能需求 (FR)

### FR-001: 基本斜線命令識別
- 系統必須識別以 `/` 開頭的輸入為斜線命令
- 斜線命令必須優先於一般 agent 處理流程被處理

### FR-002: 內建斜線命令
必須實作以下內建斜線命令：
- `/help` - 顯示可用命令說明
- `/exit`、`/quit` - 退出交互式會話
- `/clear` - 清空終端機畫面
- `/run <command>` - 執行 bash 命令
- `/config` - 顯示當前配置
- `/permission-mode [mode]` - 獲取或設置權限模式
- `/skill-doctor` - 顯示已載入技能的診斷資訊

### FR-003: 技能管理命令
必須實作技能管理相關的斜線命令：
- `/skill load <skill_name>` - 從配置的技能路徑載入技能
- `/skill list` - 列出所有已載入的技能
- `/skill remove <skill_name>` - 卸載技能
- `/skill help` - 顯示技能管理命令說明

### FR-004: 子代理管理命令
必須實作子代理管理相關的斜線命令：
- `/agent list` - 列出所有運行中的子代理
- `/agent create <agent_type> [isolation]` - 建立新子代理
- `/agent terminate <uuid>` - 終止子代理
- `/agent send <uuid> <message>` - 向子代理發送訊息
- `/agent types` - 列出可用的子代理類型
- `/agent help` - 顯示子代理管理命令說明

### FR-005: 技能載入機制
- 必須支援從配置路徑動態載入技能
- 必須支援技能的自動載入（根據配置）
- 必須防止重複載入同名技能
- 必須正確註冊技能提供的工具到 agent

### FR-006: 錯誤處理
- 對於未知的斜線命令，必須返回適當的錯誤訊息
- 對於錯誤的命令使用方式，必須返回使用說明
- 載入失敗的技能必須返回具體的錯誤資訊

## 非功能需求 (NFR)

### NFR-001: 效能
- 斜線命令的處理延遲必須小於 100ms（不包括命令執行時間）
- 技能載入必須在合理時間內完成（取決於技能大小）

### NFR-002: 可靠性
- 斜線命令處理必須不會導致 agent 崩潰
- 技能載入失敗必須不影響現有功能
- 記憶體使用必須不會因技能載入而洩漏

### NFR-003: 安全性
- 技能載入必須驗證工具類型的有效性
- 必須防止載入惡意或未授權的技能
- 命令執行必須遵守當前的權限模式設置

### NFR-004: 可維護性
- 程式碼必須遵守現有的 Rust 程式碼規範
- 必須提供完整的錯誤訊息以方便除錯
- 必須易於擴充新的斜線命令

## 可測試驗收條件

### AC-001: 基本命令功能
- 輸入 `/help` 時，必須顯示可用斜線命令列表
- 輸入 `/clear` 時，終端機畫面必須被清空
- 輸入 `/exit` 或 `/quit` 時，交互式會話必須結束

### AC-002: 技能管理功能
- 在未載入任何技能時，輸入 `/skill list` 必須顯示 "No skills loaded"
- 輸入 `/skill load example` 必須成功載入 example 技能
- 載入 example 技能後，輸入 `/skill list` 必須顯示 "Loaded skills: example"
- 輸入 `/skill remove example` 必須成功卸載 example 技能
- 卸載後輸入 `/skill list` 必須顯示 "No skills loaded"

### AC-003: 子代理管理功能
- 輸入 `/agent list` 時，必須顯示當前運行的子代理（如果有的話）
- 輸入 `/agent types` 時，必須顯示可用的子代理類型列表
- 輸入 `/agent help` 時，必須顯示子代理管理命令說明

### AC-004: 配置和權限功能
- 輸入 `/config` 時，必須顯示當前的完整配置
- 輸入 `/permission-mode` 時，必須顯示當前的權限模式
- 輸入 `/permission-mode auto` 時，必須顯示權限模式將被設置為 auto 的訊息

### AC-005: 執行命令功能
- 輸入 `/run echo "Hello World"` 時，必須執行命令並顯示結果
- 輸入 `/run ls -la` 時，必須列出當前目錄的內容

### AC-006: 診斷功能
- 輸入 `/skill-doctor` 時，必須顯示已載入技能的詳細資訊
- 在未載入技能時，必須顯示 "No skills loaded."
- 在載入技能後，必須顯示技能名稱、描述和提供的工具列表

### AC-007: 錯誤處理
- 輸入 `/unknowncommand` 時，必須返回 "Unknown command: /unknowncommand"
- 輸入 `/skill load` (缺少參數) 時，必須返回使用說明
- 輸入 `/skill load nonexistent` 時，必須返回技能未找到的錯誤
- 輸入 `/agent terminate invalid-uuid` 時，必須返回 UUID 格式錯誤

## 實作說明

此功能已在 `oh-my-moda-agent` crate 中的 `slash_commands.rs` 實作。主要組件包括：

1. `SkillManager` 結構體 - 負責技能生命週期管理和斜線命令處理
2. `SlashCommandHandler` 結構體 - CLI 介面的包裝器
3. `ToolFactory` 結構體 - 負責根據工具類型創建工具實例
4. 已更新 `oh-my-moda-skills` crate 以支援從目錄載入技能定義

斜線命令處理流程：
1. CLI 主循環檢測到以 `/` 開頭的輸入
2. 建立 `SlashCommandHandler` 並委託處理
3. `SlashCommandHandler` 調用 `SkillManager.handle_slash_command`
4. `SkillManager` 根據命令前綴路由到適當的處理函數
5. 各處理函數執行具體操作並返回結果
6. 結果被顯示給用戶

## 相關檔案
- `/home/ubuntu/Workspace/oh-my-moda/oh-my-moda/crates/oh-my-moda-agent/src/slash_commands.rs` - 主要實作
- `/home/ubuntu/Workspace/oh-my-moda/oh-my-moda/crates/oh-my-moda-skills/src/lib.rs` - 技能框架
- `/home/ubuntu/Workspace/oh-my-moda/oh-my-moda/crates/oh-my-moda-agent/src/agent.rs` - Agent 整合
- `/home/ubuntu/Workspace/oh-my-moda/oh-my-moda/crates/oh-my-moda-cli/src/main.rs` - CLI 整合