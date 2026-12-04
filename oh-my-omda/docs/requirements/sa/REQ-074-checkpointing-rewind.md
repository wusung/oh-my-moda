# 功能說明
Claude Code 會在工作過程中自動建立檢查點（checkpoint）：每當使用者送出一則提示詞（開始一個 turn），且 Claude 以檔案編輯工具修改了檔案，系統就快照該次變更前的檔案內容。使用者可在會話中以 `/rewind`（或 `/undo`）或空白輸入框按 `Esc` 兩次開啟 rewind 選單，將程式碼、對話，或兩者還原到任一先前的提示詞節點，亦可僅壓縮部分對話以釋放 context 空間。

# Claude Code 行為（來源）
基於官方文件 https://code.claude.com/docs/en/checkpointing （2026-12 擷取）：
- 每個以提示詞開始的 turn 建立新檢查點；每個會話最多保留最近 100 個檢查點，超出時丟棄最舊的快照檔（每個檔案的第一份快照除外）。{: .doc}
- 檢查點隨對話保存，`resume` 後仍可 `/rewind`。{: .doc}
- 會話檔案快照預設於會話最後保存後約 30 天（`cleanupPeriodDays`）被清理；還原時若快照已被刪除，還原會失敗並提示 `No files were restored`。{: .doc}
- 開啟方式：`/rewind`、`/undo`，或輸入框為空時按兩次 `Esc`（vim 模式下於 NORMAL mode 按兩次 Esc）；若輸入框有文字，雙 Esc 會清空文字而非開啟選單，清空的文字保留於輸入歷史可按 `Up` 取回。{: .doc}
- 選單列出本會話送出過的提示詞，選定後可選擇：
  - **Restore code and conversation**：程式碼與對話都還原到該點。
  - **Restore conversation**：對話還原到該訊息、保留當前程式碼。
  - **Restore code**：檔案變更還原，對話保留。（僅當該檢查點有可還原的檔案變更時出現）
  - **Summarize from here**：將此點之後的對話壓縮為摘要，釋放 context（類似定向 `/compact`）。
  - **Summarize up to here**：將此點之前的對話壓縮為摘要，保留之後訊息。
- 還原對話後，原提示詞會被放回輸入框供重新編輯重送；Summarize up to here 則清空輸入框。兩種摘要皆在對話中插入「Summarized conversation」標記。{: .doc}
- 摘要可加註聚焦指示（選取 Summarize 選項後輸入），引導摘要保留重點。{: .doc}
- 若先前執行過 `/clear`，rewind 選單頂端會出現 `/resume <session-id> (previous session)` 項目，可回到 `/clear` 前的會話（離開本程序或 resume 其他會話後消失）。{: .doc}
- 限制：Bash 命令造成的檔案變更不被追蹤（除非該檔案稍早已被 Claude 的編輯工具編輯過——此時 rewind 依該檔案系統層級的變更一併還原）；subagent 的編輯多數不進檢查點（前景 fork skill 例外）；外部變更可能被覆蓋；mid-turn 送出的訊息標記「No code restore」；symlink／hard link 會被跳過並警告（顯示 skipped N files）；檢查點不取代版本控制。{: .doc}

# 使用者故事
作為開發者，我希望在 agent 改壞檔案或走錯方向時，能一鍵把程式碼（甚至連對話）還原到先前的狀態，並能選擇只壓縮冗長的對話以釋放 context，而不必開新會話重來。

# 功能需求 (FR)
- FR-074-01：系統必須在每次以提示詞開始 turn 時建立檢查點，記錄被 Claude 檔案編輯工具修改的每個檔案的還原點。
- FR-074-02：系統必須提供 `/rewind`（別名 `/undo`）指令與空輸入框雙 Esc 觸發的 rewind 選單，列出本會話所有含檢查點的提示詞。
- FR-074-03：選單必須提供三種還原動作（Restore code and conversation、Restore conversation、Restore code）；code 類還原僅在所選檢查點有可追蹤變更時可用。
- FR-074-04：選單必須提供兩種摘要動作（Summarize from here、Summarize up to here），壓縮後以「Summarized conversation」標記插入對話，且可選填聚焦指示。
- FR-074-05：還原對話後，被還原提示詞的原文必須放入輸入框；summarize up to here 則清空輸入框。
- FR-074-06：系統必須為每個會話上限 100 個檢查點，超限時丟棄最舊者（保留每檔首份快照）；快照隨會話保存，resume 後仍可用。
- FR-074-07：`/clear` 之後的 rewind 選單必須提供回到 clear 前會話的入口（直到離開程序或 resume 其他會話）。
- FR-074-08：還原時若路徑為 symlink/hard link，必須跳過並顯示 skipped N files 警告，不得寫入該路徑。

# 非功能需求 (NFR)
- NFR-074-01：檢查點快照的寫入不得明顯拖慢檔案編輯工具（快照應為增量或寫入時複製，單次開銷 < 50ms（10MB 以下檔案））。
- NFR-074-02：快照儲存必須有容量上限（每會話 100 檢查點、每檔首份快照保留），並遵守 `cleanupPeriodDays`（預設約 30 天）清理，避免磁碟無限增長。
- NFR-074-03：還原操作必須原子化呈現：成功則全部應用，失敗必須報告哪些檔案未還原且不靜默部分成功。
- NFR-074-04：被還原覆蓋的外部變更必須有明確文件警告（不可逆），UI 須在執行前顯示將覆蓋的檔案清單。

# 驗收條件（可測試）
- AC-074-01：以編輯工具修改 a.txt 後執行 `/rewind` 選單可看到對應提示詞；選擇 Restore code 後 a.txt 內容回到修改前。
- AC-074-02：Restore conversation 後對話記錄截斷至所選點，a.txt 保持修改後內容。
- AC-074-03：Summarize from here 後對話出現「Summarized conversation」標記，context 用量下降，標記前的訊息不再完整出現於後續請求中。
- AC-074-04：Bash 建立的新檔案 `b.txt`（未經編輯工具）不受 rewind 影響；a.txt 被 Bash 修改但先前經編輯工具編輯過時，rewind 還原至檢查點狀態。
- AC-074-05：對 symlink 路徑的檔案執行 Restore code 時，symlink 目標不被寫入，輸出含 skipped 警告與數量。
- AC-074-06：建立 101 個檢查點後，最舊檢查點的快照已被回收（不再出現在選單或還原失敗訊息明確說明）。
- AC-074-07：輸入框有文字時按雙 Esc 清空輸入框而非開啟 rewind 選單；清空內容可用 ↑ 取回。
- AC-074-08：`/clear` 後開啟 rewind 選單，頂端出現 `/resume <session-id> (previous session)` 項目；選擇後回到 clear 前的對話。

# 相依
- REQ-010-session-resume（會話保存/resume 機制；快照隨會話保存）。
- REQ-001-builtin-tools（檔案編輯工具是檢查點的觸發源）。
- REQ-009-context-compaction（Summarize 與 compaction 共用摘要管線）。
- REQ-006-subagents（文件已定義 subagent 編輯通常不入檢查點，需與本 REQ 一致實作）。

# 建議里程碑
M2 — 直接影響使用者信任與實驗性工作流，應與 /compact、session resume 同步交付。

# 開放問題
- oh-my-moda 的檔案編輯是否全部經由內建編輯工具（決定檢查點覆蓋率），抑或需追蹤 Bash 寫入（如 `cat > file`）？文件方案為僅追蹤編輯工具。
- subagent（前景 fork）的編輯納入檢查點的實作複雜度是否接受？（官方僅保證前景 fork 編輯會被還原）
- 檢查點儲存位置（`~/.claude/` 下）與 30 天清理策略是否沿用，或改為專案內 `.moda/checkpoints/`？
- 是否需要非互動（`--print`）模式的 `rewind` 等價指令？
