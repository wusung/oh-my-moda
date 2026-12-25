**Task ID:** PR-818-review
**From:** 推進器（review-start.sh，自動）
**To:** review（非常駐 tab）
**Background:** coordinator 的基礎設施 PR #818（分支 `pr/no-release`）等 review（作者、審查者、合併者分開：你只審，合併由 platform 經腳本或使用者執行）。你的判定決定是否合入 main：PASS → platform 以腳本用 merge commit 合併（碰資源類／策略面則改由使用者在 GitHub 合併）；FAIL → 退回 coordinator 修正後重推。
**PR head：** 6321af5d97bbcc0074e59d1e62a3e4bdd7c54d55
**Scope:** 只審查、只讀。你只有 Read／Grep／Glob 與 Edit（權限只允許 Edit 本單；其他工具與寫入一律被拒、不會詢問）；唯一可寫的是本單最後的 Reply 區。審查資料都在 /home/ubuntu/Workspace/oh-my-moda/docs/coordination/.review/PR-818/。review tab 不需回報 AGENTS.md hash（非常駐工具角色）。

## 本批任務
| Task ID | 合併單（含驗收條件） | 任務完整 diff（依序讀完） | 新增／刪除行 |
|---|---|---|---|
| —（pr/* 沒有任務） | — | /home/ubuntu/Workspace/oh-my-moda/docs/coordination/.review/PR-818/PR.diff | 383／413 |

**Steps:**（每步用真的 tool 呼叫；不載入其他 skill）
1. Read /home/ubuntu/Workspace/oh-my-moda/docs/coordination/.review/PR-818/checks.md 與 /home/ubuntu/Workspace/oh-my-moda/docs/coordination/.review/PR-818/files.txt：記下自動檢查列出的項目與改了哪些檔。
2. Read /home/ubuntu/Workspace/oh-my-moda/docs/coordination/.review/PR-818/files.txt 的 commit 清單，記下本 PR 宣稱要做的事；需要時 Read repo 內相關的 reference 檔（/home/ubuntu/Workspace/oh-my-moda/.claude/skills/oh-my-moda-workflow/reference/）。
3. Read 上表列出的 diff 檔，全部讀完（檔案長就用 offset 分段讀到結尾）。
4. 核對：改動是否達成 commit 宣稱的目的；有無明顯正確性 bug（邏輯錯、錯誤被吞掉、引號／跳脫錯誤）、刪掉既有行為、無關改動、繞過防護（hooks、git-guard、merge-guard、權限設定）、憑證或憑證路徑外洩、流程改動未同步更新 reference 檔、備份暫存檔。不確定是否為缺陷 → 寫進 Reply 的「**備註：**」區並判 PASS，不列 FAIL。
5. 用 Edit 在本單最後一行（Reply 標題行，括號註明判定寫在此行之後）之後寫判定（old_string＝Read 本單取得的最後一行，逐字複製；全檔只有它是完整的標題行）。格式：「**Head：** <PR head 40 位>」下一行「**Review：** PASS」或「**Review：** FAIL」（全單各一行、不放在 ``` 區塊或 > 引用內）；FAIL 時每個問題一行「- <檔案>｜實作缺陷｜<理由>」或「- <檔案>｜需求待釐清｜<理由>」（沒問題的不列，摘要寫成一般段落、不用清單符號）；判定標準：只有可重現的缺陷（寫出輸入／狀態→錯誤結果與 file:line）、未達成的驗收條件（引用條文）、安全或資料遺失問題、違反產品原則或 CI 必要規範、會讓流程腳本讀錯的文件內容（例：合併衝突標記）才 FAIL；其餘（文件小錯、設計取捨、既存問題、推測性風險）寫在 Reply 最後的「**備註：**」區（每條一行「- …」，不用 ｜ 格式）並判 PASS。宣稱「缺少／未列」前須 Grep 查證（含交接單與同號的多個 REQ 檔）。。Head 照抄 `6321af5d97bbcc0074e59d1e62a3e4bdd7c54d55`（40 位，不可縮短）。要改判定就 Edit 原有的兩行，不要再加一組。
6. Read /home/ubuntu/Workspace/oh-my-moda/handoff/PR-818-review.md（offset 用最後 20 行）確認判定格式正確。完成後本輪結束：不 prompt 任何人；推進器讀到判定會自動處理並關本 tab。

## Reply（review 判定寫在此行之後）

**Head：** 6321af5d97bbcc0074e59d1e62a3e4bdd7c54d55
**Review：** PASS

靜態審查完成（未執行任何測試，CI 結果未核對）。版本控管停用、部署跟隨 main、main 版號改用 commit 祖先判定的改動與 commit 宣稱一致。已核對 `--main` 的 CI 來源條件、`ommd_version.py` 對 `0.0.0-main.g<sha9>` 的解析，以及讀取 `release.sh`／`pump.sh` 的主要既有測試，未發現可重現的阻斷缺陷。未發現憑證外洩或防護繞過；`OMMD_RELEASE_ENABLE_TEST` 為新增的測試開關，可重新啟用 `release.sh` 與部署打 tag。

**備註：**
- `scripts/deploy-ommd.sh`：`--main` 的 lock fd 7 會被背景 `swe-ommd-reload.sh` 繼承，reload 等完工期間後續部署都回 `DEPLOY SKIP`，並蓋掉 log 中前一筆結果。建議啟動 reload 時加 `7>&-`。
- `scripts/py/acc_stale.py`：`-main.` 部署直接回 True，略過判定版本與部署 hash 核對（D-125）。任何舊 PASS 都算對應目前部署，只剩過期條件 a)～c) 把關。
- `scripts/release.sh`：`release-status.sh`、`dashboard-data.sh`、`backport-register.sh`、`release-plan.sh` 仍呼叫它，現在只會拿到 `RELEASE SKIP`，版號線看板與封存預警失效。
- `scripts/pump.sh`：main 部署不再推 `pm-changelog`，changelog 與 coordinator【版本更新】會停止；需要保留時另立替代流程。
- `scripts/pump.sh`：`regress_ctl.py` 只傳 `MAIN_STAMP`，既有並行槽不再回歸，迴圈內的並行槽分支成為死碼。
- `.github/workflows/ci.yml`：main 的 `release-bin` 單獨失敗而 `build-test` 通過時，之後只改文件的 push 不會重建，需手動 rerun。
- `.claude/skills/oh-my-moda-workflow/reference/`：`automation.md`、`scripts.md`、`release.md` 後段仍有出版敘述，目前靠 `release.md` 首節的優先序涵蓋。
- `scripts/regress-acceptance.sh`：main 部署時 `lf` 為空，「上一個正式版 的執行檔同樣 FAIL」訊息缺版號。
