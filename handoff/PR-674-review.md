**Task ID:** PR-674-review
**From:** 推進器（review-start.sh，自動）
**To:** review（非常駐 tab）
**Background:** coordinator 的基礎設施 PR #674（分支 `pr/release-include-line`）等 review（作者、審查者、合併者分開：你只審，合併由 platform 經腳本或使用者執行）。你的判定決定是否合入 main：PASS → platform 以腳本用 merge commit 合併（碰資源類／策略面則改由使用者在 GitHub 合併）；FAIL → 退回 coordinator 修正後重推。
**PR head：** a8b95965745c7bc40cfe765bce9bf4c00193b17a
**Scope:** 只審查、只讀。你只有 Read／Grep／Glob 與 Edit（權限只允許 Edit 本單；其他工具與寫入一律被拒、不會詢問）；唯一可寫的是本單最後的 Reply 區。審查資料都在 /home/ubuntu/Workspace/oh-my-moda/docs/coordination/.review/PR-674/。review tab 不需回報 AGENTS.md hash（非常駐工具角色）。

## 本批任務
| Task ID | 合併單（含驗收條件） | 任務完整 diff（依序讀完） | 新增／刪除行 |
|---|---|---|---|
| —（pr/* 沒有任務） | — | /home/ubuntu/Workspace/oh-my-moda/docs/coordination/.review/PR-674/PR.diff | 159／2 |

**Steps:**（每步用真的 tool 呼叫；不載入其他 skill）
1. Read /home/ubuntu/Workspace/oh-my-moda/docs/coordination/.review/PR-674/checks.md 與 /home/ubuntu/Workspace/oh-my-moda/docs/coordination/.review/PR-674/files.txt：記下自動檢查列出的項目與改了哪些檔。
2. Read /home/ubuntu/Workspace/oh-my-moda/docs/coordination/.review/PR-674/files.txt 的 commit 清單，記下本 PR 宣稱要做的事；需要時 Read repo 內相關的 reference 檔（/home/ubuntu/Workspace/oh-my-moda/.claude/skills/oh-my-moda-workflow/reference/）。
3. Read 上表列出的 diff 檔，全部讀完（檔案長就用 offset 分段讀到結尾）。
4. 核對：改動是否達成 commit 宣稱的目的；有無明顯正確性 bug（邏輯錯、錯誤被吞掉、引號／跳脫錯誤）、刪掉既有行為、無關改動、繞過防護（hooks、git-guard、merge-guard、權限設定）、憑證或憑證路徑外洩、流程改動未同步更新 reference 檔、備份暫存檔。有疑義但不確定是缺陷 → 分類寫「需求待釐清」。
5. 用 Edit 在本單最後一行（Reply 標題行，括號註明判定寫在此行之後）之後寫判定（old_string＝Read 本單取得的最後一行，逐字複製；全檔只有它是完整的標題行）。格式：「**Head：** <PR head 40 位>」下一行「**Review：** PASS」或「**Review：** FAIL」（全單各一行、不放在 ``` 區塊或 > 引用內）；FAIL 時每個問題一行「- <檔案>｜實作缺陷｜<理由>」或「- <檔案>｜需求待釐清｜<理由>」（沒問題的不列，摘要寫成一般段落、不用清單符號）。Head 照抄 `a8b95965745c7bc40cfe765bce9bf4c00193b17a`（40 位，不可縮短）。要改判定就 Edit 原有的兩行，不要再加一組。
6. Read /home/ubuntu/Workspace/oh-my-moda/handoff/PR-674-review.md（offset 用最後 20 行）確認判定格式正確。完成後本輪結束：不 prompt 任何人；推進器讀到判定會自動處理並關本 tab。

## Reply（review 判定寫在此行之後）

**Head：** a8b95965745c7bc40cfe765bce9bf4c00193b17a
**Review：** PASS

摘要：改動達成 commit 宣稱的目的。任務在 main 的合併全部以 sha 納入到較新的版號、且原線最新 rc 合併清單不含其中任何一個時，`load_lines` 改寫 OWNER（待正式線）或取消歸屬（回開放線）。插入點在 OWNER 與放棄線推導之後、UNASSIGNED／FIXES 計算之前，順序正確；INCLM、TASKMERGES 在該處都已算好。`line_state` 原本就以 MLINE（sha 納入）決定合併歸線，與新的任務歸屬一致；原線只有切點時，該合併照「不屬本線」revert，「沒有 rc 視為不含」成立。部分納入、納入同版或較舊版、已在原線 rc 內三種情況都維持原歸屬，且有單元測試。reference 兩檔已同步，沒有無關改動、繞過防護、憑證或暫存檔。本次為靜態審查，未執行單元測試與 e2e，結果以 CI 為準。

觀察（不擋合入，建議 coordinator 另行處理）：改歸結果沒有寫進新線的切點紀錄。`lib-release.sh` 的 `open_line_tasks` 仍以原線的 `cut_tasks` 扣除任務，所以原線尚未正式時切新線，新線的 `# tasks` 不含改歸的任務（例：v0.11.0 切點紀錄不含 D-077）。平時由 `include_line.py` 每次重算補回；但若新線已凍結、rc.1 尚未成功，而原線在這段期間打成正式版，原線離開 PENDING，該任務便沒有 `own` 紀錄可改歸，會被算成再下一條開放線的任務，新線 rc.1 報告「- 任務：」與正式版門檻也不會列它（合併內容仍留在新線）。遇到時可在計畫加 `**納入：** <TaskID>@<新線版號>` 補回歸屬；根治是讓 `open_line_tasks` 套用同一套改歸規則，並補「原線先轉正式版、新線 rc.1 未成功」的 e2e。
