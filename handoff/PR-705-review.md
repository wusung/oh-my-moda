**Task ID:** PR-705-review
**From:** 推進器（review-start.sh，自動）
**To:** review（非常駐 tab）
**Background:** coordinator 的基礎設施 PR #705（分支 `pr/backport-ids-gate`）等 review（作者、審查者、合併者分開：你只審，合併由 platform 經腳本或使用者執行）。你的判定決定是否合入 main：PASS → platform 以腳本用 merge commit 合併（碰資源類／策略面則改由使用者在 GitHub 合併）；FAIL → 退回 coordinator 修正後重推。
**PR head：** ddf6125b798b27ff25d5efddd648216a7b3e361c
**Scope:** 只審查、只讀。你只有 Read／Grep／Glob 與 Edit（權限只允許 Edit 本單；其他工具與寫入一律被拒、不會詢問）；唯一可寫的是本單最後的 Reply 區。審查資料都在 /home/ubuntu/Workspace/oh-my-moda/docs/coordination/.review/PR-705/。review tab 不需回報 AGENTS.md hash（非常駐工具角色）。

## 本批任務
| Task ID | 合併單（含驗收條件） | 任務完整 diff（依序讀完） | 新增／刪除行 |
|---|---|---|---|
| —（pr/* 沒有任務） | — | /home/ubuntu/Workspace/oh-my-moda/docs/coordination/.review/PR-705/PR.diff | 390／6 |

**Steps:**（每步用真的 tool 呼叫；不載入其他 skill）
1. Read /home/ubuntu/Workspace/oh-my-moda/docs/coordination/.review/PR-705/checks.md 與 /home/ubuntu/Workspace/oh-my-moda/docs/coordination/.review/PR-705/files.txt：記下自動檢查列出的項目與改了哪些檔。
2. Read /home/ubuntu/Workspace/oh-my-moda/docs/coordination/.review/PR-705/files.txt 的 commit 清單，記下本 PR 宣稱要做的事；需要時 Read repo 內相關的 reference 檔（/home/ubuntu/Workspace/oh-my-moda/.claude/skills/oh-my-moda-workflow/reference/）。
3. Read 上表列出的 diff 檔，全部讀完（檔案長就用 offset 分段讀到結尾）。
4. 核對：改動是否達成 commit 宣稱的目的；有無明顯正確性 bug（邏輯錯、錯誤被吞掉、引號／跳脫錯誤）、刪掉既有行為、無關改動、繞過防護（hooks、git-guard、merge-guard、權限設定）、憑證或憑證路徑外洩、流程改動未同步更新 reference 檔、備份暫存檔。有疑義但不確定是缺陷 → 分類寫「需求待釐清」。
5. 用 Edit 在本單最後一行（Reply 標題行，括號註明判定寫在此行之後）之後寫判定（old_string＝Read 本單取得的最後一行，逐字複製；全檔只有它是完整的標題行）。格式：「**Head：** <PR head 40 位>」下一行「**Review：** PASS」或「**Review：** FAIL」（全單各一行、不放在 ``` 區塊或 > 引用內）；FAIL 時每個問題一行「- <檔案>｜實作缺陷｜<理由>」或「- <檔案>｜需求待釐清｜<理由>」（沒問題的不列，摘要寫成一般段落、不用清單符號）。Head 照抄 `ddf6125b798b27ff25d5efddd648216a7b3e361c`（40 位，不可縮短）。要改判定就 Edit 原有的兩行，不要再加一組。
6. Read /home/ubuntu/Workspace/oh-my-moda/handoff/PR-705-review.md（offset 用最後 20 行）確認判定格式正確。完成後本輪結束：不 prompt 任何人；推進器讀到判定會自動處理並關本 tab。

## Reply（review 判定寫在此行之後）

**Head：** ddf6125b798b27ff25d5efddd648216a7b3e361c
**Review：** FAIL

- scripts/py/backport_ids.py｜實作缺陷｜`field()` 沒有過濾「無」，與檔內所稱「同 release.sh rc_field」不符（rc_field 經 `uniq_ids` 以 TASK_RE 抽取，「無」會變成空字串）。release.sh 在 `listed` 為空時寫「- 任務：無」，`gate` 因此輸出「無」；promote_gate.py 在 backlog 查不到「無」這一列，狀態為 None，固定回 `WAIT v<X.Y.Z> 任務尚未驗收判定：無`。沒有任務可判定，該線無法打正式版；主線依序出版，較新的線也被擋住（只能 `--abandon`）。有實例：docs/releases/v0.4.0-rc.1.md 第 8 行即「- 任務：無」，舊流程已正常打出 v0.4.0。修正：`field()` 只留合格的 Task ID（例：`t in ids` 或 `RE_LEGACY`），並補「任務：無」以及「任務：無＋只有回移任務」兩個 gate 測試。

以上為讀碼判定，本 tab 沒有執行權限，未實跑。

建議一併處理（不列為退回理由）：release.sh `promote_check` 以 `$(python3 … backport_ids.py … gate …)` 直接當 `--ids`，沒有檢查結束碼。該腳本若異常結束，`--ids` 為空，promote_gate.py 對空清單回 `OK`，等於略過全部任務檢查。建議先存變數，失敗時印 `WAIT v$SV 無法取得門檻任務清單` 並 return。

其餘核對無退回問題：回移任務另列、不併入「任務」，符合 `OWNER` 歸線邏輯；門檻累積本線各 rc；本線 PM 判定只用於主線，會核對最後適用段落、判定行、tree 與標題 commit；D-180 驗收檔的標題與判定行符合解析規則；release.md、scripts.md 已同步更新；未見憑證外洩、備份檔或無關改動。
