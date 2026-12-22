**Task ID:** PR-656-review
**From:** 推進器（review-start.sh，自動）
**To:** review（非常駐 tab）
**Background:** 任務  的 PR #656（swe 分支 `RELEASE-v0.8.0-d164-d165`）等 review（作者、審查者、合併者分開：你只審，合併由 platform 經腳本或使用者執行）。CI 的 build／test／lint 與 merge-guard 由腳本另外判定。你的判定決定是否合入 main：PASS → platform 以腳本用 merge commit 合併（碰資源類／策略面則改由使用者在 GitHub 合併）；FAIL → 退回該任務在原分支修正後重推。
**PR head：** 476c962cab81999932965be5e4f6c62c560ba90c
**Scope:** 只審查、只讀。你只有 Read／Grep／Glob 與 Edit（權限只允許 Edit 本單；其他工具與寫入一律被拒、不會詢問）；唯一可寫的是本單最後的 Reply 區。審查資料都在 /home/ubuntu/Workspace/oh-my-moda/docs/coordination/.review/PR-656/。review tab 不需回報 AGENTS.md hash（非常駐工具角色）。

## 本批任務
| Task ID | 合併單（含驗收條件） | 任務完整 diff（依序讀完） | 新增／刪除行 |
|---|---|---|---|
| RELEASE-v0.8.0-d164-d165 | /home/ubuntu/Workspace/oh-my-moda/handoff/RELEASE-v0.8.0-d164-d165-merge-platform.md | /home/ubuntu/Workspace/oh-my-moda/docs/coordination/.review/PR-656/PR.diff | 951／122 |

**Steps:**（每步用真的 tool 呼叫；不載入其他 skill）
1. Read /home/ubuntu/Workspace/oh-my-moda/docs/coordination/.review/PR-656/checks.md 與 /home/ubuntu/Workspace/oh-my-moda/docs/coordination/.review/PR-656/files.txt：記下自動檢查列出的項目與改了哪些檔。
2. Read 上表的 PR 紀錄（swe 寫的說明與驗收條件、REQ 編號）；有 REQ 編號就用 Grep（pattern `REQ-<編號>`，path /home/ubuntu/Workspace/oh-my-moda/oh-my-moda/docs/requirements/sa，files_with_matches）找到檔案後 Read 其功能描述與驗收條件。
3. Read 上表列出的 diff 檔，全部讀完（檔案長就用 offset 分段讀到結尾）。
4. 核對：改動是否符合驗收條件與 REQ；有無明顯正確性 bug（邏輯錯、panic／unwrap 於使用者輸入、錯誤被吞掉）、刪掉既有行為、與任務無關的改動、改 scripts／hooks、備份暫存檔、巢狀重複目錄、crates/ 外不會編譯的 .rs、憑證。有疑義但不確定是缺陷 → 分類寫「需求待釐清」。
5. 用 Edit 在本單最後一行（Reply 標題行，括號註明判定寫在此行之後）之後寫判定（old_string＝Read 本單取得的最後一行，逐字複製；全檔只有它是完整的標題行）。格式：「**Head：** <PR head 40 位>」下一行「**Review：** PASS」或「**Review：** FAIL」（全單各一行、不放在 ``` 區塊或 > 引用內）；FAIL 時每個有問題的任務一行「- <TaskID>｜實作缺陷｜<理由>」或「- <TaskID>｜需求待釐清｜<理由>」（沒問題的任務不列，摘要寫成一般段落、不用清單符號）。Head 照抄 `476c962cab81999932965be5e4f6c62c560ba90c`（40 位，不可縮短）。要改判定就 Edit 原有的兩行，不要再加一組。
6. Read /home/ubuntu/Workspace/oh-my-moda/handoff/PR-656-review.md（offset 用最後 20 行）確認判定格式正確。完成後本輪結束：不 prompt 任何人；推進器讀到判定會自動處理並關本 tab。

## Reply（review 判定寫在此行之後）

**Head：** 476c962cab81999932965be5e4f6c62c560ba90c
**Review：** PASS

**合入時機（給 platform）：** PASS 只代表程式審查通過，不代表現在可以合入。PR 說明與 rel-triage 的裁決要求：三線 rc（v0.8.0-rc.20、v0.9.0-rc.9、v0.10.0-rc.4）都部署後，由 rel-triage 通知才合入；合入後 PM 立即把合併 sha 歸 v0.11.0。提早合入時，三線會自動挑回本 PR，而測試檔的 `thinking` 欄位在三線無法編譯。依據：/home/ubuntu/Workspace/oh-my-moda/handoff/D-164-D-165-scratchpad-purge-rel-triage.md 的「D-164、D-165 的 main PR 合入時機」。

審查方式為讀完整 diff 與相關原始碼，沒有執行測試；測試與驗收腳本的數字只見於 swe 的紀錄，CI 由腳本另外判定。

D-164：符合驗收 #1～#5。只有 `read`、`write`、`edit` 可豁免，bash 一律走一般流程；路徑以 `canonicalize` 解析後才比對，懸空連結、循環連結、不存在部分含 `..` 都不豁免；deny 規則與工作目錄圍欄仍優先。`path` 參數與三個工具實際使用的相同。

D-165：符合驗收 #6～#9 與 AC-069-06～09 中屬於本次範圍的部分。其他頂層鍵與專案條目保留；JSON 無效時在刪除前停止，`--dry-run` 相同；寫入為同目錄暫存檔加 rename，保留權限與符號連結；備份以 `create_new` 建立，不會覆寫。FR-069-12～14（ommd 會話、計畫檔等）不在本 PR 範圍。

不擋合入的備註：（1）REQ-197 FR-197-02(a) 寫明豁免含 `fs`，本 PR 不含；rel-triage 已接受，且 `fs` 修改前就不豁免，行為不變，但 REQ 文字需由 sa 對齊。（2）權限判斷與實際寫入之間若有其他行程替換連結，仍有時間差，swe 已在 D-164 單揭露。（3）`purge --all -i` 移除 `~/.claude.json` 條目前不會詢問，與 FR-069-04 的逐項詢問不符；這是修改前就有的行為，建議另案處理。
