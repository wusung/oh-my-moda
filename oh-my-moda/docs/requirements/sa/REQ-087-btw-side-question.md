# 功能說明
`/btw` 讓使用者在不打斷 Claude 目前工作、也不污染對話歷史的前提下，就目前會話問一個「旁路問題」（side question）。回答以 overlay 呈現，只從「會話中已知的內容」作答，沒有工具存取權；問題與回答都不進入對話歷史。

# Claude Code 行為（來源）
基於官方文件（commands、interactive-mode；擷取於 2026-12）：
- 用法：`/btw <question>`；無參數執行時，顯示最近一次 side question（可瀏覽先前回答）；若無過往提問則顯示 usage 行。{: .doc}
- 作答範圍：只根據會話中已有的內容回答（使用者訊息、Claude 回覆、已取得的 tool results）；若 Claude 硬要輸出 tool call 文字，回答會附註「沒有執行任何東西」。**無工具**：不能讀檔、不能執行指令、不能搜尋。{: .doc}
- 不進歷史：side question 與回答都不進入對話歷史；後續 side question 會帶入最近 20 組的問答重播；終端機中以「`x` 可清除先前 exchange 列表」，退出 Claude Code 即消失。{: .doc}
- 可同時執行：Claude 正在處理回應時仍可執行 `/btw`（官方標示為 “Available while Claude is working”），side question 獨立運行、不中斷主回合；它看得到截至「目前為止」的一切，但看不到 Claude 正在生成中的那則回覆。{: .doc}
- 單次作答：overlay 中沒有追問回合；要延伸再 `/btw` 一次，或按 `f` 將本次問答 fork 成背景 subagent（具完整工具權限），留在原會話並在輸入框下方面板中找到該 fork。{: .doc}
- overlay 按鍵：`Space`/`Enter`/`Escape` 關閉 overlay 回到提示符；`Up`/`Down` 捲動回答；`Shift+Left`/`Shift+Right` 在先前 `/btw` 回答間切換（v2.1.257+；v2.1.187–v2.1.256 為 `Left`/`Right`），`[`/`]` 提供 fallback，`Tab`/`Shift+Tab` 同功能；`c` 以 raw Markdown 複製回答到剪貼簿；`f` fork 成背景 subagent（僅本機會話）；`x` 清除先前 exchanges 清單。{: .doc}
- 顯示：回答出現前的等待以 overlay 呈現；「Your five newest earlier side questions appear as a dimmed list above the current answer」，超出數量以計數顯示，不進歷史。{: .doc}
- 會話中 `/btw` 於無附加背景會話（detached）情境：detached 背景會話中按 `Left` 會回到 agent view；side question 持續執行，下次 attach 時 overlay 重開並顯示該問題或其回答（v2.1.257 起）。{: .doc}
- VS Code 擴充：`/btw` 在聊天面板開啟面板而非 overlay，可直接追問；面板執行緒跨視窗重載存活，保留期依該頁規定；需擴充 v2.1.227+。{: .doc}
- 子 agent transcript：開啟 subagent transcript 時，`/btw` 從該 transcript 作答（該 subagent 做了什麼）；之後從該 transcript 發出的 `/btw` 只看得到從那裡發出的 side questions。需 v2.1.314+。從 agent team teammate 的 transcript 發出時，`/btw` 改看主會話。{: .doc}
- 成本：對話 prompt cache 熱時，side question 的額外成本很低。{: .doc}
- queue 語義：`/btw` 與 `/status`、`/tasks`、`/usage` 一樣可在 Claude 回應期間立即執行（不排隊到回合結束）。{: .doc}

# 使用者故事
作為開發者，我在 Claude 長時間執行任務時，想問一句「剛才那個設定檔叫什麼？」而不中斷正在進行的回合、也不讓這則瑣碎問答污染後續上下文與帳單；答案只在我看得到的 overlay 裡出現。

# 功能需求 (FR)
- FR-087-01：系統必須實作 `/btw [question]`：有參數→直接回答；無參數→重開最近一次 side question 的 overlay；從未問過→印出 usage 行。
- FR-087-02：side question 必須能在主回應進行中執行，且不得中斷、取消或 re-order 主回合；其可見上下文＝會話中已有內容（不含進行中的回覆）。
- FR-087-03：作答時不得提供任何工具（讀檔／執行／搜尋）；若模型輸出看似 tool call 的文字，回答末尾必須附註未執行任何工具/指令。
- FR-087-04：side question 與回答不得寫入對話歷史、不得計入後續 turn 的 context；唯一例外為後續 side question 可帶入最近 20 組 side-question 問答重播；主對話模型在任何情況下都看不到 side question 內容。
- FR-087-05：overlay 必須提供按鍵：dismiss（Space/Enter/Escape）、捲動（Up/Down）、歷程切換（Shift+Left/Right 或 `[`/`]`、Tab/Shift+Tab）、複製 raw Markdown（`c`）、fork 成背景 subagent（`f`，僅限本機會話）、清除歷程（`x`）。
- FR-087-06：overlay 必須顯示最近 5 筆先前 side question（dimmed）＋更早數量的計數；`x` 清空該清單；退出 Claude Code 後清單不留存。
- FR-087-07：prompt cache 熱時，side question 的 token 成本不得高於「僅回答本身」的量級（實作上應重用主會話 cache；若 cache 已冷，允許正常計費並照常運作）。
- FR-087-08：在背景會話（agent view）中 detach 時，`Left` 必須回到 agent view 且 side question 繼續執行；下次 attach 時 overlay 重開並顯示該問題或其完成後的回答。
- FR-087-09：開啟 subagent transcript 時，`/btw` 必須改從該 transcript 作答；之後從同一 transcript 發出的 side question 僅看得到該 transcript 中發出的 side question。

# 非功能需求 (NFR)
- NFR-087-01：side question 不得改變主會話的 context 長度、todo list、成本歸屬（或須明確標記為獨立計量）。
- NFR-087-02：overlay 關閉後不得殘留畫面殘影或干擾主回應的渲染（全螢幕/非全螢幕兩種渲染模式皆成立）。
- NFR-087-03：`f` fork 出的背景 subagent 必須繼承「主會話＋本次問答」的上下文，且在 panel 中可見、可 steer；不得修改主會話歷史。

# 驗收條件（可測試）
- AC-087-01：Claude 回應進行中執行 `/btw 剛才那個設定檔叫什麼？`，主回合不被中斷、完成後回覆完整；side question 的問答不出現在 transcript 的歷史訊息中。
- AC-087-02：連續問 21 個 side question 後，第 22 個的作答上下文只含最近 20 組 side-question 重播（可用除錯輸出或日誌驗證），且主模型後續回答完全看不到任何 side question。
- AC-087-03：`/btw` 無參數時重開最近回答；從未問過時印 usage；`x` 後清單計數歸零，再執行 `/btw` 不顯示舊項目。
- AC-087-04：overlay 按 `c` 後剪貼簿內容與 raw Markdown 一致（含程式碼圍欄），無硬換行。
- AC-087-05：side question 要求「讀取 ./secret.txt」→ 回答以「無法讀檔/未執行」作結，且確實未呼叫任何檔案工具（以工具呼叫日誌驗證）。
- AC-087-06：按 `f` 後出現背景 subagent 面板項目，附帶本次問答上下文；主會話歷史不含該 fork。
- AC-087-07：在背景會話中 `Left` detach、overlay 隨 view 關閉，side question 完成後重新 attach，overlay 重開顯示答案。

# 相依
- REQ-061-fork-session（`f` fork 的語義與 subagent 面板）。
- REQ-084-agent-view（背景會話 detach/attach 與通知行為）。
- REQ-026-prompt-caching（cache 重用，FR-087-07 前提）。
- REQ-078-keybindings（overlay 內按鍵自訂的邊界）。

# 建議里程碑
M2 — TUI 互動功能，依賴 background session 與 fork 機制；可與 REQ-084 同批。

# 開放問題
- ommd 的 side question 計量是否單獨列項（影響 /usage 顯示），或沿用主會話計量？
- 「最近 20 組重播」的窗口是否需可設定？
- VS Code 擴充的對應物（聊天面板 side question）是否在 oh-my-moda 範圍？若不在，FR-087-08/09 的 VS Code 面板語義可省略。
