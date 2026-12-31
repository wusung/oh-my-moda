# 互動輸入層上下文建議與 Tab 接受（prompt suggestions）

# 功能說明
Claude Code 的 prompt suggestions：模型每次回應後，以同一模型發起背景請求，依對話歷史預測「下一個使用者輸入」，以灰字顯示於輸入區；使用者按 `Tab` 或 `→` 將建議放入輸入框（不自動送出），開始輸入即關閉建議。ommd 目前僅有靜態清單（REQ-046 v1），無上下文分析、無鍵盤接受機制。

【來源：https://code.claude.com/docs/en/interactive-mode.md（Prompt suggestions 節，2026-12-05 讀取）；https://code.claude.com/docs/en/cli-reference（`--prompt-suggestions` 列，2026-12-05 讀取）】

CC 行為要點：
1. 首次開啟 session 時顯示灰色範例命令（取自專案 git 歷史）；之後每輪回應後可產生下一個 prompt 建議。
2. 按 `Tab` 或 `Right arrow` 將建議放入輸入框，`Enter` 送出；開始打字即關閉。
3. 背景請求計入用量（重用 prompt cache，成本低）；不產生建議的情況：cache 冷、回應以錯誤結束、plan 模式、用量接近上限、agent team 隊友 session 等。
4. 關閉：`/config` 的 Prompt suggestions 開關、`promptSuggestionEnabled: false`（settings）、`CLAUDE_CODE_ENABLE_PROMPT_SUGGESTION=false`（env，優先於 settings）。
5. print 模式預設不產生；`-p --output-format stream-json --verbose --prompt-suggestions` 時每個可產生的回合後發出 `prompt_suggestion` 訊息。

【來源: 同上】

# 使用者故事
作為 ommd 使用者，我希望在連續對話中看到與當前上下文相關的下一步輸入建議，並按 Tab 直接採用，以減少打字量並保持工作流連續。

# 功能需求 (FR)
- **FR-198-01（上下文建議生成）**：互動模式每輪模型回應結束後，ommd 以同一模型發起一次背景請求，產生「下一個使用者輸入」建議（單一、一句）。背景請求失敗或逾時 → 靜默略過（不顯示、不報錯），不阻塞輸入。
- **FR-198-02（顯示）**：建議以 dim/灰色呈現於輸入提示處，不改動使用者既有輸入緩衝；終端不支援 dim 時降級為不顯示（不得破壞輸入列編輯）。
- **FR-198-03（接受）**：`Tab` 或 `→` 將建議文字填入輸入緩衝（不送出）；使用者按其他鍵開始輸入即關閉建議顯示；`Enter` 依現行邏輯送出當前緩衝（建議不自動送出）。
- **FR-198-04（關閉管道）**：設定鍵 `promptSuggestionEnabled`（ommd config，預設 true）可關閉；環境變數 `OMMD_ENABLE_PROMPT_SUGGESTION=false` 強制關閉且優先於設定（依 REQ-184 命名前綴）；`/config` TUI 切換（若 ommd TUI 有 /config，否則以 config 檔為準）。關閉時行為退回 REQ-046 v1 的靜態清單（見 OQ-2）。
- **FR-198-05（略過條件）**：以下情況不產生建議：(a) 上一輪回應以錯誤結束；(b) plan 模式中；（冷 cache／用量上限之成本保護為可選項，見 OQ-3）。
- **FR-198-06（print 模式）**：`-p` 預設不產生；`--prompt-suggestions -p --output-format stream-json --verbose` 時，每個可產生的回合後輸出一則 `prompt_suggestion` 訊息（欄位名對齊 CC：`type: "prompt_suggestion"` 與建議文字）；無建議時不輸出該訊息。**（PM 2026-12-31：本項由 D-356 PR-2 依 REQ-046 FR-046-04～07 實作與驗收；SA-198 只剩互動部分。事件放在 `result` 之後，用量不計入該 `result`；CC 行為未實測。）**
- **FR-198-07（取代靜態清單）**：上下文建議啟用時，不顯示 REQ-046 的靜態清單；關閉時退回靜態清單行為。

# 非功能需求
- NFR-198-01：背景請求不得阻塞輸入迴圈；輸入延遲不知覺（目標 <16ms 的輸入路徑不變）。
- NFR-198-02：建議內容不得包含敏感資訊；請求重用 prompt cache（若後端支援）。
- NFR-198-03：不改變 `-p` 既有輸出協定（僅在 `--prompt-suggestions`＋stream-json 下新增訊息型別）。
- NFR-198-04：建議請求計入 session 的用量統計與 transcript（可稽核），不得隱藏計費來源。

# 非目標（本 REQ 不做）
- 首次開啟 session 的「git 歷史灰字範例」（可另案；v1 不做）。
- 「You should know」類旁註 mod、CC agent teams 的建議抑制。
- 多條建議、建議排序、自訂建議來源。

# 驗收條件（可測試）
- AC-198-01：fake model script 驅動兩輪對話後，輸入區顯示與前文相關的建議文字（非 REQ-046 靜態清單內容）。
- AC-198-02：建議顯示中按 `Tab` → 輸入緩衝填入建議文字、未送出；`Enter` 後才送出。
- AC-198-03：建議顯示中直接打字元 → 建議消失、字元進入緩衝。
- AC-198-04：config `promptSuggestionEnabled=false` → 不顯示建議；改設 `OMMD_ENABLE_PROMPT_SUGGESTION=false` 且 config 為 true → 仍不顯示（env 優先）。
- AC-198-05：上一輪以錯誤結束 → 本輪無建議顯示。
- AC-198-06：`-p --output-format stream-json --verbose --prompt-suggestions "query"` → stdout 含 `prompt_suggestion` 訊息且文字為字串；未加 `--prompt-suggestions` → 無該訊息。
- AC-198-07：背景請求失敗（fake 端點 500）→ 無建議、無錯誤輸出、輸入迴圈正常。
- AC-198-08：REQ-046 旗標相容：`--prompt-suggestions false` 整體關閉（含本 REQ 功能），行為同 REQ-046 關閉語義。
- AC-198-09：關閉建議（總開關）後，互動模式退回 REQ-046 靜態清單（或依 OQ-2 裁決的行為）。

# 開放問題
- **OQ-1【PM】** 設定鍵名與 env 名定案（建議：config `promptSuggestionEnabled`＋env `OMMD_ENABLE_PROMPT_SUGGESTION`；CC 為 `CLAUDE_CODE_ENABLE_PROMPT_SUGGESTION`，ommd 依 REQ-184 前綴自訂）；是否接受。
- **OQ-2【Lead】** 關閉上下文建議後的退路：退回 REQ-046 靜態清單（建議）vs 完全不顯示。
- **OQ-3【PM】** 是否暴露「依用量上限抑制建議」的成本保護（CC 有此行為）；v1 建議不做，僅記錄。
- **OQ-4【Lead】** Tab 與現有補全（斜線命令補全）撞鍵時的優先序（建議：輸入緩衝空且建議顯示時，Tab 採用建議；否則原補全邏輯）。

# 相依
- REQ-046（v1 旗標與靜態清單）；REQ-184（`OMMD_*` 命名）；REQ-021（`-p` 語義、stream-json）；REQ-012（print 模式輸出協定）。與權限系統無關。

# 建議里程碑
M4 候選（PM 定；依互動輸入層改動量，實作者需評估 TUI 輸入路徑）。

# 變更紀錄
- 2026-12-05：初版。由 REQ-046 縮小範圍（PM 裁決 2026-12-05，commit 8920aa3）移出 FR-03／FR-04 與原 NFR-02 而成立；CC 行為依 interactive-mode.md（Prompt suggestions 節）與 cli-reference（`--prompt-suggestions`），2026-12-05 讀取。
