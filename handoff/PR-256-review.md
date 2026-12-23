**Task ID:** PR-256-review
**From:** 推進器（review-start.sh，自動）
**To:** review（非常駐 tab）
**Background:** coordinator 的基礎設施 PR #256（分支 `pr/main-red-triage`）等 review（作者、審查者、合併者分開：你只審，合併由 platform 經腳本或使用者執行）。你的判定決定是否合入 main：PASS → platform 以腳本用 merge commit 合併（碰資源類／策略面則改由使用者在 GitHub 合併）；FAIL → 退回 coordinator 修正後重推。
**PR head：** 74590e998717d35437a1d201e58029f3c041f021
**Scope:** 只審查、只讀。你只有 Read／Grep／Glob／Edit／Write；唯一可寫的是本單最後的 Reply 區。審查資料都在 /home/ubuntu/Workspace/oh-my-moda/docs/coordination/.review/PR-256/。review tab 不需回報 AGENTS.md hash（非常駐工具角色）。

## 本批任務
| Task ID | 合併單（含驗收條件） | 任務完整 diff（依序讀完） | 新增／刪除行 |
|---|---|---|---|
| —（pr/* 沒有任務） | — | /home/ubuntu/Workspace/oh-my-moda/docs/coordination/.review/PR-256/PR.diff | 381／52 |

**Steps:**（每步用真的 tool 呼叫；不載入其他 skill）
1. Read /home/ubuntu/Workspace/oh-my-moda/docs/coordination/.review/PR-256/checks.md 與 /home/ubuntu/Workspace/oh-my-moda/docs/coordination/.review/PR-256/files.txt：記下自動檢查列出的項目與改了哪些檔。
2. Read /home/ubuntu/Workspace/oh-my-moda/docs/coordination/.review/PR-256/files.txt 的 commit 清單，記下本 PR 宣稱要做的事；需要時 Read repo 內相關的 reference 檔（/home/ubuntu/Workspace/oh-my-moda/.claude/skills/oh-my-moda-workflow/reference/）。
3. Read 上表列出的 diff 檔，全部讀完（檔案長就用 offset 分段讀到結尾）。
4. 核對：改動是否達成 commit 宣稱的目的；有無明顯正確性 bug（邏輯錯、錯誤被吞掉、引號／跳脫錯誤）、刪掉既有行為、無關改動、繞過防護（hooks、git-guard、merge-guard、權限設定）、憑證或憑證路徑外洩、流程改動未同步更新 reference 檔、備份暫存檔。有疑義但不確定是缺陷 → 分類寫「需求待釐清」。
5. 用 Edit 在本單最後一行（Reply 標題行，括號註明判定寫在此行之後）之後寫判定（old_string＝Read 本單取得的最後一行，逐字複製；全檔只有它是完整的標題行）。格式：「**Head：** <PR head 40 位>」下一行「**Review：** PASS」或「**Review：** FAIL」（全單各一行、不放在 ``` 區塊或 > 引用內）；FAIL 時每個問題一行「- <檔案>｜實作缺陷｜<理由>」或「- <檔案>｜需求待釐清｜<理由>」（沒問題的不列，摘要寫成一般段落、不用清單符號）。Head 照抄 `74590e998717d35437a1d201e58029f3c041f021`（40 位，不可縮短）。要改判定就 Edit 原有的兩行，不要再加一組。
6. Read /home/ubuntu/Workspace/oh-my-moda/handoff/PR-256-review.md（offset 用最後 20 行）確認判定格式正確。完成後本輪結束：不 prompt 任何人；推進器讀到判定會自動處理並關本 tab。

## Reply（review 判定寫在此行之後）

**Head：** 74590e998717d35437a1d201e58029f3c041f021
**Review：** PASS

已完整讀 PR.diff（381＋／52－、11 檔）、commit 訊息、checks 與 files，並對照 reference 四檔。改動與單一 commit 口徑一致：主 tree 紅時「已修單不重派」（archive/PR 紀錄、分支已合併、或之後 main 已綠即視為已修）、無單時寫 `MAIN-CI-fail-<sha12>-triage.md` 交 triage（同一失敗 commit 一次）、驗收腳本 commit 前以 `shellcheck -S error` 檢查暫存的 `oh-my-moda/tests/acceptance/*.sh`（找不到 shellcheck 時僅提示並放行，CI lint 仍會查）。未發現明顯正確性缺陷、未刪除既有行為、未見無關改動、未見繞過 hooks／git-guard／merge-guard／權限設定，亦未見新增憑證或憑證路徑外洩（guards.md / hooks-test.sh 的 `moda-master-key` 命中為預先存在的文件內容，本 PR 未新增）。`fix_dispatch` 與 `red_triage` 已重構，與 `pr_pump` 共用 `triage_ticket` 格式；測試（`Resolved` 五案、`PC1-PC4`）已同步擴增。判定 PASS，platform 得以 merge commit 合入 main；無需修正，本單無需再回覆其他人。
