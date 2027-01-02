**Task ID:** PR-1230-review
**From:** 推進器（review-start.sh，自動）
**To:** review（非常駐 tab）
**Background:** 任務 SA-440 的 PR #1230（swe 分支 `SA-440-swe-20263029`）等 review（作者、審查者、合併者分開：你只審，合併由 platform 經腳本或使用者執行）。CI 的 build／test／lint 與 merge-guard 由腳本另外判定。你的判定決定是否合入 main：PASS → platform 以腳本用 merge commit 合併（碰資源類／策略面則改由使用者在 GitHub 合併）；FAIL → 退回該任務在原分支修正後重推。
**PR head：** cb84feedc1cccad24d83605a1cc00682f6088bcd
**Scope:** 只審查、只讀。你只有 Read／Grep／Glob 與 Edit（權限只允許 Edit 本單；其他工具與寫入一律被拒、不會詢問）；唯一可寫的是本單最後的 Reply 區。審查資料都在 /home/ubuntu/Workspace/oh-my-moda/docs/coordination/.review/PR-1230/。review tab 不需回報 AGENTS.md hash（非常駐工具角色）。

## 本批任務
| Task ID | 合併單（含驗收條件） | 任務完整 diff（依序讀完） | 新增／刪除行 |
|---|---|---|---|
| SA-440 | /home/ubuntu/Workspace/oh-my-moda/handoff/SA-440-merge-platform.md | /home/ubuntu/Workspace/oh-my-moda/docs/coordination/.review/PR-1230/PR.diff | 714／5 |

**Steps:**（每步用真的 tool 呼叫；不載入其他 skill）
1. Read /home/ubuntu/Workspace/oh-my-moda/docs/coordination/.review/PR-1230/checks.md 與 /home/ubuntu/Workspace/oh-my-moda/docs/coordination/.review/PR-1230/files.txt：記下自動檢查列出的項目與改了哪些檔。
2. Read 上表的 PR 紀錄（swe 寫的說明與驗收條件、REQ 編號）；有 REQ 編號就用 Grep（pattern `REQ-<編號>`，path /home/ubuntu/Workspace/oh-my-moda/oh-my-moda/docs/requirements/sa，files_with_matches）找到檔案後 Read 其功能描述與驗收條件。
3. Read 上表列出的 diff 檔，全部讀完（檔案長就用 offset 分段讀到結尾）。
4. 核對：改動是否符合驗收條件與 REQ；有無明顯正確性 bug（邏輯錯、panic／unwrap 於使用者輸入、錯誤被吞掉）、刪掉既有行為、與任務無關的改動、改 scripts／hooks、備份暫存檔、巢狀重複目錄、crates/ 外不會編譯的 .rs、憑證。不確定是否為缺陷 → 寫進 Reply 的「**備註：**」區並判 PASS，不列 FAIL。以「測試會失敗」作為 FAIL 理由前，先查同一 head 的 CI 結果；CI 已顯示該測試 PASS，則不得以此為 FAIL 理由；CI 尚未跑完則等 CI 結果。
5. 用 Edit 在本單最後一行（Reply 標題行，括號註明判定寫在此行之後）之後寫判定（old_string＝Read 本單取得的最後一行，逐字複製；全檔只有它是完整的標題行）。格式：「**Head：** <PR head 40 位>」下一行「**Review：** PASS」或「**Review：** FAIL」（全單各一行、不放在 ``` 區塊或 > 引用內）；FAIL 時每個有問題的任務一行「- <TaskID>｜實作缺陷｜<理由>」或「- <TaskID>｜需求待釐清｜<理由>」（沒問題的任務不列，摘要寫成一般段落、不用清單符號）；判定標準：只有可重現的缺陷（寫出輸入／狀態→錯誤結果與 file:line）、未達成的驗收條件（引用條文）、安全或資料遺失問題、違反產品原則或 CI 必要規範、會讓流程腳本讀錯的文件內容（例：合併衝突標記）才 FAIL；其餘（文件小錯、設計取捨、既存問題、推測性風險）寫在 Reply 最後的「**備註：**」區（每條一行「- …」，不用 ｜ 格式）並判 PASS。宣稱「缺少／未列」前須 Grep 查證（含交接單與同號的多個 REQ 檔）。。Head 照抄 `cb84feedc1cccad24d83605a1cc00682f6088bcd`（40 位，不可縮短）。要改判定就 Edit 原有的兩行，不要再加一組。
6. Read /home/ubuntu/Workspace/oh-my-moda/handoff/PR-1230-review.md（offset 用最後 20 行）確認判定格式正確。完成後本輪結束：不 prompt 任何人；推進器讀到判定會自動處理並關本 tab。

## Reply（review 判定寫在此行之後）
**Head：** cb84feedc1cccad24d83605a1cc00682f6088bcd
**Review：** FAIL
- SA-440｜實作缺陷｜新檔於符號連結位置未被拒絕（即 PR 自述仍需修正的 `sa440_target_swap::new_file_at_symlink_location_is_refused`，sa440_target_swap.rs:358-369）：`record_write_pin`（tool_call.rs:149-164）對寫入目標本身是符號連結的情況仍會記錄 pin（相對連結），或因 `resolve_links`（pinned.rs:518-554）解析後目標不存在而不記 pin，導致 `pinned_check`（pinned.rs:565-627）對「新檔位置已是連結」回傳 `Ok(())`，寫入得穿透/建立於連結目標。輸入：`write` 至 `new.txt`，核准前 `proj/new.txt` 已是符號連結；預期：拒絕並回覆含「refusing」的訊息，連結目標內容不變（FR-250-03-11、AC-250-03-11、SA-440 任務目標）；實際：不拒絕，驗收條件未達成。修正僅針對連結目標為絕對路徑的情況不記 pin，相對連結仍會落入 pin 比對命中而放行，未消除該缺陷。
**備註：**
- 其餘 sa440_ 情境（寫入／Edit／NotebookEdit 核准後換成指向工作目錄外檔案的連結、父目錄換成連結、判定前即存在 hard link 的對照）與 `pinned.rs` 單元測試（regular 匹配、外部連結、父目錄連結、hard link 換檔、判定時 hard link、新檔於外部連結位置、FIFO）邏輯正確；d134 工作目錄內合法連結寫入仍由 pin 比對放行，未回歸。
- merge 單引用的 CI 證據（run 53230243248 sa440_ 8 passed／0 failed；run 53230484513 pinned 7 passed／0 failed）本單無法獨立重跑（本單唯讀、不跑 cargo）；若該 CI 確為本 head cb84feedc 之綠燈，則與上述程式碼逐讀矛盾，建議平台先澄清 CI head 後再重推修正。
- `loop_.rs` 新增 `pinned: PinnedTable` 欄位；`AgenticLoop` 其它建構處（含測試）是否補齊，未由本單獨立編譯驗證。
- `record_write_pin`/`pinned_check` 僅 `#[cfg(unix)]` 記錄與比對，非 Unix 平台不記 pin 並放行，可接受。
