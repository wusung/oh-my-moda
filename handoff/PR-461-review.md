**Task ID:** PR-461-review
**From:** 推進器（review-start.sh，自動）
**To:** review（非常駐 tab）
**Background:** 任務 D-053 的 PR #461（swe 分支 `D-053-swe-20261922`）等 review（作者、審查者、合併者分開：你只審，合併由 platform 經腳本或使用者執行）。CI 的 build／test／lint 與 merge-guard 由腳本另外判定。你的判定決定是否合入 main：PASS → platform 以腳本用 merge commit 合併（碰資源類／策略面則改由使用者在 GitHub 合併）；FAIL → 退回該任務在原分支修正後重推。
**PR head：** 5c6929c8b8627a2094ccb6c49e0e07100bbcb9de
**Scope:** 只審查、只讀。你只有 Read／Grep／Glob 與 Edit（權限只允許 Edit 本單；其他工具與寫入一律被拒、不會詢問）；唯一可寫的是本單最後的 Reply 區。審查資料都在 /home/ubuntu/Workspace/oh-my-moda/docs/coordination/.review/PR-461/。review tab 不需回報 AGENTS.md hash（非常駐工具角色）。

## 本批任務
| Task ID | 合併單（含驗收條件） | 任務完整 diff（依序讀完） | 新增／刪除行 |
|---|---|---|---|
| D-053 | /home/ubuntu/Workspace/oh-my-moda/handoff/D-053-merge-platform.md | /home/ubuntu/Workspace/oh-my-moda/docs/coordination/.review/PR-461/PR.diff | 805／71 |

**Steps:**（每步用真的 tool 呼叫；不載入其他 skill）
1. Read /home/ubuntu/Workspace/oh-my-moda/docs/coordination/.review/PR-461/checks.md 與 /home/ubuntu/Workspace/oh-my-moda/docs/coordination/.review/PR-461/files.txt：記下自動檢查列出的項目與改了哪些檔。
2. Read 上表的 PR 紀錄（swe 寫的說明與驗收條件、REQ 編號）；有 REQ 編號就用 Grep（pattern `REQ-<編號>`，path /home/ubuntu/Workspace/oh-my-moda/oh-my-moda/docs/requirements/sa，files_with_matches）找到檔案後 Read 其功能描述與驗收條件。
3. Read 上表列出的 diff 檔，全部讀完（檔案長就用 offset 分段讀到結尾）。
4. 核對：改動是否符合驗收條件與 REQ；有無明顯正確性 bug（邏輯錯、panic／unwrap 於使用者輸入、錯誤被吞掉）、刪掉既有行為、與任務無關的改動、改 scripts／hooks、備份暫存檔、巢狀重複目錄、crates/ 外不會編譯的 .rs、憑證。有疑義但不確定是缺陷 → 分類寫「需求待釐清」。
5. 用 Edit 在本單最後一行（Reply 標題行，括號註明判定寫在此行之後）之後寫判定（old_string＝Read 本單取得的最後一行，逐字複製；全檔只有它是完整的標題行）。格式：「**Head：** <PR head 40 位>」下一行「**Review：** PASS」或「**Review：** FAIL」（全單各一行、不放在 ``` 區塊或 > 引用內）；FAIL 時每個有問題的任務一行「- <TaskID>｜實作缺陷｜<理由>」或「- <TaskID>｜需求待釐清｜<理由>」（沒問題的任務不列，摘要寫成一般段落、不用清單符號）。Head 照抄 `5c6929c8b8627a2094ccb6c49e0e07100bbcb9de`（40 位，不可縮短）。要改判定就 Edit 原有的兩行，不要再加一組。
6. Read /home/ubuntu/Workspace/oh-my-moda/handoff/PR-461-review.md（offset 用最後 20 行）確認判定格式正確。完成後本輪結束：不 prompt 任何人；推進器讀到判定會自動處理並關本 tab。

## Reply（review 判定寫在此行之後）
**Head：** 5c6929c8b8627a2094ccb6c49e0e07100bbcb9de
**Review：** PASS

D-053 對照 lead 裁決 1～6 與驗收 (a)～(g) 全數落實：local scope 改由 config/local_store.rs 寫 ~/.ommd.json 的 projects.<cwd>.mcpServers（讀→改→寫保留其他鍵、同目錄暫存檔＋rename、0600、projects 非物件時拒絕覆寫），全程不碰 ~/.claude.json；project 維持 ./.mcp.json，user 未動；config/compat.rs 讀取 type 優先、沒有才讀 transport，寫入只用 type；reset-project-choices 改為只處理 Scope::Project；add/websocket.rs 在 parse_transport 前拒絕 ws/wss/websocket 與 ws(s):// 目標；oauth_discovery.rs 走 RFC 9728 → RFC 8414，用 oh_my_moda_model::tls::client_builder()，任何失敗（含 URL 無效、404、缺 authorization_endpoint）都退回 <server>/oauth/authorize 並寫 stderr，token 端點同樣退回原本的 <server>/oauth/token，舊行為保留；--no-browser 實際生效，browser.rs 只 spawn 不等待、失敗退回印 URL。parse_kv_list 抽出後行為等價（collect 到 BTreeMap，後值覆蓋前值，與原迴圈 insert 相同）。已到 worktree 查證：commands/mcp 以外沒有程式讀 .mcp.json 或 list_all／load_config，所以 local 搬到 ~/.ommd.json、欄位改名 type 都不會讓執行期載入失效（執行期載入 local 已在 PR 註明不在範圍）。既有單元測試改用 project scope，避免寫到真實 HOME；整合測試用 tempdir HOME 與 127.0.0.1 stub。docs/notes/swe/D-053.md 符合 repo 根 docs/notes/swe/ 既有慣例。沒有改 scripts／hooks，沒有備份檔、巢狀目錄或憑證，也沒看到使用者輸入路徑上的 unwrap/panic（save_to 的 expect 已由 read_state 保證根節點是物件）。非阻擋觀察：原本存在 ./.mcp.json 的 local 伺服器升級後會改顯示為 project scope，不會遺失；若要讓使用者知道，可在 release note 註明。
