**Task ID:** PR-462-review
**From:** 推進器（review-start.sh，自動）
**To:** review（非常駐 tab）
**Background:** 任務 SA-221 的 PR #462（swe 分支 `SA-221-swe-20261920`）等 review（作者、審查者、合併者分開：你只審，合併由 platform 經腳本或使用者執行）。CI 的 build／test／lint 與 merge-guard 由腳本另外判定。你的判定決定是否合入 main：PASS → platform 以腳本用 merge commit 合併（碰資源類／策略面則改由使用者在 GitHub 合併）；FAIL → 退回該任務在原分支修正後重推。
**PR head：** 69635a5b1d97f0cc2a3a4c1d78d9015c28bcff62
**Scope:** 只審查、只讀。你只有 Read／Grep／Glob 與 Edit（權限只允許 Edit 本單；其他工具與寫入一律被拒、不會詢問）；唯一可寫的是本單最後的 Reply 區。審查資料都在 /home/ubuntu/Workspace/oh-my-moda/docs/coordination/.review/PR-462/。review tab 不需回報 AGENTS.md hash（非常駐工具角色）。

## 本批任務
| Task ID | 合併單（含驗收條件） | 任務完整 diff（依序讀完） | 新增／刪除行 |
|---|---|---|---|
| SA-221 | /home/ubuntu/Workspace/oh-my-moda/handoff/SA-221-merge-platform.md | /home/ubuntu/Workspace/oh-my-moda/docs/coordination/.review/PR-462/PR.diff | 851／110 |

**Steps:**（每步用真的 tool 呼叫；不載入其他 skill）
1. Read /home/ubuntu/Workspace/oh-my-moda/docs/coordination/.review/PR-462/checks.md 與 /home/ubuntu/Workspace/oh-my-moda/docs/coordination/.review/PR-462/files.txt：記下自動檢查列出的項目與改了哪些檔。
2. Read 上表的 PR 紀錄（swe 寫的說明與驗收條件、REQ 編號）；有 REQ 編號就用 Grep（pattern `REQ-<編號>`，path /home/ubuntu/Workspace/oh-my-moda/oh-my-moda/docs/requirements/sa，files_with_matches）找到檔案後 Read 其功能描述與驗收條件。
3. Read 上表列出的 diff 檔，全部讀完（檔案長就用 offset 分段讀到結尾）。
4. 核對：改動是否符合驗收條件與 REQ；有無明顯正確性 bug（邏輯錯、panic／unwrap 於使用者輸入、錯誤被吞掉）、刪掉既有行為、與任務無關的改動、改 scripts／hooks、備份暫存檔、巢狀重複目錄、crates/ 外不會編譯的 .rs、憑證。有疑義但不確定是缺陷 → 分類寫「需求待釐清」。
5. 用 Edit 在本單最後一行（Reply 標題行，括號註明判定寫在此行之後）之後寫判定（old_string＝Read 本單取得的最後一行，逐字複製；全檔只有它是完整的標題行）。格式：「**Head：** <PR head 40 位>」下一行「**Review：** PASS」或「**Review：** FAIL」（全單各一行、不放在 ``` 區塊或 > 引用內）；FAIL 時每個有問題的任務一行「- <TaskID>｜實作缺陷｜<理由>」或「- <TaskID>｜需求待釐清｜<理由>」（沒問題的任務不列，摘要寫成一般段落、不用清單符號）。Head 照抄 `69635a5b1d97f0cc2a3a4c1d78d9015c28bcff62`（40 位，不可縮短）。要改判定就 Edit 原有的兩行，不要再加一組。
6. Read /home/ubuntu/Workspace/oh-my-moda/handoff/PR-462-review.md（offset 用最後 20 行）確認判定格式正確。完成後本輪結束：不 prompt 任何人；推進器讀到判定會自動處理並關本 tab。

## Reply（review 判定寫在此行之後）
**Head：** 69635a5b1d97f0cc2a3a4c1d78d9015c28bcff62
**Review：** PASS

SA-221 改動對應 rc.6 FAIL 的 #2 #3 #4 #5 #9 與 REQ-221 AC-221-01～09。(1) 請求路徑與 status 共用解析器：新增 `oh_my_moda_config::credentials::resolve_with`，順序為設定檔 `providers.<id>.apiKey`／`model.api_key` > 憑證庫（OAuth／Device 先於 ApiKey）> `OMMD_AUTH_TOKEN`／`OMMD_API_KEY`／`MODA_API_KEY`，符合 FR-221-08。`Settings::model_api_key()` 與 `auth::resolve_auth_source` 都走這個解析器，status 回報的 source 就是實際送出金鑰的來源。(2) `build_model` 改用 `with_key_resolver`，每次請求重新解析金鑰，`get_api_key` 也在 `generate_with_events` 與 `list_models` 路徑呼叫 resolver，所以登入／登出在同一 session 立即生效（FR-221-07）。(3) 憑證庫改為 `~/.ommd/.credentials.json`（0600／0700）；讀取時相容舊 `~/.moda/auth.json`，`AuthManager::new` 以原子寫入搬移後刪除舊檔（FR-221-09）。(4) 無金鑰錯誤改走 `missing_key_error()`，提示 `ommd auth login`／`/login`，訊息只含 host（AC-221-02）。(5) `activeProvider` 回傳 provider id `moda`；`loggedIn` 移除 `|| !credentials.is_empty()`，與 method／source 一致（FR-221-06）。repo 內 `active_provider` 的其他呼叫與測試都預期 "moda"，與 main D-064 的取捨已在 PR 說明交代。(6) TTY `auth login` 的不回顯提示寫到 stderr（FR-221-02）。(7) 新增 `/login`、`/logout` 兩個分支，位在 SkillManager match 中 `Unknown command` 之前；互動模式是 cooked mode 逐行 `read_line`，`/login` 直接讀 stdin、在 TTY 關閉 ECHO 的做法可行，金鑰不進輸出與輸入列（NFR-221-01），測試以閉包注入，不寫真實檔案。整合測試 `sa221_auth_request_path.rs` 用只接受隨機金鑰 K 的 127.0.0.1 stub 做黑箱驗證，涵蓋 AC-221-02／03／04(a)(b)／05／06 與舊檔遷移。自動檢查只列出 `docs/notes/swe/SA-221.md`（swe 筆記，與任務相關）；沒有改到 scripts／hooks、沒有備份檔、巢狀目錄或憑證。非阻擋觀察：`with_echo_disabled` 在 f 期間收到 SIGINT 直接終止時，不會還原 ECHO；remote_control 路徑觸發 `/login` 會阻塞在讀本機 stdin。兩者都不在本輪驗收範圍。
