# 功能描述
hooks 系統允許用戶在 Claude Code 執行週期的特定點註冊自定義腳本或命令，以實現自動化、擴充功能或整合外部系統。

# Claude Code 行為（含來源）
基於 `claude --help` 顯示的選項和官方文件，hooks 系統提供以下相關選項：
- --append-system-prompt: 在每次請求結尾追加自定義系統提示詞
- 其他 hooks 相關選項（根據官方文件）：預提示詞、後提示詞、工具執行前後釩、會話事件等等
【來源: claude --help】{: .claude-help}

# 使用者故事
作為一個希望將 Claude Code 整合到現有工作流程或自動化特定任務的開發者，我想要能夠註冊自定義腳本在特定事件觸發時自動執行。這樣我就可以在不修改 Claude Code 核心代碼的情況下，實現如自動程式碼格式化、自動執行測試、自動更新 issue 狀態或發送通知等功能。

# 功能需求 (FR)
FR-004-01: 系統必須提供機制來註冊和管理自定義 hooks
FR-004-02: 系統必須支援 --append-system-prompt 選項來追加自定義系統提示詞
FR-004-03: 系統必須在適當的點觸發註冊的 hooks（具體觸發點根據官方文件定義）
FR-004-04: 系統必須允許 hooks 訪問相關的上下文資訊（如當前會話狀態、工具參數等）
FR-004-05: 系統必須適當處理 hooks 執行錯誤而不影響主要工作流程
FR-004-06（2026-12-22 新增，D-112）: 每個 hook 可設選用欄位 `timeout`（秒），優先於預設值。逾時後終止該 hook 並捨棄其輸出，錯誤訊息顯示實際秒數；後續處理依該事件既有規則（PreToolUse 不阻擋工具，除非設 `onFailure: "block"`，見 REQ-145）。
  - 預設值依「事件＋類型」查表；事件專屬值優先於 command／HTTP／MCP tool 的預設：

    | 對象 | 預設 | ommd |
    |---|---|---|
    | command／HTTP／MCP tool hook | 600 秒 | D-112：`PreToolUse`、`Stop` 的 command hook；其他類型尚未支援 |
    | prompt hook | 30 秒 | 隨 SA-306（REQ-288） |
    | agent hook | 60 秒 | 尚未支援 |
    | 事件 `Interrupt` | 30 秒 | D-112 |
    | 事件 `UserPromptSubmit`、`PreModelSwitch`、`PostModelSwitch` | 30 秒 | 尚未支援 |
    | 事件 `MessageDisplay` | 10 秒 | 尚未支援 |
    | 事件 `SessionEnd` | 所有 hook 共用 1.5 秒；個別 `timeout` 可把總額提高到最多 60 秒 | 尚未支援 |

  - 來源：https://code.claude.com/docs/en/hooks 「Timeouts」與「SessionEnd」（2026-12-22 讀取）。事件專屬值與 prompt／agent 類型預設值並存時何者優先，官方未載明；日後支援該組合時再實測。

# 非功能需求
NFR-004-01: hooks 執行不應該顯著增加回應時間
NFR-004-02: 系統應該提供清晰的文檔說明可用的 hook 類型和觸發時機
NFR-004-03: hooks 執行應該在沙盒環境中進行以確保安全
NFR-004-04: 系統應該提供 hooks 的啟用/禁用機制

# 驗收條件（可測試）
AC-004-01: 註冊一個簡單的 append-system-prompt hook 後，執行 claude 應該會將自定義文字追加到系統提示詞
AC-004-02: 註冊一個在工具執行前觸發的 hook 後，使用相應工具應該會先觸發 hook 然後執行工具
AC-004-03: 當 hook 執行時拋出異常時，系統應該記錄錯誤但繼續主要工作流程
AC-004-04: 提供啟用/禁用 hooks 的機制應該正常運作
AC-004-05（2026-12-22 新增，D-112）: 依 backlog D-112 的驗收 (a)～(d)：未設 `timeout` 時 PreToolUse／Stop／Interrupt 為 600／600／30 秒；`timeout: 1` 對 `sleep 5` 的 hook 約 1 秒後終止且 PreToolUse 的工具照常執行；Interrupt 的 `timeout: 1` 同樣生效；既有設定不改也能載入。

# 相依
- 外掛程式腳本執行環境（必須能夠安全地執行自定義腳本）
- 事件系統（必須能夠在適當的點觸發註冊的 hooks）
- 上下文管理系統（必須能夠將相關資訊傳遞給 hooks）
- 安全沙盒（必須確保 hooks 執行不會對系統造成威脅）

# 建議里程碑
M2 - 這是一個擴充功能，建議在核心功能穩定後添加

# 開放問題
- 官方文件中描述的具體 hook 類型和觸發時機是什麼？
- 應該提供什麼樣的介面來註冊和管理 hooks？
- hooks 應該能夠訪問哪些類型的上下文資訊？
- 是否應該支援異步 hooks 執行？
- 應該如何處理 hooks 的依賴管理和版本控制？

# 變更紀錄
- 2026-12-22：新增 FR-004-06、AC-004-05（hook 逾時，D-112；PM 指示）。
