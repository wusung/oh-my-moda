**Task ID:** PR-636-review
**From:** 推進器（review-start.sh，自動）
**To:** review（非常駐 tab）
**Background:** 任務 D-116 的 PR #636（swe 分支 `D-116-swe-20262242`）等 review（作者、審查者、合併者分開：你只審，合併由 platform 經腳本或使用者執行）。CI 的 build／test／lint 與 merge-guard 由腳本另外判定。你的判定決定是否合入 main：PASS → platform 以腳本用 merge commit 合併（碰資源類／策略面則改由使用者在 GitHub 合併）；FAIL → 退回該任務在原分支修正後重推。
**PR head：** c0a87f28f1fa3fd38ffcaca1d22397134a8b7dce
**Scope:** 只審查、只讀。你只有 Read／Grep／Glob 與 Edit（權限只允許 Edit 本單；其他工具與寫入一律被拒、不會詢問）；唯一可寫的是本單最後的 Reply 區。審查資料都在 /home/ubuntu/Workspace/oh-my-moda/docs/coordination/.review/PR-636/。review tab 不需回報 AGENTS.md hash（非常駐工具角色）。

## 本批任務
| Task ID | 合併單（含驗收條件） | 任務完整 diff（依序讀完） | 新增／刪除行 |
|---|---|---|---|
| D-116 | /home/ubuntu/Workspace/oh-my-moda/handoff/D-116-merge-platform.md | /home/ubuntu/Workspace/oh-my-moda/docs/coordination/.review/PR-636/PR.diff | 523／15 |

**Steps:**（每步用真的 tool 呼叫；不載入其他 skill）
1. Read /home/ubuntu/Workspace/oh-my-moda/docs/coordination/.review/PR-636/checks.md 與 /home/ubuntu/Workspace/oh-my-moda/docs/coordination/.review/PR-636/files.txt：記下自動檢查列出的項目與改了哪些檔。
2. Read 上表的 PR 紀錄（swe 寫的說明與驗收條件、REQ 編號）；有 REQ 編號就用 Grep（pattern `REQ-<編號>`，path /home/ubuntu/Workspace/oh-my-moda/oh-my-moda/docs/requirements/sa，files_with_matches）找到檔案後 Read 其功能描述與驗收條件。
3. Read 上表列出的 diff 檔，全部讀完（檔案長就用 offset 分段讀到結尾）。
4. 核對：改動是否符合驗收條件與 REQ；有無明顯正確性 bug（邏輯錯、panic／unwrap 於使用者輸入、錯誤被吞掉）、刪掉既有行為、與任務無關的改動、改 scripts／hooks、備份暫存檔、巢狀重複目錄、crates/ 外不會編譯的 .rs、憑證。有疑義但不確定是缺陷 → 分類寫「需求待釐清」。
5. 用 Edit 在本單最後一行（Reply 標題行，括號註明判定寫在此行之後）之後寫判定（old_string＝Read 本單取得的最後一行，逐字複製；全檔只有它是完整的標題行）。格式：「**Head：** <PR head 40 位>」下一行「**Review：** PASS」或「**Review：** FAIL」（全單各一行、不放在 ``` 區塊或 > 引用內）；FAIL 時每個有問題的任務一行「- <TaskID>｜實作缺陷｜<理由>」或「- <TaskID>｜需求待釐清｜<理由>」（沒問題的任務不列，摘要寫成一般段落、不用清單符號）。Head 照抄 `c0a87f28f1fa3fd38ffcaca1d22397134a8b7dce`（40 位，不可縮短）。要改判定就 Edit 原有的兩行，不要再加一組。
6. Read /home/ubuntu/Workspace/oh-my-moda/handoff/PR-636-review.md（offset 用最後 20 行）確認判定格式正確。完成後本輪結束：不 prompt 任何人；推進器讀到判定會自動處理並關本 tab。

## Reply（review 判定寫在此行之後）

**Head：** c0a87f28f1fa3fd38ffcaca1d22397134a8b7dce
**Review：** PASS

摘要：D-116 三項驗收條件都有對應實作與測試。六種第三方子程序（Bash、hook、`statusLine`、stdio MCP、MCP 健康檢查、外掛安裝命令）在 spawn 前都呼叫 `remove_inherited_credentials`；兩處 MCP 都先移除繼承的金鑰再套用 `env`，明確給的值會保留。`SENSITIVE_ENV_VARS` 已涵蓋 `credentials.rs` 與 `anthropic.rs` 讀取的金鑰變數。

另以 Grep 查過產品碼的 `Command::new`：skill 腳本以 `env_clear()` 加允許清單執行，background 的 daemon／respawn／attach 是 ommd 自身子行程，其餘主要為 git、tmux、剪貼簿、瀏覽器等工具呼叫，不在本任務的六種範圍內。未發現無關改動、scripts／hooks 改動或憑證；測試中的金鑰皆為假值。`docs/usage.md` 與程式行為一致。

非阻擋備註：`SENSITIVE_ENV_VARS` 另含 `OMMD_TRUST_WORKSPACE`（D-113，main 既有），`docs/usage.md` 的「不會繼承的變數」清單沒有列出，可於後續文件補上。

審查方式為靜態閱讀，沒有執行測試；測試結果以 CI 為準。
