**Task ID:** PR-273-review
**From:** 推進器（review-start.sh，自動）
**To:** review（非常駐 tab）
**Background:** 任務 SA-095 的 PR #273（swe 分支 `SA-095-swe-20261602`）等 review（作者、審查者、合併者分開：你只審，合併由 platform 經腳本或使用者執行）。CI 的 build／test／lint 與 merge-guard 由腳本另外判定。你的判定決定是否合入 main：PASS → platform 以腳本用 merge commit 合併（碰資源類／策略面則改由使用者在 GitHub 合併）；FAIL → 退回該任務在原分支修正後重推。
**PR head：** 175f4a8d384d77243466064e41e1399053521074
**Scope:** 只審查、只讀。你只有 Read／Grep／Glob／Edit／Write；唯一可寫的是本單最後的 Reply 區。審查資料都在 /home/ubuntu/Workspace/oh-my-moda/docs/coordination/.review/PR-273/。review tab 不需回報 AGENTS.md hash（非常駐工具角色）。

## 本批任務
| Task ID | 合併單（含驗收條件） | 任務完整 diff（依序讀完） | 新增／刪除行 |
|---|---|---|---|
| SA-095 | /home/ubuntu/Workspace/oh-my-moda/handoff/SA-095-merge-platform.md | /home/ubuntu/Workspace/oh-my-moda/docs/coordination/.review/PR-273/PR.diff | 672／38 |

**Steps:**（每步用真的 tool 呼叫；不載入其他 skill）
1. Read /home/ubuntu/Workspace/oh-my-moda/docs/coordination/.review/PR-273/checks.md 與 /home/ubuntu/Workspace/oh-my-moda/docs/coordination/.review/PR-273/files.txt：記下自動檢查列出的項目與改了哪些檔。
2. Read 上表的 PR 紀錄（swe 寫的說明與驗收條件、REQ 編號）；有 REQ 編號就用 Grep（pattern `REQ-<編號>`，path /home/ubuntu/Workspace/oh-my-moda/oh-my-moda/docs/requirements/sa，files_with_matches）找到檔案後 Read 其功能描述與驗收條件。
3. Read 上表列出的 diff 檔，全部讀完（檔案長就用 offset 分段讀到結尾）。
4. 核對：改動是否符合驗收條件與 REQ；有無明顯正確性 bug（邏輯錯、panic／unwrap 於使用者輸入、錯誤被吞掉）、刪掉既有行為、與任務無關的改動、改 scripts／hooks、備份暫存檔、巢狀重複目錄、crates/ 外不會編譯的 .rs、憑證。有疑義但不確定是缺陷 → 分類寫「需求待釐清」。
5. 用 Edit 在本單最後一行（Reply 標題行，括號註明判定寫在此行之後）之後寫判定（old_string＝Read 本單取得的最後一行，逐字複製；全檔只有它是完整的標題行）。格式：「**Head：** <PR head 40 位>」下一行「**Review：** PASS」或「**Review：** FAIL」（全單各一行、不放在 ``` 區塊或 > 引用內）；FAIL 時每個有問題的任務一行「- <TaskID>｜實作缺陷｜<理由>」或「- <TaskID>｜需求待釐清｜<理由>」（沒問題的任務不列，摘要寫成一般段落、不用清單符號）。Head 照抄 `175f4a8d384d77243466064e41e1399053521074`（40 位，不可縮短）。要改判定就 Edit 原有的兩行，不要再加一組。
6. Read /home/ubuntu/Workspace/oh-my-moda/handoff/PR-273-review.md（offset 用最後 20 行）確認判定格式正確。完成後本輪結束：不 prompt 任何人；推進器讀到判定會自動處理並關本 tab。

## Reply（review 判定寫在此行之後）

**Head：** 175f4a8d384d77243466064e41e1399053521074
**Review：** PASS

SA-095：三項先前審查失敗均已修正（selected() 改用 find_exact 大小寫敏感比對，拼錯退回 Default；Agent::new 從 settings.outputStyle 種子 selected，使 .claude/settings.local.json 的 outputStyle 在新會話生效；system_prompt_parts 依 keep-coding-instructions 與風格來源決定是否保留內建 SWE 指令），並新增對應測試（selected_is_case_sensitive、settings 種子、錯誤大小寫退回 Default、keep-coding-instructions false/true）。FR-075-01~07 與 AC-075-01~06 均已覆蓋。未動到 scripts／hooks／.claude／.github／AGENTS.md；無備份暫存檔、巢狀重複目錄、crates/ 外 .rs 或憑證；docs/notes/swe/SA-095.md 為本單預期的 sweep 筆記。agent.rs 匯入的 DEFAULT_STYLE 似乎未使用，僅屬編譯警告（工作區無 deny(warnings)），不影響合併。
