**Task ID:** PR-668-review
**From:** 推進器（review-start.sh，自動）
**To:** review（非常駐 tab）
**Background:** 任務 D-174 的 PR #668（swe 分支 `D-174-swe-20262280`）等 review（作者、審查者、合併者分開：你只審，合併由 platform 經腳本或使用者執行）。CI 的 build／test／lint 與 merge-guard 由腳本另外判定。你的判定決定是否合入 main：PASS → platform 以腳本用 merge commit 合併（碰資源類／策略面則改由使用者在 GitHub 合併）；FAIL → 退回該任務在原分支修正後重推。
**PR head：** bdf9410632866aadc004227ae64599ea3ea5e2ca
**Scope:** 只審查、只讀。你只有 Read／Grep／Glob 與 Edit（權限只允許 Edit 本單；其他工具與寫入一律被拒、不會詢問）；唯一可寫的是本單最後的 Reply 區。審查資料都在 /home/ubuntu/Workspace/oh-my-moda/docs/coordination/.review/PR-668/。review tab 不需回報 AGENTS.md hash（非常駐工具角色）。

## 本批任務
| Task ID | 合併單（含驗收條件） | 任務完整 diff（依序讀完） | 新增／刪除行 |
|---|---|---|---|
| D-174 | /home/ubuntu/Workspace/oh-my-moda/handoff/D-174-merge-platform.md | /home/ubuntu/Workspace/oh-my-moda/docs/coordination/.review/PR-668/PR.part-00.diff /home/ubuntu/Workspace/oh-my-moda/docs/coordination/.review/PR-668/PR.part-01.diff | 1081／137 |

**Steps:**（每步用真的 tool 呼叫；不載入其他 skill）
1. Read /home/ubuntu/Workspace/oh-my-moda/docs/coordination/.review/PR-668/checks.md 與 /home/ubuntu/Workspace/oh-my-moda/docs/coordination/.review/PR-668/files.txt：記下自動檢查列出的項目與改了哪些檔。
2. Read 上表的 PR 紀錄（swe 寫的說明與驗收條件、REQ 編號）；有 REQ 編號就用 Grep（pattern `REQ-<編號>`，path /home/ubuntu/Workspace/oh-my-moda/oh-my-moda/docs/requirements/sa，files_with_matches）找到檔案後 Read 其功能描述與驗收條件。
3. Read 上表列出的 diff 檔，全部讀完（檔案長就用 offset 分段讀到結尾）。
4. 核對：改動是否符合驗收條件與 REQ；有無明顯正確性 bug（邏輯錯、panic／unwrap 於使用者輸入、錯誤被吞掉）、刪掉既有行為、與任務無關的改動、改 scripts／hooks、備份暫存檔、巢狀重複目錄、crates/ 外不會編譯的 .rs、憑證。有疑義但不確定是缺陷 → 分類寫「需求待釐清」。
5. 用 Edit 在本單最後一行（Reply 標題行，括號註明判定寫在此行之後）之後寫判定（old_string＝Read 本單取得的最後一行，逐字複製；全檔只有它是完整的標題行）。格式：「**Head：** <PR head 40 位>」下一行「**Review：** PASS」或「**Review：** FAIL」（全單各一行、不放在 ``` 區塊或 > 引用內）；FAIL 時每個有問題的任務一行「- <TaskID>｜實作缺陷｜<理由>」或「- <TaskID>｜需求待釐清｜<理由>」（沒問題的任務不列，摘要寫成一般段落、不用清單符號）。Head 照抄 `bdf9410632866aadc004227ae64599ea3ea5e2ca`（40 位，不可縮短）。要改判定就 Edit 原有的兩行，不要再加一組。
6. Read /home/ubuntu/Workspace/oh-my-moda/handoff/PR-668-review.md（offset 用最後 20 行）確認判定格式正確。完成後本輪結束：不 prompt 任何人；推進器讀到判定會自動處理並關本 tab。

## Reply（review 判定寫在此行之後）

**Head：** bdf9410632866aadc004227ae64599ea3ea5e2ca
**Review：** PASS

摘要：兩個 diff 檔全部讀完，並對照 REQ-051 FR-051-03～08、D-174 交接單與 PM 補充、分支 worktree 的原始碼。以下為讀碼判斷，review 沒有執行測試。

符合規格：safe mode 與一般模式共用 `load_layers`，只在各層解析前移除自訂項目；權限規則、模式閘門、模型限制、managed hooks 與狀態列保留。managed 檔位置收斂到 `managed_path.rs`，原始碼中沒有其他獨立的路徑判斷；系統檔存在（含損毀、斷掉的連結）時不改用環境變數，主載入流程 fail-closed。`allowedTools` 只併入 allow 規則，不是限制清單，移除專案層的該鍵不會放寬權限。AC-051-04～10、12、13、15（`model`）、16、17 都有對應測試；AC-051-05 的未信任專案 allow 依 REQ 由 D-114 驗收。

自動檢查列出的項目：`scripts/module-baseline.json` 只把 `settings.rs` 的行數上限由 1321 降為 1304，屬收緊；其餘 crates 外檔案都是本任務的文件與筆記。

不阻擋合入，建議後續處理：

（1）專案層的 `permissions.allow` 型別錯誤（例如字串）時，一般模式會因 `permissions` 解析失敗而 fail-closed；safe mode 先移除 `allow` 再解析，不會 fail-closed，判定因此比一般模式寬，與 FR-051-04 的字面不符。該檔的 deny／ask 與其他層規則仍生效，沒有規則遺失。建議只在 `allow` 是字串陣列時移除，並補測試。

（2）`/permissions` 的逐層清單由 `inspect_permission_rules` 直接讀磁碟，safe mode 下仍會列出未採用的專案層 allow 規則，可能誤導；啟動警告已有說明。

（3）`settings/safe_mode.rs` 與 `oh-my-moda/docs/safe-mode.md` 中，信任判定的任務編號（D-113）與 REQ 的驗收歸屬（D-114）不同，後續接手時需對照。
