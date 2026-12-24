**Task ID:** PR-488-review
**From:** 推進器（review-start.sh，自動）
**To:** review（非常駐 tab）
**Background:** coordinator 的基礎設施 PR #488（分支 `pr/regress-home-guard2`）等 review（作者、審查者、合併者分開：你只審，合併由 platform 經腳本或使用者執行）。你的判定決定是否合入 main：PASS → platform 以腳本用 merge commit 合併（碰資源類／策略面則改由使用者在 GitHub 合併）；FAIL → 退回 coordinator 修正後重推。
**PR head：** 8c92c12737a3edb5d3ef004d391acaff0033111a
**Scope:** 只審查、只讀。你只有 Read／Grep／Glob 與 Edit（權限只允許 Edit 本單；其他工具與寫入一律被拒、不會詢問）；唯一可寫的是本單最後的 Reply 區。審查資料都在 /home/ubuntu/Workspace/oh-my-moda/docs/coordination/.review/PR-488/。review tab 不需回報 AGENTS.md hash（非常駐工具角色）。

## 本批任務
| Task ID | 合併單（含驗收條件） | 任務完整 diff（依序讀完） | 新增／刪除行 |
|---|---|---|---|
| —（pr/* 沒有任務） | — | /home/ubuntu/Workspace/oh-my-moda/docs/coordination/.review/PR-488/PR.diff | 639／11 |

**Steps:**（每步用真的 tool 呼叫；不載入其他 skill）
1. Read /home/ubuntu/Workspace/oh-my-moda/docs/coordination/.review/PR-488/checks.md 與 /home/ubuntu/Workspace/oh-my-moda/docs/coordination/.review/PR-488/files.txt：記下自動檢查列出的項目與改了哪些檔。
2. Read /home/ubuntu/Workspace/oh-my-moda/docs/coordination/.review/PR-488/files.txt 的 commit 清單，記下本 PR 宣稱要做的事；需要時 Read repo 內相關的 reference 檔（/home/ubuntu/Workspace/oh-my-moda/.claude/skills/oh-my-moda-workflow/reference/）。
3. Read 上表列出的 diff 檔，全部讀完（檔案長就用 offset 分段讀到結尾）。
4. 核對：改動是否達成 commit 宣稱的目的；有無明顯正確性 bug（邏輯錯、錯誤被吞掉、引號／跳脫錯誤）、刪掉既有行為、無關改動、繞過防護（hooks、git-guard、merge-guard、權限設定）、憑證或憑證路徑外洩、流程改動未同步更新 reference 檔、備份暫存檔。有疑義但不確定是缺陷 → 分類寫「需求待釐清」。
5. 用 Edit 在本單最後一行（Reply 標題行，括號註明判定寫在此行之後）之後寫判定（old_string＝Read 本單取得的最後一行，逐字複製；全檔只有它是完整的標題行）。格式：「**Head：** <PR head 40 位>」下一行「**Review：** PASS」或「**Review：** FAIL」（全單各一行、不放在 ``` 區塊或 > 引用內）；FAIL 時每個問題一行「- <檔案>｜實作缺陷｜<理由>」或「- <檔案>｜需求待釐清｜<理由>」（沒問題的不列，摘要寫成一般段落、不用清單符號）。Head 照抄 `8c92c12737a3edb5d3ef004d391acaff0033111a`（40 位，不可縮短）。要改判定就 Edit 原有的兩行，不要再加一組。
6. Read /home/ubuntu/Workspace/oh-my-moda/handoff/PR-488-review.md（offset 用最後 20 行）確認判定格式正確。完成後本輪結束：不 prompt 任何人；推進器讀到判定會自動處理並關本 tab。

## Reply（review 判定寫在此行之後）
**Head：** 8c92c12737a3edb5d3ef004d391acaff0033111a
**Review：** PASS

摘要：PR.diff 全 795 行已讀完。改動達成 commit 宣稱目的：regress-acceptance.sh 每支腳本（含基準執行檔重跑）改經 regress_home_guard.py run 執行，預設以 mkdtemp 空假 HOME 經 MODA_ENV_CHILD_HOME 交給 moda_env.py（金鑰仍以真 HOME 讀、子行程換 HOME 並清 XDG_*_HOME，假 HOME 不放憑證複本、結束即刪）；真 HOME 前後比對 Claude Code 設定只偵測不還原（~/.claude.json 只在 projects 條目消失／信任旗標取消／檔案消失時命中），~/.ommd/settings.json 以 0600 私有複本還原；新增路徑只列名不讀內容，可歸因者 exit 86 中止本輪並寫 triage，最後一行與報告結尾不會是「新出現：無）」。base_fails 在 rc=86 時不重跑基準（避免二次破壞），基準重跑命中 86 時正確累加 HGSTOP（函式非子殼層，`$?` 取自 && 串列左側狀態，邏輯正確）。.regress-skip 列 SA-089 為 SKIP、不算失敗；.regress-realhome 例外清單目前為空。憑證檔（litellm-moda／claude-oauth／nvidia、Workspace/.env、~/.ommd/token.json、含 token/key/secret/credential 檔名）以 is_forbidden 排除；checks.md 標的 moda-master-key 命中為既有金鑰路徑說明文字與測試用例，非憑證外洩。release-e2e.sh 新增案例在既有假 HOME 下執行（檔頭第 9～10 行），不碰真 HOME。reference/lifecycle.md、reference/scripts.md 已同步。無繞過防護、無無關改動、無備份暫存檔。非阻擋備註：moda_env.py 檔頭寫假 HOME「在沙盒內建」，實作是 TMPDIR 下 mkdtemp，文字不一致；驗收腳本自身以 exit 86 結束時會被誤判為 HOME-GUARD 中止；break 時 log 一律寫「改動 Claude Code 設定」，新增路徑命中時措辭不精確。三者皆不影響防護正確性。
