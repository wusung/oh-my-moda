# 功能說明
Claude Code 在多個互動式終端畫面中加入「輸入即過濾」（type-to-filter）搜尋框，讓長列表免於捲動尋找：`/skills`（2.1.121）、`/model`（清單超過 25 個模型時，2.1.334）、`/help` 的命令列表且搜尋欄改為單行（2.1.336）。本 REQ 規範 ommd 互動式終端中同類長列表的搜尋行為。

# Claude Code 行為（來源）
Claude Code changelog（https://code.claude.com/docs/en/changelog），Added 節，逐字原文：

> 2.1.121（2026-04-28）：Added a type-to-filter search box to
> `/skills`
> so you can find a skill in long lists without scrolling

> 2.1.334（2026-12-01）：Added a search box to
> `/model`
> when the list has more than 25 models, matching names and model IDs; press ↓ for
> s
> and number keys (anthropics/claude-code#99239) (anthropics/claude-code#107237)

> 2.1.336（2026-12-03）：Added search to the command lists in
> `/help`
> , and changed search fields to one line instead of a box

補充脈絡（不改寫來源語意）：
- 三處為同一互動模式在不同畫面的落地；來源對鍵位、比對語意（大小寫、子字串 vs 前綴、模糊比對）、高亮、無結果狀態的細節描述不一（`/model` 條目的鍵位描述在原文即不完整），細節列為開放問題，不自行發明。
- `/model` 條明示僅在「清單超過 25 個模型」時提供搜尋；此門檻是否推廣到其他清單未定義。
- 「changed search fields to one line instead of a box」為呈現層變更，列為同一模式的一部分但不另立 FR。

# 使用者故事
作為在長列表（大量 skills、模型、命令）中找特定項目終端機使用者，我希望直接輸入關鍵字即時過濾出候選列，而不是靠方向鍵逐頁捲動比對。

# 功能需求 (FR)
- FR-134-01：`/skills` 列表必須提供 type-to-filter 搜尋框：輸入關鍵字即時縮小顯示的 skill 列表，不需捲動尋找。
- FR-134-02：`/model` 列表在項目數超過 25 時必須顯示搜尋框；比對必須同時涵蓋模型顯示名稱與模型 ID。
- FR-134-03：`/help` 的命令列表必須提供搜尋；搜尋欄以單行輸入框呈現（非多行／方盒）。
- FR-134-04：搜尋比對至少支援大小寫不敏感的子字串比對（名稱與 ID 同時納入比對範圍，依各畫面既有欄位）。
- FR-134-05：無符合項目時必須顯示明確的空狀態（例如「無符合項目」），且不得 crash 或清空輸入框。
- FR-134-06：搜尋框獲焦時，原列舉的鍵盤導覽（上下移動、Enter 選取、Esc 退出）必須維持可用；清除搜尋文字後恢復完整列表。
- FR-134-07：搜尋為純本地過濾，不發出任何網路請求；列表資料來源與無搜尋時一致。

# 非功能需求
- NFR-134-01：每次按鍵後的過濾延遲須讓人感覺不到（目標 ≤ 16 ms 對數百筆資料）。
- NFR-134-02：過濾只縮小顯示集合，不改變底層資料、順序或選取語意；退出搜尋後選擇狀態正確還原。
- NFR-134-03：搜尋框呈現風格一致（單行輸入行＋占位提示），與全域 TUI 輸入樣式一致。

# 驗收條件（可測試）
- AC-134-01：fixture 含 50 個 skill；輸入 `review` → 列表即時縮為名稱含 `review`（不分大小寫）的項目；清空輸入 → 恢復 50 項。
- AC-134-02：fixture 提供 30 個模型；開 `/model` 見搜尋框；輸入模型 ID 片段與顯示名稱片段各過濾出正確子集；列表 ≤ 25 個模型時不顯示搜尋框（依來源門檻）。
- AC-134-03：`/help` 命令列表輸入 `comp` → 僅顯示名稱含 `comp` 的命令；搜尋欄為單行呈現（人工目視驗收）。
- AC-134-04：輸入無匹配關鍵字 → 顯示空狀態文字；不清空輸入框、不影響 Esc 行為。
- AC-134-05：搜尋狀態下按 Enter 選取高亮列，行為與無搜尋時一致；Esc 先清除／退出搜尋（逐層行為依既有按鍵語意）。
- AC-134-06：過濾期間無網路請求（以請求攔截 fixture 驗證）。

# 開放問題（待確認，不自行決定）
- `/model` 條文的「press ↓ for `s` and number keys」逐字語意：是指 `s` 鍵進入搜尋、或數字鍵直接選取第 N 項？需要以實際 2.1.334 行為或原始 changelog HTML 確認，不臆測寫入 FR。
- 比對演算法：子字串、前綴、模糊（fuzzy）或多關鍵字 AND？是否支援描述欄位？
- 門檻 25 是否為常數；`/skills` 與 `/help` 是否也有未明示的門檻？
- 高亮比對片段？候選排序規則（原序 vs 相關度）？
- 無結果狀態的文案與鍵盤後援（如「按 Esc 清除」）？
- 搜尋欄的占位字（placeholder）文案與 i18n？
- `/help`「command lists」範圍：built-in 命令、slash commands、skill 列表是否皆納入？

# 相依
- REQ-126-slash-command-arg-completion.md（slash 命令互動輸入的相鄰互動模式，鍵位語意應一致）
- REQ-003-slash-commands.md、REQ-007-skills.md（/skills 列表資料來源）
- REQ-029-model.md、REQ-013-model-selection.md（/model 列表資料來源）
- REQ-078-keybindings.md（鍵位語意的共用規範）

# 建議里程碑
M2 — 終端機互動體驗補強；與 /help、/model、/skills 各列表面同批實作。
