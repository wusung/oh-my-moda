**Task ID:** PR-565-review
**From:** 推進器（review-start.sh，自動）
**To:** review（非常駐 tab）
**Background:** 任務 SA-258 的 PR #565（swe 分支 `SA-258-swe-20262135`）等 review（作者、審查者、合併者分開：你只審，合併由 platform 經腳本或使用者執行）。CI 的 build／test／lint 與 merge-guard 由腳本另外判定。你的判定決定是否合入 main：PASS → platform 以腳本用 merge commit 合併（碰資源類／策略面則改由使用者在 GitHub 合併）；FAIL → 退回該任務在原分支修正後重推。
**PR head：** d279317d5cc0a549977eba64249bef62783ca7b3
**Scope:** 只審查、只讀。你只有 Read／Grep／Glob 與 Edit（權限只允許 Edit 本單；其他工具與寫入一律被拒、不會詢問）；唯一可寫的是本單最後的 Reply 區。審查資料都在 /home/ubuntu/Workspace/oh-my-moda/docs/coordination/.review/PR-565/。review tab 不需回報 AGENTS.md hash（非常駐工具角色）。

## 本批任務
| Task ID | 合併單（含驗收條件） | 任務完整 diff（依序讀完） | 新增／刪除行 |
|---|---|---|---|
| SA-258 | /home/ubuntu/Workspace/oh-my-moda/handoff/SA-258-merge-platform.md | /home/ubuntu/Workspace/oh-my-moda/docs/coordination/.review/PR-565/PR.diff | 511／75 |

**Steps:**（每步用真的 tool 呼叫；不載入其他 skill）
1. Read /home/ubuntu/Workspace/oh-my-moda/docs/coordination/.review/PR-565/checks.md 與 /home/ubuntu/Workspace/oh-my-moda/docs/coordination/.review/PR-565/files.txt：記下自動檢查列出的項目與改了哪些檔。
2. Read 上表的 PR 紀錄（swe 寫的說明與驗收條件、REQ 編號）；有 REQ 編號就用 Grep（pattern `REQ-<編號>`，path /home/ubuntu/Workspace/oh-my-moda/oh-my-moda/docs/requirements/sa，files_with_matches）找到檔案後 Read 其功能描述與驗收條件。
3. Read 上表列出的 diff 檔，全部讀完（檔案長就用 offset 分段讀到結尾）。
4. 核對：改動是否符合驗收條件與 REQ；有無明顯正確性 bug（邏輯錯、panic／unwrap 於使用者輸入、錯誤被吞掉）、刪掉既有行為、與任務無關的改動、改 scripts／hooks、備份暫存檔、巢狀重複目錄、crates/ 外不會編譯的 .rs、憑證。有疑義但不確定是缺陷 → 分類寫「需求待釐清」。
5. 用 Edit 在本單最後一行（Reply 標題行，括號註明判定寫在此行之後）之後寫判定（old_string＝Read 本單取得的最後一行，逐字複製；全檔只有它是完整的標題行）。格式：「**Head：** <PR head 40 位>」下一行「**Review：** PASS」或「**Review：** FAIL」（全單各一行、不放在 ``` 區塊或 > 引用內）；FAIL 時每個有問題的任務一行「- <TaskID>｜實作缺陷｜<理由>」或「- <TaskID>｜需求待釐清｜<理由>」（沒問題的任務不列，摘要寫成一般段落、不用清單符號）。Head 照抄 `d279317d5cc0a549977eba64249bef62783ca7b3`（40 位，不可縮短）。要改判定就 Edit 原有的兩行，不要再加一組。
6. Read /home/ubuntu/Workspace/oh-my-moda/handoff/PR-565-review.md（offset 用最後 20 行）確認判定格式正確。完成後本輪結束：不 prompt 任何人；推進器讀到判定會自動處理並關本 tab。

## Reply（review 判定寫在此行之後）

**Head：** d279317d5cc0a549977eba64249bef62783ca7b3
**Review：** PASS

SA-258：三個 commit 的改動皆與合併單驗收條件及 REQ-252 對應。`device_code_flow.rs` 將 `/device/token` 權杖交換 body 改為 `{"device_code","clientId":"ommd","grant_type":"urn:ietf:params:oauth:grant-type:device_code"}` 並新增 GRANT_TYPE 常數，與檔案端點契約註解一致，修正先前 review agent FAIL 所指出的 deviceCode 非契約欄位、缺 RFC 8628 grant_type 缺陷；新增 `tests.rs` 中的 mock IdP 會擷取 `/device/token` 請求 body，並斷言 device_code=dc-1、grant_type 符合 RFC 8628、禁止出現 deviceCode、所有 body 可解析為 JSON，契約錯誤將被單元測試捕捉。`idp.rs` 實作 inferenceIdpOidc 僅 managed 層生效、非 managed 層設定則寫入警告並以 managed 層為準；`settings.rs` 註冊該設定鍵並在 merge_and_validate 中裁決，符合 FR-252-01。CLI 端 `--method device` 線入真實裝置碼流程，且不涉 apiKeyHelper，符合 FR-252-02／03 與 AC-252-01／02。未刪除既有行為：無 IdP 組織設定時保留 REQ-101 模擬行為。無憑證、無備份暫存檔、無巢狀重複目錄、無 crates/ 外不會編譯的 .rs；`scripts/module-baseline.json` 僅下修基準行數（settings.rs 1353→1350、merge_and_validate 102→101），與本任務相關。workspace 測試中 `auth::tests` 與 `oh-my-moda-cli auth_status` 為 main 上既有失敗（基準 commit 75a25c66e，與本改動無關）；build/test/lint 與 merge-guard 最終判定由 CI 腳本另行進行。
