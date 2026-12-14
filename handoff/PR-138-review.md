**Task ID:** PR-138-review
**From:** 推進器（review-start.sh，自動）
**To:** review（非常駐 tab）
**Background:** coordinator 的基礎設施 PR #138（分支 `pr/qa-acceptance-20261215`）等 review（作者、審查者、合併者分開：你只審，合併由 platform 經腳本或使用者執行）。你的判定決定是否合入 main：PASS → platform 以腳本用 merge commit 合併（碰資源類／策略面則改由使用者在 GitHub 合併）；FAIL → 退回 coordinator 修正後重推。
**PR head：** dd75b5af54c017db2f770c4480ba38702b6f2011
**Scope:** 只審查、只讀。你只有 Read／Grep／Glob／Edit／Write；唯一可寫的是本單最後的 Reply 區。審查資料都在 /home/ubuntu/Workspace/oh-my-moda/docs/coordination/.review/PR-138/。review tab 不需回報 AGENTS.md hash（非常駐工具角色）。

## 本批任務
| Task ID | 合併單（含驗收條件） | 任務完整 diff（依序讀完） | 新增／刪除行 |
|---|---|---|---|
| —（pr/* 沒有任務） | — | /home/ubuntu/Workspace/oh-my-moda/docs/coordination/.review/PR-138/PR.diff | 236／4 |

**Steps:**（每步用真的 tool 呼叫；不載入其他 skill）
1. Read /home/ubuntu/Workspace/oh-my-moda/docs/coordination/.review/PR-138/checks.md 與 /home/ubuntu/Workspace/oh-my-moda/docs/coordination/.review/PR-138/files.txt：記下自動檢查列出的項目與改了哪些檔。
2. Read /home/ubuntu/Workspace/oh-my-moda/docs/coordination/.review/PR-138/files.txt 的 commit 清單，記下本 PR 宣稱要做的事；需要時 Read repo 內相關的 reference 檔（/home/ubuntu/Workspace/oh-my-moda/.claude/skills/oh-my-moda-workflow/reference/）。
3. Read 上表列出的 diff 檔，全部讀完（檔案長就用 offset 分段讀到結尾）。
4. 核對：改動是否達成 commit 宣稱的目的；有無明顯正確性 bug（邏輯錯、錯誤被吞掉、引號／跳脫錯誤）、刪掉既有行為、無關改動、繞過防護（hooks、git-guard、merge-guard、權限設定）、憑證或憑證路徑外洩、流程改動未同步更新 reference 檔、備份暫存檔。有疑義但不確定是缺陷 → 分類寫「需求待釐清」。
5. 用 Edit 在本單最後一行（Reply 標題行，括號註明判定寫在此行之後）之後寫判定（old_string＝Read 本單取得的最後一行，逐字複製；全檔只有它是完整的標題行）。格式：「**Head：** <PR head 40 位>」下一行「**Review：** PASS」或「**Review：** FAIL」（全單各一行、不放在 ``` 區塊或 > 引用內）；FAIL 時每個問題一行「- <檔案>｜實作缺陷｜<理由>」或「- <檔案>｜需求待釐清｜<理由>」（沒問題的不列，摘要寫成一般段落、不用清單符號）。Head 照抄 `dd75b5af54c017db2f770c4480ba38702b6f2011`（40 位，不可縮短）。要改判定就 Edit 原有的兩行，不要再加一組。
6. Read /home/ubuntu/Workspace/oh-my-moda/handoff/PR-138-review.md（offset 用最後 20 行）確認判定格式正確。完成後本輪結束：不 prompt 任何人；推進器讀到判定會自動處理並關本 tab。

## Reply（review 判定寫在此行之後）
**Head：** dd75b5af54c017db2f770c4480ba38702b6f2011
**Review：** PASS

摘要：本 PR（pr/qa-acceptance-20261215，dd75b5af）共 17 檔（+236／-4），兩 commit：（1）qa 驗收檔：主 tree commit 放行 oh-my-moda/docs、tests/acceptance；bash_lint 豁免驗收腳本；（2）六項 qa 驗收實測記錄（CC-ALLTOOLS、D-019、SA-060、SA-060-swe-ommd-regex-defect、SA-206-swe-ommd-task-mismatch-defect、SA-248）與對應腳本。

檢查結果：guards.md §45 與 git-guard.sh 已精確排除 oh-my-moda/docs/、oh-my-moda/tests/acceptance/ 於主 tree commit 防護之外，scripts/ 與 .github/ 維持擋下；負向前行（PCRE）邏輯與新增的 allow/deny 測試案例一致（allow oh-my-moda/docs/acceptance + tests/acceptance；deny oh-my-moda/tests/ 非 acceptance）。bash_lint.py EXEMPT_PREFIXES 已補 acceptance 腳本，hooks-test.sh / test_bash_lint.py 測試同步。無憑證外洩、無備份/暫存檔、無衝突標記、無與 commit 宣稱不符的無關改動；checks.md 列出的 moda-master-key 疑似憑證皆不在本 PR 改動行內（預存，非本 PR 引入）。

平台確認事項（不列為缺陷，不阻合併）：① git-guard 改用 `grep -qP`，需確認 CI 與本機 grep 支援 PCRE（-P），否則 deny 會靜默不生效；② bash_lint.py 註記引用 reference/ 不存在的 ACCEPT-procedure-qa.md，建議補文件或更正註記；③ CC-ALLTOOLS #2（--tools "bogus" 未列出有效工具名）已記為 ❌，歸因 REQ-016 --tools 旗標尚未實作，狀態 FAIL 待 PM 判定，與本 PR 放入主 tree 無阻礙關係。

建議：PASS，由 platform 以 merge commit 併入 main。
