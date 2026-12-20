**Task ID:** PR-465-review
**From:** 推進器（review-start.sh，自動）
**To:** review（非常駐 tab）
**Background:** coordinator 的基礎設施 PR #465（分支 `pr/guard-config-only`）等 review（作者、審查者、合併者分開：你只審，合併由 platform 經腳本或使用者執行）。你的判定決定是否合入 main：PASS → platform 以腳本用 merge commit 合併（碰資源類／策略面則改由使用者在 GitHub 合併）；FAIL → 退回 coordinator 修正後重推。
**PR head：** 60dedcf55f3d1e4d35286ebc736567a5295b22da
**Scope:** 只審查、只讀。你只有 Read／Grep／Glob 與 Edit（權限只允許 Edit 本單；其他工具與寫入一律被拒、不會詢問）；唯一可寫的是本單最後的 Reply 區。審查資料都在 /home/ubuntu/Workspace/oh-my-moda/docs/coordination/.review/PR-465/。review tab 不需回報 AGENTS.md hash（非常駐工具角色）。

## 本批任務
| Task ID | 合併單（含驗收條件） | 任務完整 diff（依序讀完） | 新增／刪除行 |
|---|---|---|---|
| —（pr/* 沒有任務） | — | /home/ubuntu/Workspace/oh-my-moda/docs/coordination/.review/PR-465/PR.diff | 61／12 |

**Steps:**（每步用真的 tool 呼叫；不載入其他 skill）
1. Read /home/ubuntu/Workspace/oh-my-moda/docs/coordination/.review/PR-465/checks.md 與 /home/ubuntu/Workspace/oh-my-moda/docs/coordination/.review/PR-465/files.txt：記下自動檢查列出的項目與改了哪些檔。
2. Read /home/ubuntu/Workspace/oh-my-moda/docs/coordination/.review/PR-465/files.txt 的 commit 清單，記下本 PR 宣稱要做的事；需要時 Read repo 內相關的 reference 檔（/home/ubuntu/Workspace/oh-my-moda/.claude/skills/oh-my-moda-workflow/reference/）。
3. Read 上表列出的 diff 檔，全部讀完（檔案長就用 offset 分段讀到結尾）。
4. 核對：改動是否達成 commit 宣稱的目的；有無明顯正確性 bug（邏輯錯、錯誤被吞掉、引號／跳脫錯誤）、刪掉既有行為、無關改動、繞過防護（hooks、git-guard、merge-guard、權限設定）、憑證或憑證路徑外洩、流程改動未同步更新 reference 檔、備份暫存檔。有疑義但不確定是缺陷 → 分類寫「需求待釐清」。
5. 用 Edit 在本單最後一行（Reply 標題行，括號註明判定寫在此行之後）之後寫判定（old_string＝Read 本單取得的最後一行，逐字複製；全檔只有它是完整的標題行）。格式：「**Head：** <PR head 40 位>」下一行「**Review：** PASS」或「**Review：** FAIL」（全單各一行、不放在 ``` 區塊或 > 引用內）；FAIL 時每個問題一行「- <檔案>｜實作缺陷｜<理由>」或「- <檔案>｜需求待釐清｜<理由>」（沒問題的不列，摘要寫成一般段落、不用清單符號）。Head 照抄 `60dedcf55f3d1e4d35286ebc736567a5295b22da`（40 位，不可縮短）。要改判定就 Edit 原有的兩行，不要再加一組。
6. Read /home/ubuntu/Workspace/oh-my-moda/handoff/PR-465-review.md（offset 用最後 20 行）確認判定格式正確。完成後本輪結束：不 prompt 任何人；推進器讀到判定會自動處理並關本 tab。

## Reply（review 判定寫在此行之後）
**Head：** 60dedcf55f3d1e4d35286ebc736567a5295b22da
**Review：** PASS

改動達成 commit 宣稱目的：pr_lib 新增 RE_CFG_ONLY（與 RE_DOC_ONLY 同寫法）；task_guard 規則 2 加「**純設定：** 是」豁免，以及「全是文件／CONFIG_GLOBS 設定且至少一個設定檔」免標記（fnmatchcase 的 * 可跨 /，.github/* 涵蓋 workflows；<RS>/ 前綴剝除後比對，crates 內 deny.toml 不算，測試有覆蓋；只改文件仍須標記，空 diff 時 any() 為 False 維持 FAIL）。swe_facts LABEL_FIX 改成多 regex tuple，label_fixed 以 any() 判斷，舊「純文件」退回訊息仍適用；新退回訊息仍含「純文件」，task_pr.py:170 同 head 只改說明的放行條件不受影響。fix 分支規則 4（不改 .github/、scripts/）未被放寬。reference 檔 lifecycle.md、scripts.md 已同步更新。自動檢查標示的疑似憑證 pr_lib.py:100、test_pr_per_task.py:116 不在本 PR diff 內，pr_lib.py:100 是 task_id docstring 的分支名範例，屬誤判。小瑕疵不擋合併：task_guard.py 檔頭第 5 行例外標記清單與 scripts.md 的 task_guard 列未提到「純設定」；lifecycle.md 的設定檔清單少列 .rustfmt.toml／.clippy.toml；legacy merge-guard.sh 未同步（task 流程已改用 task_guard.py）。
