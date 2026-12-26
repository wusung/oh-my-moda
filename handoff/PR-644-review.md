**Task ID:** PR-644-review
**From:** 推進器（review-start.sh，自動）
**To:** review（非常駐 tab）
**Background:** 任務 D-113 的 PR #644（swe 分支 `D-113-swe-20262235`）等 review（作者、審查者、合併者分開：你只審，合併由 platform 經腳本或使用者執行）。CI 的 build／test／lint 與 merge-guard 由腳本另外判定。你的判定決定是否合入 main：PASS → platform 以腳本用 merge commit 合併（碰資源類／策略面則改由使用者在 GitHub 合併）；FAIL → 退回該任務在原分支修正後重推。
**PR head：** 8ff4e18c7a111b92a852567623a3dc6009bc0139
**Scope:** 只審查、只讀。你只有 Read／Grep／Glob 與 Edit（權限只允許 Edit 本單；其他工具與寫入一律被拒、不會詢問）；唯一可寫的是本單最後的 Reply 區。審查資料都在 /home/ubuntu/Workspace/oh-my-moda/docs/coordination/.review/PR-644/。review tab 不需回報 AGENTS.md hash（非常駐工具角色）。

## 本批任務
| Task ID | 合併單（含驗收條件） | 任務完整 diff（依序讀完） | 新增／刪除行 |
|---|---|---|---|
| D-113 | /home/ubuntu/Workspace/oh-my-moda/handoff/D-113-merge-platform.md | /home/ubuntu/Workspace/oh-my-moda/docs/coordination/.review/PR-644/PR.part-00.diff /home/ubuntu/Workspace/oh-my-moda/docs/coordination/.review/PR-644/PR.part-01.diff /home/ubuntu/Workspace/oh-my-moda/docs/coordination/.review/PR-644/PR.part-02.diff | 2159／244 |

**Steps:**（每步用真的 tool 呼叫；不載入其他 skill）
1. Read /home/ubuntu/Workspace/oh-my-moda/docs/coordination/.review/PR-644/checks.md 與 /home/ubuntu/Workspace/oh-my-moda/docs/coordination/.review/PR-644/files.txt：記下自動檢查列出的項目與改了哪些檔。
2. Read 上表的 PR 紀錄（swe 寫的說明與驗收條件、REQ 編號）；有 REQ 編號就用 Grep（pattern `REQ-<編號>`，path /home/ubuntu/Workspace/oh-my-moda/oh-my-moda/docs/requirements/sa，files_with_matches）找到檔案後 Read 其功能描述與驗收條件。
3. Read 上表列出的 diff 檔，全部讀完（檔案長就用 offset 分段讀到結尾）。
4. 核對：改動是否符合驗收條件與 REQ；有無明顯正確性 bug（邏輯錯、panic／unwrap 於使用者輸入、錯誤被吞掉）、刪掉既有行為、與任務無關的改動、改 scripts／hooks、備份暫存檔、巢狀重複目錄、crates/ 外不會編譯的 .rs、憑證。有疑義但不確定是缺陷 → 分類寫「需求待釐清」。
5. 用 Edit 在本單最後一行（Reply 標題行，括號註明判定寫在此行之後）之後寫判定（old_string＝Read 本單取得的最後一行，逐字複製；全檔只有它是完整的標題行）。格式：「**Head：** <PR head 40 位>」下一行「**Review：** PASS」或「**Review：** FAIL」（全單各一行、不放在 ``` 區塊或 > 引用內）；FAIL 時每個有問題的任務一行「- <TaskID>｜實作缺陷｜<理由>」或「- <TaskID>｜需求待釐清｜<理由>」（沒問題的任務不列，摘要寫成一般段落、不用清單符號）。Head 照抄 `8ff4e18c7a111b92a852567623a3dc6009bc0139`（40 位，不可縮短）。要改判定就 Edit 原有的兩行，不要再加一組。
6. Read /home/ubuntu/Workspace/oh-my-moda/handoff/PR-644-review.md（offset 用最後 20 行）確認判定格式正確。完成後本輪結束：不 prompt 任何人；推進器讀到判定會自動處理並關本 tab。

## Reply（review 判定寫在此行之後）
**Head：** 8ff4e18c7a111b92a852567623a3dc6009bc0139
**Review：** PASS

摘要：讀完三份 diff，對照 REQ-292 FR-292-01～09 與 AC-292-01～17、19、20，未發現阻擋合入的缺陷。只讀碼，沒有編譯或執行測試；PR 說明載明此 head 未在本機編譯或測試，編譯與測試以 CI 為準。

金鑰取得：config crate 的金鑰解析函式改為 crate 內部可見，worktree 內帶模型金鑰的請求（messages、chat/completions、models、模型上限查詢、files 下載）都經 `Settings::model_access` 系列；`setup-token` 在讀取憑證前以 `endpoint_for_user_credential` 檢查。設定解析器後不再退回環境變數，拒絕以錯誤傳遞。

來源判定：逐層逐鍵記錄，`providers.moda.apiKey` 優先於 `model.api_key` 的順序與 `config_key` 一致；managed 覆蓋時來源同步更新。另查證 `model` 寫成陣列不能繞過來源記錄（serde 的 untagged struct variant 不接受陣列，該欄位會解析失敗並被移除）。

信任判定：只讀檔、不執行 git；巢狀 repo、偽造或符號連結的 `.git` 檔、家目錄與 `/`、含換行的路徑都有處理與測試。單次信任綁定啟動資料夾，環境變數在建立執行緒前移除；`ultrareview` 以目前目錄判定，旗標仍有效。

自動檢查項目：support.rs 第 12、13 行是測試用假金鑰，不是憑證；`scripts/module-baseline.json` 只調低兩項數值；`Cargo.toml` 新增 `url` 供主機解析使用，與任務相關。

不阻擋的小問題：`oh-my-moda-cli/src/remote_control.rs` 第 11 行的 `DEFAULT_MODEL_ENDPOINT` 匯入已無使用處，會產生編譯警告（CI 的 clippy 不阻擋 warning）；D-113 筆記分散在 `docs/notes/swe/` 與 `oh-my-moda/docs/notes/swe/` 兩處，可於後續整併。
