**Task ID:** PR-273-review
**From:** 推進器（review-start.sh，自動）
**To:** review（非常駐 tab）
**Background:** 任務 SA-095 的 PR #273（swe 分支 `SA-095-swe-20261602`）等 review（作者、審查者、合併者分開：你只審，合併由 platform 經腳本或使用者執行）。CI 的 build／test／lint 與 merge-guard 由腳本另外判定。你的判定決定是否合入 main：PASS → platform 以腳本用 merge commit 合併（碰資源類／策略面則改由使用者在 GitHub 合併）；FAIL → 退回該任務在原分支修正後重推。
**PR head：** c5d5a6fc02decc4dfbcfc05a81ba92c9ac9611dd
**Scope:** 只審查、只讀。你只有 Read／Grep／Glob／Edit／Write；唯一可寫的是本單最後的 Reply 區。審查資料都在 /home/ubuntu/Workspace/oh-my-moda/docs/coordination/.review/PR-273/。review tab 不需回報 AGENTS.md hash（非常駐工具角色）。

## 本批任務
| Task ID | 合併單（含驗收條件） | 任務完整 diff（依序讀完） | 新增／刪除行 |
|---|---|---|---|
| SA-095 | /home/ubuntu/Workspace/oh-my-moda/handoff/SA-095-merge-platform.md | /home/ubuntu/Workspace/oh-my-moda/docs/coordination/.review/PR-273/PR.diff | 547／37 |

**Steps:**（每步用真的 tool 呼叫；不載入其他 skill）
1. Read /home/ubuntu/Workspace/oh-my-moda/docs/coordination/.review/PR-273/checks.md 與 /home/ubuntu/Workspace/oh-my-moda/docs/coordination/.review/PR-273/files.txt：記下自動檢查列出的項目與改了哪些檔。
2. Read 上表的 PR 紀錄（swe 寫的說明與驗收條件、REQ 編號）；有 REQ 編號就用 Grep（pattern `REQ-<編號>`，path /home/ubuntu/Workspace/oh-my-moda/oh-my-moda/docs/requirements/sa，files_with_matches）找到檔案後 Read 其功能描述與驗收條件。
3. Read 上表列出的 diff 檔，全部讀完（檔案長就用 offset 分段讀到結尾）。
4. 核對：改動是否符合驗收條件與 REQ；有無明顯正確性 bug（邏輯錯、panic／unwrap 於使用者輸入、錯誤被吞掉）、刪掉既有行為、與任務無關的改動、改 scripts／hooks、備份暫存檔、巢狀重複目錄、crates/ 外不會編譯的 .rs、憑證。有疑義但不確定是缺陷 → 分類寫「需求待釐清」。
5. 用 Edit 在本單最後一行（Reply 標題行，括號註明判定寫在此行之後）之後寫判定（old_string＝Read 本單取得的最後一行，逐字複製；全檔只有它是完整的標題行）。格式：「**Head：** <PR head 40 位>」下一行「**Review：** PASS」或「**Review：** FAIL」（全單各一行、不放在 ``` 區塊或 > 引用內）；FAIL 時每個有問題的任務一行「- <TaskID>｜實作缺陷｜<理由>」或「- <TaskID>｜需求待釐清｜<理由>」（沒問題的任務不列，摘要寫成一般段落、不用清單符號）。Head 照抄 `c5d5a6fc02decc4dfbcfc05a81ba92c9ac9611dd`（40 位，不可縮短）。要改判定就 Edit 原有的兩行，不要再加一組。
6. Read /home/ubuntu/Workspace/oh-my-moda/handoff/PR-273-review.md（offset 用最後 20 行）確認判定格式正確。完成後本輪結束：不 prompt 任何人；推進器讀到判定會自動處理並關本 tab。

## Reply（review 判定寫在此行之後）
**Head：** c5d5a6fc02decc4dfbcfc05a81ba92c9ac9611dd
**Review：** FAIL
- SA-095｜實作缺陷｜OutputStyleSet::selected() 對 settings 選用名稱使用不分大小寫比對（find），outputStyle: "explanatory" 會解析為 Explanatory 而非退回 Default，違反 AC-075-02 與 REQ-075 §5（設定值大小寫敏感、拼錯退回 Default）。
- SA-095｜實作缺陷｜Agent::new 建立 OutputStyleSet 時 selected 為 None，未從 settings.output_style 種子，已寫入 .claude/settings.local.json 的 outputStyle 在新會話不生效（需先執行一次 /output-style），違反 FR-075-05 與 AC-075-02 設定檔路徑。
- SA-095｜需求待釐清｜keep-coding-instructions 已從 frontmatter 解析並儲存，但 system_prompt_parts / output_style_system_part 未依此旗標移除或保留內建 SWE 指令，AC-075-06 的 true/false 行為差異不存在；REQ-075 自身亦將 full prompt 開關列為開放問題，請先釐清機制後再實作。

說明：diff 共 6 個 crates/ 檔（547 新增／37 刪除），未動到 scripts／hooks／.claude/.github/AGENTS.md，無備份暫存檔、巢狀重複目錄、衝突標記或憑證；run() 重構僅提取 system_prompt_parts 與 output_style_system_part，既有行為保留；CI build/test/lint 由合併腳本另判。前述三處違反或未落實驗收條件，請退回 SA-095-swe-20261602 修正後重推。
