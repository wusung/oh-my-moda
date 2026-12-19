**Task ID:** PR-273-review
**From:** 推進器（review-start.sh，自動）
**To:** review（非常駐 tab）
**Background:** 任務 SA-095 的 PR #273（swe 分支 `SA-095-swe-20261602`）等 review（作者、審查者、合併者分開：你只審，合併由 platform 經腳本或使用者執行）。CI 的 build／test／lint 與 merge-guard 由腳本另外判定。你的判定決定是否合入 main：PASS → platform 以腳本用 merge commit 合併（碰資源類／策略面則改由使用者在 GitHub 合併）；FAIL → 退回該任務在原分支修正後重推。
**PR head：** b7ac3855e35fac38727e5d0fa06faf73ebc9c7aa
**Scope:** 只審查、只讀。你只有 Read／Grep／Glob／Edit／Write；唯一可寫的是本單最後的 Reply 區。審查資料都在 /home/ubuntu/Workspace/oh-my-moda/docs/coordination/.review/PR-273/。review tab 不需回報 AGENTS.md hash（非常駐工具角色）。

## 本批任務
| Task ID | 合併單（含驗收條件） | 任務完整 diff（依序讀完） | 新增／刪除行 |
|---|---|---|---|
| SA-095 | /home/ubuntu/Workspace/oh-my-moda/handoff/SA-095-merge-platform.md | /home/ubuntu/Workspace/oh-my-moda/docs/coordination/.review/PR-273/PR.diff | 686／46 |

**Steps:**（每步用真的 tool 呼叫；不載入其他 skill）
1. Read /home/ubuntu/Workspace/oh-my-moda/docs/coordination/.review/PR-273/checks.md 與 /home/ubuntu/Workspace/oh-my-moda/docs/coordination/.review/PR-273/files.txt：記下自動檢查列出的項目與改了哪些檔。
2. Read 上表的 PR 紀錄（swe 寫的說明與驗收條件、REQ 編號）；有 REQ 編號就用 Grep（pattern `REQ-<編號>`，path /home/ubuntu/Workspace/oh-my-moda/oh-my-moda/docs/requirements/sa，files_with_matches）找到檔案後 Read 其功能描述與驗收條件。
3. Read 上表列出的 diff 檔，全部讀完（檔案長就用 offset 分段讀到結尾）。
4. 核對：改動是否符合驗收條件與 REQ；有無明顯正確性 bug（邏輯錯、panic／unwrap 於使用者輸入、錯誤被吞掉）、刪掉既有行為、與任務無關的改動、改 scripts／hooks、備份暫存檔、巢狀重複目錄、crates/ 外不會編譯的 .rs、憑證。有疑義但不確定是缺陷 → 分類寫「需求待釐清」。
5. 用 Edit 在本單最後一行（Reply 標題行，括號註明判定寫在此行之後）之後寫判定（old_string＝Read 本單取得的最後一行，逐字複製；全檔只有它是完整的標題行）。格式：「**Head：** <PR head 40 位>」下一行「**Review：** PASS」或「**Review：** FAIL」（全單各一行、不放在 ``` 區塊或 > 引用內）；FAIL 時每個有問題的任務一行「- <TaskID>｜實作缺陷｜<理由>」或「- <TaskID>｜需求待釐清｜<理由>」（沒問題的任務不列，摘要寫成一般段落、不用清單符號）。Head 照抄 `b7ac3855e35fac38727e5d0fa06faf73ebc9c7aa`（40 位，不可縮短）。要改判定就 Edit 原有的兩行，不要再加一組。
6. Read /home/ubuntu/Workspace/oh-my-moda/handoff/PR-273-review.md（offset 用最後 20 行）確認判定格式正確。完成後本輪結束：不 prompt 任何人；推進器讀到判定會自動處理並關本 tab。

## Reply（review 判定寫在此行之後）
**Head：** b7ac3855e35fac38727e5d0fa06faf73ebc9c7aa
**Review：** PASS

判定摘要：SA-095（PR #273）三項退回缺陷皆已修正並與 REQ-075 AC-075-01~06 對齊：(1) `OutputStyleSet::selected()` 改用 `find_exact` 大小寫敏感比對，`outputStyle: "explanatory"` 退回 Default、不報錯；`/output-style` 指令路徑仍用不分大小寫的 `find`（AC-075-02、FR-075-02）。(2) `Agent::new` 建立 `OutputStyleSet` 後，以 `settings.output_style` 呼叫 `set_selected` 種子，新會話即生效（FR-075-05、AC-075-02）。(3) `system_prompt_parts` 依 `keep_coding_instructions` 與風格來源移除／保留內建 SWE 核心提示（AC-075-06）。`settings.rs` 新增 `outputStyle` 欄位並將 `.claude/settings.local.json` 列入候選路徑（REQ-011、AC-075-01）；`output_style.rs` 實作內建＋自訂風格載入、專案巢狀最近者優先、frontmatter 未知欄位忽略與 YAML 失敗降級（FR-075-01~04、AC-075-03~04）。新增測試分別覆蓋設定種子、大小寫拼錯回退與 keep-coding-instructions 兩分支。無刪除既有行為、無與任務無關改動、未碰觸 scripts／hooks／.claude／.github／AGENTS.md、無憑證或備份暫存檔；agent.rs／slash_commands.rs 僅有未具名使用之匯入（警告級別，工作區無 deny(warnings)，不影響 cargo check）。
