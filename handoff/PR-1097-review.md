**Task ID:** PR-1097-review
**From:** 推進器（review-start.sh，自動）
**To:** review（非常駐 tab）
**Background:** 任務 SA-366 的 PR #1097（swe 分支 `SA-366-swe-20262771`）等 review（作者、審查者、合併者分開：你只審，合併由 platform 經腳本或使用者執行）。CI 的 build／test／lint 與 merge-guard 由腳本另外判定。你的判定決定是否合入 main：PASS → platform 以腳本用 merge commit 合併（碰資源類／策略面則改由使用者在 GitHub 合併）；FAIL → 退回該任務在原分支修正後重推。
**PR head：** 2d3c686c8baedd8dde0efc1fa87d55eb89c9518b
**Scope:** 只審查、只讀。你只有 Read／Grep／Glob 與 Edit（權限只允許 Edit 本單；其他工具與寫入一律被拒、不會詢問）；唯一可寫的是本單最後的 Reply 區。審查資料都在 /home/ubuntu/Workspace/oh-my-moda/docs/coordination/.review/PR-1097/。review tab 不需回報 AGENTS.md hash（非常駐工具角色）。

## 本批任務
| Task ID | 合併單（含驗收條件） | 任務完整 diff（依序讀完） | 新增／刪除行 |
|---|---|---|---|
| SA-366 | /home/ubuntu/Workspace/oh-my-moda/handoff/SA-366-merge-platform.md | /home/ubuntu/Workspace/oh-my-moda/docs/coordination/.review/PR-1097/PR.part-00.diff /home/ubuntu/Workspace/oh-my-moda/docs/coordination/.review/PR-1097/PR.part-01.diff /home/ubuntu/Workspace/oh-my-moda/docs/coordination/.review/PR-1097/PR.part-02.diff /home/ubuntu/Workspace/oh-my-moda/docs/coordination/.review/PR-1097/PR.part-03.diff | 4452／66 |

**Steps:**（每步用真的 tool 呼叫；不載入其他 skill）
1. Read /home/ubuntu/Workspace/oh-my-moda/docs/coordination/.review/PR-1097/checks.md 與 /home/ubuntu/Workspace/oh-my-moda/docs/coordination/.review/PR-1097/files.txt：記下自動檢查列出的項目與改了哪些檔。
2. Read 上表的 PR 紀錄（swe 寫的說明與驗收條件、REQ 編號）；有 REQ 編號就用 Grep（pattern `REQ-<編號>`，path /home/ubuntu/Workspace/oh-my-moda/oh-my-moda/docs/requirements/sa，files_with_matches）找到檔案後 Read 其功能描述與驗收條件。
3. Read 上表列出的 diff 檔，全部讀完（檔案長就用 offset 分段讀到結尾）。
4. 核對：改動是否符合驗收條件與 REQ；有無明顯正確性 bug（邏輯錯、panic／unwrap 於使用者輸入、錯誤被吞掉）、刪掉既有行為、與任務無關的改動、改 scripts／hooks、備份暫存檔、巢狀重複目錄、crates/ 外不會編譯的 .rs、憑證。不確定是否為缺陷 → 寫進 Reply 的「**備註：**」區並判 PASS，不列 FAIL。以「測試會失敗」作為 FAIL 理由前，先查同一 head 的 CI 結果；CI 已顯示該測試 PASS，則不得以此為 FAIL 理由；CI 尚未跑完則等 CI 結果。
5. 用 Edit 在本單最後一行（Reply 標題行，括號註明判定寫在此行之後）之後寫判定（old_string＝Read 本單取得的最後一行，逐字複製；全檔只有它是完整的標題行）。格式：「**Head：** <PR head 40 位>」下一行「**Review：** PASS」或「**Review：** FAIL」（全單各一行、不放在 ``` 區塊或 > 引用內）；FAIL 時每個有問題的任務一行「- <TaskID>｜實作缺陷｜<理由>」或「- <TaskID>｜需求待釐清｜<理由>」（沒問題的任務不列，摘要寫成一般段落、不用清單符號）；判定標準：只有可重現的缺陷（寫出輸入／狀態→錯誤結果與 file:line）、未達成的驗收條件（引用條文）、安全或資料遺失問題、違反產品原則或 CI 必要規範、會讓流程腳本讀錯的文件內容（例：合併衝突標記）才 FAIL；其餘（文件小錯、設計取捨、既存問題、推測性風險）寫在 Reply 最後的「**備註：**」區（每條一行「- …」，不用 ｜ 格式）並判 PASS。宣稱「缺少／未列」前須 Grep 查證（含交接單與同號的多個 REQ 檔）。。Head 照抄 `2d3c686c8baedd8dde0efc1fa87d55eb89c9518b`（40 位，不可縮短）。要改判定就 Edit 原有的兩行，不要再加一組。
6. Read /home/ubuntu/Workspace/oh-my-moda/handoff/PR-1097-review.md（offset 用最後 20 行）確認判定格式正確。完成後本輪結束：不 prompt 任何人；推進器讀到判定會自動處理並關本 tab。

## Reply（review 判定寫在此行之後）

**Head：** 2d3c686c8baedd8dde0efc1fa87d55eb89c9518b
**Review：** PASS

SA-366（PR #1097）單一任務判定 PASS。全部 50 個改動檔與 files.txt 記錄一致；未改動 scripts／hooks／.claude／.github／AGENTS.md；無備份／暫存檔、無巢狀重複目錄、無合併衝突標記；crates/ 外僅增 docs/notes/swe/SA-366.md 與修改 docs/usage.md，均屬本任務文件。無憑證外洩：測試檔與夾具中的 openai-key／private-key 樣式命中皆為測試用假值（FAKE-CHATGPT-TOKEN、sk-fake-sa366、JWT 分三段儲存的夾具），非真實憑證。

與合併單驗收條件四款皆符合：`ommd auth login --provider chatgpt`、`/login`、`/logout chatgpt`、`auth status` 行為與 PR 說明一致；FR-324-12 的 `notice_shown` 用 `serde(default)` 持久化，登出只清除 token 不清除旗標，`take_notice()` 讀寫失敗以 `unwrap_or(true)` 寧可再顯示一次；端點為常數，不受設定或環境變數更改；token、授權碼、verifier 不進入 Debug 與錯誤訊息（Tokens／Account／Attempt／Grant 手寫 Debug 印 `<secret>`，`error_code` 嚴格過濾）。

REQ-324 本階段可靜態與測試驗證的條文均已覆蓋：FR-324-05 入口與會話內取消／逾時／失敗只印訊息、會話繼續；FR-324-06 UUIDv4 主機識別（urn:uuid：、0600 檔／0700 目錄，不由機器或帳號推算）；FR-324-07 授權網址參數、PKCE S256、state/nonce/verifier 每次重新產生、redirect_uri 鎖 127.0.0.1 回呼、首次送 agent_name_hint 且不帶 id_token；FR-324-08 回呼檢查順序 state→error→code→client_id；FR-324-09 JWKS 簽章先驗證再解析 claims，檢查 iss／aud（client_id 或單元素陣列）／exp（容許 60 秒）／nonce／sub，再次登入身分須與所選帳號相符，任一失敗不寫入憑證且既有內容逐位元不變；FR-324-10 scope 缺少 chatgpt.tokens.use.direct 回 NoPlan、不送模型請求；FR-324-11 無瀏覽器或遠端主機先印 ssh -L（含實際 port），再給貼上備用並標示「不是 OpenAI 記載的做法」；FR-324-13 帳號分離儲存於 ~/.ommd/chatgpt/accounts.json，相同 email 的多筆不合併；FR-324-14 選單選既有或新增帳號，同一時間一個使用中，`auth status` 列出全部並標示使用中；FR-324-15 300 秒更新門檻與 earliest_refresh_at、跨程序檔案鎖＋取得鎖後重讀、一次寫入全部欄位、invalid_grant 等不可用代碼清除 token 保留 client ID、網路錯誤與 5xx 保留憑證；FR-324-16 撤銷後清本機、撤銷重試後仍失敗仍清並說明未確認，`--provider chatgpt` 與不帶 provider 的登出皆包含 ChatGPT；FR-324-17 對應 NFR-221-01，無秘密值進 stdout/stderr／錯誤／日誌。NFR-221-02（0600／0700）與 NFR-221-03（5 分鐘逾時、Ctrl-C 結束碼 130、錯誤結束碼 1）皆有對應測試。

備註：
- PR 說明已註記第 3 張（模型清單、Responses 協定差異、錯誤處理與顯示）尚未做，對應 REQ-324 FR-324-18～24 與 AC-09～AC-13；AC-14 的 `providers.chatgpt` 鍵忽略與警告屬設定層，上述皆阻塞於 REQ-323 第 2 批之後的另一任務，非本 PR 範圍，不列為 FAIL。
- AC-16 需真實 ChatGPT Plus/Pro 帳號，PM 裁決 OQ-3 規定 AC 01～15 與 17 通過即可合入；本 PR 以本機假 OAuth 伺服器的單元與整合測試驗證（cargo test），本機 quick_test 回報 QUICK PASS，全套 CI（build／test／lint、merge-guard）由合併腳本另行判定，本審查未獨立執行 CI。
- docs/usage.md:4903 的 private-key 樣式命中為既有內容（本 PR 之 diff 只碰到 1962／2221／2315 附近），不視為本批問題。
