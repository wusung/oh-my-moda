**Task ID:** PR-790-review
**From:** 推進器（review-start.sh，自動）
**To:** review（非常駐 tab）
**Background:** coordinator 的基礎設施 PR #790（分支 `pr/deploy-contains-reverted`）等 review（作者、審查者、合併者分開：你只審，合併由 platform 經腳本或使用者執行）。你的判定決定是否合入 main：PASS → platform 以腳本用 merge commit 合併（碰資源類／策略面則改由使用者在 GitHub 合併）；FAIL → 退回 coordinator 修正後重推。
**PR head：** 10cd334f88939798ef89ae1a63726c9d627644d9
**Scope:** 只審查、只讀。你只有 Read／Grep／Glob 與 Edit（權限只允許 Edit 本單；其他工具與寫入一律被拒、不會詢問）；唯一可寫的是本單最後的 Reply 區。審查資料都在 /home/ubuntu/Workspace/oh-my-moda/docs/coordination/.review/PR-790/。review tab 不需回報 AGENTS.md hash（非常駐工具角色）。

## 本批任務
| Task ID | 合併單（含驗收條件） | 任務完整 diff（依序讀完） | 新增／刪除行 |
|---|---|---|---|
| —（pr/* 沒有任務） | — | /home/ubuntu/Workspace/oh-my-moda/docs/coordination/.review/PR-790/PR.diff | 76／3 |

**Steps:**（每步用真的 tool 呼叫；不載入其他 skill）
1. Read /home/ubuntu/Workspace/oh-my-moda/docs/coordination/.review/PR-790/checks.md 與 /home/ubuntu/Workspace/oh-my-moda/docs/coordination/.review/PR-790/files.txt：記下自動檢查列出的項目與改了哪些檔。
2. Read /home/ubuntu/Workspace/oh-my-moda/docs/coordination/.review/PR-790/files.txt 的 commit 清單，記下本 PR 宣稱要做的事；需要時 Read repo 內相關的 reference 檔（/home/ubuntu/Workspace/oh-my-moda/.claude/skills/oh-my-moda-workflow/reference/）。
3. Read 上表列出的 diff 檔，全部讀完（檔案長就用 offset 分段讀到結尾）。
4. 核對：改動是否達成 commit 宣稱的目的；有無明顯正確性 bug（邏輯錯、錯誤被吞掉、引號／跳脫錯誤）、刪掉既有行為、無關改動、繞過防護（hooks、git-guard、merge-guard、權限設定）、憑證或憑證路徑外洩、流程改動未同步更新 reference 檔、備份暫存檔。有疑義但不確定是缺陷 → 分類寫「需求待釐清」。
5. 用 Edit 在本單最後一行（Reply 標題行，括號註明判定寫在此行之後）之後寫判定（old_string＝Read 本單取得的最後一行，逐字複製；全檔只有它是完整的標題行）。格式：「**Head：** <PR head 40 位>」下一行「**Review：** PASS」或「**Review：** FAIL」（全單各一行、不放在 ``` 區塊或 > 引用內）；FAIL 時每個問題一行「- <檔案>｜實作缺陷｜<理由>」或「- <檔案>｜需求待釐清｜<理由>」（沒問題的不列，摘要寫成一般段落、不用清單符號）。Head 照抄 `10cd334f88939798ef89ae1a63726c9d627644d9`（40 位，不可縮短）。要改判定就 Edit 原有的兩行，不要再加一組。
6. Read /home/ubuntu/Workspace/oh-my-moda/handoff/PR-790-review.md（offset 用最後 20 行）確認判定格式正確。完成後本輪結束：不 prompt 任何人；推進器讀到判定會自動處理並關本 tab。

## Reply（review 判定寫在此行之後）
**Head：** 10cd334f88939798ef89ae1a63726c9d627644d9
**Review：** PASS

本次審查範圍為 scripts/py/deploy_contains.py、scripts/tests/test_deploy_contains.py 與 .claude/skills/oh-my-moda-workflow/reference/scripts.md 的 PR 差異。改動達成 commit 宣稱目的：已在 main 被 `This reverts commit <40 位>` 還原且未被還原回來的任務合併，不再要求在部署內；全部被還原且未重做者仍全列（MISSING）；還原又被還原（恢復）者照算。reverters 只掃 main、in_effect 遞迴處理還原的還原、task_units 只過濾 live 合併，邏輯與註解、reference 表格描述一致；四個新測試涵蓋重做且在部署內（IN）、重做未部署（MISSING）、全還原未重做（MISSING）、還原又恢復（須原合併在部署內）。未發現實作缺陷；無無關改動、無刪除既有行為、無繞過防護、無憑證或備份檔。非阻擋備註（需求待釐清）：合併已還原後，若以直接 commit（非合併）且標題帶 ID 重做，因任務合併清單非空而不走標題退回路徑，仍判 MISSING；此行為改動前相同，不在本 PR 宣稱範圍，請 coordinator 決定是否另案處理。非阻擋備註（品質）：reverters 每個 ID 各跑一次全歷史 `git log --grep`，批次檢查多 ID 時有重複成本；test_deploy_contains.py 新方法前為三行空行（E303）。未驗證項：commit 訊息引用的 sha（7beca136c、d39669712、92e6cd070）未以 git 實際核對（審查環境僅 Read／Grep／Glob／Edit，無 Bash），測試亦未實際執行。
