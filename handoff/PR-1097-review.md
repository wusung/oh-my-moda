**Task ID:** PR-1097-review
**From:** 推進器（review-start.sh，自動）
**To:** review（非常駐 tab）
**Background:** 任務 SA-366 的 PR #1097（swe 分支 `SA-366-swe-20262771`）等 review（作者、審查者、合併者分開：你只審，合併由 platform 經腳本或使用者執行）。CI 的 build／test／lint 與 merge-guard 由腳本另外判定。你的判定決定是否合入 main：PASS → platform 以腳本用 merge commit 合併（碰資源類／策略面則改由使用者在 GitHub 合併）；FAIL → 退回該任務在原分支修正後重推。
**PR head：** 5473029ef718a6d8b2eb460549f43397ea031c0e
**Scope:** 只審查、只讀。你只有 Read／Grep／Glob 與 Edit（權限只允許 Edit 本單；其他工具與寫入一律被拒、不會詢問）；唯一可寫的是本單最後的 Reply 區。審查資料都在 /home/ubuntu/Workspace/oh-my-moda/docs/coordination/.review/PR-1097/。review tab 不需回報 AGENTS.md hash（非常駐工具角色）。

## 本批任務
| Task ID | 合併單（含驗收條件） | 任務完整 diff（依序讀完） | 新增／刪除行 |
|---|---|---|---|
| SA-366 | /home/ubuntu/Workspace/oh-my-moda/handoff/SA-366-merge-platform.md | /home/ubuntu/Workspace/oh-my-moda/docs/coordination/.review/PR-1097/PR.part-00.diff /home/ubuntu/Workspace/oh-my-moda/docs/coordination/.review/PR-1097/PR.part-01.diff /home/ubuntu/Workspace/oh-my-moda/docs/coordination/.review/PR-1097/PR.part-02.diff /home/ubuntu/Workspace/oh-my-moda/docs/coordination/.review/PR-1097/PR.part-03.diff | 4146／62 |

**Steps:**（每步用真的 tool 呼叫；不載入其他 skill）
1. Read /home/ubuntu/Workspace/oh-my-moda/docs/coordination/.review/PR-1097/checks.md 與 /home/ubuntu/Workspace/oh-my-moda/docs/coordination/.review/PR-1097/files.txt：記下自動檢查列出的項目與改了哪些檔。
2. Read 上表的 PR 紀錄（swe 寫的說明與驗收條件、REQ 編號）；有 REQ 編號就用 Grep（pattern `REQ-<編號>`，path /home/ubuntu/Workspace/oh-my-moda/oh-my-moda/docs/requirements/sa，files_with_matches）找到檔案後 Read 其功能描述與驗收條件。
3. Read 上表列出的 diff 檔，全部讀完（檔案長就用 offset 分段讀到結尾）。
4. 核對：改動是否符合驗收條件與 REQ；有無明顯正確性 bug（邏輯錯、panic／unwrap 於使用者輸入、錯誤被吞掉）、刪掉既有行為、與任務無關的改動、改 scripts／hooks、備份暫存檔、巢狀重複目錄、crates/ 外不會編譯的 .rs、憑證。不確定是否為缺陷 → 寫進 Reply 的「**備註：**」區並判 PASS，不列 FAIL。以「測試會失敗」作為 FAIL 理由前，先查同一 head 的 CI 結果；CI 已顯示該測試 PASS，則不得以此為 FAIL 理由；CI 尚未跑完則等 CI 結果。
5. 用 Edit 在本單最後一行（Reply 標題行，括號註明判定寫在此行之後）之後寫判定（old_string＝Read 本單取得的最後一行，逐字複製；全檔只有它是完整的標題行）。格式：「**Head：** <PR head 40 位>」下一行「**Review：** PASS」或「**Review：** FAIL」（全單各一行、不放在 ``` 區塊或 > 引用內）；FAIL 時每個有問題的任務一行「- <TaskID>｜實作缺陷｜<理由>」或「- <TaskID>｜需求待釐清｜<理由>」（沒問題的任務不列，摘要寫成一般段落、不用清單符號）；判定標準：只有可重現的缺陷（寫出輸入／狀態→錯誤結果與 file:line）、未達成的驗收條件（引用條文）、安全或資料遺失問題、違反產品原則或 CI 必要規範、會讓流程腳本讀錯的文件內容（例：合併衝突標記）才 FAIL；其餘（文件小錯、設計取捨、既存問題、推測性風險）寫在 Reply 最後的「**備註：**」區（每條一行「- …」，不用 ｜ 格式）並判 PASS。宣稱「缺少／未列」前須 Grep 查證（含交接單與同號的多個 REQ 檔）。。Head 照抄 `5473029ef718a6d8b2eb460549f43397ea031c0e`（40 位，不可縮短）。要改判定就 Edit 原有的兩行，不要再加一組。
6. Read /home/ubuntu/Workspace/oh-my-moda/handoff/PR-1097-review.md（offset 用最後 20 行）確認判定格式正確。完成後本輪結束：不 prompt 任何人；推進器讀到判定會自動處理並關本 tab。

## Reply（review 判定寫在此行之後）
**Head：** 5473029ef718a6d8b2eb460549f43397ea031c0e
**Review：** PASS

SA-366 PR #1097（head 5473029ef…）實作 REQ-324 第 1、2 張：ChatGPT 帳號的登入、切換、查看、登出與 token 更新。全部 diff 已讀完（4 份部分、46 個檔），並與 REQ-324 驗收標準 AC-01～15、17 及合併單說明對檢。

判定依據：
- 授權請求：client_id=dynamic_agent_client、PKCE S256、state/nonce/verifier 每次重新產生、redirect_uri 固定 127.0.0.1 並先監聽後開瀏覽器、首次 agent_name_hint=ommd、再次登入使用保存的 client_id 且不送 agent_name_hint（authorize.rs）。
- 回呼檢查：順序固定為 state → error → code → client_id；access_denied 不換取；首次無 client_id 或與再次登入保存的不同皆拒絕（authorize.rs accept）。
- 身分驗證：JWKS RS256 簽章驗證後再解析 claims；檢查 iss、aud（字串或單元素陣列等於 client_id）、exp（+60 秒容差）、nonce、非空 sub；任何不符不寫入憑證，且失敗路徑不觸及 store.update，既有內容逐位元不變（id_token.rs、sign_in.rs）。
- 憑證保存：~/.ommd/.chatgpt.json（檔案 0600、目錄 0700）、與 .credentials.json 分離、同一 (client_id, subject) 取代、相同電子郵件的多個身分並存、flock 跨行程獨占、change 回錯誤時檔案不變（accounts.rs）。
- 登入入口：ommd auth login --provider chatgpt 與互動 /login（清單第 2 項 Continue with ChatGPT）、/logout chatgpt、不帶 --provider 的 /logout 也包含 ChatGPT、auth status 輸出 chatgptAccounts（沒有帳號時該欄位不輸出）（cli commands、slash_commands、interactive/auth_command、status）。
- 更新/登出：剩餘 300 秒內更新、每次換發新 refresh token、檔案鎖＋獨立 tokio 工作（呼叫端取消後仍存檔/清除）、invalid_grant 等清除 token 並保留 client_id 與提示重新登入、503/網路錯誤保留憑證、撤銷失敗仍清除本機並回報未確認（refresh.rs、sign_out.rs）。
- 無瀏覽器/遠端主機：先印授權網址與含實際 port 的 ssh -L 做法，再列貼上回呼網址的備用做法，並註明並非 OpenAI 記載；貼上網址經完整 FR-324-08／09 檢查，state 錯誤拒絕且憑證不變（chatgpt.rs、login.rs accept_pasted、paste.rs）。
- 測試：sa366_auth_chatgpt 10 項＋sa366_session_login 8 項共 18 項以本機假伺服器與假 token 執行，不連線 OpenAI；合併單列出的 CI 結果（sa366_ 18、d258_ 20、sa064_ 5、d242_ 36、agent --lib 1735）已在同一 head 通過。AC-16 真實帳號驗收由 PM 排程，OQ-3 裁決：AC-01～15 與 17 通過即可合入，docs/usage.md 已標「尚未以真實帳號驗證」。

流程核對：無 scripts／hooks／.claude／.github／AGENTS.md 變更；無巢狀重複目錄、備份／暫存檔、衝突標記；crates/ 外無 .rs；旗標列出的「憑證」項皆為測試夾具（sk-fake-sa366-…、FAKE-CHATGPT-TOKEN、JWT 拆三段儲存的 id_tokens.json），非真實憑證；docs/usage.md:4754 為既存內容，不在本 diff 範圍。

備註：
- 貼上回呼網址為 OQ-2 已裁決保留的備用做法，非 OpenAI 官方記載，文件已註明。
- Windows 貼上輸入與真實帳號登入（AC-16）尚未實測；已以「未實測」標示，不阻合入。
- 第 3 張（模型清單、Responses 協定差異、訂閱額度執行）不在本 PR 範圍，未實作，與文件／SWE 筆記「尚未做」一致。
