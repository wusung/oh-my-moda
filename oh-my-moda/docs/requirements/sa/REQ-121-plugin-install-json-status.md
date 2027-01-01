# 功能描述
`plugin install --json` 的 JSON 結果新增兩個機器可讀欄位：`commandPrinted`（外掛的 install 命令是否向 stderr 輸出內容）與 `commandFailed`（該命令是否以錯誤退出、被 kill 或逾時）。供 CI／腳本可靠判斷安裝過程，而不必解析 stderr 文字。

# Claude Code 行為（含來源）
- Claude Code 2.1.330（2026-11-20）changelog（Added 節），原文：
  - "Added `commandPrinted` to `claude plugin install --json` results, true when the plugin's install command wrote to stderr, and `commandFailed` when it exited with an error, was killed or timed out"
- 來源：`https://code.claude.com/docs/en/changelog`（2026-12-05 取得）。
- "install command" 指外掛宣告的安裝命令（例如取得依賴或建置步驟）；其宣告位置與格式由外掛 manifest 定義，本 REQ 不新增宣告機制。
- 相關既有需求：REQ-063-plugin-command（`plugin` 子命令族，含 `install`）。

# 使用者故事
作為在 CI 中安裝 Claude Code 外掛的維運人員，我希望 `--json` 輸出直接告訴我外掛的 install 命令是否失敗、是否有輸出到 stderr，以便機器判斷要不要中止流程、要不要顯示警告，而不必解析人類可讀的 stderr。

# 功能需求 (FR)

**PM 修訂（2027-01-01，D-418；取代下列衝突條文）：**
- Claude Code 的「install 命令」是 marketplace 項目的 `source: "command"`，執行前要使用者同意；技能 frontmatter 沒有 `install` 欄位。原條文理解有誤。
- ommd **不得執行**外掛 `SKILL.md` 宣告的 `install` 命令（安裝與更新皆同）。有該欄位時 stderr 印一行「不會執行外掛宣告的 install 命令：…」（命令文字跳脫控制字元），安裝照常完成、結束碼不變。
- `--json` 的 `commandPrinted`、`commandFailed` 保留，固定 `false`。AC-121-01、03、04 移至日後支援 marketplace `command` 來源的需求。
- 驗收：依 `docs/architecture/PLUGIN-INSTALL-COMMAND/report.md` 第 1、5 節，命令為建立標記檔；斷言標記檔不存在、stderr 有提示、結束碼 0；更新例由無命令版升到有命令版。

- FR-121-01：`ommd plugin install <plugin>[@marketplace] --json` 的輸出 JSON 必須包含 `commandPrinted` 與 `commandFailed` 兩個布林欄位。
- FR-121-02：`commandPrinted` 為 `true`，若且唯若外掛的 install 命令在本次安裝期間向 stderr 寫入了至少一個位元組。
- FR-121-03：`commandFailed` 為 `true`，若且唯若外掛的 install 命令：以非零退出碼結束，或被訊號終止（含 timeout 逾時後的 kill）。
- FR-121-04：外掛無 install 命令時，兩欄位皆為 `false`。
- FR-121-05：兩欄位恆存在於 `--json` 輸出（不因外掛類型而缺省），且型別為 JSON boolean。
- FR-121-06：`commandFailed=true` 時，`--json` 輸出仍須為合法 JSON 且 exit code 語義與既有錯誤處理一致（是否改變 exit code 見開放問題）；不得因欄位新增而破壞既有 `--json` 消費者的解析。

# 非功能需求
- NFR-121-01：欄位計算不得改變 install 命令本身的執行方式與逾時行為。
- NFR-121-02：`--json` 輸出除新增欄位外不得刪除或更名既有欄位。
- NFR-121-03：`commandPrinted` 僅偵測 stderr 位元組，不緩存或轉寫 stderr 內容（避免記憶體與機敏外洩風險）。

# 驗收條件（可測試）
- AC-121-01：安裝一個 install 命令會向 stderr 寫入內容的測試外掛，`commandPrinted == true`。
- AC-121-02：安裝一個 install 命令向 stderr 無輸出的測試外掛，`commandPrinted == false`。
- AC-121-03：install 命令 `exit 1` → `commandFailed == true`；正常結束 → `false`。
- AC-121-04：install 命令 sleep 超過逾時上限被終止 → `commandFailed == true`。
- AC-121-05：無 install 命令的外掛安裝成功 → 兩欄位皆 `false`，且不報錯。
- AC-121-06：以 jq 解析 `--json` 輸出取兩欄位，型別為 boolean。

# 相依
- REQ-063-plugin-command（`plugin install` 本體與 `--json` 輸出慣例）

# 建議里程碑
M2 — 外掛子命令的機器可讀介面強化；改動面小。

# 開放問題
- changelog 未說明 `commandFailed=true` 時整體 exit code 是否非零、外掛是否仍被標記為已安裝（半完成狀態）；實作前需對照官方文件或實測確認。
- install 命令的宣告位置與格式（manifest 欄位名）未述明。
- 逾時值由誰決定（外掛宣告／CLI 預設／可設定旗標）未述明。
- `commandPrinted` 是否涵蓋 install 命令的子行程 stderr，或僅直接子行程，未述明。
