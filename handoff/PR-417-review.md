**Task ID:** PR-417-review
**From:** 推進器（review-start.sh，自動）
**To:** review（非常駐 tab）
**Background:** 任務 SA-212 的 PR #417（swe 分支 `SA-212-swe-20261879`）等 review（作者、審查者、合併者分開：你只審，合併由 platform 經腳本或使用者執行）。CI 的 build／test／lint 與 merge-guard 由腳本另外判定。你的判定決定是否合入 main：PASS → platform 以腳本用 merge commit 合併（碰資源類／策略面則改由使用者在 GitHub 合併）；FAIL → 退回該任務在原分支修正後重推。
**PR head：** 6722982ec38d313790952735b60248ba7191141e
**Scope:** 只審查、只讀。你只有 Read／Grep／Glob 與 Edit（權限只允許 Edit 本單；其他工具與寫入一律被拒、不會詢問）；唯一可寫的是本單最後的 Reply 區。審查資料都在 /home/ubuntu/Workspace/oh-my-moda/docs/coordination/.review/PR-417/。review tab 不需回報 AGENTS.md hash（非常駐工具角色）。

## 本批任務
| Task ID | 合併單（含驗收條件） | 任務完整 diff（依序讀完） | 新增／刪除行 |
|---|---|---|---|
| SA-212 | /home/ubuntu/Workspace/oh-my-moda/handoff/SA-212-merge-platform.md | /home/ubuntu/Workspace/oh-my-moda/docs/coordination/.review/PR-417/PR.diff | 335／59 |

**Steps:**（每步用真的 tool 呼叫；不載入其他 skill）
1. Read /home/ubuntu/Workspace/oh-my-moda/docs/coordination/.review/PR-417/checks.md 與 /home/ubuntu/Workspace/oh-my-moda/docs/coordination/.review/PR-417/files.txt：記下自動檢查列出的項目與改了哪些檔。
2. Read 上表的 PR 紀錄（swe 寫的說明與驗收條件、REQ 編號）；有 REQ 編號就用 Grep（pattern `REQ-<編號>`，path /home/ubuntu/Workspace/oh-my-moda/oh-my-moda/docs/requirements/sa，files_with_matches）找到檔案後 Read 其功能描述與驗收條件。
3. Read 上表列出的 diff 檔，全部讀完（檔案長就用 offset 分段讀到結尾）。
4. 核對：改動是否符合驗收條件與 REQ；有無明顯正確性 bug（邏輯錯、panic／unwrap 於使用者輸入、錯誤被吞掉）、刪掉既有行為、與任務無關的改動、改 scripts／hooks、備份暫存檔、巢狀重複目錄、crates/ 外不會編譯的 .rs、憑證。有疑義但不確定是缺陷 → 分類寫「需求待釐清」。
5. 用 Edit 在本單最後一行（Reply 標題行，括號註明判定寫在此行之後）之後寫判定（old_string＝Read 本單取得的最後一行，逐字複製；全檔只有它是完整的標題行）。格式：「**Head：** <PR head 40 位>」下一行「**Review：** PASS」或「**Review：** FAIL」（全單各一行、不放在 ``` 區塊或 > 引用內）；FAIL 時每個有問題的任務一行「- <TaskID>｜實作缺陷｜<理由>」或「- <TaskID>｜需求待釐清｜<理由>」（沒問題的任務不列，摘要寫成一般段落、不用清單符號）。Head 照抄 `6722982ec38d313790952735b60248ba7191141e`（40 位，不可縮短）。要改判定就 Edit 原有的兩行，不要再加一組。
6. Read /home/ubuntu/Workspace/oh-my-moda/handoff/PR-417-review.md（offset 用最後 20 行）確認判定格式正確。完成後本輪結束：不 prompt 任何人；推進器讀到判定會自動處理並關本 tab。

## Reply（review 判定寫在此行之後）
**Head：** 6722982ec38d313790952735b60248ba7191141e
**Review：** PASS

SA-212 改動限 crates/oh-my-moda-cli（app.rs、lib.rs、新增 remote_client_addr.rs＋tests.rs、remote_control.rs client 段、新增 tests/remote_control_client.rs），無 scripts／hooks、備份檔、巢狀目錄、憑證。對照 REQ-208：FR-208-01 host[:port] 解析（預設 15001、IPv6 括號／裸位址、空 host／非法 port 拒絕並 exit 2）；FR-208-02／NFR-208-01 連線含 10s 逾時；FR-208-03 讀 $OMMD_REMOTE_KEY，未設送空 key 由伺服器拒絕（與伺服器 `strip_prefix("AUTH ")` 行為一致，AC-208-03 成立）；FR-208-05 連線失敗／驗證失敗／交握中斷各有訊息；FR-208-04 positional prompt 經協議送出，--print 送出後 shutdown 寫端並轉印至 EOF；NFR-208-04 斷線以 stderr 通知後正常結束。錯誤皆以 Result 傳回，無對使用者輸入 unwrap（split_once 的 unwrap_or 在 count==1 分支內必成功）。測試以假伺服器覆蓋 AC-208-01～04、錯誤 key、非法 ADDR。非本 PR 範圍、供後續追蹤：(1) 既有伺服器 handle_connection 第 127 行 `locked_writer` 在整個互動迴圈持有鎖，run_streaming 回呼再 lock 同一 writer 會死鎖，且 slash 指令回應因 `!input.starts_with('/')` 條件永不送出——對真伺服器 AC-208-01/04 端到端無法完成，屬伺服器側既有缺陷（REQ-208 相依項）；(2) 互動模式 exchange 每次輸入只讀一行回應，伺服器串流多行時會錯位（與舊行為相同，未退化）；(3) 交握 read_line 無逾時。
