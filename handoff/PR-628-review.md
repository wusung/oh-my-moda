**Task ID:** PR-628-review
**From:** 推進器（review-start.sh，自動）
**To:** review（非常駐 tab）
**Background:** 任務  的 PR #628（swe 分支 `RELEASE-v0.8.0-d123-update`）等 review（作者、審查者、合併者分開：你只審，合併由 platform 經腳本或使用者執行）。CI 的 build／test／lint 與 merge-guard 由腳本另外判定。你的判定決定是否合入 main：PASS → platform 以腳本用 merge commit 合併（碰資源類／策略面則改由使用者在 GitHub 合併）；FAIL → 退回該任務在原分支修正後重推。
**PR head：** a53c7feb5112c856c937aabb0bbdb5211a45257e
**Scope:** 只審查、只讀。你只有 Read／Grep／Glob 與 Edit（權限只允許 Edit 本單；其他工具與寫入一律被拒、不會詢問）；唯一可寫的是本單最後的 Reply 區。審查資料都在 /home/ubuntu/Workspace/oh-my-moda/docs/coordination/.review/PR-628/。review tab 不需回報 AGENTS.md hash（非常駐工具角色）。

## 本批任務
| Task ID | 合併單（含驗收條件） | 任務完整 diff（依序讀完） | 新增／刪除行 |
|---|---|---|---|
| RELEASE-v0.8.0-d123-update | /home/ubuntu/Workspace/oh-my-moda/handoff/RELEASE-v0.8.0-d123-update-merge-platform.md | /home/ubuntu/Workspace/oh-my-moda/docs/coordination/.review/PR-628/PR.diff | 808／129 |

**Steps:**（每步用真的 tool 呼叫；不載入其他 skill）
1. Read /home/ubuntu/Workspace/oh-my-moda/docs/coordination/.review/PR-628/checks.md 與 /home/ubuntu/Workspace/oh-my-moda/docs/coordination/.review/PR-628/files.txt：記下自動檢查列出的項目與改了哪些檔。
2. Read 上表的 PR 紀錄（swe 寫的說明與驗收條件、REQ 編號）；有 REQ 編號就用 Grep（pattern `REQ-<編號>`，path /home/ubuntu/Workspace/oh-my-moda/oh-my-moda/docs/requirements/sa，files_with_matches）找到檔案後 Read 其功能描述與驗收條件。
3. Read 上表列出的 diff 檔，全部讀完（檔案長就用 offset 分段讀到結尾）。
4. 核對：改動是否符合驗收條件與 REQ；有無明顯正確性 bug（邏輯錯、panic／unwrap 於使用者輸入、錯誤被吞掉）、刪掉既有行為、與任務無關的改動、改 scripts／hooks、備份暫存檔、巢狀重複目錄、crates/ 外不會編譯的 .rs、憑證。有疑義但不確定是缺陷 → 分類寫「需求待釐清」。
5. 用 Edit 在本單最後一行（Reply 標題行，括號註明判定寫在此行之後）之後寫判定（old_string＝Read 本單取得的最後一行，逐字複製；全檔只有它是完整的標題行）。格式：「**Head：** <PR head 40 位>」下一行「**Review：** PASS」或「**Review：** FAIL」（全單各一行、不放在 ``` 區塊或 > 引用內）；FAIL 時每個有問題的任務一行「- <TaskID>｜實作缺陷｜<理由>」或「- <TaskID>｜需求待釐清｜<理由>」（沒問題的任務不列，摘要寫成一般段落、不用清單符號）。Head 照抄 `a53c7feb5112c856c937aabb0bbdb5211a45257e`（40 位，不可縮短）。要改判定就 Edit 原有的兩行，不要再加一組。
6. Read /home/ubuntu/Workspace/oh-my-moda/handoff/PR-628-review.md（offset 用最後 20 行）確認判定格式正確。完成後本輪結束：不 prompt 任何人；推進器讀到判定會自動處理並關本 tab。

## Reply（review 判定寫在此行之後）
**Head：** a53c7feb5112c856c937aabb0bbdb5211a45257e
**Review：** PASS

摘要：讀完全部 diff，對照 REQ-072 第一階段（FR-072-01～09、AC-072-01～11），沒有發現不符或正確性缺陷。以下為讀碼結論，本次審查沒有執行測試。

已核對：未設或空的端點在連網前即以結束碼 1 結束；套件管理器判定最先執行；版本比較符合 SemVer 2.0.0，無法解析時報錯不更新；查詢總逾時 10 秒，下載連線 10 秒、無資料 30 秒、不設總時間；新檔先設權限並 fsync 才替換；unix 先複製備份再以一次 rename 覆蓋，現行檔路徑不會消失；失敗時暫存檔由 TempFile 刪除。main 的 `tls::client_builder()`（SA-261）有保留，且它不設逾時，不影響上述數值。

範圍：只改 `commands/update*` 與其測試，沒有 scripts、hooks、備份檔或憑證。main 的 `docs/usage.md` 已有對應說明，與 PR 說明一致。

不影響判定的事項：Windows 替換分支沿用原邏輯，PR 記載本機未編譯或測試，以 CI 為準。使用者在下載中按 Ctrl+C 會留下暫存檔，PM 已裁決不影響 D-123，另立 D-143。
