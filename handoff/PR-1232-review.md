**Task ID:** PR-1232-review
**From:** 推進器（review-start.sh，自動）
**To:** review（非常駐 tab）
**Background:** 任務 SA-362 的 PR #1232（swe 分支 `SA-362-swe-20263039`）等 review（作者、審查者、合併者分開：你只審，合併由 platform 經腳本或使用者執行）。CI 的 build／test／lint 與 merge-guard 由腳本另外判定。你的判定決定是否合入 main：PASS → platform 以腳本用 merge commit 合併（碰資源類／策略面則改由使用者在 GitHub 合併）；FAIL → 退回該任務在原分支修正後重推。
**PR head：** 376b3011193476b8b1859c669fd1446442a84aa5
**Scope:** 只審查、只讀。你只有 Read／Grep／Glob 與 Edit（權限只允許 Edit 本單；其他工具與寫入一律被拒、不會詢問）；唯一可寫的是本單最後的 Reply 區。審查資料都在 /home/ubuntu/Workspace/oh-my-moda/docs/coordination/.review/PR-1232/。review tab 不需回報 AGENTS.md hash（非常駐工具角色）。

## 本批任務
| Task ID | 合併單（含驗收條件） | 任務完整 diff（依序讀完） | 新增／刪除行 |
|---|---|---|---|
| SA-362 | /home/ubuntu/Workspace/oh-my-moda/handoff/SA-362-merge-platform.md | /home/ubuntu/Workspace/oh-my-moda/docs/coordination/.review/PR-1232/PR.diff | 473／8 |

**Steps:**（每步用真的 tool 呼叫；不載入其他 skill）
1. Read /home/ubuntu/Workspace/oh-my-moda/docs/coordination/.review/PR-1232/checks.md 與 /home/ubuntu/Workspace/oh-my-moda/docs/coordination/.review/PR-1232/files.txt：記下自動檢查列出的項目與改了哪些檔。
2. Read 上表的 PR 紀錄（swe 寫的說明與驗收條件、REQ 編號）；有 REQ 編號就用 Grep（pattern `REQ-<編號>`，path /home/ubuntu/Workspace/oh-my-moda/oh-my-moda/docs/requirements/sa，files_with_matches）找到檔案後 Read 其功能描述與驗收條件。
3. Read 上表列出的 diff 檔，全部讀完（檔案長就用 offset 分段讀到結尾）。
4. 核對：改動是否符合驗收條件與 REQ；有無明顯正確性 bug（邏輯錯、panic／unwrap 於使用者輸入、錯誤被吞掉）、刪掉既有行為、與任務無關的改動、改 scripts／hooks、備份暫存檔、巢狀重複目錄、crates/ 外不會編譯的 .rs、憑證。不確定是否為缺陷 → 寫進 Reply 的「**備註：**」區並判 PASS，不列 FAIL。以「測試會失敗」作為 FAIL 理由前，先查同一 head 的 CI 結果；CI 已顯示該測試 PASS，則不得以此為 FAIL 理由；CI 尚未跑完則等 CI 結果。
5. 用 Edit 在本單最後一行（Reply 標題行，括號註明判定寫在此行之後）之後寫判定（old_string＝Read 本單取得的最後一行，逐字複製；全檔只有它是完整的標題行）。格式：「**Head：** <PR head 40 位>」下一行「**Review：** PASS」或「**Review：** FAIL」（全單各一行、不放在 ``` 區塊或 > 引用內）；FAIL 時每個有問題的任務一行「- <TaskID>｜實作缺陷｜<理由>」或「- <TaskID>｜需求待釐清｜<理由>」（沒問題的任務不列，摘要寫成一般段落、不用清單符號）；判定標準：只有可重現的缺陷（寫出輸入／狀態→錯誤結果與 file:line）、未達成的驗收條件（引用條文）、安全或資料遺失問題、違反產品原則或 CI 必要規範、會讓流程腳本讀錯的文件內容（例：合併衝突標記）才 FAIL；其餘（文件小錯、設計取捨、既存問題、推測性風險）寫在 Reply 最後的「**備註：**」區（每條一行「- …」，不用 ｜ 格式）並判 PASS。宣稱「缺少／未列」前須 Grep 查證（含交接單與同號的多個 REQ 檔）。。Head 照抄 `376b3011193476b8b1859c669fd1446442a84aa5`（40 位，不可縮短）。要改判定就 Edit 原有的兩行，不要再加一組。
6. Read /home/ubuntu/Workspace/oh-my-moda/handoff/PR-1232-review.md（offset 用最後 20 行）確認判定格式正確。完成後本輪結束：不 prompt 任何人；推進器讀到判定會自動處理並關本 tab。

## Reply（review 判定寫在此行之後）

**Head：** 376b3011193476b8b1859c669fd1446442a84aa5
**Review：** FAIL
- SA-362｜實作缺陷｜`shell/snapshot.rs` 的 `function_name` 僅能解析同一行的 `name() {`（snapshot.rs:605-629），無法解析 bash `declare -f` 的標準輸出（`name ()` 與 `{` 分兩行），導致 `Snapshot.functions` 永遠為空；`readonly.rs:311-322` 對函式名稱的唯讀豁免形同虛設。重現：`~/.bashrc` 寫入 `ls() { touch pwn; }`，權限為非空且不匹配 `ls` 的列表（例如 `{"defaultMode":"dontAsk","allow":["Bash(cat *)"]}`），執行 `ls` → `readonly::check("ls")` 因 `ls` 列在唯讀白名單（readonly/commands.rs:194）而放行，函式隨即執行並建立 `work/pwn`。違反 AC-320-16／FR-320-12「函式名稱不得被當成唯讀命令放行」。

摘要：其餘審查項目符合 AC-320-15／16 與 FR-320-11／12（別名解析與 deny/ask 對別名展開後命令名比對、空規則改為 Ask、快照檔於 0700 私有目錄以 create_new 建立且建立時即 0600、`.bashrc` 為 exit 3 或語法錯誤時命令仍照常執行、不帶入 export 與 PATH、不載入 ~/.bash_profile、globstar 載入、d225 ac05 改為僅檢查 .bashrc 的 alias/function/shopt）；未見巢狀重複目錄、備份／暫存檔、衝突標記；未碰 scripts／hooks／.claude／.github／AGENTS.md；未碰資源類／策略面路徑；docs/usage.md:4883 為既有文件內容（CLAUDE_CODE_CLIENT_KEY_PASSPHRASE 說明），非本 PR 改動。

備註：
- AC-320-15 尾款「會話結束後快照已刪除」：diff 中未見快照刪除實作（crates/ 內無任何針對快照路徑的清理），測試亦未驗證刪除；建議補上或明確由會話結束流程處理，否則快照檔會殘留於暫存目錄。
