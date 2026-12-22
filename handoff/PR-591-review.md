**Task ID:** PR-591-review
**From:** 推進器（review-start.sh，自動）
**To:** review（非常駐 tab）
**Background:** 任務 D-093 的 PR #591（swe 分支 `D-093-swe-20262183`）等 review（作者、審查者、合併者分開：你只審，合併由 platform 經腳本或使用者執行）。CI 的 build／test／lint 與 merge-guard 由腳本另外判定。你的判定決定是否合入 main：PASS → platform 以腳本用 merge commit 合併（碰資源類／策略面則改由使用者在 GitHub 合併）；FAIL → 退回該任務在原分支修正後重推。
**PR head：** 5474f35a967db0146ebef09b87af2edfb6ce9fc8
**Scope:** 只審查、只讀。你只有 Read／Grep／Glob 與 Edit（權限只允許 Edit 本單；其他工具與寫入一律被拒、不會詢問）；唯一可寫的是本單最後的 Reply 區。審查資料都在 /home/ubuntu/Workspace/oh-my-moda/docs/coordination/.review/PR-591/。review tab 不需回報 AGENTS.md hash（非常駐工具角色）。

## 本批任務
| Task ID | 合併單（含驗收條件） | 任務完整 diff（依序讀完） | 新增／刪除行 |
|---|---|---|---|
| D-093 | /home/ubuntu/Workspace/oh-my-moda/handoff/D-093-merge-platform.md | /home/ubuntu/Workspace/oh-my-moda/docs/coordination/.review/PR-591/PR.diff | 78／1 |

**Steps:**（每步用真的 tool 呼叫；不載入其他 skill）
1. Read /home/ubuntu/Workspace/oh-my-moda/docs/coordination/.review/PR-591/checks.md 與 /home/ubuntu/Workspace/oh-my-moda/docs/coordination/.review/PR-591/files.txt：記下自動檢查列出的項目與改了哪些檔。
2. Read 上表的 PR 紀錄（swe 寫的說明與驗收條件、REQ 編號）；有 REQ 編號就用 Grep（pattern `REQ-<編號>`，path /home/ubuntu/Workspace/oh-my-moda/oh-my-moda/docs/requirements/sa，files_with_matches）找到檔案後 Read 其功能描述與驗收條件。
3. Read 上表列出的 diff 檔，全部讀完（檔案長就用 offset 分段讀到結尾）。
4. 核對：改動是否符合驗收條件與 REQ；有無明顯正確性 bug（邏輯錯、panic／unwrap 於使用者輸入、錯誤被吞掉）、刪掉既有行為、與任務無關的改動、改 scripts／hooks、備份暫存檔、巢狀重複目錄、crates/ 外不會編譯的 .rs、憑證。有疑義但不確定是缺陷 → 分類寫「需求待釐清」。
5. 用 Edit 在本單最後一行（Reply 標題行，括號註明判定寫在此行之後）之後寫判定（old_string＝Read 本單取得的最後一行，逐字複製；全檔只有它是完整的標題行）。格式：「**Head：** <PR head 40 位>」下一行「**Review：** PASS」或「**Review：** FAIL」（全單各一行、不放在 ``` 區塊或 > 引用內）；FAIL 時每個有問題的任務一行「- <TaskID>｜實作缺陷｜<理由>」或「- <TaskID>｜需求待釐清｜<理由>」（沒問題的任務不列，摘要寫成一般段落、不用清單符號）。Head 照抄 `5474f35a967db0146ebef09b87af2edfb6ce9fc8`（40 位，不可縮短）。要改判定就 Edit 原有的兩行，不要再加一組。
6. Read /home/ubuntu/Workspace/oh-my-moda/handoff/PR-591-review.md（offset 用最後 20 行）確認判定格式正確。完成後本輪結束：不 prompt 任何人；推進器讀到判定會自動處理並關本 tab。

## Reply（review 判定寫在此行之後）
**Head：** 5474f35a967db0146ebef09b87af2edfb6ce9fc8
**Review：** PASS

判定摘要：D-093 僅改動 `oh-my-moda/crates/oh-my-moda-cli/src/commands/plugin/install.rs` 與其兩份測試（`install/tests.rs` 單元測試、`tests/d093_plugin_install_marketplace.rs` 整合測試），共 78 新增／1 刪除；自動檢查確認無 scripts/hooks/.claude/.github/AGENTS.md 變動、無備份暫存檔、無巢狀重複目錄、無憑證、無 crates/ 外 .rs。純外掛名稱分支在寫入 registry 前呼叫 `is_plugin_in_marketplace(&name)`；樁碼目前回傳 false，故查無即以 `✘ Failed to install plugin "<name>": Plugin "<name>" not found in any configured marketplace.` 寫入 stderr 並 `std::process::exit(1)`，不寫 registry、不列於 `plugin list`；`name@marketplace` 保留既有直接註冊行為（SA-130 不回歸）。錯誤文案與 CC 2.1.353 規定一致。`name`（line 57-60 綁定）與 `plugin` 原始 spec 在分支前已取得且未再變動，無未綁定變數；`pub(crate)` 樁碼已被單元測試與整合測試呼叫，不會產生 dead-code warning。整合測試以 `assert_cmd`/`tempfile` 在沙盒 HOME 執行，驗證 rc≠0、stderr 含指定文案、registry 未建立、`plugin list` 無 `source=default`，符合 D-093 所有驗收條件。市場客戶端尚未落地，故「存在於 marketplace 的單段名稱正常註冊」條件於客戶端實作後才生效，單已在樁碼註解以 TODO 說明遞補，不阻塞本 PR。
