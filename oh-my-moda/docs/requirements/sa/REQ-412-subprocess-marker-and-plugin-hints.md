# REQ-412：子行程標記環境變數與外掛安裝提示（`<claude-code-hint />`）

## 功能描述

外部 CLI／SDK 偵測自己是否在 agent 內執行，並可在 stderr 印一行 `<claude-code-hint />` 建議安裝對應外掛。agent 端要：(1) 設定標記環境變數；(2) 在模型看到輸出前移除提示行；(3) 互動模式詢問一次是否安裝。

來源：<https://code.claude.com/docs/en/plugins/cli-hints>（2027-01-01 讀）。

## 現況（ommd）

`crates/` 沒有設定 `CLAUDECODE`／`CLAUDE_CODE_CHILD_SESSION`，也沒有處理 `claude-code-hint`（讀碼，`rg` 零命中）。提示行會原樣進模型；依這兩個變數判斷的工具在 ommd 內不會啟用對應行為。

## CC 行為

實測 2.1.358（`-p`，`docs/architecture/SA-412-hint/`）：

| 項目 | 結果 |
|---|---|
| Bash 子行程、hook 命令 | `CLAUDECODE=1`、`CLAUDE_CODE_CHILD_SESSION=1` |
| 整行的提示（stdout 或 stderr、有前置空白、`v`／`type` 不認得） | 從工具結果移除 |
| 行中內嵌的提示 | 保留 |

僅依文件、未實測：

- 屬性 `v="1"`、`type="plugin"`、`value="name@marketplace"`，三者必填；值可加雙引號或不加。
- 只在互動主會話詢問；`-p`、子代理、hook 輸出只移除不詢問。
- 詢問條件：外掛在本機的官方市集副本中、未安裝、未被政策阻擋；分析功能開啟；每會話一次、每外掛永遠一次、每台機器上限 100 個；本機且有人值守。
- 對話框 `Plugin recommendation`，顯示命令首字、外掛、市集、描述；選項 `Yes, install`（user scope）、`No`、`No, and don't show plugin installation hints again`；30 秒未答視為 No。
- PowerShell 工具同樣處理。

## 功能需求

- FR-412-01：Bash（含背景）、`!` 命令、技能內嵌命令、command hook、statusLine 命令的子行程設 `CLAUDECODE=1`、`CLAUDE_CODE_CHILD_SESSION=1`；stdio MCP 伺服器只設 `CLAUDECODE=1`。user settings、`--settings` 的 `env` 或啟動環境給 `0` 不覆蓋；MCP 伺服器設定自己的 `env` 優先（覆蓋 `CLAUDECODE`）。（PM 2027-01-01，照 CC 2.1.358）
- FR-412-02：Bash 工具結果中，去除前後空白後整行為 `<claude-code-hint … />` 的行一律移除，再交給模型、畫面與會話紀錄；行中內嵌者原樣。背景輸出同樣處理。
- FR-412-03：互動主會話中，提示為 `v=1`、`type=plugin`，且外掛存在於已加入的官方市集、未安裝、未被政策阻擋時，顯示一次安裝詢問；選項與 30 秒逾時照 CC。回答與「不再顯示」持久保存。
- FR-412-04：`-p`、子代理、hook 輸出只移除不詢問。
- FR-412-05：提示內容不得決定安裝來源以外的任何行為；外掛名稱與市集必須比對本機市集清單，不依提示下載。

## 驗收條件

- AC-412-01：Bash 執行 `echo $CLAUDECODE` → `1`；command hook 內同。
- AC-412-02：指令印出整行提示（stderr）與兩行一般文字 → 模型收到的結果只有一般文字；同一標籤放在行中 → 保留。
- AC-412-03：`v="9"` 的整行提示 → 移除且不詢問。
- AC-412-04：`-p` 下合格的提示 → 移除、不詢問、不安裝。
- AC-412-05：互動下合格的提示連續出現兩次 → 只詢問一次；選 No 後新會話不再詢問。

## 待決事項（pm）

| ID | 問題 | 預設做法 |
|---|---|---|
| OQ-1 | ommd 是否另設 `OMMD=1` 類自有標記 | 不設；照 CC 設兩個變數即可讓既有工具生效 |
| OQ-2 | 「官方市集」在 ommd 指哪些 | 沿用 CC 的官方市集名稱；ommd 尚無分析開關，不設該條件。**PM 2027-01-01：官方市集名稱為保留名（`claude-plugins-official`），只接受官方來源；其他來源以該名稱 `marketplace add` 須拒絕。「未被政策阻擋」以 SA-164 為準，SA-445 等 SA-164 合入，不做偏離版。** |
| OQ-3 | 是否分兩批 | 第 1 批 FR-412-01、02、04（小）；第 2 批詢問對話框，依賴外掛安裝流程 |

## PM 裁決（2027-01-01）

採用，OQ-1～3 均照預設。OQ-2 中不設「分析功能開啟」條件是對 CC 的偏離，理由：ommd 沒有分析開關。第 1 批＝SA-444（FR-412-01、02、04，AC-412-01、02、04），第 2 批＝SA-445（FR-412-03、05，AC-412-03、05）。`v` 或 `type` 不認得的整行提示在第 1 批就要移除。

## CC 2.1.358 補測：子行程範圍、覆寫、hook 回應（sa 2027-01-01，SA-444）

| 子行程 | `CLAUDECODE` | `CLAUDE_CODE_CHILD_SESSION` |
|---|---|---|
| Bash 工具、`!` 命令、技能內嵌 `` !`…` `` 命令、command hook（SessionStart、UserPromptSubmit、PreToolUse、Stop）、statusLine | `1` | `1` |
| stdio MCP 伺服器 | `1` | **未設** |
| git（CC 自行呼叫） | 未設（沿用繼承環境） | 未設（沿用繼承環境） |

技能附帶的腳本由模型經 Bash 執行時，即上表第一列。

覆寫：user settings `env`、`--settings` 的 `env`、啟動環境把兩個變數設為 `0`，上表前兩列**仍是** `1`（MCP 為 `CLAUDECODE=1`、CHILD 在本探針未量覆寫值）；git 看到 `0`。managed 未測。

提示行（互動外，`-p`）：

| 來源 | 整行提示是否移除 |
|---|---|
| hook 純文字 stdout、exit 2 的 stderr | 移除 |
| hook JSON 欄位 `additionalContext`、`updatedToolOutput`、`permissionDecisionReason`（command 與 http 相同） | **不移除**，原樣進模型 |

故 FR-412-04 的範圍照 CC 只及於 hook 原始輸出；JSON 欄位與 http 回應不處理。

對 FR-412-01 的影響：CC 另給 statusLine（兩個）與 stdio MCP（僅 `CLAUDECODE`），建議併入 SA-444 或下一批（pm）。

## CC 2.1.358 實測：stdio MCP 伺服器自己的 `env`（sa 2027-01-01，`docs/architecture/D-440/`）

伺服器設定的 `env` 把 `CLAUDECODE`、`CLAUDE_CODE_CHILD_SESSION` 設為 `other` → 伺服器看到 `other`（伺服器 `env` 優先）。未設定時為 `CLAUDECODE=1`、CHILD 未設。

## CC 2.1.358 實測：安裝詢問對話框（sa 2027-01-01，SA-445，`docs/architecture/SA-445/`）

互動 PTY、隔離 HOME 內的假官方市集副本、離線。

文字：
```
Plugin recommendation
The echo command suggests installing a plugin.
Plugin: alpha
Marketplace: claude-plugins-official
Description: DESC-alpha
Plugins can run code on your computer, with access to your files and shell.
Would you like to install it?
❯ 1. No
  2. Yes, install
  3. No, and don't show plugin installation hints again
enter to confirm · esc to cancel
```

| 項目 | 結果 |
|---|---|
| 預設游標 | `No` |
| 出現時機 | 命令結束後（執行中不出現） |
| Esc、30 秒逾時、選 `No` | 同樣記入 `.claude.json` 的 `claudeCodeHints.plugin`，之後不再問該外掛 |
| 顯示後未回答就結束 | 不記錄，新會話再問 |
| 第 3 項 | 另記 `claudeCodeHints.disabled: true`，任何外掛都不再問 |
| 同一輸出多個提示 | 取**最後一個** |
| 每會話一次 | 跨外掛；新會話可問另一個 |
| `!` 命令 | 觸發 |
| 背景 Bash 命令 | 完成後與下一回合都未出現（未測讀取背景輸出時） |
| 選 `Yes, install` | user scope 安裝，顯示 `Plugins: alpha@claude-plugins-official installed and active.`，同會話指令立即可用 |

