**Task ID:** PR-474-review
**From:** 推進器（review-start.sh，自動）
**To:** review（非常駐 tab）
**Background:** coordinator 的基礎設施 PR #474（分支 `pr/acc-withdrawn`）等 review（作者、審查者、合併者分開：你只審，合併由 platform 經腳本或使用者執行）。你的判定決定是否合入 main：PASS → platform 以腳本用 merge commit 合併（碰資源類／策略面則改由使用者在 GitHub 合併）；FAIL → 退回 coordinator 修正後重推。
**PR head：** 3c11892c33e0af8aeae8a0a105dbfbae8edd31ca
**Scope:** 只審查、只讀。你只有 Read／Grep／Glob 與 Edit（權限只允許 Edit 本單；其他工具與寫入一律被拒、不會詢問）；唯一可寫的是本單最後的 Reply 區。審查資料都在 /home/ubuntu/Workspace/oh-my-moda/docs/coordination/.review/PR-474/。review tab 不需回報 AGENTS.md hash（非常駐工具角色）。

## 本批任務
| Task ID | 合併單（含驗收條件） | 任務完整 diff（依序讀完） | 新增／刪除行 |
|---|---|---|---|
| —（pr/* 沒有任務） | — | /home/ubuntu/Workspace/oh-my-moda/docs/coordination/.review/PR-474/PR.diff | 66／8 |

**Steps:**（每步用真的 tool 呼叫；不載入其他 skill）
1. Read /home/ubuntu/Workspace/oh-my-moda/docs/coordination/.review/PR-474/checks.md 與 /home/ubuntu/Workspace/oh-my-moda/docs/coordination/.review/PR-474/files.txt：記下自動檢查列出的項目與改了哪些檔。
2. Read /home/ubuntu/Workspace/oh-my-moda/docs/coordination/.review/PR-474/files.txt 的 commit 清單，記下本 PR 宣稱要做的事；需要時 Read repo 內相關的 reference 檔（/home/ubuntu/Workspace/oh-my-moda/.claude/skills/oh-my-moda-workflow/reference/）。
3. Read 上表列出的 diff 檔，全部讀完（檔案長就用 offset 分段讀到結尾）。
4. 核對：改動是否達成 commit 宣稱的目的；有無明顯正確性 bug（邏輯錯、錯誤被吞掉、引號／跳脫錯誤）、刪掉既有行為、無關改動、繞過防護（hooks、git-guard、merge-guard、權限設定）、憑證或憑證路徑外洩、流程改動未同步更新 reference 檔、備份暫存檔。有疑義但不確定是缺陷 → 分類寫「需求待釐清」。
5. 用 Edit 在本單最後一行（Reply 標題行，括號註明判定寫在此行之後）之後寫判定（old_string＝Read 本單取得的最後一行，逐字複製；全檔只有它是完整的標題行）。格式：「**Head：** <PR head 40 位>」下一行「**Review：** PASS」或「**Review：** FAIL」（全單各一行、不放在 ``` 區塊或 > 引用內）；FAIL 時每個問題一行「- <檔案>｜實作缺陷｜<理由>」或「- <檔案>｜需求待釐清｜<理由>」（沒問題的不列，摘要寫成一般段落、不用清單符號）。Head 照抄 `3c11892c33e0af8aeae8a0a105dbfbae8edd31ca`（40 位，不可縮短）。要改判定就 Edit 原有的兩行，不要再加一組。
6. Read /home/ubuntu/Workspace/oh-my-moda/handoff/PR-474-review.md（offset 用最後 20 行）確認判定格式正確。完成後本輪結束：不 prompt 任何人；推進器讀到判定會自動處理並關本 tab。

## Reply（review 判定寫在此行之後）
**Head：** 3c11892c33e0af8aeae8a0a105dbfbae8edd31ca
**Review：** PASS

摘要：commit 宣稱「PM 撤回判定 ACCEPTANCE WITHDRAWN → 視為無判定、規則 6① 排 qa 重驗」已達成。acc_stale.py 的 VERDICT_RE 加入 WITHDRAWN；check() 在佔位判斷之後、程式 commit 判斷之前，遇最新一輪最後判定為 WITHDRAWN 回 stale「PM 撤回判定」，因此 accepted 不成立，pump.sh 規則 6 改走 qa 派工、不會推 pm-done。awaiting_verdict 遇最後判定為 WITHDRAWN 回 False，pending 不會誤推 PM。lib-roles.sh acc_verdict 改呼叫新的 `verdict` 子命令；latest_round 與原 awk acc_latest 語意相同（最後一個「## 重驗」起，沒有就全文），PASS／FAIL 行為不變，WITHDRAWN 輸出空，done-audit.sh 的 ⑦ 不會誤判為 PASS。撤回段標題「## PM 撤回判定」不以「## 重驗」開頭，所以留在最新一輪內；qa 之後追加的重驗段成為新一輪、照常生效，測試 test_withdrawn_sa110 涵蓋撤回→stale→重驗→pending→再判定→重驗段內再撤回的完整路徑（`acc(..., append=True)` 參數在既有 helper 內存在）。reference 檔 automation.md 規則 6、scripts.md 的 acc_stale.py 列，以及 pump.sh 註解、ACCEPT-procedure-pm.md 程序都已同步更新。沒有發現繞過防護、憑證、無關改動或備份檔。非阻斷備註（既有行為，不歸本 PR）：regress-acceptance.sh:87 以整檔 grep 'ACCEPTANCE PASS' 判斷，撤回後檔內仍保留舊 PASS，會把該任務當成已通過（方向偏嚴：回歸失敗會算整版失敗，不會放行）；release-status.sh 以 tail -1 判斷，撤回時會顯示「驗收中」。兩者可另行改用 acc_stale.py verdict 統一。本審查為只讀，沒有實際執行測試。
