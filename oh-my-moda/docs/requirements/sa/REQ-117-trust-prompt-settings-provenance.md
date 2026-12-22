> **狀態：已由 REQ-293 取代（PM 2026-12-22），勿實作。** SA-126 為 Superseded。CC 於 2026-12-18 的 changelog 移除啟動對話框的設定檔與 hooks 清單，CC 2.1.355 實測相符。以下內文只作紀錄。
>
> | 原 FR | 去向 |
> |---|---|
> | FR-117-01～03 | 取消 |
> | FR-117-04 | 併入日後的 `/cd` 需求（ommd 目前沒有 `/cd`） |
> | FR-117-05 | 由 REQ-293 FR-293-07 涵蓋（D-114） |
> | FR-117-06、FR-117-08 | 取消，只為該清單而設 |
> | FR-117-07 | 由 REQ-293 FR-293-02 與 C 節涵蓋（D-114） |

# 功能描述
資料夾信任（folder trust）提示在啟動與 `/cd` 切換目錄時，必須明列將被載入的專案設定檔，並在啟動時標示其中哪些檔案會執行命令（例如宣告 hooks 的檔案）；信任對話框另須警告指出此資料夾的 hooks 宣告於何處。使用者拒絕信任後，提示必須說明 Claude Code 為何結束。

# Claude Code 行為（含來源）
- Claude Code 2.1.329（2026-11-19）changelog（Added 節），原文：
  - "Added a trust dialog warning that says where a folder's hooks are declared"
- Claude Code 2.1.330（2026-11-20）changelog（Improved 節），原文：
  - "Improved the folder trust prompt, at launch and in `/cd`, to name the project settings files Claude Code will load; at launch it also marks files that run commands"
  - "Improved the folder trust prompt to say why Claude Code exited"
- 來源：`https://code.claude.com/docs/en/changelog`（2026-12-05 取得）。
- 相關既有需求：REQ-011-config-layers（設定層級與載入順序）、REQ-004-hooks 與 REQ-030-hooks（hooks 系統與 trust 閘）、REQ-091-goal（trust 未授予時 `/goal` 不可用，說明 trust 為 hooks 類功能的前置閘）。
- VS Code 專用項（decline 後訊息框上方顯示 "Review trust" 連結以重新開啟信任提示）不在本 REQ 範圍，oh-my-moda 為終端 TUI。

# 使用者故事
作為在一個不熟悉的 repo 中啟動 Claude Code 的使用者，我希望在按下「信任此資料夾」之前，就能看見這個資料夾會載入哪些專案設定檔、其中哪些會執行命令、hooks 宣告在哪個檔案，從而判斷是否信任；若我拒絕，我希望知道為什麼程式結束。

# 功能需求 (FR)
- FR-117-01：啟動時的 folder trust 提示必須列出本次將要載入的專案層級設定檔（例如 `.claude/settings.json`、`.claude/settings.local.json`，實際清單依實作支援的檔名）。
- FR-117-02：啟動時的提示必須標示上述檔案中哪些會執行命令（例如含 hooks、statusLine command、或其他可執行 shell 的設定），使使用者無需自行翻閱檔案。
- FR-117-03：信任對話框必須顯示一則警告，指出此資料夾的 hooks 宣告於哪個檔案（可為絕對路徑或相對於專案根的路徑）。
- FR-117-04：`/cd` 切換到未信任目錄時，同樣適用 FR-117-01/02 的列名行為（changelog：at launch and in `/cd`）。
- FR-117-05：使用者拒絕信任而導致程式結束時，提示訊息必須說明結束原因（拒絕信任），而非無聲退出或僅顯示一般錯誤。
- FR-117-06：標示與警告不得洩漏設定檔內容（不印出 hook 命令全文、不印出環境變數值）；僅顯示檔案名稱、路徑與「會執行命令」之事實及 hooks 宣告位置。
- FR-117-07：信任狀態未授予前，上述檔案中宣告的任何 hook 不得執行；列名與警告的顯示不得觸發其中任何命令。
- FR-117-08：列出的檔案集合必須與實際將載入的集合一致（不得漏列會被載入的檔案，也不得列出實際不會載入的檔案）。

# 非功能需求
- NFR-117-01：列名與標示在本機完成，不得發起網路請求。
- NFR-117-02：提示渲染不得顯著延遲啟動（< 100 ms 額外開銷，不含讀檔）。
- NFR-117-03：檔案路徑顯示使用與執行平台一致的格式；路徑含特殊字元時原樣顯示，不做 shell 跳脫。
- NFR-117-04：當專案設定檔無法解析（JSON 語法錯誤）時，提示仍須列出該檔案並標示「無法解析」，不得因此略過列名或中止啟動流程。

# 驗收條件（可測試）
- AC-117-01：在含 `.claude/settings.json`（含 hooks）的未信任資料夾啟動，提示中列出該檔案，並標示其會執行命令；hooks 宣告位置警告可見。
- AC-117-02：在僅含 `.claude/settings.local.json` 且其無 hooks 的資料夾啟動，提示列出該檔案且不標示為「會執行命令」。
- AC-117-03：啟動後拒絕信任，程式結束且訊息說明因拒絕信任而結束；該資料夾的任何 hook 未被執行（以 sentinel 檔案驗證）。
- AC-117-04：`/cd` 進入另一未信任資料夾時，提示同樣列出該資料夾的專案設定檔。
- AC-117-05：`settings.json` 含 JSON 語法錯誤時，提示仍列出該檔案並標示無法解析；啟動流程不崩潰。
- AC-117-06：提示輸出中不出現任何環境變數值或 hook 命令全文（以 grep 驗證哨兵字串不存在）。

# 相依
- REQ-004-hooks（hooks 系統與 trust 閘）
- REQ-030-hooks（hooks 與系統提示詞自訂）
- REQ-011-config-layers（設定層級與載入順序；決定「將被載入的專案設定檔」集合）

# 建議里程碑
M2 — 安全相關的信任流程強化；隨 hooks／settings 系統一併交付。

# 開放問題
- changelog 未定義「project settings files」的完整清單；是否包含 `.mcp.json`、`.claude/settings.json`、`.claude/settings.local.json`、managed settings 路徑，需對照實作或官方文件確認。
- 「標示會執行命令」的判定範圍（僅 hooks？含 statusLine command、`awsCredentialExport` 類 helper、MCP server 啟動命令？）未述明。
- hooks 宣告位置警告在多檔案宣告 hooks 時的呈現格式未述明（逐檔列出或彙總）。
- 非互動模式（`-p`）在未授予信任時的行為（直接失敗 vs. 沿用既有信任狀態）未述明。
- `/cd` 的列名行為是否同時標示「會執行命令」（changelog 僅說 "name the project settings files"，「at launch it also marks files that run commands」的 "at launch" 限定是否排除 `/cd`，需確認）。
