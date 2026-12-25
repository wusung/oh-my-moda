**Task ID:** PR-818-review
**From:** 推進器（review-start.sh，自動）
**To:** review（非常駐 tab）
**Background:** coordinator 的基礎設施 PR #818（分支 `pr/no-release`）等 review（作者、審查者、合併者分開：你只審，合併由 platform 經腳本或使用者執行）。你的判定決定是否合入 main：PASS → platform 以腳本用 merge commit 合併（碰資源類／策略面則改由使用者在 GitHub 合併）；FAIL → 退回 coordinator 修正後重推。
**PR head：** 23ff1da91999991f783d9622e3d1447314531034
**Scope:** 只審查、只讀。你只有 Read／Grep／Glob 與 Edit（權限只允許 Edit 本單；其他工具與寫入一律被拒、不會詢問）；唯一可寫的是本單最後的 Reply 區。審查資料都在 /home/ubuntu/Workspace/oh-my-moda/docs/coordination/.review/PR-818/。review tab 不需回報 AGENTS.md hash（非常駐工具角色）。

## 本批任務
| Task ID | 合併單（含驗收條件） | 任務完整 diff（依序讀完） | 新增／刪除行 |
|---|---|---|---|
| —（pr/* 沒有任務） | — | /home/ubuntu/Workspace/oh-my-moda/docs/coordination/.review/PR-818/PR.diff | 361／411 |

**Steps:**（每步用真的 tool 呼叫；不載入其他 skill）
1. Read /home/ubuntu/Workspace/oh-my-moda/docs/coordination/.review/PR-818/checks.md 與 /home/ubuntu/Workspace/oh-my-moda/docs/coordination/.review/PR-818/files.txt：記下自動檢查列出的項目與改了哪些檔。
2. Read /home/ubuntu/Workspace/oh-my-moda/docs/coordination/.review/PR-818/files.txt 的 commit 清單，記下本 PR 宣稱要做的事；需要時 Read repo 內相關的 reference 檔（/home/ubuntu/Workspace/oh-my-moda/.claude/skills/oh-my-moda-workflow/reference/）。
3. Read 上表列出的 diff 檔，全部讀完（檔案長就用 offset 分段讀到結尾）。
4. 核對：改動是否達成 commit 宣稱的目的；有無明顯正確性 bug（邏輯錯、錯誤被吞掉、引號／跳脫錯誤）、刪掉既有行為、無關改動、繞過防護（hooks、git-guard、merge-guard、權限設定）、憑證或憑證路徑外洩、流程改動未同步更新 reference 檔、備份暫存檔。不確定是否為缺陷 → 寫進 Reply 的「**備註：**」區並判 PASS，不列 FAIL。
5. 用 Edit 在本單最後一行（Reply 標題行，括號註明判定寫在此行之後）之後寫判定（old_string＝Read 本單取得的最後一行，逐字複製；全檔只有它是完整的標題行）。格式：「**Head：** <PR head 40 位>」下一行「**Review：** PASS」或「**Review：** FAIL」（全單各一行、不放在 ``` 區塊或 > 引用內）；FAIL 時每個問題一行「- <檔案>｜實作缺陷｜<理由>」或「- <檔案>｜需求待釐清｜<理由>」（沒問題的不列，摘要寫成一般段落、不用清單符號）；判定標準：只有可重現的缺陷（寫出輸入／狀態→錯誤結果與 file:line）、未達成的驗收條件（引用條文）、安全或資料遺失問題、違反產品原則或 CI 必要規範、會讓流程腳本讀錯的文件內容（例：合併衝突標記）才 FAIL；其餘（文件小錯、設計取捨、既存問題、推測性風險）寫在 Reply 最後的「**備註：**」區（每條一行「- …」，不用 ｜ 格式）並判 PASS。宣稱「缺少／未列」前須 Grep 查證（含交接單與同號的多個 REQ 檔）。。Head 照抄 `23ff1da91999991f783d9622e3d1447314531034`（40 位，不可縮短）。要改判定就 Edit 原有的兩行，不要再加一組。
6. Read /home/ubuntu/Workspace/oh-my-moda/handoff/PR-818-review.md（offset 用最後 20 行）確認判定格式正確。完成後本輪結束：不 prompt 任何人；推進器讀到判定會自動處理並關本 tab。

## Reply（review 判定寫在此行之後）

**Head：** 23ff1da91999991f783d9622e3d1447314531034
**Review：** FAIL

- .github/workflows/ci.yml｜實作缺陷｜ci.yml:280（release-bin「version」步驟 main 分支）`echo "OMMD_VERSION=0.0.0-main.g${GITHUB_SHA:0:9}"   # …讀版號 | tee -a "$GITHUB_ENV"`：`| tee -a "$GITHUB_ENV"` 位於 `#` 註解之後，不會執行。輸入：push main 且 code 或 scripts 有變動。結果：`OMMD_VERSION` 未寫入 GITHUB_ENV，步驟仍 exit 0；後續 cargo build 回退 CARGO_PKG_VERSION（main.rs `ommd_version()`），package 步驟比對 `--version` 與空的 `$OMMD_VERSION` 失敗（`--version 不符`），不產生 `ommd-release` artifact，`deploy-ommd.sh --main` 無新版可部署。部署跟隨 main 的目的未達成。修法：把 `| tee -a "$GITHUB_ENV"` 移到註解之前。

scripts/tests/deploy-ci-test.sh 第 14 組只以字串比對 `OMMD_VERSION=0.0.0-main.g…` 是否出現，測不出上述缺陷；建議修正時一併改為驗證該行實際寫入 GITHUB_ENV。

**備註：**
- scripts/pump.sh 規則 6b：`regress_ctl.py supersede／order` 不再傳並行槽 stamp，並行槽停止回歸；automation.md／註解仍描述並行槽回歸。
- scripts/pump.sh：main 版號的部署一律不推 pm-changelog，版本控管停用後 changelog 無自動觸發來源。
- .claude/skills/oh-my-moda-workflow/reference/automation.md：僅改規則 1 列，其他列仍有 release.sh／rc 敘述；由 release.md 首節的優先序條款涵蓋。
