# 檔案檢查點與 /rewind（checkpointing）

# 功能說明
Claude Code 自動追蹤**檔案編輯工具**造成的檔案變更：每次使用者送出、開啟一個 turn 的 prompt 都會建立一個 checkpoint。使用者可在工作階段中執行 `/rewind`（別名 `/undo`）或（在輸入框空白時按兩次 `Esc`）開啟 rewind 選單，選擇還原點與動作，在「程式碼」與「對話」兩個維度上回退或摘要。ommd 目前沒有會話級的檢查點／還原機制：檔案一旦被 Write/Edit 覆寫即無法在會話中救回（REQ-074 的 `ommd checkpoint` 子命令與會話無關，`checkpoint` 設定沒有作用；PM 2026-12-31：本 REQ 不改兩者）。

【來源：https://code.claude.com/docs/en/checkpointing（2026-12-05 讀取）】

CC 行為要點：
1. **自動追蹤**：僅追蹤檔案編輯工具（Write/Edit 等）造成的變更；Bash 等 shell 指令本身不產生快照，但若某檔案已被編輯工具追蹤，其後由 shell 造成的變更會被後續 checkpoint 擷取。僅由 shell 改過的檔案不被追蹤。
2. **Checkpoint 建立時點**：每個使用者 prompt 觸發的 turn 開始時建立一個 checkpoint。每 session 保留最近 100 個 checkpoint；丟棄較舊者時一併刪除其獨佔的快照檔（每個檔案的第一個快照除外）。
3. **持久化**：checkpoint 隨會話 transcript 保存，`/resume` 後仍可 `/rewind`；快照檔由 session 資料 retention sweep 一併清除（預設約 30 天後，見 `cleanupPeriodDays`，對應 ommd REQ-176）。
4. **選單動作**（選取一個 checkpoint 後）：
   - **Restore code and conversation**：程式碼與對話都回到該點；
   - **Restore conversation**：僅回退對話，保留當前程式碼；
   - **Restore code**：僅回退檔案，保留對話；
   - **Summarize from here**：將該點之後的對話壓縮為摘要（釋放 context）；
   - **Summarize up to here**：將該點之前的對話壓縮為摘要，保留後續訊息；
   - **Never mind**：返回。
   兩個 Restore code 選項僅在該 checkpoint 有可還原的追蹤變更時出現。Restore conversation／Summarize from here 之後，該 prompt 原文會放回輸入框供編輯重送。兩種 Summarize 都在原位置插入「Summarized conversation」標記；摘要可加註引導（選單中輸入 context）。
5. **與 git 的關係**：檢查點是 session 級快速復原，**不取代版本控制**；不追 subagent（非 foreground fork）的編輯；不還原 symlink／hardlink 檔案（跳過並警告）；外部（他 session／編輯器）對已追蹤檔案的變更在 Restore code 時會被覆寫；turn 進行中才送出的訊息無自有 checkpoint（標「No code restore」）。
6. **`/clear` 後 rewind**：同一 process 內 `/clear` 後，rewind 選單頂端出現 `/resume <session-id> (previous session)` 項目，可切回清除前的 session；離開程式或 resume 其他 session 後消失。
7. **vim 模式**：vim NORMAL 模式按兩次 `Esc` 開啟 rewind；非 vim 模式下輸入框有文字時雙 `Esc` 為清空輸入（清掉的字進入輸入歷史，可 `Up` 取回）。

# 使用者故事
作為 ommd 使用者，我希望模型改壞檔案或對話走進死路時，可以用 `/rewind` 一鍵回到某個時間點（可選：程式碼、對話、或兩者），並可用摘要功能把冗長的對話中段壓縮掉以釋放 context，而不必靠手動 git 操作或開新 session。

# 功能需求 (FR)
- **FR-199-01（追蹤範圍）**：ommd 記錄所有經檔案編輯工具（Write/Edit，含 notebook 編輯，若 REQ-188 落地）寫入的檔案之「編輯前內容」快照；shell（Bash）寫入不納入基礎追蹤，但已被追蹤檔案之後的 shell 變更會被後續 turn 的 checkpoint 擷取。
- **FR-199-02（建立時點與數量）**：每個由使用者 prompt 開啟的 turn 開始時建立一個 checkpoint；同一 session 最多保留 100 個，超出時丟棄最舊者並刪除其獨佔快照。
- **FR-199-03（持久化）**：checkpoint 快照與 transcript 綁定存放（ommd：`~/.moda/sessions/<id>/` 下或 sidecar，實作定案於 OQ-1），`ommd --resume <id>` 後 `/rewind` 可用；快照隨 session retention（REQ-176 `cleanupPeriodDays`）一併清除。
- **FR-199-04（rewind 選單）**：互動模式提供 `/rewind`（別名 `/undo`）與雙 `Esc`（輸入框空白時）開啟選單，列出本 session 各 checkpoint（prompt 原文摘要）；動作：Restore code and conversation / Restore conversation / Restore code / Summarize from here / Summarize up to here / Never mind。
- **FR-199-05（還原語義）**：Restore code：把自該 checkpoint 起所有被追蹤檔案還原至快照內容；跳過 symlink/hardlink（警告並計數）；Restore conversation：截斷 transcript 至該點；Restore both：兩者；還原後輸入框預填該 prompt 原文。任何還原不觸碰未被追蹤的檔案。還原對話後立即寫入會話檔（PM 2026-12-31，核准與 CC 的差異：CC 在送出下一則訊息前離開，被還原的訊息會回來，使已還原的程式碼與對話不一致）。
- **FR-199-06（Summarize）**：「Summarize from here」／「Summarize up to here」以「對話壓縮」（對齊 ommd 現有 autocompact 實作路徑）壓縮指定區段，插入「Summarized conversation」標記；摘要請求可附使用者引導文字（選單中輸入）。
- **FR-199-07（`/clear` 互動）**：同一 process 內 `/clear` 後，rewind 選單頂端列出被 clear 的前一 session（`/resume <id>` 語意），選取即切回該 session；離開程式或 resume 其他 session 後該入口消失。
- **FR-199-08（subagent／背景任務）**：subagent（非 foreground fork）的編輯不納入 checkpoint 還原；文件須明示此限制（同 CC）。
- **FR-199-09（訊息分類）**：turn 進行中才送出的訊息無自有 checkpoint，選單標「No code restore」。
- **FR-199-10（文件）**：`--help`／usage 文件說明 `/rewind`、`/undo`、雙 `Esc`、100 個 checkpoint 上限、快照隨 session retention 清除、與 git 的分工。

# 非功能需求
- NFR-199-01：快照寫入不得顯著拖慢 turn 啟動（單檔快照為 copy-on-write 或增量；實作選型見 OQ-1）。
- NFR-199-02：快照內容含檔案原文，屬敏感資料——不得寫入遙測／log；權限比照 session 資料（0600/0700）。
- NFR-199-03：還原操作需原子或可復原（還原中斷不得留下半寫狀態；先寫暫存再 rename）。
- NFR-199-04：不新增網路依賴。

# 非目標（本 REQ 不做）
- 取代 git／提供跨 session 的版本歷史。
- 背景子行程檔案變更的追蹤（untracked）。
- 跨機器同步快照。
- vim 模式（若 ommd 無 vim 模式，FR-199-04 之 vim 條款不適用）。

# 驗收條件（可測試）
- AC-199-01：互動 session 中連續兩個編輯 turn 後，`/rewind` 開啟選單，可見兩個 checkpoint 條目（以 prompt 原文識別）。
- AC-199-02：對修改過的檔案選「Restore code」→ 檔案內容回到該 checkpoint 時的狀態；對話不變。
- AC-199-03：選「Restore conversation」→ 對話截斷至該點、檔案維持現狀。
- AC-199-04：選「Restore code and conversation」→ 兩者皆回滾。
- AC-199-05：選「Summarize from here」→ 上下文壓縮、出現 Summarized conversation 標記、後續請求的 context 含摘要而非原文。
- AC-199-06：`ommd --resume <id>` 後 `/rewind` 可用同一組 checkpoint。
- AC-199-07：100 個 checkpoint 上限——第 101 個 turn 後最舊 checkpoint 消失且其獨佔快照被刪（以目錄掃描驗證）。
- AC-199-08：session 被 REQ-176 retention 清除後，快照一併不存在。
- AC-199-09：symlink 檔案列入還原範圍時被跳過並印出警告（含路徑），其餘檔案正常還原。
- AC-199-10：shell 直接覆寫的、未被編輯工具追蹤的檔案，Restore code 後內容不變（不誤還原）。
- AC-199-11：turn 進行中送出的訊息在選單中標「No code restore」。
- AC-199-12：`/rewind` 出現在 `/help` 輸出中，`/undo` 可用。

# 開放問題
- **OQ-1【Lead】** 快照存放格式與位置（`~/.moda/sessions/<id>.checkpoints/` 目錄 vs SQLite blob；全量複製 vs copy-on-write reflink）；與 transcript 的一致性保證。
- **OQ-2【PM】** 100 個上限是否沿用 CC；ommd 是否調整（建議沿用）。
- **OQ-3【Lead】** Summarize 實作是否直接重用 autocompact 管線（settings 中既有 `autocompact` 設定）；若 ommd compaction 尚未穩定，Summarize 是否列為第二期。（SA 建議，2026-12-23：現行 autocompact 不產生摘要，不可重用；改用 REQ-310 的摘要請求，等 REQ-310 批次 1 合入後實作。）
- **OQ-4【PM】** 雙 `Esc` 開啟 rewind 與既有「雙 Ctrl+C 退出」／輸入清空快捷鍵的衝突協調（ommd 若無 Esc 綁定則直接採用 CC 語義）。
- **OQ-5【Lead】** Windows 上 symlink 判定（junction／目錄 symlink）與 size 上限（單檔快照上限？建議超過 N MB 拒絕快照並警告，避免大檔案爆量——CC 未文件化，ommd 自訂）。

# 相依
- REQ-176（`cleanupPeriodDays` retention sweep，快照清除繫於此）；REQ-021（`-p` 語義，headless 不適用 rewind）；REQ-183 之前已有的 Read/Edit/Write 工具（追蹤對象）；REQ-188（NotebookEdit，若落地則納入追蹤）；REQ-196/D-019 無關。

# 建議里程碑
M4（互動模式體驗；依賴 Edit/Write 工具穩定）。最終由 PM 裁決。

# 變更紀錄
- 2026-12-05：初版。來源：Claude Code checkpointing 文件（2026-12-05 讀取）；對照 ommd 現況：無 checkpoint、無 `/rewind`、無快照機制（grep `rewind|checkpoint` 於 `crates/` 無結果）。
