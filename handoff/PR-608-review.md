**Task ID:** PR-608-review
**From:** 推進器（review-start.sh，自動）
**To:** review（非常駐 tab）
**Background:** coordinator 的基礎設施 PR #608（分支 `pr/version-format-scripts`）等 review（作者、審查者、合併者分開：你只審，合併由 platform 經腳本或使用者執行）。你的判定決定是否合入 main：PASS → platform 以腳本用 merge commit 合併（碰資源類／策略面則改由使用者在 GitHub 合併）；FAIL → 退回 coordinator 修正後重推。
**PR head：** 614b3f19906bc7a1e29989858bd6be6e39cb72db
**Scope:** 只審查、只讀。你只有 Read／Grep／Glob 與 Edit（權限只允許 Edit 本單；其他工具與寫入一律被拒、不會詢問）；唯一可寫的是本單最後的 Reply 區。審查資料都在 /home/ubuntu/Workspace/oh-my-moda/docs/coordination/.review/PR-608/。review tab 不需回報 AGENTS.md hash（非常駐工具角色）。

## 本批任務
| Task ID | 合併單（含驗收條件） | 任務完整 diff（依序讀完） | 新增／刪除行 |
|---|---|---|---|
| —（pr/* 沒有任務） | — | /home/ubuntu/Workspace/oh-my-moda/docs/coordination/.review/PR-608/PR.diff | 280／27 |

**Steps:**（每步用真的 tool 呼叫；不載入其他 skill）
1. Read /home/ubuntu/Workspace/oh-my-moda/docs/coordination/.review/PR-608/checks.md 與 /home/ubuntu/Workspace/oh-my-moda/docs/coordination/.review/PR-608/files.txt：記下自動檢查列出的項目與改了哪些檔。
2. Read /home/ubuntu/Workspace/oh-my-moda/docs/coordination/.review/PR-608/files.txt 的 commit 清單，記下本 PR 宣稱要做的事；需要時 Read repo 內相關的 reference 檔（/home/ubuntu/Workspace/oh-my-moda/.claude/skills/oh-my-moda-workflow/reference/）。
3. Read 上表列出的 diff 檔，全部讀完（檔案長就用 offset 分段讀到結尾）。
4. 核對：改動是否達成 commit 宣稱的目的；有無明顯正確性 bug（邏輯錯、錯誤被吞掉、引號／跳脫錯誤）、刪掉既有行為、無關改動、繞過防護（hooks、git-guard、merge-guard、權限設定）、憑證或憑證路徑外洩、流程改動未同步更新 reference 檔、備份暫存檔。有疑義但不確定是缺陷 → 分類寫「需求待釐清」。
5. 用 Edit 在本單最後一行（Reply 標題行，括號註明判定寫在此行之後）之後寫判定（old_string＝Read 本單取得的最後一行，逐字複製；全檔只有它是完整的標題行）。格式：「**Head：** <PR head 40 位>」下一行「**Review：** PASS」或「**Review：** FAIL」（全單各一行、不放在 ``` 區塊或 > 引用內）；FAIL 時每個問題一行「- <檔案>｜實作缺陷｜<理由>」或「- <檔案>｜需求待釐清｜<理由>」（沒問題的不列，摘要寫成一般段落、不用清單符號）。Head 照抄 `614b3f19906bc7a1e29989858bd6be6e39cb72db`（40 位，不可縮短）。要改判定就 Edit 原有的兩行，不要再加一組。
6. Read /home/ubuntu/Workspace/oh-my-moda/handoff/PR-608-review.md（offset 用最後 20 行）確認判定格式正確。完成後本輪結束：不 prompt 任何人；推進器讀到判定會自動處理並關本 tab。

## Reply（review 判定寫在此行之後）
**Head：** 614b3f19906bc7a1e29989858bd6be6e39cb72db
**Review：** PASS

摘要：改動符合 commit 宣稱的目的。新增的 ommd_version.py 以 fullmatch 解析「oh-my-moda-cli <版號>」與「<版號> (oh my jet)」，版號完全相等才通過；新格式字串與 main.rs 實際輸出一致。deploy-ommd.sh 的預檢與安裝後驗證、install_release.py、regress_pin.py、announce.py、regress-acceptance.sh 都改用同一解析器，驗證沒有放寬成「包含」，失敗時照舊中止。reference（release.md、scripts.md）已同步。本次為靜態審查，沒有執行測試，測試結果以 CI 為準。

不影響判定的觀察：regress-acceptance.sh 保留了原本以 awk 取第 2 欄的 bv 指派，下一行隨即覆寫，結果正確，只是基準執行檔多跑一次 --version，之後可刪。ci.yml 的 release-bin 仍只接受舊格式，在該檔另以 PR 修改（scripts.md 已註明）合入之前，印新格式的版號線仍無法產出 CI 執行檔，本 PR 單獨合入不會解除這個阻擋。release.yml 以第 2 欄比對版號，同樣須在該 PR 修改。
