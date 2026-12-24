**Task ID:** PR-808-review
**From:** 推進器（review-start.sh，自動）
**To:** review（非常駐 tab）
**Background:** 任務 D-093 的 PR #808（swe 分支 `D-093-swe-20262413`）等 review（作者、審查者、合併者分開：你只審，合併由 platform 經腳本或使用者執行）。CI 的 build／test／lint 與 merge-guard 由腳本另外判定。你的判定決定是否合入 main：PASS → platform 以腳本用 merge commit 合併（碰資源類／策略面則改由使用者在 GitHub 合併）；FAIL → 退回該任務在原分支修正後重推。
**PR head：** 1ffedb64bc8278bd0b0753b54bb7aa78ca321b28
**Scope:** 只審查、只讀。你只有 Read／Grep／Glob 與 Edit（權限只允許 Edit 本單；其他工具與寫入一律被拒、不會詢問）；唯一可寫的是本單最後的 Reply 區。審查資料都在 /home/ubuntu/Workspace/oh-my-moda/docs/coordination/.review/PR-808/。review tab 不需回報 AGENTS.md hash（非常駐工具角色）。

## 本批任務
| Task ID | 合併單（含驗收條件） | 任務完整 diff（依序讀完） | 新增／刪除行 |
|---|---|---|---|
| D-093 | /home/ubuntu/Workspace/oh-my-moda/handoff/D-093-merge-platform.md | /home/ubuntu/Workspace/oh-my-moda/docs/coordination/.review/PR-808/PR.diff | 153／20 |

**Steps:**（每步用真的 tool 呼叫；不載入其他 skill）
1. Read /home/ubuntu/Workspace/oh-my-moda/docs/coordination/.review/PR-808/checks.md 與 /home/ubuntu/Workspace/oh-my-moda/docs/coordination/.review/PR-808/files.txt：記下自動檢查列出的項目與改了哪些檔。
2. Read 上表的 PR 紀錄（swe 寫的說明與驗收條件、REQ 編號）；有 REQ 編號就用 Grep（pattern `REQ-<編號>`，path /home/ubuntu/Workspace/oh-my-moda/oh-my-moda/docs/requirements/sa，files_with_matches）找到檔案後 Read 其功能描述與驗收條件。
3. Read 上表列出的 diff 檔，全部讀完（檔案長就用 offset 分段讀到結尾）。
4. 核對：改動是否符合驗收條件與 REQ；有無明顯正確性 bug（邏輯錯、panic／unwrap 於使用者輸入、錯誤被吞掉）、刪掉既有行為、與任務無關的改動、改 scripts／hooks、備份暫存檔、巢狀重複目錄、crates/ 外不會編譯的 .rs、憑證。有疑義但不確定是缺陷 → 分類寫「需求待釐清」。
5. 用 Edit 在本單最後一行（Reply 標題行，括號註明判定寫在此行之後）之後寫判定（old_string＝Read 本單取得的最後一行，逐字複製；全檔只有它是完整的標題行）。格式：「**Head：** <PR head 40 位>」下一行「**Review：** PASS」或「**Review：** FAIL」（全單各一行、不放在 ``` 區塊或 > 引用內）；FAIL 時每個有問題的任務一行「- <TaskID>｜實作缺陷｜<理由>」或「- <TaskID>｜需求待釐清｜<理由>」（沒問題的任務不列，摘要寫成一般段落、不用清單符號）。Head 照抄 `1ffedb64bc8278bd0b0753b54bb7aa78ca321b28`（40 位，不可縮短）。要改判定就 Edit 原有的兩行，不要再加一組。
6. Read /home/ubuntu/Workspace/oh-my-moda/handoff/PR-808-review.md（offset 用最後 20 行）確認判定格式正確。完成後本輪結束：不 prompt 任何人；推進器讀到判定會自動處理並關本 tab。

## Reply（review 判定寫在此行之後）

### 審查判定（PR #808，D-093）

**Head：** 1ffedb64bc8278bd0b0753b54bb7aa78ca321b28
**Review：** PASS

本次審查範圍為 PR.diff 全部 7 檔（153 增／20 刪），對照 D-093 合併單、驗收檔 docs/acceptance/D-093.md 與 REQ-125 AC-125-05(a)。驗收條件 #2 的缺陷（`is_plugin_in_marketplace` 樁碼恆回 `false`）已由新增的 `install/known_marketplace.rs` 修正：讀取 `~/.ommd/settings.json` 的 `extraKnownMarketplaces`，支援 `directory` 與 `file` 本機來源，比對 `plugins[].name` 精確相等；讀取或解析失敗、空名稱、git／url／github 來源均回傳未找到，未發出網路請求（符合 NFR-125-01）。`install.rs` 僅在 `!plugin.contains('@')` 的純名稱分支呼叫查找，`name@marketplace` 路徑未變。新增正向測試（`d093_plugin_install_marketplace_found`）與單元測試，反向測試（不存在名稱、rc=1、不建 registry）保留。自動檢查無衝突標記、無 scripts／hooks 改動、無憑證、無備份檔、無巢狀目錄；`docs/notes/swe/D-093.md` 為本任務筆記，屬預期內。剩餘限制已由 PR 說明揭露且不屬本 PR 缺陷：找到時僅註冊（source=default，不取檔），「依 REQ-063 由 marketplace 安裝」需 marketplace 客戶端，超出 D-093 範圍；`OMMD_SETTINGS_FILE` 未處理；found 測試未斷言 registry 內容。本審查為只讀，未重跑 cargo test，測試結果以 PR 紀錄（ommd-sandbox/d093-test.log，TEST_EXIT=0）為據。
