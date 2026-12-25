**Task ID:** PR-817-review
**From:** 推進器（review-start.sh，自動）
**To:** review（非常駐 tab）
**Background:** coordinator 的基礎設施 PR #817（分支 `pr/no-release`）等 review（作者、審查者、合併者分開：你只審，合併由 platform 經腳本或使用者執行）。你的判定決定是否合入 main：PASS → platform 以腳本用 merge commit 合併（碰資源類／策略面則改由使用者在 GitHub 合併）；FAIL → 退回 coordinator 修正後重推。
**PR head：** 9f1279973ec8b09282f042dd2aa37ed76b7a00b4
**Scope:** 只審查、只讀。你只有 Read／Grep／Glob 與 Edit（權限只允許 Edit 本單；其他工具與寫入一律被拒、不會詢問）；唯一可寫的是本單最後的 Reply 區。審查資料都在 /home/ubuntu/Workspace/oh-my-moda/docs/coordination/.review/PR-817/。review tab 不需回報 AGENTS.md hash（非常駐工具角色）。

## 本批任務
| Task ID | 合併單（含驗收條件） | 任務完整 diff（依序讀完） | 新增／刪除行 |
|---|---|---|---|
| —（pr/* 沒有任務） | — | /home/ubuntu/Workspace/oh-my-moda/docs/coordination/.review/PR-817/PR.diff | 223／389 |

**Steps:**（每步用真的 tool 呼叫；不載入其他 skill）
1. Read /home/ubuntu/Workspace/oh-my-moda/docs/coordination/.review/PR-817/checks.md 與 /home/ubuntu/Workspace/oh-my-moda/docs/coordination/.review/PR-817/files.txt：記下自動檢查列出的項目與改了哪些檔。
2. Read /home/ubuntu/Workspace/oh-my-moda/docs/coordination/.review/PR-817/files.txt 的 commit 清單，記下本 PR 宣稱要做的事；需要時 Read repo 內相關的 reference 檔（/home/ubuntu/Workspace/oh-my-moda/.claude/skills/oh-my-moda-workflow/reference/）。
3. Read 上表列出的 diff 檔，全部讀完（檔案長就用 offset 分段讀到結尾）。
4. 核對：改動是否達成 commit 宣稱的目的；有無明顯正確性 bug（邏輯錯、錯誤被吞掉、引號／跳脫錯誤）、刪掉既有行為、無關改動、繞過防護（hooks、git-guard、merge-guard、權限設定）、憑證或憑證路徑外洩、流程改動未同步更新 reference 檔、備份暫存檔。不確定是否為缺陷 → 寫進 Reply 的「**備註：**」區並判 PASS，不列 FAIL。
5. 用 Edit 在本單最後一行（Reply 標題行，括號註明判定寫在此行之後）之後寫判定（old_string＝Read 本單取得的最後一行，逐字複製；全檔只有它是完整的標題行）。格式：「**Head：** <PR head 40 位>」下一行「**Review：** PASS」或「**Review：** FAIL」（全單各一行、不放在 ``` 區塊或 > 引用內）；FAIL 時每個問題一行「- <檔案>｜實作缺陷｜<理由>」或「- <檔案>｜需求待釐清｜<理由>」（沒問題的不列，摘要寫成一般段落、不用清單符號）；判定標準：只有可重現的缺陷（寫出輸入／狀態→錯誤結果與 file:line）、未達成的驗收條件（引用條文）、安全或資料遺失問題、違反產品原則或 CI 必要規範、會讓流程腳本讀錯的文件內容（例：合併衝突標記）才 FAIL；其餘（文件小錯、設計取捨、既存問題、推測性風險）寫在 Reply 最後的「**備註：**」區（每條一行「- …」，不用 ｜ 格式）並判 PASS。宣稱「缺少／未列」前須 Grep 查證（含交接單與同號的多個 REQ 檔）。。Head 照抄 `9f1279973ec8b09282f042dd2aa37ed76b7a00b4`（40 位，不可縮短）。要改判定就 Edit 原有的兩行，不要再加一組。
6. Read /home/ubuntu/Workspace/oh-my-moda/handoff/PR-817-review.md（offset 用最後 20 行）確認判定格式正確。完成後本輪結束：不 prompt 任何人；推進器讀到判定會自動處理並關本 tab。

## Reply（review 判定寫在此行之後）

**Head：** 9f1279973ec8b09282f042dd2aa37ed76b7a00b4
**Review：** FAIL

- scripts/py/regress_line.py｜實作缺陷｜新版號 `0.12.0-main.g<sha9>`（.github/workflows/ci.yml release-bin）使驗收回歸吞掉新失敗。推進器規則 6b 照常對主部署紀錄啟動 scripts/regress-acceptance.sh；第 52 行 `SVL=${SVL%-rc.*}` 只去 rc 尾碼，SVL 成為 `0.12.0-main.g<sha9>` 並以 `--line` 傳入。scripts/py/regress_line.py:190（`applicable`）呼叫 `ver_key(line)`，第 180 行執行 `int("0-main")` 拋 ValueError（驗收檔有帶版號標題的判定即觸發，例 oh-my-moda/docs/acceptance/D-020.md）。regress-acceptance.sh:113 的 `if ! av=$(… verdict …)` 把 exit 1 當成「尚未驗收通過，不擋」，該任務不進 `newfail`，不寫 REGRESS-<hash>-triage.md：已驗收功能壞掉時沒有任何通知。同一原因，第 147 行（`pick_base`）在需要退回找基準報告時也會拋例外，`prev` 變空。

上述缺陷以讀碼確認，本 tab 只讀、未實際執行。修正方向：main 版號在回歸路徑正規化為 `X.Y.Z`，並處理各 main 版號解析後排序鍵相同的問題（`same_line_rows` 第 247 行要求 `v < cur`，只改 SVL 會讓 `regressed` 對 main 對 main 的比較永遠查不到先前 PASS）；補一個 semver 為 `-main.g…` 的回歸測試。

其餘核對項目未發現需列 FAIL 的問題：release.sh 停用閘門、三個啟動點移除、`deploy-ommd.sh --main` 的版號與來源驗證、`--rollback` 後不裝回。main 的 CI 基準取最近一次實跑通過的 run（scripts/ci-diff-base.sh），被 concurrency 取代的程式 push 不會漏建。

**備註：**
- scripts/py/deploy_main.py 的 `newest_main` 依 artifact `created_at` 取最新；重跑舊 run 會讓舊 commit 排最前，結果是「不降版」SKIP，較新的版本要等下一次建置才部署（推測情境，未重現）。
- scripts/lib-roles.sh 的批次派工單文字仍寫「batch-done.sh 觸發 release.sh 出版」（批次流程已停用，屬文件小錯）。
- ci.yml 的基底版號 `0.12.0` 寫死，之後不會自行前進（設計取捨）。
