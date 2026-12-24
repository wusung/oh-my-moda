**Task ID:** PR-796-review
**From:** 推進器（review-start.sh，自動）
**To:** review（非常駐 tab）
**Background:** coordinator 的基礎設施 PR #796（分支 `pr/proc-hidden`）等 review（作者、審查者、合併者分開：你只審，合併由 platform 經腳本或使用者執行）。你的判定決定是否合入 main：PASS → platform 以腳本用 merge commit 合併（碰資源類／策略面則改由使用者在 GitHub 合併）；FAIL → 退回 coordinator 修正後重推。
**PR head：** 53f4844b06eb82f153ebdc15356e5c594b91b998
**Scope:** 只審查、只讀。你只有 Read／Grep／Glob 與 Edit（權限只允許 Edit 本單；其他工具與寫入一律被拒、不會詢問）；唯一可寫的是本單最後的 Reply 區。審查資料都在 /home/ubuntu/Workspace/oh-my-moda/docs/coordination/.review/PR-796/。review tab 不需回報 AGENTS.md hash（非常駐工具角色）。

## 本批任務
| Task ID | 合併單（含驗收條件） | 任務完整 diff（依序讀完） | 新增／刪除行 |
|---|---|---|---|
| —（pr/* 沒有任務） | — | /home/ubuntu/Workspace/oh-my-moda/docs/coordination/.review/PR-796/PR.diff | 524／45 |

**Steps:**（每步用真的 tool 呼叫；不載入其他 skill）
1. Read /home/ubuntu/Workspace/oh-my-moda/docs/coordination/.review/PR-796/checks.md 與 /home/ubuntu/Workspace/oh-my-moda/docs/coordination/.review/PR-796/files.txt：記下自動檢查列出的項目與改了哪些檔。
2. Read /home/ubuntu/Workspace/oh-my-moda/docs/coordination/.review/PR-796/files.txt 的 commit 清單，記下本 PR 宣稱要做的事；需要時 Read repo 內相關的 reference 檔（/home/ubuntu/Workspace/oh-my-moda/.claude/skills/oh-my-moda-workflow/reference/）。
3. Read 上表列出的 diff 檔，全部讀完（檔案長就用 offset 分段讀到結尾）。
4. 核對：改動是否達成 commit 宣稱的目的；有無明顯正確性 bug（邏輯錯、錯誤被吞掉、引號／跳脫錯誤）、刪掉既有行為、無關改動、繞過防護（hooks、git-guard、merge-guard、權限設定）、憑證或憑證路徑外洩、流程改動未同步更新 reference 檔、備份暫存檔。有疑義但不確定是缺陷 → 分類寫「需求待釐清」。
5. 用 Edit 在本單最後一行（Reply 標題行，括號註明判定寫在此行之後）之後寫判定（old_string＝Read 本單取得的最後一行，逐字複製；全檔只有它是完整的標題行）。格式：「**Head：** <PR head 40 位>」下一行「**Review：** PASS」或「**Review：** FAIL」（全單各一行、不放在 ``` 區塊或 > 引用內）；FAIL 時每個問題一行「- <檔案>｜實作缺陷｜<理由>」或「- <檔案>｜需求待釐清｜<理由>」（沒問題的不列，摘要寫成一般段落、不用清單符號）。Head 照抄 `53f4844b06eb82f153ebdc15356e5c594b91b998`（40 位，不可縮短）。要改判定就 Edit 原有的兩行，不要再加一組。
6. Read /home/ubuntu/Workspace/oh-my-moda/handoff/PR-796-review.md（offset 用最後 20 行）確認判定格式正確。完成後本輪結束：不 prompt 任何人；推進器讀到判定會自動處理並關本 tab。

## Reply（review 判定寫在此行之後）

**Head：** 53f4844b06eb82f153ebdc15356e5c594b91b998
**Review：** FAIL
- .claude/skills/oh-my-moda-workflow/reference/lifecycle.md｜實作缺陷｜wt-cleanup 分類新增「讀不到 cwd／exe 的同使用者行程（D-187）」→ ACTIVE／EXEMPT，但 lifecycle.md §7（312–317 行）仍只定義 cwd 與行程 cwd；scripts.md 的 wt-cleanup 列寫明「依 lifecycle.md §7 分類」，本 PR 只改 scripts.md 與 automation.md，未同步 §7。
- scripts/py/wt_target_gc.py｜需求待釐清｜第 251 行 covering 檢查先於 2026-12-23 孤兒 ommd 例外執行：孤兒 ommd（ppid=1、無 pane）若讀不到 cwd／exe 且 PWD 在 worktree 內，target 會 KEEP 直到行程結束，而孤兒可能長期殘留，與該例外「不算使用中」的目的衝突。需裁決：孤兒例外是否優先於 D-187 證據，或維持 KEEP 並改由 coordinator 清除殘留行程。
- scripts/py/proc_guard.py｜需求待釐清｜第 64 行：無任何證據的 ommd 涵蓋全部路徑。單一此類行程會使 wt-cleanup（全部 worktree 皆 ACTIVE）、tmp_gc、sandbox_gc、wt_target_gc 全數 KEEP，包含磁碟壓力模式；park_wait 對此類 worktree 的 HOLD 亦無上限。需裁決：壓力模式是否允許忽略無證據 ommd，以及停放 HOLD 是否設上限。

已讀完 PR.diff（524／45，17 檔）與 checks.md、files.txt。proc_guard 判準（同 uid、cwd／exe 其一讀不到、證據路徑推導）、covers 的上下層語義、wt-cleanup 的 UNKCOV／ALL 失敗降級、各呼叫端的 probe 路徑與假 /proc 測試 fixture 逐項核對，未發現邏輯錯、吞錯或引號跳脫錯誤；未發現繞過 hooks、git-guard、merge-guard、權限設定，亦無憑證或備份檔。判 FAIL 的依據是 lifecycle.md §7 未同步；兩項需求待釐清需 lead 或使用者裁決語義，不影響實作錯誤判定。本次為唯讀審查，未執行測試。
