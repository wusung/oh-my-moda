# 功能說明
`/voice` 為 Claude Code 的語音聽寫（voice dictation）：以口語輸入提示詞，語音即時轉錄插入輸入框，可與鍵盤輸入混用。支援 hold（按住空白鍵錄音，預設）與 tap（輕敲開始/再敲送出）兩種模式，僅限 Claude.ai 帳號登入、本機有麥克風的環境。

# Claude Code 行為（來源）
基於官方文件 https://code.claude.com/docs/en/voice-dictation（2026-12 擷取）：
- 啟用：`/voice`（切換，保留目前 mode）、`/voice hold`、`/voice tap`、`/voice off`；啟用時執行麥克風檢查（macOS 觸發系統授權提示）；`/voice` 提示含目前 mode 與 dictation language，可用 `/config` 修改。{: .doc}
- 持久化：寫入 user settings `"voice": {"enabled": true, "mode": "tap"}`；`autoSubmit: true` 放在 `voice` 物件中，hold 放開時自動送出（≥3 詞才送出）。{: .doc}
- 資格條件：必須以 Claude.ai 帳號登入（`/login`）；使用 `ANTHROPIC_API_KEY`、`apiKeyHelper`、Bedrock、Agent Platform、Foundry 或自訂 provider 時不可用；不支援雲端 session、SSH session；WSL 需要 WSLg（WSL1 不可用）；無本機麥克風不可用。{: .doc}
- 隱私/成本：音訊串流至 Anthropic 伺服器轉錄（不在本地處理）；不消耗 Claude 訊息/token、不計入 `/usage`；組織政策可整體停用（`Voice mode is disabled by your organization's policy`）。首三次啟用顯示 `hold space to speak` 提示（不可自訂文字、有自訂 statusline 時不顯示）。{: .doc}
- Hold 模式（預設）：按住 `Space` 錄音、放開停止並定稿插入游標處；透過終端機 key-repeat 事件偵測按住（有短暫 warmup，顯示 `keep holding…`，啟用後顯示 `listening…`）；游標變成隨音量起伏的 bar（`prefersReducedMotion` 時關閉）；前 1–2 個重複字元會被自動刪除；單敲 `Space` 仍輸出空格；釋放後等待 Enter 送出（`autoSubmit: true` 時 ≥3 詞自動送出）。{: .doc}
- Tap 模式：輕敲 `Space` 開始、再敲停止；無 warmup；footer 顯示 `● REC · tap to send`；transcript ≥3 詞自動送出、<3 詞僅插入不送出；60 秒無辨識詞或總長 10 分鐘自動停止；停止時 footer 說明原因（`dictation stopped after 1m with no new words`／`at its 10m limit`／`lost the connection`／`lost the microphone`／`the prompt lost focus`／`the terminal detached`／`the prompt changed`）；resume：游標在文字尾再敲 `Space` 可繼續錄音並併入送出。{: .doc}
- 取消：`Esc` 或 `Ctrl+C` 捨棄本次錄音並還原提示符；不影響正在進行的 Claude 回應、不計入 `Ctrl+C` 兩連按退出。{: .doc}
- 語言：沿用 `language` 設定（BCP-47 或語言名稱）；支援約 20 種語言（含中/日/韓/印尼/捷/丹/荷/英/法/德/希/印/義/挪/波/葡/俄/西/瑞/土/烏）；未設時預設英文；`language` 不在清單內時 `/voice` 警告並退回英文（文字回應不受影響）；日/中/泰語沒有空格分詞，逐字計數，達標即自動送出。{: .doc}
- 辨識調優：針對程式碼詞彙（如 regex、OAuth、JSON、localhost）；自動將當前專案名稱與 git branch 作為 recognition hints。{: .doc}
- 重新綁定：`~/.claude/keybindings.json` 的 `Chat` context `voice:pushToTalk`（預設 `Space`）；建議 modifier 組合（如 `meta+k`，無 warmup）；綁定新鍵會取代預設而非並存；不可綁 `Caps Lock`（終端機不送出）。{: .doc}
- 可靠性：10 秒內 3 次失敗 → 暫停聽寫 10 秒（`Voice input is failing repeatedly`）；連線失敗重試政策（4xx 不重試、其他狀態重試一次）；Linux 原生模組載入失敗時退回 `arecord`（ALSA）或 `rec`（SoX），皆無則印出該 distro 的安裝指令。{: .doc}
- 平台：VS Code 擴充亦支援（同樣需要 Claude.ai 帳號，不含 Remote/SSH/Dev Containers/Codespaces）；transcript 面板隱藏時限縮更短（15 秒無詞/2 分鐘上限）。{: .doc}
- 背景會話：attached background session 的 agent view 中，在 dispatch 輸入框或 peek 面板按住 push-to-talk 鍵即可對背景會話聽寫。{: .doc}
- 語音在 shell mode（`!` 前綴）：插入 transcript、等待 Enter，不自動送出（v2.1.333+）。{: .doc}

# 使用者故事
作為開發者，我想在想清楚怎麼說時直接開口描述修改內容，AI 立即把話轉成文字插入輸入框，我檢查後按 Enter 送出——尤其適合中英夾雜的程式術語。

# 功能需求 (FR)
- FR-089-01：系統必須實作 `/voice`、`/voice hold|tap|off`；無參數切換 on/off 並保留目前 mode；狀態變更需顯示模式與目前 dictation language。
- FR-089-02：必須持久化 `"voice": {"enabled": bool, "mode": "hold"|"tap", "autoSubmit": bool?}` 至使用者 settings；`/voice` 與 settings 雙向一致。
- FR-089-03：資格檢查：非 Claude.ai 帳號（API key／Bedrock／Agent Platform／Foundry／apiKeyHelper）、無本機麥克風、雲端 session、SSH session、WSL 無 WSLg 時，`/voice` 必須明確報錯並說明原因與解法，不得靜默失敗。
- FR-089-04：Hold 模式：按住 `Space` 以 key-repeat 偵測開始錄音（含 warmup、`keep holding…` → `listening…` 狀態列示意與游標音量 bar）；放開定稿插入游標處；前置 warmup 期間誤入的 1–2 個空格必須自動刪除。
- FR-089-05：Tap 模式：輕敲開始／再敲停止；無 warmup；≥3 詞自動送出（日中泰語逐字計數）、<3 詞僅插入；60 秒無辨識詞或 10 分鐘上限自動停止，footer 顯示對應停止原因；可從文字尾端 resume 續錄。
- FR-089-06：`Esc`/`Ctrl+C` 可取消進行中錄音並還原提示符內容；不得觸發其他 Esc/Ctrl+C 語義。
- FR-089-07：錄音/轉錄經 Anthropic 服務處理（不得宣稱本地處理）；不得計入 `/usage` 額度；組織政策停用時顯示明確訊息。
- FR-089-08：語言：dictation 語言 = `language` 設定（BCP-47 或語言名稱）；預設英文；不支援的語言值於啟用時警告並退回英文；支援清單至少涵蓋官方 20 種語言。
- FR-089-09：`voice:pushToTalk`（Chat context，預設 `Space`）可經 `~/.claude/keybindings.json` 重綁；自訂鍵取代預設；按住偵測僅保證 key-repeat 終端機可用，modifier 組合免 warmup。
- FR-089-10：失敗處理：10 秒內 3 次失敗 → 暫停 10 秒；連線失敗分 4xx（不重試）與其他（重試一次）；Linux 原生音訊模組失敗時退回 ALSA/SoX，皆無則印出 distro 安裝指令；所有錯誤訊息需含可操作解法。
- FR-089-11：錄音中的音訊、transcript 插入點、編輯互動（混合打字）需於 transcript 完成後游標停在插入文字末端。
- FR-089-12：背景 agent view 中，dispatch 輸入框與 peek 面板的 push-to-talk 鍵必須可用；shell mode 下轉錄文字插入但不自動送出；transcript viewer／vim 非 INSERT 模式下 `Space` 不觸發錄音（提示使用者重綁 modifier 鍵）。

# 非功能需求 (NFR)
- NFR-089-01：轉錄延遲：說完到文字入框 < 1.5 秒（正常網路）；失敗不得讓已說內容靜默遺失（保留於 prompt 或明示原因）。
- NFR-089-02：未啟用 `/voice` 時不得初始化音訊子系統或請求麥克風權限。
- NFR-089-03：`autoSubmit` 僅在 transcript ≥3 詞時送出，避免誤觸把雜訊送出；shell mode 永不 auto-submit。
- NFR-089-04：語音功能不可用時，其餘 CLI 功能不受影響（lazy init、失敗隔離）。

# 驗收條件（可測試）
- AC-089-01：`/voice` 開啟後 footer 顯示 mode 與語言；`Ctrl+C` 不會誤退出；關閉後麥克風不再被存取。
- AC-089-02：hold 模式按住空白鍵說話放開，文字插入游標位置且前置 warmup 字元已被移除；混合打字後插入位置正確。
- AC-089-03：tap 模式說 ≥3 詞後再敲 `Space` → 自動送出；說 1–2 詞 → 僅插入不送出。
- AC-089-04：tap 模式 60 秒無辨識詞 → 自動停止且 footer 顯示對應原因；錄音中 `Esc` → 文字不留存、提示符還原。
- AC-089-05：`language: "french"` 時以法語辨識；設成未支援值（如 `klingon`）→ `/voice` 警告並退回英文。
- AC-089-06：`ANTHROPIC_API_KEY` 環境下執行 `/voice` → 明確錯誤訊息含「需要 Claude.ai 帳號」語意；`claude --help` 不受影響。
- AC-089-07：keybindings.json 設 `meta+k` 後按 `meta+k` 可錄音且無 warmup；`Space` 恢復輸入空格。
- AC-089-08：模擬 3 次連續轉錄失敗（mock）→ 第 3 次後顯示暫停 10 秒訊息，期間 `/voice` 不再嘗試連線。

# 相依
- REQ-078-keybindings（`voice:pushToTalk` 綁定）。
- REQ-006-config-layers（`voice`／`language` settings 層級）。
- REQ-084-agent-view（背景會話中聽寫）。
- REQ-013-model-selection（影響 provider 可用性判斷，但轉錄不依賴模型）。

# 建議里程碑
M3 — 需麥克風/音訊鏈路與 Anthropic 轉錄服務整合；先做 hold 模式 + en/zh，其餘語言與 tap 模式可並行。

# 開放問題
- oh-my-moda 非 Anthropic provider（如 Mistral）無 Claude.ai 轉錄服務時，`/voice` 是否完全停用、或串接其他 STT？需 lead/user 決策。
- 轉錄服務在中國大陸網路環境可達性？若不可用，是否提供離線 STT 選項？
- `autoSubmit` 的 3 詞門檻是否依語言調整（日文/中文逐字計數已改，但門檻是否一致）？
