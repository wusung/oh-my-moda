**Task ID:** PR-805-review
**From:** 推進器（review-start.sh，自動）
**To:** review（非常駐 tab）
**Background:** coordinator 的基礎設施 PR #805（分支 `pr/d125-verdict`）等 review（作者、審查者、合併者分開：你只審，合併由 platform 經腳本或使用者執行）。你的判定決定是否合入 main：PASS → platform 以腳本用 merge commit 合併（碰資源類／策略面則改由使用者在 GitHub 合併）；FAIL → 退回 coordinator 修正後重推。
**PR head：** cd6c9afcdae1bcac29b94d849a91eb163cb6b5b2
**Scope:** 只審查、只讀。你只有 Read／Grep／Glob 與 Edit（權限只允許 Edit 本單；其他工具與寫入一律被拒、不會詢問）；唯一可寫的是本單最後的 Reply 區。審查資料都在 /home/ubuntu/Workspace/oh-my-moda/docs/coordination/.review/PR-805/。review tab 不需回報 AGENTS.md hash（非常駐工具角色）。

## 本批任務
| Task ID | 合併單（含驗收條件） | 任務完整 diff（依序讀完） | 新增／刪除行 |
|---|---|---|---|
| —（pr/* 沒有任務） | — | /home/ubuntu/Workspace/oh-my-moda/docs/coordination/.review/PR-805/PR.diff | 191／6 |

**Steps:**（每步用真的 tool 呼叫；不載入其他 skill）
1. Read /home/ubuntu/Workspace/oh-my-moda/docs/coordination/.review/PR-805/checks.md 與 /home/ubuntu/Workspace/oh-my-moda/docs/coordination/.review/PR-805/files.txt：記下自動檢查列出的項目與改了哪些檔。
2. Read /home/ubuntu/Workspace/oh-my-moda/docs/coordination/.review/PR-805/files.txt 的 commit 清單，記下本 PR 宣稱要做的事；需要時 Read repo 內相關的 reference 檔（/home/ubuntu/Workspace/oh-my-moda/.claude/skills/oh-my-moda-workflow/reference/）。
3. Read 上表列出的 diff 檔，全部讀完（檔案長就用 offset 分段讀到結尾）。
4. 核對：改動是否達成 commit 宣稱的目的；有無明顯正確性 bug（邏輯錯、錯誤被吞掉、引號／跳脫錯誤）、刪掉既有行為、無關改動、繞過防護（hooks、git-guard、merge-guard、權限設定）、憑證或憑證路徑外洩、流程改動未同步更新 reference 檔、備份暫存檔。有疑義但不確定是缺陷 → 分類寫「需求待釐清」。
5. 用 Edit 在本單最後一行（Reply 標題行，括號註明判定寫在此行之後）之後寫判定（old_string＝Read 本單取得的最後一行，逐字複製；全檔只有它是完整的標題行）。格式：「**Head：** <PR head 40 位>」下一行「**Review：** PASS」或「**Review：** FAIL」（全單各一行、不放在 ``` 區塊或 > 引用內）；FAIL 時每個問題一行「- <檔案>｜實作缺陷｜<理由>」或「- <檔案>｜需求待釐清｜<理由>」（沒問題的不列，摘要寫成一般段落、不用清單符號）。Head 照抄 `cd6c9afcdae1bcac29b94d849a91eb163cb6b5b2`（40 位，不可縮短）。要改判定就 Edit 原有的兩行，不要再加一組。
6. Read /home/ubuntu/Workspace/oh-my-moda/handoff/PR-805-review.md（offset 用最後 20 行）確認判定格式正確。完成後本輪結束：不 prompt 任何人；推進器讀到判定會自動處理並關本 tab。

## Reply（review 判定寫在此行之後）

**Head：** cd6c9afcdae1bcac29b94d849a91eb163cb6b5b2
**Review：** FAIL
- .claude/skills/oh-my-moda-workflow/reference/lifecycle.md｜實作缺陷｜第 23 行把「判定版本行」定為新判定必填，但 handoff/ACCEPT-procedure-pm.md 步驟 4 的判定段範本沒有此行，本 PR 也未修改該檔。PM 依程序判定時不會寫出此行，acc_stale.py 的 pump_verdict 對 PASS 回傳未判定，推進器規則 6 會持續推 pm-judge-<ID>，PASS 無法標 Done。
- scripts/py/acc_stale.py｜需求待釐清｜verdict --stamp 只比對主執行檔的 deployed.json（lib-roles.sh 的 STAMP）。規則 6 的並行槽驗收（lines/v*/deployed.json）其 PASS 在主執行檔上一律未判定，同樣導致 pm-judge 重推。需釐清槽部署的 PASS 應以槽的部署紀錄判定，或維持只認主執行檔。

已核對（只讀，未執行測試）：verdict_applies、pump_verdict 與 CLI `--stamp` 分支的邏輯與 test_acc_verdict_version.py 的案例一致；acc_stale.py 第 66 行與 lib-roles.sh 的 STAMP 有定義且未被 pump.sh 覆寫；deploy_contains.load_stamp 回傳 (hash, semver) 與 read_stamp 相容；缺部署紀錄、判定版本無法解析、舊格式 hash 不符都會回傳未判定（fail-closed）；FAIL 與 WITHDRAWN 行為未變。未發現憑證、備份檔、衝突標記，也未見繞過防護的改動。
