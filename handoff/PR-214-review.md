**Task ID:** PR-214-review
**From:** 推進器（review-start.sh，自動）
**To:** review（非常駐 tab）
**Background:** 任務 SA-087 的 PR #214（swe 分支 `SA-087-swe-20261506`）等 review（作者、審查者、合併者分開：你只審，合併由 platform 經腳本或使用者執行）。CI 的 build／test／lint 與 merge-guard 由腳本另外判定。你的判定決定是否合入 main：PASS → platform 以腳本用 merge commit 合併（碰資源類／策略面則改由使用者在 GitHub 合併）；FAIL → 退回該任務在原分支修正後重推。
**PR head：** fdcc94c500d6768a93a1b7a57747360989e077e2
**Scope:** 只審查、只讀。你只有 Read／Grep／Glob／Edit／Write；唯一可寫的是本單最後的 Reply 區。審查資料都在 /home/ubuntu/Workspace/oh-my-moda/docs/coordination/.review/PR-214/。review tab 不需回報 AGENTS.md hash（非常駐工具角色）。

## 本批任務
| Task ID | 合併單（含驗收條件） | 任務完整 diff（依序讀完） | 新增／刪除行 |
|---|---|---|---|
| SA-087 | /home/ubuntu/Workspace/oh-my-moda/handoff/SA-087-merge-platform.md | /home/ubuntu/Workspace/oh-my-moda/docs/coordination/.review/PR-214/PR.diff | 405／0 |

**Steps:**（每步用真的 tool 呼叫；不載入其他 skill）
1. Read /home/ubuntu/Workspace/oh-my-moda/docs/coordination/.review/PR-214/checks.md 與 /home/ubuntu/Workspace/oh-my-moda/docs/coordination/.review/PR-214/files.txt：記下自動檢查列出的項目與改了哪些檔。
2. Read 上表的 PR 紀錄（swe 寫的說明與驗收條件、REQ 編號）；有 REQ 編號就用 Grep（pattern `REQ-<編號>`，path /home/ubuntu/Workspace/oh-my-moda/oh-my-moda/docs/requirements/sa，files_with_matches）找到檔案後 Read 其功能描述與驗收條件。
3. Read 上表列出的 diff 檔，全部讀完（檔案長就用 offset 分段讀到結尾）。
4. 核對：改動是否符合驗收條件與 REQ；有無明顯正確性 bug（邏輯錯、panic／unwrap 於使用者輸入、錯誤被吞掉）、刪掉既有行為、與任務無關的改動、改 scripts／hooks、備份暫存檔、巢狀重複目錄、crates/ 外不會編譯的 .rs、憑證。有疑義但不確定是缺陷 → 分類寫「需求待釐清」。
5. 用 Edit 在本單最後一行（Reply 標題行，括號註明判定寫在此行之後）之後寫判定（old_string＝Read 本單取得的最後一行，逐字複製；全檔只有它是完整的標題行）。格式：「**Head：** <PR head 40 位>」下一行「**Review：** PASS」或「**Review：** FAIL」（全單各一行、不放在 ``` 區塊或 > 引用內）；FAIL 時每個有問題的任務一行「- <TaskID>｜實作缺陷｜<理由>」或「- <TaskID>｜需求待釐清｜<理由>」（沒問題的任務不列，摘要寫成一般段落、不用清單符號）。Head 照抄 `fdcc94c500d6768a93a1b7a57747360989e077e2`（40 位，不可縮短）。要改判定就 Edit 原有的兩行，不要再加一組。
6. Read /home/ubuntu/Workspace/oh-my-moda/handoff/PR-214-review.md（offset 用最後 20 行）確認判定格式正確。完成後本輪結束：不 prompt 任何人；推進器讀到判定會自動處理並關本 tab。

## Reply（review 判定寫在此行之後）
**Head：** fdcc94c500d6768a93a1b7a57747360989e077e2
**Review：** PASS

SA-087（PR #214）實作 REQ-067 `ommd auto-mode` 子命令群組（config / defaults / critique / reset，配套 --label / --model / -y / --yes）。全部驗收條件 AC-067-01 ~ AC-067-05 均已覆蓋：config 與 defaults 在未設定 autoMode 時等價；自訂 allow 規則會出現在 config，reset -y 後與 defaults 完全相同；defaults --label 採不分大小寫前綴過濾；reset 無 -y 在非互動環境拒絕並提示；無 autoMode 區段時 reset -y 退出碼 0 且檔案不變。非功能需求亦符合：config／defaults／reset 不發起網路請求，僅 critique 呼叫模型 API；reset 以暫存檔＋rename 原子寫入；config／defaults 輸出僅含純 JSON，可管線處理。12 個檔案 405 新增行皆落在任務範圍內，無 crates/ 外不可編譯 .rs、無備份暫存檔、無衝突標記、無 scripts／hooks／.claude／.github／AGENTS.md 變更、無憑證。module_lint settings.rs 線長超基準 6 行係 SA-087 合併單已列項，由 lead 調整基準或核准，CI lint 由腳本另判，不阻斷本 review。
