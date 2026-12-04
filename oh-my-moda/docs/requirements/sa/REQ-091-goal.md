# 功能說明
`/goal <條件>` 設定一個完成條件，之後每個回合結束時由一個小型快速模型（haiku 級）評估條件是否滿足；不滿足則自動開啟下一回合，直到條件達成、被判不可能、或發生需人工修復的錯誤。本質是「session 範圍的 prompt-based Stop hook」。

# Claude Code 行為（來源）
基於官方文件 https://code.claude.com/docs/en/goal（2026-12 擷取）：
- 設定：`/goal <condition>`（條件最長 4,000 字元）；同 session 同時只能有一個 goal，新設定取代舊的；設定後立即開始一個回合，條件本身即指令，不需另送 prompt；狀態列顯示 `◎ /goal active` 與已執行時長。{: .doc}
- 查詢：無參數 `/goal` 顯示條件、已執行時長、已評估回合數、目前 token 花費、評估器最近一則理由；若先前已達成，顯示達成條件與耗時/回合/token。{: .doc}
- 清除：`/goal clear`；別名 `stop|off|reset|none|cancel`；`/clear` 開新對話也會移除 goal。{: .doc}
- 恢復：session 結束時仍 active 的 goal，以 `--continue`/`--resume`/session picker 恢復時一併恢復（picker 需 v2.1.239+）；回合數與計時器歸零。{: .doc}
- 非互動：`-p` 模式可用；`-p "/goal <cond>"` 會跑到完成為止；配合 `--output-format stream-json --verbose` 逐則輸出；`Ctrl+C` 可中斷。{: .doc}
- 評估機制：每個回合結束，把「條件＋至今對話」送給設定的 small fast model，回傳三態 verdict＋一句理由：Not yet met（繼續，理由作為下回合指引）／Met（清除 goal、記錄 achieved）／Impossible（清除 goal、記錄 failed 及理由）。評估器不呼叫工具，只能依對話中已呈現的內容判斷——條件必須可由 Claude 自己的輸出證明（如「`npm test` exits 0」）。{: .doc}
- 卡死保護：連續多回合無 tool use → 停止迴圈、印警告、把控制權交還使用者（goal 保留，下一個 prompt 後恢復評估）。{: .doc}
- 錯誤處理：「需人工修復」類錯誤（認證失敗且憑證由 Claude Code 自行管理、磁碟滿導致無法續期登入、credit 用盡、auto-compact 無法解的 context overflow、模型不可用）→ goal 自動清除並印 `Goal cleared after an unrecoverable error … Run /goal again to continue`；其他錯誤 → goal 保留；v2.1.269+ 於互動 session 印出原因並自動重試（暫時性錯誤）或暫停（如 rate limit、usage limit、hook 終結回合）；自動重試上限 3 次後暫停；`CLAUDE_CODE_GOAL_CHECKIN_MINUTES=0` 可關閉重試與 check-in。{: .doc}
- 背景工作：回合結束時若 subagent/背景 shell 仍在跑，該回合跳過評估；待背景工作完成再評估；背景工作讓 goal 等待達 30 分鐘即觸發 check-in（列出運行中任務，要求 Claude 確認進度或修掉卡住的任務）；此後每次間隔加倍，最多 4 倍（預設 1 小 → 2 小時上限）；互動 session 中 check-in 可主動開回合送達，每個 goal 最多 3 次主動 check-in（v2.1.236+）；v2.1.246 前未設上限。{: .doc}
- 成本：評估 token 另計；評估模型＝`ANTHROPIC_DEFAULT_HAIKU_MODEL`（注意：此變數同時影響 haiku alias、session title 等所有 small-fast 用途）；評估器走 session 目前 provider。{: .doc}
- 需求：與 hooks 同樣的 workspace trust 規則；`disableAllHooks: true` 或 managed settings 的 `allowManagedHooksOnly` 時 `/goal` 不可用。{: .doc}
- 與 auto mode 互補：auto mode 免逐工具確認單一回合內的工具呼叫；`/goal` 免逐回合催促；兩者可並用。{: .doc}

# 使用者故事
作為開發者，我想設定一個可驗證的終點（「test/auth 全部通過且 lint 乾淨」）就讓 Claude 自己做到做完為止，不用每回合手動說繼續，且做完或卡住時系統明確告訴我。

# 功能需求 (FR)
- FR-091-01：系統必須實作 `/goal <condition>`：設定條件（≤4,000 字元）並立即開始第一回合；同時僅允許一個 active goal，新設定取代舊設定並提示。
- FR-091-02：每回合結束必須觸發評估（session 範圍 prompt-based Stop hook 語義）：向 small fast model 送出「條件＋對話」，取得 Not yet met / Met / Impossible 三態 verdict 與理由。
- FR-091-03：Met → 清除 goal 並於 transcript 記錄 achieved；Impossible → 清除並記錄 failed＋理由；兩者皆需印出結果訊息。
- FR-091-04：評估器不得呼叫任何工具；條件判斷僅依對話內容；UI/文件須引導使用者把條件寫成「Claude 輸出可證明」的形式（含驗證指令）。
- FR-091-05：`/goal` 無參數顯示：條件、已執行時長、已評估回合數、token 花費、評估器最近理由；若先前已達成，顯示達成記錄（耗時/回合/token）。
- FR-091-06：`/goal clear`（別名 stop/off/reset/none/cancel）清除 active goal；`/clear` 連帶清除；輸出確認訊息或「No goal set」。
- FR-091-07：背景工作（subagent/背景 shell）執行中時，該回合不評估；背景工作完成後於下一個無背景工作的回合評估；等待 ≥30 分鐘觸發 check-in（列出任務、要求確認或修復），之後間隔倍增（預設 30m→1h→2h→2h），互動 session 主動 check-in 上限 3 次（v2.1.236+）。
- FR-091-08：卡死保護：連續多回合無 tool use → 停止迴圈、印警告交還控制（goal 保留）。
- FR-091-09：錯誤分類：可修復錯誤（auth 失敗且 CLI 自管憑證、磁碟滿、credit 用盡、auto-compact 無效的 overflow、模型不可用）→ 清除 goal 並印 `Goal cleared after an unrecoverable error` 系列訊息；其他錯誤 → goal 保留，v2.1.269+ 印出原因，暫時性錯誤自動重試（上限 3 次），rate limit 類暫停（若處於等待 usage limit reset 狀態則恢復時續行）。
- FR-091-10：`CLAUDE_CODE_GOAL_CHECKIN_MINUTES=0` 必須同時停用 check-in 與自動重試；非零值調整首個 check-in 間隔，後續間隔等比放大。
- FR-091-11：`--resume`/`--continue`/picker 恢復 session 時必須還原未完成 goal（turn 計數與計時器歸零）；`-p` 模式可用且跑到完成為止。
- FR-091-12：transcript 中每則評估 verdict 需可檢視（Ctrl+O 顯示理由）；狀態列/狀態區顯示 `◎ /goal active` 與時長。
- FR-091-13：可用性閘：`disableAllHooks` 生效或 managed settings 設 `allowManagedHooksOnly` 時 `/goal` 不可用；workspace trust 未授予時不可用。
- FR-091-14：評估成本可計量；`ANTHROPIC_DEFAULT_HAIKU_MODEL` 可覆寫評估模型（文件需註明此變數也影響其他 small-fast 用途）。

# 非功能需求 (NFR)
- NFR-091-01：評估不得阻塞使用者輸入超過一次模型呼叫的延遲；評估 token 必須單獨計量並在 `/goal` 狀態中顯示。
- NFR-091-02：目標失敗/暫停時不得吞掉使用者未送出的草稿輸入。
- NFR-091-03：非互動 `-p` 模式下，goal 未達成且被使用者 Ctrl+C 中斷時，exit code 與已輸出內容必須可由腳本判讀。
- NFR-091-04：評估模型呼叫失敗本身不得誤判為 Impossible。

# 驗收條件（可測試）
- AC-091-01：`/goal all tests in test/auth pass` → 立即開始回合；條件達成後 transcript 出現 achieved 記錄、狀態列 goal 消失。
- AC-091-02：條件為不可能事（如「檔案不存在也要內容包含 X」）→ 評估器回 Impossible，goal 被清除並記錄 failed＋理由。
- AC-091-03：`/goal`（無參數）顯示條件、時長、回合數、token、最近理由；`/goal clear` 後再執行顯示 `No goal set`。
- AC-091-04：模擬 evaluator 連續回 Not-yet-met 且 Claude 無 tool use 多回合 → 系統停止迴圈並印警告，goal 仍 active。
- AC-091-05：背景 subagent 執行 >30 分鐘 → 收到 check-in（列出運行中任務）；主動 check-in 第 4 次不再觸發。
- AC-091-06：`--resume` 恢復含 active goal 的 session → goal 仍 active、計時歸零；達成後 transcript 記錄 achieved。
- AC-091-07：`disableAllHooks: true` → `/goal` 回報不可用且不送任何評估請求。
- AC-091-08：`CLAUDE_CODE_GOAL_CHECKIN_MINUTES=0` → 無 check-in、無自動重試（rate limit 錯誤直接暫停）。
- AC-091-09：auth 失敗（自管憑證情境）→ goal 自動清除且訊息含 `Goal cleared after an unrecoverable error`。

# 相依
- REQ-030-hooks（prompt-based Stop hook 機制；本功能即其 session 綁定封裝）。
- REQ-033-permission-modes（與 Manual/Auto 模式的互動）。
- REQ-038-resume（goal 隨 resume 還原）。
- REQ-004-hooks（trust 閘與 hooks 停用開關）。

# 建議里程碑
M2 — 與 hooks/Stop hook 同批；是 oh-my-moda 目前（本會話即為手動 /goal 範式）最高價值的自動化原語之一。

# 開放問題
- ommd 若使用非 Anthropic provider（Mistral），評估器模型如何指定（`ANTHROPIC_DEFAULT_HAIKU_MODEL` 語義在非 Anthropic provider 下如何映射）？
- goal 的「達成/失敗」記錄是否需要落盤到 `.ommd/goals.log` 以供報表？
- check-in 的提示模板是否開放自訂？
