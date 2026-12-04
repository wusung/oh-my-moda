# 功能說明
Session recap 在使用者離開終端機一段時間後返回時，自動用一行摘要說明本會話進度；`/recap` 指令可隨時手動產生同樣的摘要。摘要僅在背景生成、只在互動模式顯示。

# Claude Code 行為（來源）
基於官方文件 interactive-mode（Session recap 章節）與 commands（`/recap`）（2026-12 擷取）：
- 自動 recap：最後一個回合完成後至少過了 3 分鐘、且終端機失去焦點時，在背景產生一行摘要；使用者回來時已備妥。僅當會話至少有 3 個回合時才顯示；不會連續顯示兩次。{: .doc}
- `/recap`：隨時手動產生一行摘要；僅在使用者主動要求時才執行；400 字元上限（自動與手動皆然）。{: .doc}
- 來源濾除：若訊息是從 Slack／Teams／專案 thread 轉發而來，或是由雲端排程任務送出的 prompt，`/recap` 只回一則 notice 而非 recap。{: .doc}
- 預設開啟：所有方案與 provider 預設啟用；可於 `/config` 關閉「Session recap」（僅影響自動 recap；`/recap` 手動指令不受影響——文件未明示，見開放問題）。非互動模式永不顯示自動 recap。{: .doc}

# 使用者故事
作為長時間跑 Claude Code 的使用者，我切去做別的事再回來時，想一眼看到「剛剛做到哪裡」，而不必翻 transcript。

# 功能需求 (FR)
- FR-092-01：系統必須在「最後回合完成 ≥3 分鐘且終端機失去焦點」時，於背景生成 ≤400 字元的單行會話摘要；不得阻塞 UI、不得在回合進行中觸發。
- FR-092-02：regain focus 時，若 recap 已備妥且會話 ≥3 回合，顯示該行；不得連續兩次顯示（never twice in a row）。
- FR-092-03：`/recap`：立即生成並顯示同格式摘要；400 字元硬上限；`/recap` 只在使用者主動要求時執行。
- FR-092-04：`/config` 必須提供「Session recap」開關；關閉後停用自動 recap；`/recap` 手動指令行為依文件未明示者，預設仍可用（見開放問題）。
- FR-092-05：`/recap` 在「訊息由 Slack/Teams/專案 thread 轉發」或「雲端排程任務送出的 prompt」情境下，必須只回 notice 而非摘要。
- FR-092-06：非互動（`-p`）模式永不顯示自動 recap。

# 非功能需求 (NFR)
- NFR-092-01：recap 生成為背景任務，不得增加可感知的輸入延遲；失敗時靜默降級（不顯示 recap，不報錯）。
- NFR-092-02：recap 內容不得包含逐字敏感資料外洩防護以外的額外遙測；僅本機生成（隨 session 所在 provider 計費）。

# 驗收條件（可測試）
- AC-092-01：回合結束後閒置 3 分鐘以上、終端機失焦後重新聚焦 → 顯示一行摘要（≤400 字元）；連續兩次回來不重複顯示。
- AC-092-02：會話少於 3 回合時不顯示自動 recap。
- AC-092-03：`/recap` 立即輸出摘要；超長時截斷至 400 字元。
- AC-092-04：`/config` 關閉 Session recap 後，閒置返回不再顯示；重新開啟後恢復。
- AC-092-05：非互動 `-p` 模式執行會話不出現 recap。

# 相依
- REQ-022-betas / REQ-011-config-layers（`/config` 開關持久化）。
- REQ-090-schedule-cloud-tasks（雲端排程任務的 prompt 來源識別）。

# 建議里程碑
M3 — 小型 UX 功能，依賴 focus 事件偵測與背景生成。

# 開放問題
- `/recap` 在「Session recap」關閉時是否仍可用？文件未明示。
- 自動 recap 的 3 分鐘/3 回合門檻是否可配置？
- recap 是否計入 `/usage` 計量？
