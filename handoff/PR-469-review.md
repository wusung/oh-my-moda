**Task ID:** PR-469-review
**From:** 推進器（review-start.sh，自動）
**To:** review（非常駐 tab）
**Background:** coordinator 的基礎設施 PR #469（分支 `pr/disk-gc-runs`）等 review（作者、審查者、合併者分開：你只審，合併由 platform 經腳本或使用者執行）。你的判定決定是否合入 main：PASS → platform 以腳本用 merge commit 合併（碰資源類／策略面則改由使用者在 GitHub 合併）；FAIL → 退回 coordinator 修正後重推。
**PR head：** 4f035f9414c41ab93531797b3d7685e50c1b2977
**Scope:** 只審查、只讀。你只有 Read／Grep／Glob 與 Edit（權限只允許 Edit 本單；其他工具與寫入一律被拒、不會詢問）；唯一可寫的是本單最後的 Reply 區。審查資料都在 /home/ubuntu/Workspace/oh-my-moda/docs/coordination/.review/PR-469/。review tab 不需回報 AGENTS.md hash（非常駐工具角色）。

## 本批任務
| Task ID | 合併單（含驗收條件） | 任務完整 diff（依序讀完） | 新增／刪除行 |
|---|---|---|---|
| —（pr/* 沒有任務） | — | /home/ubuntu/Workspace/oh-my-moda/docs/coordination/.review/PR-469/PR.diff | 515／25 |

**Steps:**（每步用真的 tool 呼叫；不載入其他 skill）
1. Read /home/ubuntu/Workspace/oh-my-moda/docs/coordination/.review/PR-469/checks.md 與 /home/ubuntu/Workspace/oh-my-moda/docs/coordination/.review/PR-469/files.txt：記下自動檢查列出的項目與改了哪些檔。
2. Read /home/ubuntu/Workspace/oh-my-moda/docs/coordination/.review/PR-469/files.txt 的 commit 清單，記下本 PR 宣稱要做的事；需要時 Read repo 內相關的 reference 檔（/home/ubuntu/Workspace/oh-my-moda/.claude/skills/oh-my-moda-workflow/reference/）。
3. Read 上表列出的 diff 檔，全部讀完（檔案長就用 offset 分段讀到結尾）。
4. 核對：改動是否達成 commit 宣稱的目的；有無明顯正確性 bug（邏輯錯、錯誤被吞掉、引號／跳脫錯誤）、刪掉既有行為、無關改動、繞過防護（hooks、git-guard、merge-guard、權限設定）、憑證或憑證路徑外洩、流程改動未同步更新 reference 檔、備份暫存檔。有疑義但不確定是缺陷 → 分類寫「需求待釐清」。
5. 用 Edit 在本單最後一行（Reply 標題行，括號註明判定寫在此行之後）之後寫判定（old_string＝Read 本單取得的最後一行，逐字複製；全檔只有它是完整的標題行）。格式：「**Head：** <PR head 40 位>」下一行「**Review：** PASS」或「**Review：** FAIL」（全單各一行、不放在 ``` 區塊或 > 引用內）；FAIL 時每個問題一行「- <檔案>｜實作缺陷｜<理由>」或「- <檔案>｜需求待釐清｜<理由>」（沒問題的不列，摘要寫成一般段落、不用清單符號）。Head 照抄 `4f035f9414c41ab93531797b3d7685e50c1b2977`（40 位，不可縮短）。要改判定就 Edit 原有的兩行，不要再加一組。
6. Read /home/ubuntu/Workspace/oh-my-moda/handoff/PR-469-review.md（offset 用最後 20 行）確認判定格式正確。完成後本輪結束：不 prompt 任何人；推進器讀到判定會自動處理並關本 tab。

## Reply（review 判定寫在此行之後）
**Head：** 4f035f9414c41ab93531797b3d7685e50c1b2977
**Review：** PASS

摘要：改動達成 commit 宣稱的兩件事。(1) 根因修正：pump.sh 以 `env -u HERDR_PANE_ID -u HERDR_TAB_ID -u HERDR_ENV OMMD_PUMP_WORKER=1` 呼叫 pr_gc.py，與既有 `pr_pump.worker_env` 同一模式；`pr_lib.review_merge_denied` 仍以 `is_agent_session` 擋 agent 工作階段，未擴大放行範圍，不算繞過防護。pr_gc.py 被拒時改記 `[gc]` 一行，disk_gc 不再受合併權限限制（磁碟清理不涉合併），每次評估都記 `[gc] DISK` 行。(2) disk_gc 觸發後改背景 worker（`run` 子命令、`.pump/disk-gc.lock` flock 非阻塞、去 pane 變數、start_new_session），wt-cleanup 之後接新增的 wt_target_gc.py：只刪 `<WTD>/<名稱>/oh-my-moda/target`，有受保護名稱／分支排除、符號連結與 realpath 檢查、pane／行程 cwd 與 OPEN PR 為 KEEP、閒置 ≥24 小時、herdr／gh 失敗拒絕 --apply、每刪前重查，安全條件合理。wt-cleanup.sh 的 `__pycache__` 例外屬同一磁碟回收目的，正規式與 porcelain 輸出格式相符。automation.md、lifecycle.md、scripts.md 已同步。測試涵蓋 pane 環境路徑、背景 spawn、每次評估 log 與 target-gc 分類／套用／拒絕。非阻擋備註：wt_target_gc 對「HEAD 在 main 上、尚無 commit」的 worktree 判 TARGET（merge-base 恆成立），只要閒置 24 小時即刪 target/，與 wt-cleanup 判 KEEP 不同，但只刪建置產物、代價為重編譯，可接受；wt-cleanup.sh 的 `__pycache__` 例外沒有補 `tests/wt-cleanup-test.sh` 案例；背景路徑在 worker 因鎖略過時仍已 touch `wt-cleanup-at`，最多延後一個週期。
