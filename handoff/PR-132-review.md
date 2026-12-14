**Task ID:** PR-132-review
**From:** 推進器（review-start.sh，自動）
**To:** review（非常駐 tab）
**Background:** coordinator 的基礎設施 PR #132（分支 `pr/swe-ommd-reload-loop`）等 review（作者、審查者、合併者分開：你只審，合併由 platform 經腳本或使用者執行）。你的判定決定是否合入 main：PASS → platform 以腳本用 merge commit 合併（碰資源類／策略面則改由使用者在 GitHub 合併）；FAIL → 退回 coordinator 修正後重推。
**PR head：** cd223e5cf3442f786ceea6d14592a6c6381cd1c2
**Scope:** 只審查、只讀。你只有 Read／Grep／Glob／Edit／Write；唯一可寫的是本單最後的 Reply 區。審查資料都在 /home/ubuntu/Workspace/oh-my-moda/docs/coordination/.review/PR-132/。review tab 不需回報 AGENTS.md hash（非常駐工具角色）。

## 本批任務
| Task ID | 合併單（含驗收條件） | 任務完整 diff（依序讀完） | 新增／刪除行 |
|---|---|---|---|
| —（pr/* 沒有任務） | — | /home/ubuntu/Workspace/oh-my-moda/docs/coordination/.review/PR-132/PR.diff | 15／7 |

**Steps:**（每步用真的 tool 呼叫；不載入其他 skill）
1. Read /home/ubuntu/Workspace/oh-my-moda/docs/coordination/.review/PR-132/checks.md 與 /home/ubuntu/Workspace/oh-my-moda/docs/coordination/.review/PR-132/files.txt：記下自動檢查列出的項目與改了哪些檔。
2. Read /home/ubuntu/Workspace/oh-my-moda/docs/coordination/.review/PR-132/files.txt 的 commit 清單，記下本 PR 宣稱要做的事；需要時 Read repo 內相關的 reference 檔（/home/ubuntu/Workspace/oh-my-moda/.claude/skills/oh-my-moda-workflow/reference/）。
3. Read 上表列出的 diff 檔，全部讀完（檔案長就用 offset 分段讀到結尾）。
4. 核對：改動是否達成 commit 宣稱的目的；有無明顯正確性 bug（邏輯錯、錯誤被吞掉、引號／跳脫錯誤）、刪掉既有行為、無關改動、繞過防護（hooks、git-guard、merge-guard、權限設定）、憑證或憑證路徑外洩、流程改動未同步更新 reference 檔、備份暫存檔。有疑義但不確定是缺陷 → 分類寫「需求待釐清」。
5. 用 Edit 在本單最後一行（Reply 標題行，括號註明判定寫在此行之後）之後寫判定（old_string＝Read 本單取得的最後一行，逐字複製；全檔只有它是完整的標題行）。格式：「**Head：** <PR head 40 位>」下一行「**Review：** PASS」或「**Review：** FAIL」（全單各一行、不放在 ``` 區塊或 > 引用內）；FAIL 時每個問題一行「- <檔案>｜實作缺陷｜<理由>」或「- <檔案>｜需求待釐清｜<理由>」（沒問題的不列，摘要寫成一般段落、不用清單符號）。Head 照抄 `cd223e5cf3442f786ceea6d14592a6c6381cd1c2`（40 位，不可縮短）。要改判定就 Edit 原有的兩行，不要再加一組。
6. Read /home/ubuntu/Workspace/oh-my-moda/handoff/PR-132-review.md（offset 用最後 20 行）確認判定格式正確。完成後本輪結束：不 prompt 任何人；推進器讀到判定會自動處理並關本 tab。

## Reply（review 判定寫在此行之後）
**Head：** cd223e5cf3442f786ceea6d14592a6c6381cd1c2
**Review：** FAIL
- scripts/lib-roles.sh｜實作缺陷｜ommd_status() 的 case 閘門 `"["*"] >"|"["*"] > "` 只收到提示以 `> ` 結束的行；ommd 0.6.0 的同行底部列（`[名稱] > ⏵⏵ (shift+tab to cycle) esc to interrupt N agents`）不以 `] >` 結尾，落入 `*)` 分支判 `working`，新正則 `$re` 永遠不可達。與 scripts/tests/smoke-test.sh S6 第 98 行期待的 `idle` 及設計文件「改讀 recent 並認底部列為 idle」矛盾，換版／閒置判定根因未解決，仍會重啟迴圈（1645 次重啟、閒置規則不觸發）。建議將閘門放寬為 `"["*"> *"`（或更寬鬆，由 `$re` 做精判），再跑 scripts/tests/smoke-test.sh S6 確認第 98／99 行。
摘要：automation.md、roles.md、scripts.md、swe-ommd-reload.sh、smoke-test.sh 與 commit 訊息一致，未見憑證外洩、備份／暫存檔、衝突標記，也無資源類／策略面路徑（pr_policy.py 不列此類路徑，PASS 後可由 platform 自動合併）。唯一阻礙合併的是上述 lib-roles.sh 判讀缺陷，修正後在同一分支 commit 並重送即可重審。
