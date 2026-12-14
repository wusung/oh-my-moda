**Task ID:** PR-84-review
**From:** 推進器（review-start.sh，自動）
**To:** review（非常駐 tab）
**Background:** coordinator 的基礎設施 PR #84（分支 `pr/sandbox-moda-env`）等 review（作者、審查者、合併者分開：你只審，合併由 platform 經腳本或使用者執行）。你的判定決定是否合入 main：PASS → platform 以腳本用 merge commit 合併（碰資源類／策略面則改由使用者在 GitHub 合併）；FAIL → 退回 coordinator 修正後重推。
**PR head：** 133824fbfee1df515923bc5a88c5c30e16bfe2b3
**Scope:** 只審查、只讀。你只有 Read／Grep／Glob／Edit／Write；唯一可寫的是本單最後的 Reply 區。審查資料都在 /home/ubuntu/Workspace/oh-my-moda/docs/coordination/.review/PR-84/。review tab 不需回報 AGENTS.md hash（非常駐工具角色）。

## 本批任務
| Task ID | 合併單（含驗收條件） | 任務完整 diff（依序讀完） | 新增／刪除行 |
|---|---|---|---|
| —（pr/* 沒有任務） | — | /home/ubuntu/Workspace/oh-my-moda/docs/coordination/.review/PR-84/PR.diff | 146／7 |

**Steps:**（每步用真的 tool 呼叫；不載入其他 skill）
1. Read /home/ubuntu/Workspace/oh-my-moda/docs/coordination/.review/PR-84/checks.md 與 /home/ubuntu/Workspace/oh-my-moda/docs/coordination/.review/PR-84/files.txt：記下自動檢查列出的項目與改了哪些檔。
2. Read /home/ubuntu/Workspace/oh-my-moda/docs/coordination/.review/PR-84/files.txt 的 commit 清單，記下本 PR 宣稱要做的事；需要時 Read repo 內相關的 reference 檔（/home/ubuntu/Workspace/oh-my-moda/.claude/skills/oh-my-moda-workflow/reference/）。
3. Read 上表列出的 diff 檔，全部讀完（檔案長就用 offset 分段讀到結尾）。
4. 核對：改動是否達成 commit 宣稱的目的；有無明顯正確性 bug（邏輯錯、錯誤被吞掉、引號／跳脫錯誤）、刪掉既有行為、無關改動、繞過防護（hooks、git-guard、merge-guard、權限設定）、憑證或憑證路徑外洩、流程改動未同步更新 reference 檔、備份暫存檔。有疑義但不確定是缺陷 → 分類寫「需求待釐清」。
5. 用 Edit 在本單最後一行（Reply 標題行，括號註明判定寫在此行之後）之後寫判定（old_string＝Read 本單取得的最後一行，逐字複製；全檔只有它是完整的標題行）。格式：「**Head：** <PR head 40 位>」下一行「**Review：** PASS」或「**Review：** FAIL」（全單各一行、不放在 ``` 區塊或 > 引用內）；FAIL 時每個問題一行「- <檔案>｜實作缺陷｜<理由>」或「- <檔案>｜需求待釐清｜<理由>」（沒問題的不列，摘要寫成一般段落、不用清單符號）。Head 照抄 `133824fbfee1df515923bc5a88c5c30e16bfe2b3`（40 位，不可縮短）。要改判定就 Edit 原有的兩行，不要再加一組。
6. Read /home/ubuntu/Workspace/oh-my-moda/handoff/PR-84-review.md（offset 用最後 20 行）確認判定格式正確。完成後本輪結束：不 prompt 任何人；推進器讀到判定會自動處理並關本 tab。

## Reply（review 判定寫在此行之後）

**Head：** 133824fbfee1df515923bc5a88c5c30e16bfe2b3
**Review：** PASS

本 PR（pr/sandbox-moda-env，1 個 commit，146 新增／7 刪除）宣稱「沙盒 moda 金鑰注入：moda_env.py＋qa 驗收／回歸經它執行」，全部 6 個檔案均服務於此目的，無無關改動：新增 scripts/py/moda_env.py（執行時才讀 ~/.config/litellm-moda/master_key，僅放入子行程 OMMD_AUTH_TOKEN；清 ANTHROPIC_* 與 OMMD_API_KEY；設定 OMMD_BASE_URL／OMMD_MODEL 等後 exec 指令；讀不到金鑰時 WARN 並照常執行，不擋回歸／驗收；不印、不寫、不以參數傳遞金鑰）、regress-acceptance.sh 與 handoff/ACCEPT-procedure-qa.md（ommd 與驗收腳本改經 python3 -I scripts/py/moda_env.py 執行）、lifecycle.md §C.2 與 scripts.md 腳本表（同步記載上述變更），並新增 scripts/tests/test_moda_env.py（涵蓋 token 注入、ANTHROPIC_* 清除、CLAUDE_MODA_MODEL 覆寫、無金鑰照跑、用法錯誤 exit 2、不存在指令 exit 1）。

逐項核對：改動達成 commit 宣稱目的；無邏輯錯誤、錯誤被吞、引號／跳脫問題；未刪除既有行為；無備份／暫存檔、無衝突標記；未繞過 hooks／git-guard／merge-guard（agent 仍不得自行讀金鑰檔）；無憑證外洩（checks.md 列出的兩處 master_key 引用為金鑰檔路徑參考，非金鑰內容，且測試斷言 token 未出現在 stderr）；流程改動已同步更新 reference 檔。

判定：PASS，可供 platform 以 merge commit 合併入 main。
