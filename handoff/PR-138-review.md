**Task ID:** PR-138-review
**From:** 推進器（review-start.sh，自動）
**To:** review（非常駐 tab）
**Background:** coordinator 的基礎設施 PR #138（分支 `pr/qa-acceptance-20261215`）等 review（作者、審查者、合併者分開：你只審，合併由 platform 經腳本或使用者執行）。你的判定決定是否合入 main：PASS → platform 以腳本用 merge commit 合併（碰資源類／策略面則改由使用者在 GitHub 合併）；FAIL → 退回 coordinator 修正後重推。
**PR head：** ddd5c3b3fa7f633d455b932663e5ae1bee9d980f
**Scope:** 只審查、只讀。你只有 Read／Grep／Glob／Edit／Write；唯一可寫的是本單最後的 Reply 區。審查資料都在 /home/ubuntu/Workspace/oh-my-moda/docs/coordination/.review/PR-138/。review tab 不需回報 AGENTS.md hash（非常駐工具角色）。

## 本批任務
| Task ID | 合併單（含驗收條件） | 任務完整 diff（依序讀完） | 新增／刪除行 |
|---|---|---|---|
| —（pr/* 沒有任務） | — | /home/ubuntu/Workspace/oh-my-moda/docs/coordination/.review/PR-138/PR.diff | 160／4 |

**Steps:**（每步用真的 tool 呼叫；不載入其他 skill）
1. Read /home/ubuntu/Workspace/oh-my-moda/docs/coordination/.review/PR-138/checks.md 與 /home/ubuntu/Workspace/oh-my-moda/docs/coordination/.review/PR-138/files.txt：記下自動檢查列出的項目與改了哪些檔。
2. Read /home/ubuntu/Workspace/oh-my-moda/docs/coordination/.review/PR-138/files.txt 的 commit 清單，記下本 PR 宣稱要做的事；需要時 Read repo 內相關的 reference 檔（/home/ubuntu/Workspace/oh-my-moda/.claude/skills/oh-my-moda-workflow/reference/）。
3. Read 上表列出的 diff 檔，全部讀完（檔案長就用 offset 分段讀到結尾）。
4. 核對：改動是否達成 commit 宣稱的目的；有無明顯正確性 bug（邏輯錯、錯誤被吞掉、引號／跳脫錯誤）、刪掉既有行為、無關改動、繞過防護（hooks、git-guard、merge-guard、權限設定）、憑證或憑證路徑外洩、流程改動未同步更新 reference 檔、備份暫存檔。有疑義但不確定是缺陷 → 分類寫「需求待釐清」。
5. 用 Edit 在本單最後一行（Reply 標題行，括號註明判定寫在此行之後）之後寫判定（old_string＝Read 本單取得的最後一行，逐字複製；全檔只有它是完整的標題行）。格式：「**Head：** <PR head 40 位>」下一行「**Review：** PASS」或「**Review：** FAIL」（全單各一行、不放在 ``` 區塊或 > 引用內）；FAIL 時每個問題一行「- <檔案>｜實作缺陷｜<理由>」或「- <檔案>｜需求待釐清｜<理由>」（沒問題的不列，摘要寫成一般段落、不用清單符號）。Head 照抄 `ddd5c3b3fa7f633d455b932663e5ae1bee9d980f`（40 位，不可縮短）。要改判定就 Edit 原有的兩行，不要再加一組。
6. Read /home/ubuntu/Workspace/oh-my-moda/handoff/PR-138-review.md（offset 用最後 20 行）確認判定格式正確。完成後本輪結束：不 prompt 任何人；推進器讀到判定會自動處理並關本 tab。

## Reply（review 判定寫在此行之後）

**Head：** ddd5c3b3fa7f633d455b932663e5ae1bee9d980f
**Review：** PASS

判定摘要：本 PR 為 qa 驗收檔放行主 tree commit（oh-my-moda/docs/、oh-my-moda/tests/acceptance/），並同步調整 git-guard 與 bash_lint 豁免。全檔（11 檔，160+4 行）逐讀如下：

1. guards.md / git-guard.sh：把 oh-my-moda/docs/ 與 tests/acceptance/ 從「禁止 commit 程式碼」路徑中移出，錯誤訊息與正規式同步更新（grep -P lookaround）。邏輯正確：docs/ 與 tests/acceptance/ 放行；oh-my-moda/ 其他子目錄、scripts/、.github/ 仍被擋。未刪除既有防護，未繞過 hooks；checks.md 列出的 moda-master-key 均為既有行，本 PR 未動。
2. 新增 6 個 qa 驗收腳本（CC-ALLTOOLS、D-019、SA-060、SA-060-swe-ommd-regex-defect、SA-206-swe-ommd-task-mismatch-defect、SA-248）：內容以 skip 為主，少量 ok/ng 為黑箱檢查（--tools ""／bogus、--help、互動 --max-turns 被拒），模型端點不可用條件皆正確標註 skip 並說明原因；與各自 REQ/AC 對齊，無實作缺陷，無備份暫存檔，無衝突標記。
3. bash_lint.py：EXEMPT_PREFIXES 增加 oh-my-moda/tests/acceptance/，與 commit 註解（ACCEPT-procedure-qa.md 規定 qa 產 <ID>.sh）及 hooks-test / test_bash_lint 新增案例一致。
4. hooks-test.sh / test_bash_lint.py：新增的 expect / 測試案例與放寬後的規則一致。

待釐清（不阻斷合併）：.claude/skills/oh-my-moda-workflow/reference/scripts.md 行 25 的 bash_lint 豁免路徑說明尚未同步新增 oh-my-moda/tests/acceptance/，建議合入後補齊文件。

建議：PASS，platform 以 merge commit 合併；合併後請補齊 scripts.md 豁免路徑說明。
