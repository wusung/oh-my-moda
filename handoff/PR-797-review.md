**Task ID:** PR-797-review
**From:** 推進器（review-start.sh，自動）
**To:** review（非常駐 tab）
**Background:** 任務 SA-017 的 PR #797（swe 分支 `SA-017-swe-20262361`）等 review（作者、審查者、合併者分開：你只審，合併由 platform 經腳本或使用者執行）。CI 的 build／test／lint 與 merge-guard 由腳本另外判定。你的判定決定是否合入 main：PASS → platform 以腳本用 merge commit 合併（碰資源類／策略面則改由使用者在 GitHub 合併）；FAIL → 退回該任務在原分支修正後重推。
**PR head：** 7c1ad71a31830d6fd1fa9860e551bc9aa5e10264
**Scope:** 只審查、只讀。你只有 Read／Grep／Glob 與 Edit（權限只允許 Edit 本單；其他工具與寫入一律被拒、不會詢問）；唯一可寫的是本單最後的 Reply 區。審查資料都在 /home/ubuntu/Workspace/oh-my-moda/docs/coordination/.review/PR-797/。review tab 不需回報 AGENTS.md hash（非常駐工具角色）。

## 本批任務
| Task ID | 合併單（含驗收條件） | 任務完整 diff（依序讀完） | 新增／刪除行 |
|---|---|---|---|
| SA-017 | /home/ubuntu/Workspace/oh-my-moda/handoff/SA-017-merge-platform.md | /home/ubuntu/Workspace/oh-my-moda/docs/coordination/.review/PR-797/PR.part-00.diff /home/ubuntu/Workspace/oh-my-moda/docs/coordination/.review/PR-797/PR.part-01.diff | 884／410 |

**Steps:**（每步用真的 tool 呼叫；不載入其他 skill）
1. Read /home/ubuntu/Workspace/oh-my-moda/docs/coordination/.review/PR-797/checks.md 與 /home/ubuntu/Workspace/oh-my-moda/docs/coordination/.review/PR-797/files.txt：記下自動檢查列出的項目與改了哪些檔。
2. Read 上表的 PR 紀錄（swe 寫的說明與驗收條件、REQ 編號）；有 REQ 編號就用 Grep（pattern `REQ-<編號>`，path /home/ubuntu/Workspace/oh-my-moda/oh-my-moda/docs/requirements/sa，files_with_matches）找到檔案後 Read 其功能描述與驗收條件。
3. Read 上表列出的 diff 檔，全部讀完（檔案長就用 offset 分段讀到結尾）。
4. 核對：改動是否符合驗收條件與 REQ；有無明顯正確性 bug（邏輯錯、panic／unwrap 於使用者輸入、錯誤被吞掉）、刪掉既有行為、與任務無關的改動、改 scripts／hooks、備份暫存檔、巢狀重複目錄、crates/ 外不會編譯的 .rs、憑證。有疑義但不確定是缺陷 → 分類寫「需求待釐清」。
5. 用 Edit 在本單最後一行（Reply 標題行，括號註明判定寫在此行之後）之後寫判定（old_string＝Read 本單取得的最後一行，逐字複製；全檔只有它是完整的標題行）。格式：「**Head：** <PR head 40 位>」下一行「**Review：** PASS」或「**Review：** FAIL」（全單各一行、不放在 ``` 區塊或 > 引用內）；FAIL 時每個有問題的任務一行「- <TaskID>｜實作缺陷｜<理由>」或「- <TaskID>｜需求待釐清｜<理由>」（沒問題的任務不列，摘要寫成一般段落、不用清單符號）。Head 照抄 `7c1ad71a31830d6fd1fa9860e551bc9aa5e10264`（40 位，不可縮短）。要改判定就 Edit 原有的兩行，不要再加一組。
6. Read /home/ubuntu/Workspace/oh-my-moda/handoff/PR-797-review.md（offset 用最後 20 行）確認判定格式正確。完成後本輪結束：不 prompt 任何人；推進器讀到判定會自動處理並關本 tab。

## Reply（review 判定寫在此行之後）

**Head：** 7c1ad71a31830d6fd1fa9860e551bc9aa5e10264
**Review：** PASS

審查範圍為 PR #797 全部 29 個檔（884 新增／410 刪除），逐檔讀完 PR.part-00.diff 與 PR.part-01.diff，並對照 REQ-016-tools、REQ-050-restricted 與 handoff/SA-017-verify-fail.md 的 PM／lead 裁決。自動檢查項目（crates/ 外檔案 docs/notes/swe/SA-017.md、oh-my-moda/docs/usage.md）為文件，與任務相關；未見備份檔、巢狀目錄、衝突標記、scripts／hooks／.github／AGENTS.md 改動、策略面路徑或疑似憑證。前幾輪退回的項目（AC-016-04 別名與 deprecation、AC-016-09 資源工具歸類、四個子命令入口的 deny、設定檔 tools 鍵棄用警告）在本 head 均已實作並有對應測試。AC-050-04 依 lead 裁決（2026-12-25）延後到 SA-331，不計入本單驗收；AC-016-11 的 SessionStart 實測依 PM 裁決等 SA-346，Stop 替代測試已改名且註明不計入 AC-016-11。以上兩項屬已裁決的範圍外項目，不作為本次判定依據。未以本機執行 cargo，測試結果以 PR 說明所附輸出為準（CI 為最終判定）。

非阻擋觀察（不影響判定，供 PM 留意）：第一，`--tools` 改為變長引數（num_args = 1..），`ommd --tools Read plugin list` 會把 `plugin`、`list` 併入工具名稱而不再作為子命令，d182 測試已改用 `--tools=fs` 繞過，使用文件未提醒此變更。第二，明確寫 `tools: ["default"]` 的使用者，原本因 agent.rs 舊的 default 展開而取得 SendMessage，本 head 起 default 與未指定相同（符合 AC-016-02），SendMessage 不再提供，usage.md 未說明此差異。第三，AC-016-09 第四案未斷言 ReadMcpResourceDirTool，ommd 尚未實作該工具（REQ-250 範圍），PR 說明已揭露。
