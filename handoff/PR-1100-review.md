**Task ID:** PR-1100-review
**From:** 推進器（review-start.sh，自動）
**To:** review（非常駐 tab）
**Background:** 任務 SA-116 的 PR #1100（swe 分支 `SA-116-swe-20262778`）等 review（作者、審查者、合併者分開：你只審，合併由 platform 經腳本或使用者執行）。CI 的 build／test／lint 與 merge-guard 由腳本另外判定。你的判定決定是否合入 main：PASS → platform 以腳本用 merge commit 合併（碰資源類／策略面則改由使用者在 GitHub 合併）；FAIL → 退回該任務在原分支修正後重推。
**PR head：** 1b2b4f07a43d2b4b18e93b2ced266e302aa1f98d
**Scope:** 只審查、只讀。你只有 Read／Grep／Glob 與 Edit（權限只允許 Edit 本單；其他工具與寫入一律被拒、不會詢問）；唯一可寫的是本單最後的 Reply 區。審查資料都在 /home/ubuntu/Workspace/oh-my-moda/docs/coordination/.review/PR-1100/。review tab 不需回報 AGENTS.md hash（非常駐工具角色）。

## 本批任務
| Task ID | 合併單（含驗收條件） | 任務完整 diff（依序讀完） | 新增／刪除行 |
|---|---|---|---|
| SA-116 | /home/ubuntu/Workspace/oh-my-moda/handoff/SA-116-merge-platform.md | /home/ubuntu/Workspace/oh-my-moda/docs/coordination/.review/PR-1100/PR.diff | 453／16 |

**Steps:**（每步用真的 tool 呼叫；不載入其他 skill）
1. Read /home/ubuntu/Workspace/oh-my-moda/docs/coordination/.review/PR-1100/checks.md 與 /home/ubuntu/Workspace/oh-my-moda/docs/coordination/.review/PR-1100/files.txt：記下自動檢查列出的項目與改了哪些檔。
2. Read 上表的 PR 紀錄（swe 寫的說明與驗收條件、REQ 編號）；有 REQ 編號就用 Grep（pattern `REQ-<編號>`，path /home/ubuntu/Workspace/oh-my-moda/oh-my-moda/docs/requirements/sa，files_with_matches）找到檔案後 Read 其功能描述與驗收條件。
3. Read 上表列出的 diff 檔，全部讀完（檔案長就用 offset 分段讀到結尾）。
4. 核對：改動是否符合驗收條件與 REQ；有無明顯正確性 bug（邏輯錯、panic／unwrap 於使用者輸入、錯誤被吞掉）、刪掉既有行為、與任務無關的改動、改 scripts／hooks、備份暫存檔、巢狀重複目錄、crates/ 外不會編譯的 .rs、憑證。不確定是否為缺陷 → 寫進 Reply 的「**備註：**」區並判 PASS，不列 FAIL。以「測試會失敗」作為 FAIL 理由前，先查同一 head 的 CI 結果；CI 已顯示該測試 PASS，則不得以此為 FAIL 理由；CI 尚未跑完則等 CI 結果。
5. 用 Edit 在本單最後一行（Reply 標題行，括號註明判定寫在此行之後）之後寫判定（old_string＝Read 本單取得的最後一行，逐字複製；全檔只有它是完整的標題行）。格式：「**Head：** <PR head 40 位>」下一行「**Review：** PASS」或「**Review：** FAIL」（全單各一行、不放在 ``` 區塊或 > 引用內）；FAIL 時每個有問題的任務一行「- <TaskID>｜實作缺陷｜<理由>」或「- <TaskID>｜需求待釐清｜<理由>」（沒問題的任務不列，摘要寫成一般段落、不用清單符號）；判定標準：只有可重現的缺陷（寫出輸入／狀態→錯誤結果與 file:line）、未達成的驗收條件（引用條文）、安全或資料遺失問題、違反產品原則或 CI 必要規範、會讓流程腳本讀錯的文件內容（例：合併衝突標記）才 FAIL；其餘（文件小錯、設計取捨、既存問題、推測性風險）寫在 Reply 最後的「**備註：**」區（每條一行「- …」，不用 ｜ 格式）並判 PASS。宣稱「缺少／未列」前須 Grep 查證（含交接單與同號的多個 REQ 檔）。。Head 照抄 `1b2b4f07a43d2b4b18e93b2ced266e302aa1f98d`（40 位，不可縮短）。要改判定就 Edit 原有的兩行，不要再加一組。
6. Read /home/ubuntu/Workspace/oh-my-moda/handoff/PR-1100-review.md（offset 用最後 20 行）確認判定格式正確。完成後本輪結束：不 prompt 任何人；推進器讀到判定會自動處理並關本 tab。

## Reply（review 判定寫在此行之後）

**Head：** 1b2b4f07a43d2b4b18e93b2ced266e302aa1f98d
**Review：** PASS

SA-116（PR #1100，分支 SA-116-swe-20262778，head 1b2b4f07a43d2b4b18e93b2ced266e302aa1f98d）實作互動模式 `/status`（REQ-097 第 1 段）。合併單已明確將 FR-097-02（背景會話 Session kind：background job · attached/unattended）與 FR-097-03（回應進行中立即執行）標記「還沒做」留至第 2 段，故審查範圍限定在第 1 段的互動會話。

判定 PASS。逐條核對如下：
AC-097-01 已達成：顯示版本（ommd_version() 與 `ommd --version` 一致）、目前模型（未設定則顯示 "not set"）、帳號識別（moda 授權來源；自訂供應商顯示 key configured／no key；Route::Unavailable 則顯示 not logged in）與連線狀態（OK／failed(錯誤訊息首行，最多 200 字元)／逾時顯示 "unknown (no response within 5s)"）。端點連不上顯示 failed(...) 而非成功；連線檢查以 5 秒 timeout 外包，符合 NFR-097-02 的 ≤5 秒上限與逾時不卡 UI。
無金鑰外洩：Endpoint::display_host 僅顯示主機名稱（已由私有改為 pub），網址中的帳號、密碼與查詢字串不出現在 Provider 欄；所有顯示文字經 for_stdout 過濾終端控制字元；Account 欄不印憑證值。e2e 測試 secrets_are_not_shown 已驗證 URL 帳號密碼、查詢字串與測試 token 皆不出現在畫面原始輸出。
`-p` 模式：registry 註冊 `/status` 為 Unavailable，`ommd -p "/status"` 輸出 `/status isn't available in this environment.`，結束碼 0，且不向端點發任何請求（stub.received() == 0）。
連線檢查置於非 Connection 列印出並 flush 之後執行，Connection 欄為 render 的最後一列，畫面不會因連線等待而停住。
註冊完整：slash_commands.rs /help 新增 `/status` 一行；registry COMMANDS 在 /stats 與 /statusline 之間加入 cmd("/status", Unavailable)，並從 unsupported.rs 移除 "/status"；registry 單元測試 unavailable_commands_are_exactly_these 清單已同步更新。
互動主迴圈在 `/model` 分支之後、session_switch 之前以 status_view::command 分派 `/status`；只比對完整指令名稱，參數忽略，`/statusline` 不受影響（e2e 測試 statusline_is_a_different_command）。
既有測試遷移正確：d185_queue_invalid、d198_queue、d198_queue_edges 已將 `/status` 改用 `/stickers`，斷言不變；sa116_status.rs 已登記於 tests/it/main.rs。
測試覆蓋：單元測試 3 項（render 欄位對齊、省略 Session name、控制字元移除）與端到端測試 6 項（正常顯示並隨 `/model` 切換更新、端點連不上顯示 failed、靜默端點 5 秒逾時顯示 unknown、不洩漏密鑰、/statusline 獨立、-p 不可用），與合併單宣稱的 sa116_ 6 項通過一致；同 head 的 d198_、d185_、sa318_、agent --lib 與 config --lib 測試亦已回報綠燈，不以測試未通過為由 FAIL。CI 的 build／test／lint 與 merge-guard 由腳本另判。

備註：
- interactive.rs 中 `/model` 分支的 `await; continue;` 改為同一行，純排版調整，無行為改動。
- docs/usage.md:4757 的「私密金鑰」自動檢查命中是既有內容（企業 CA 憑證重簽說明中的「簽發」字），不在本批新增區段（新增約第 3156–3185 行的 /status 小節），非本 PR 引入，無須處理。
- 本段 Session kind 固定為 "interactive"；背景會話的 `background job · attached/unattended` 與回應中立即執行已列於「還沒做」，不列為本審缺陷。
