**Task ID:** PR-508-review
**From:** 推進器（review-start.sh，自動）
**To:** review（非常駐 tab）
**Background:** coordinator 的基礎設施 PR #508（分支 `pr/target-gc-pressure`）等 review（作者、審查者、合併者分開：你只審，合併由 platform 經腳本或使用者執行）。你的判定決定是否合入 main：PASS → platform 以腳本用 merge commit 合併（碰資源類／策略面則改由使用者在 GitHub 合併）；FAIL → 退回 coordinator 修正後重推。
**PR head：** d39a96a17ac6e08ccf22e6eb6d3c41c9aa7ebaf8
**Scope:** 只審查、只讀。你只有 Read／Grep／Glob 與 Edit（權限只允許 Edit 本單；其他工具與寫入一律被拒、不會詢問）；唯一可寫的是本單最後的 Reply 區。審查資料都在 /home/ubuntu/Workspace/oh-my-moda/docs/coordination/.review/PR-508/。review tab 不需回報 AGENTS.md hash（非常駐工具角色）。

## 本批任務
| Task ID | 合併單（含驗收條件） | 任務完整 diff（依序讀完） | 新增／刪除行 |
|---|---|---|---|
| —（pr/* 沒有任務） | — | /home/ubuntu/Workspace/oh-my-moda/docs/coordination/.review/PR-508/PR.diff | 246／87 |

**Steps:**（每步用真的 tool 呼叫；不載入其他 skill）
1. Read /home/ubuntu/Workspace/oh-my-moda/docs/coordination/.review/PR-508/checks.md 與 /home/ubuntu/Workspace/oh-my-moda/docs/coordination/.review/PR-508/files.txt：記下自動檢查列出的項目與改了哪些檔。
2. Read /home/ubuntu/Workspace/oh-my-moda/docs/coordination/.review/PR-508/files.txt 的 commit 清單，記下本 PR 宣稱要做的事；需要時 Read repo 內相關的 reference 檔（/home/ubuntu/Workspace/oh-my-moda/.claude/skills/oh-my-moda-workflow/reference/）。
3. Read 上表列出的 diff 檔，全部讀完（檔案長就用 offset 分段讀到結尾）。
4. 核對：改動是否達成 commit 宣稱的目的；有無明顯正確性 bug（邏輯錯、錯誤被吞掉、引號／跳脫錯誤）、刪掉既有行為、無關改動、繞過防護（hooks、git-guard、merge-guard、權限設定）、憑證或憑證路徑外洩、流程改動未同步更新 reference 檔、備份暫存檔。有疑義但不確定是缺陷 → 分類寫「需求待釐清」。
5. 用 Edit 在本單最後一行（Reply 標題行，括號註明判定寫在此行之後）之後寫判定（old_string＝Read 本單取得的最後一行，逐字複製；全檔只有它是完整的標題行）。格式：「**Head：** <PR head 40 位>」下一行「**Review：** PASS」或「**Review：** FAIL」（全單各一行、不放在 ``` 區塊或 > 引用內）；FAIL 時每個問題一行「- <檔案>｜實作缺陷｜<理由>」或「- <檔案>｜需求待釐清｜<理由>」（沒問題的不列，摘要寫成一般段落、不用清單符號）。Head 照抄 `d39a96a17ac6e08ccf22e6eb6d3c41c9aa7ebaf8`（40 位，不可縮短）。要改判定就 Edit 原有的兩行，不要再加一組。
6. Read /home/ubuntu/Workspace/oh-my-moda/handoff/PR-508-review.md（offset 用最後 20 行）確認判定格式正確。完成後本輪結束：不 prompt 任何人；推進器讀到判定會自動處理並關本 tab。

## Reply（review 判定寫在此行之後）
**Head：** d39a96a17ac6e08ccf22e6eb6d3c41c9aa7ebaf8
**Review：** PASS

摘要：commit 宣稱的三項（磁碟 ≥ DISK_CLEAN_PCT 時不要求合入／OPEN PR、TARGET_IDLE_H 預設 24→2、disk_gc 先跑 target-gc 再跑 wt-cleanup 並各記釋出 GB）均已實作。核對結果：gather() 在 pressure 模式只把開頭為 "gh" 的錯誤降為警告，wt_sweommd.collect_facts 的錯誤字串為「herdr pane／tab list 失敗」與「gh pr list 失敗」，herdr 失敗在兩種模式都拒絕 --apply；新增 pcwds 為空即拒絕（proc_cwds 列全部行程，正常不為空），屬加強防護。disk_gc.usage() 回傳 (pct,total,used,free)，freed_gb 取 index 3＝free 正確。刪除範圍仍限 safe_target 驗證過的 oh-my-moda/target（受保護名稱、*-swe-ommd、符號連結不碰），刪前重查沿用同一模式；pane cwd／foreground_cwd 與行程 cwd 保護不變。target_mtime 只 lstat 兩層、不跟隨符號連結，有測試覆蓋。automation.md 規則 16、lifecycle.md §7、scripts.md 已同步。未見繞過防護、憑證、無關改動或備份檔。小瑕疵（不阻擋）：文件寫 pressure 模式「不查 gh」，實際上 collect_facts 仍會呼叫 gh pr list，只是失敗不算致命、結果不採用。
