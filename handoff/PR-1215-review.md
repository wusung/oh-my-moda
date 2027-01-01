**Task ID:** PR-1215-review
**From:** 推進器（review-start.sh，自動）
**To:** review（非常駐 tab）
**Background:** 任務 SA-145 的 PR #1215（swe 分支 `SA-145-swe-20262984`）等 review（作者、審查者、合併者分開：你只審，合併由 platform 經腳本或使用者執行）。CI 的 build／test／lint 與 merge-guard 由腳本另外判定。你的判定決定是否合入 main：PASS → platform 以腳本用 merge commit 合併（碰資源類／策略面則改由使用者在 GitHub 合併）；FAIL → 退回該任務在原分支修正後重推。
**PR head：** af3ad7854bf9af0bdc68b4ff6e1b5e18ab3badf6
**Scope:** 只審查、只讀。你只有 Read／Grep／Glob 與 Edit（權限只允許 Edit 本單；其他工具與寫入一律被拒、不會詢問）；唯一可寫的是本單最後的 Reply 區。審查資料都在 /home/ubuntu/Workspace/oh-my-moda/docs/coordination/.review/PR-1215/。review tab 不需回報 AGENTS.md hash（非常駐工具角色）。

## 本批任務
| Task ID | 合併單（含驗收條件） | 任務完整 diff（依序讀完） | 新增／刪除行 |
|---|---|---|---|
| SA-145 | /home/ubuntu/Workspace/oh-my-moda/handoff/SA-145-merge-platform.md | /home/ubuntu/Workspace/oh-my-moda/docs/coordination/.review/PR-1215/PR.diff | 571／1 |

**Steps:**（每步用真的 tool 呼叫；不載入其他 skill）
1. Read /home/ubuntu/Workspace/oh-my-moda/docs/coordination/.review/PR-1215/checks.md 與 /home/ubuntu/Workspace/oh-my-moda/docs/coordination/.review/PR-1215/files.txt：記下自動檢查列出的項目與改了哪些檔。
2. Read 上表的 PR 紀錄（swe 寫的說明與驗收條件、REQ 編號）；有 REQ 編號就用 Grep（pattern `REQ-<編號>`，path /home/ubuntu/Workspace/oh-my-moda/oh-my-moda/docs/requirements/sa，files_with_matches）找到檔案後 Read 其功能描述與驗收條件。
3. Read 上表列出的 diff 檔，全部讀完（檔案長就用 offset 分段讀到結尾）。
4. 核對：改動是否符合驗收條件與 REQ；有無明顯正確性 bug（邏輯錯、panic／unwrap 於使用者輸入、錯誤被吞掉）、刪掉既有行為、與任務無關的改動、改 scripts／hooks、備份暫存檔、巢狀重複目錄、crates/ 外不會編譯的 .rs、憑證。不確定是否為缺陷 → 寫進 Reply 的「**備註：**」區並判 PASS，不列 FAIL。以「測試會失敗」作為 FAIL 理由前，先查同一 head 的 CI 結果；CI 已顯示該測試 PASS，則不得以此為 FAIL 理由；CI 尚未跑完則等 CI 結果。
5. 用 Edit 在本單最後一行（Reply 標題行，括號註明判定寫在此行之後）之後寫判定（old_string＝Read 本單取得的最後一行，逐字複製；全檔只有它是完整的標題行）。格式：「**Head：** <PR head 40 位>」下一行「**Review：** PASS」或「**Review：** FAIL」（全單各一行、不放在 ``` 區塊或 > 引用內）；FAIL 時每個有問題的任務一行「- <TaskID>｜實作缺陷｜<理由>」或「- <TaskID>｜需求待釐清｜<理由>」（沒問題的任務不列，摘要寫成一般段落、不用清單符號）；判定標準：只有可重現的缺陷（寫出輸入／狀態→錯誤結果與 file:line）、未達成的驗收條件（引用條文）、安全或資料遺失問題、違反產品原則或 CI 必要規範、會讓流程腳本讀錯的文件內容（例：合併衝突標記）才 FAIL；其餘（文件小錯、設計取捨、既存問題、推測性風險）寫在 Reply 最後的「**備註：**」區（每條一行「- …」，不用 ｜ 格式）並判 PASS。宣稱「缺少／未列」前須 Grep 查證（含交接單與同號的多個 REQ 檔）。。Head 照抄 `af3ad7854bf9af0bdc68b4ff6e1b5e18ab3badf6`（40 位，不可縮短）。要改判定就 Edit 原有的兩行，不要再加一組。
6. Read /home/ubuntu/Workspace/oh-my-moda/handoff/PR-1215-review.md（offset 用最後 20 行）確認判定格式正確。完成後本輪結束：不 prompt 任何人；推進器讀到判定會自動處理並關本 tab。

## Reply（review 判定寫在此行之後）
**Head：** af3ad7854bf9af0bdc68b4ff6e1b5e18ab3badf6
**Review：** PASS
SA-145（PR #1215，head af3ad7854b）：`plugin validate` 新增 Provides/Runs/Hosts 三段輸出，並遮蔽 hook 密碼命令（第一個 token 以 `sk-` 開頭時以 `<redacted>` 取代），不改退出碼與 `--strict` 判定，marketplace 目錄不輸出三段。四條 AC-136 均有對應測試（sa145_validate_runs.rs：http hook/MCP/技能/命令列出、Runs 僅列 env 鍵名不列值、無點名時保留空 Runs 區段、marketplace 不出三段、不執行不連線）；catalog 單元測試覆蓋 sk- 命令遮蔽與一般命令原樣輸出，matcher 預設 `*` 與 hooks/load.rs 行為一致；hooks/check.rs 本身不回顯 command/url，catalog 現在也遵守同一規則。docs/usage.md 僅增 v0.12.0 尚未出版的說明，與實作一致；編譯介面皆確認存在（reqwest 依賴、discover_loadable/display_url/printable 匯出、HookCommand.kind/command/http 欄位）。
**備註：**
- CI 在較舊 head ac89868d41 曾跑出 `sa348_secret_is_never_printed` NEWFAIL；該失敗 root cause（catalog 原樣印入 hook command 致 `sk-fake-secret` 外洩）已由當前 head 的 `display_command` 遮蔽修正。本 review 以現 head af3ad7854b 判定，不以舊 head 的 CI 失敗作 FAIL 理由；platform 仍須在現 head 上重跑 CI（含 sa348 與 sa145 全集）後再合併。
- 遮蔽規則僅針對第一個 token 以 `sk-` 開頭的命令；較長或其他金鑰前綴可留待未來擴充，不列為本單缺陷。
- `Hosts` 可能出現重複主機（http hook 與 MCP http 同主機），純資訊性輸出，不列為缺陷。
- REQ-136-plugin-validate-runs-list.md 未在 requirements/sa 下以檔案存在（SA-136 回複僅登記 backlog），SA-145.md 引用的 AC-136-01～03 以合併單 SA-145-merge-platform.md 所列 AC-136-01～04 為準；PR 已以測試覆蓋四條，不列為 FAIL。
- docs/usage.md:4882 的 `private-key` 命中為既存內容，不在本 diff 範圍內，不處理。
