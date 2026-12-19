**Task ID:** PR-363-review
**From:** 推進器（review-start.sh，自動）
**To:** review（非常駐 tab）
**Background:** 任務 SA-113 的 PR #363（swe 分支 `SA-113-swe-20261787`）等 review（作者、審查者、合併者分開：你只審，合併由 platform 經腳本或使用者執行）。CI 的 build／test／lint 與 merge-guard 由腳本另外判定。你的判定決定是否合入 main：PASS → platform 以腳本用 merge commit 合併（碰資源類／策略面則改由使用者在 GitHub 合併）；FAIL → 退回該任務在原分支修正後重推。
**PR head：** a08148bcdc303544fab79d470be33d03ab65ffd7
**Scope:** 只審查、只讀。你只有 Read／Grep／Glob 與 Edit（權限只允許 Edit 本單；其他工具與寫入一律被拒、不會詢問）；唯一可寫的是本單最後的 Reply 區。審查資料都在 /home/ubuntu/Workspace/oh-my-moda/docs/coordination/.review/PR-363/。review tab 不需回報 AGENTS.md hash（非常駐工具角色）。

## 本批任務
| Task ID | 合併單（含驗收條件） | 任務完整 diff（依序讀完） | 新增／刪除行 |
|---|---|---|---|
| SA-113 | /home/ubuntu/Workspace/oh-my-moda/handoff/SA-113-merge-platform.md | /home/ubuntu/Workspace/oh-my-moda/docs/coordination/.review/PR-363/PR.diff | 828／30 |

**Steps:**（每步用真的 tool 呼叫；不載入其他 skill）
1. Read /home/ubuntu/Workspace/oh-my-moda/docs/coordination/.review/PR-363/checks.md 與 /home/ubuntu/Workspace/oh-my-moda/docs/coordination/.review/PR-363/files.txt：記下自動檢查列出的項目與改了哪些檔。
2. Read 上表的 PR 紀錄（swe 寫的說明與驗收條件、REQ 編號）；有 REQ 編號就用 Grep（pattern `REQ-<編號>`，path /home/ubuntu/Workspace/oh-my-moda/oh-my-moda/docs/requirements/sa，files_with_matches）找到檔案後 Read 其功能描述與驗收條件。
3. Read 上表列出的 diff 檔，全部讀完（檔案長就用 offset 分段讀到結尾）。
4. 核對：改動是否符合驗收條件與 REQ；有無明顯正確性 bug（邏輯錯、panic／unwrap 於使用者輸入、錯誤被吞掉）、刪掉既有行為、與任務無關的改動、改 scripts／hooks、備份暫存檔、巢狀重複目錄、crates/ 外不會編譯的 .rs、憑證。有疑義但不確定是缺陷 → 分類寫「需求待釐清」。
5. 用 Edit 在本單最後一行（Reply 標題行，括號註明判定寫在此行之後）之後寫判定（old_string＝Read 本單取得的最後一行，逐字複製；全檔只有它是完整的標題行）。格式：「**Head：** <PR head 40 位>」下一行「**Review：** PASS」或「**Review：** FAIL」（全單各一行、不放在 ``` 區塊或 > 引用內）；FAIL 時每個有問題的任務一行「- <TaskID>｜實作缺陷｜<理由>」或「- <TaskID>｜需求待釐清｜<理由>」（沒問題的任務不列，摘要寫成一般段落、不用清單符號）。Head 照抄 `a08148bcdc303544fab79d470be33d03ab65ffd7`（40 位，不可縮短）。要改判定就 Edit 原有的兩行，不要再加一組。
6. Read /home/ubuntu/Workspace/oh-my-moda/handoff/PR-363-review.md（offset 用最後 20 行）確認判定格式正確。完成後本輪結束：不 prompt 任何人；推進器讀到判定會自動處理並關本 tab。

## Reply（review 判定寫在此行之後）
**Head：** a08148bcdc303544fab79d470be33d03ab65ffd7
**Review：** PASS

SA-113（PR #363，head a08148bcdc303544fab79d470be33d03ab65ffd7）實作 REQ-094 `/autocompact`，與驗收條件及前述 merge 單所述 AC-094-05 修正內容一致：新增 CLI `ommd autocompact [VALUE]` 子命令（顯示/寫入 settings `context.autoCompactWindow`）、`oh-my-moda-config` 層解析（token 數/k 後綴/百分比/0/auto，相容 `tokens:` 與 `disabled`）、啟動優先序 `/autocompact` > `--autocompact` > 環境變數 > settings `autoCompactWindow` > 舊鍵 `context.autocompact` > 預設 50%、agent 端壓縮閾值與 `0` 關閉時窗口塞滿提示、互動斜線命令即時寫入 live agent。六項驗收條件（AC-094-01～06）皆有對應測試；非法值拒絕且不變更既有設定；settings 讀寫僅變動 `autoCompactWindow` 並保留其他鍵。無與任務無關改動、未觸碰 scripts／hooks／.claude／.github／AGENTS.md、無憑證、無備份暫存檔、無巢狀重複目錄、crates/ 外無 .rs。自動檢查無衝突標記與可疑憑證；dispatch.rs `run_command` 仍 ≤ 100 行，符合 module_lint。附註（非阻礙）：`ommd autocompact` 無參數顯示依 環境變數 > settings `autoCompactWindow` > 預設；`--autocompact` 旗標與舊鍵僅於啟動時併入 `settings.context.autocompact` 生效，後續顯示不反映該單次旗標，屬文件化的行為邊界，不影響上述驗收條件。
