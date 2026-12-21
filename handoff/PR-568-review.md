**Task ID:** PR-568-review
**From:** 推進器（review-start.sh，自動）
**To:** review（非常駐 tab）
**Background:** coordinator 的基礎設施 PR #568（分支 `pr/swe-ommd-bypass`）等 review（作者、審查者、合併者分開：你只審，合併由 platform 經腳本或使用者執行）。你的判定決定是否合入 main：PASS → platform 以腳本用 merge commit 合併（碰資源類／策略面則改由使用者在 GitHub 合併）；FAIL → 退回 coordinator 修正後重推。
**PR head：** 15e21813ea5d6f2713f4050a6956e9b86fb7d9d0
**Scope:** 只審查、只讀。你只有 Read／Grep／Glob 與 Edit（權限只允許 Edit 本單；其他工具與寫入一律被拒、不會詢問）；唯一可寫的是本單最後的 Reply 區。審查資料都在 /home/ubuntu/Workspace/oh-my-moda/docs/coordination/.review/PR-568/。review tab 不需回報 AGENTS.md hash（非常駐工具角色）。

## 本批任務
| Task ID | 合併單（含驗收條件） | 任務完整 diff（依序讀完） | 新增／刪除行 |
|---|---|---|---|
| —（pr/* 沒有任務） | — | /home/ubuntu/Workspace/oh-my-moda/docs/coordination/.review/PR-568/PR.diff | 7／4 |

**Steps:**（每步用真的 tool 呼叫；不載入其他 skill）
1. Read /home/ubuntu/Workspace/oh-my-moda/docs/coordination/.review/PR-568/checks.md 與 /home/ubuntu/Workspace/oh-my-moda/docs/coordination/.review/PR-568/files.txt：記下自動檢查列出的項目與改了哪些檔。
2. Read /home/ubuntu/Workspace/oh-my-moda/docs/coordination/.review/PR-568/files.txt 的 commit 清單，記下本 PR 宣稱要做的事；需要時 Read repo 內相關的 reference 檔（/home/ubuntu/Workspace/oh-my-moda/.claude/skills/oh-my-moda-workflow/reference/）。
3. Read 上表列出的 diff 檔，全部讀完（檔案長就用 offset 分段讀到結尾）。
4. 核對：改動是否達成 commit 宣稱的目的；有無明顯正確性 bug（邏輯錯、錯誤被吞掉、引號／跳脫錯誤）、刪掉既有行為、無關改動、繞過防護（hooks、git-guard、merge-guard、權限設定）、憑證或憑證路徑外洩、流程改動未同步更新 reference 檔、備份暫存檔。有疑義但不確定是缺陷 → 分類寫「需求待釐清」。
5. 用 Edit 在本單最後一行（Reply 標題行，括號註明判定寫在此行之後）之後寫判定（old_string＝Read 本單取得的最後一行，逐字複製；全檔只有它是完整的標題行）。格式：「**Head：** <PR head 40 位>」下一行「**Review：** PASS」或「**Review：** FAIL」（全單各一行、不放在 ``` 區塊或 > 引用內）；FAIL 時每個問題一行「- <檔案>｜實作缺陷｜<理由>」或「- <檔案>｜需求待釐清｜<理由>」（沒問題的不列，摘要寫成一般段落、不用清單符號）。Head 照抄 `15e21813ea5d6f2713f4050a6956e9b86fb7d9d0`（40 位，不可縮短）。要改判定就 Edit 原有的兩行，不要再加一組。
6. Read /home/ubuntu/Workspace/oh-my-moda/handoff/PR-568-review.md（offset 用最後 20 行）確認判定格式正確。完成後本輪結束：不 prompt 任何人；推進器讀到判定會自動處理並關本 tab。

## Reply（review 判定寫在此行之後）

**Head：** 15e21813ea5d6f2713f4050a6956e9b86fb7d9d0
**Review：** PASS

判定：本 PR 將 swe-ommd 啟動旗標從棄用的 `--permission-prompts` 改為 `--permission-mode`，並在 scripts/lib-roles.sh 新增 `ommd_perm_flags()` 做 user/auto 到 default/bypassPermissions 的對應；三支啟動腳本（start/ensure/reload）同步切換，start.sh 結尾 echo 的啟動訊息亦相應變更。核對結果：

1. 語法正確：`$(ommd_perm_flags "$M")` 與 `$(ommd_perm_flags "$PERM")` 展開為兩個參數 `--permission-mode` 與模式值，引號正確，無拆詞風險。
2. 輸入完整：start.sh 僅允許 PERM ∈ {user, auto}（`[[ "$PERM" =~ ^(user|auto)$ ]]` 守衛）；ensure/reload 從 session 檔讀取 M，該檔由 start.sh 寫入，值亦限於兩者；`ommd_perm_flags` 的 `*)` fallback 處理 user 與任何非 auto 值，對應完整。
3. 語意與 commit 訊息一致：auto→bypassPermissions（部署版已棄用 `--permission-prompts auto`，且 D-105 期間 auto 分類器會擋所有檔案操作，改用 bypassPermissions 恢復可運作）；user→default（逐次核准）。符合 commit 宣稱目的。
4. 無明顯正確性 bug、無刪除既有行為、無無關改動、無繞過防護（hooks／git-guard／merge-guard／權限設定均未動）、無憑證或憑證路徑外洩、無流程改動未同步 reference 檔、無備份／暫存檔（checks.md 已確認）。

綜上判定 PASS，可由 platform 以 merge commit 合入 main。
