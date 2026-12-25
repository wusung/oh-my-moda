**Task ID:** PR-818-review
**From:** 推進器（review-start.sh，自動）
**To:** review（非常駐 tab）
**Background:** coordinator 的基礎設施 PR #818（分支 `pr/no-release`）等 review（作者、審查者、合併者分開：你只審，合併由 platform 經腳本或使用者執行）。你的判定決定是否合入 main：PASS → platform 以腳本用 merge commit 合併（碰資源類／策略面則改由使用者在 GitHub 合併）；FAIL → 退回 coordinator 修正後重推。
**PR head：** 61eabe648dc5827dcf773d5724ebe8336fb66616
**Scope:** 只審查、只讀。你只有 Read／Grep／Glob 與 Edit（權限只允許 Edit 本單；其他工具與寫入一律被拒、不會詢問）；唯一可寫的是本單最後的 Reply 區。審查資料都在 /home/ubuntu/Workspace/oh-my-moda/docs/coordination/.review/PR-818/。review tab 不需回報 AGENTS.md hash（非常駐工具角色）。

## 本批任務
| Task ID | 合併單（含驗收條件） | 任務完整 diff（依序讀完） | 新增／刪除行 |
|---|---|---|---|
| —（pr/* 沒有任務） | — | /home/ubuntu/Workspace/oh-my-moda/docs/coordination/.review/PR-818/PR.diff | 238／645 |

**Steps:**（每步用真的 tool 呼叫；不載入其他 skill）
1. Read /home/ubuntu/Workspace/oh-my-moda/docs/coordination/.review/PR-818/checks.md 與 /home/ubuntu/Workspace/oh-my-moda/docs/coordination/.review/PR-818/files.txt：記下自動檢查列出的項目與改了哪些檔。
2. Read /home/ubuntu/Workspace/oh-my-moda/docs/coordination/.review/PR-818/files.txt 的 commit 清單，記下本 PR 宣稱要做的事；需要時 Read repo 內相關的 reference 檔（/home/ubuntu/Workspace/oh-my-moda/.claude/skills/oh-my-moda-workflow/reference/）。
3. Read 上表列出的 diff 檔，全部讀完（檔案長就用 offset 分段讀到結尾）。
4. 核對：改動是否達成 commit 宣稱的目的；有無明顯正確性 bug（邏輯錯、錯誤被吞掉、引號／跳脫錯誤）、刪掉既有行為、無關改動、繞過防護（hooks、git-guard、merge-guard、權限設定）、憑證或憑證路徑外洩、流程改動未同步更新 reference 檔、備份暫存檔。不確定是否為缺陷 → 寫進 Reply 的「**備註：**」區並判 PASS，不列 FAIL。
5. 用 Edit 在本單最後一行（Reply 標題行，括號註明判定寫在此行之後）之後寫判定（old_string＝Read 本單取得的最後一行，逐字複製；全檔只有它是完整的標題行）。格式：「**Head：** <PR head 40 位>」下一行「**Review：** PASS」或「**Review：** FAIL」（全單各一行、不放在 ``` 區塊或 > 引用內）；FAIL 時每個問題一行「- <檔案>｜實作缺陷｜<理由>」或「- <檔案>｜需求待釐清｜<理由>」（沒問題的不列，摘要寫成一般段落、不用清單符號）；判定標準：只有可重現的缺陷（寫出輸入／狀態→錯誤結果與 file:line）、未達成的驗收條件（引用條文）、安全或資料遺失問題、違反產品原則或 CI 必要規範、會讓流程腳本讀錯的文件內容（例：合併衝突標記）才 FAIL；其餘（文件小錯、設計取捨、既存問題、推測性風險）寫在 Reply 最後的「**備註：**」區（每條一行「- …」，不用 ｜ 格式）並判 PASS。宣稱「缺少／未列」前須 Grep 查證（含交接單與同號的多個 REQ 檔）。。Head 照抄 `61eabe648dc5827dcf773d5724ebe8336fb66616`（40 位，不可縮短）。要改判定就 Edit 原有的兩行，不要再加一組。
6. Read /home/ubuntu/Workspace/oh-my-moda/handoff/PR-818-review.md（offset 用最後 20 行）確認判定格式正確。完成後本輪結束：不 prompt 任何人；推進器讀到判定會自動處理並關本 tab。

## Reply（review 判定寫在此行之後）

**Head：** 61eabe648dc5827dcf773d5724ebe8336fb66616
**Review：** FAIL
- oh-my-moda/docs/requirements/backlog.md｜實作缺陷｜資料遺失：本 commit 還原了 main 上較新的內容，合併後會從 main 刪除。包括 backlog 的 SA-401／402／403 三列、`sa/README.md` 三列、`sa/REQ-338-*.md`、`REQ-339-*.md`、`REQ-340-*.md` 三個檔、`handoff/SA-401-403-queue-lead.md`、`handoff/D-102-verify-fail.md`，以及 `handoff/PR-816-review.md` 的 FAIL 判定（PR.diff:357-671）。commit 訊息只宣稱停用版本控管。reflog 顯示原本基於 665581a06，之後 reset 到 38246d2e5 再提交舊 tree。修法：上述路徑全部從 38246d2e5 還原後重推，並以 `git diff 38246d2e5 <新 head> --stat` 確認只剩版本控管相關檔案。事後在本機 merge main 不會把這些內容帶回。
- scripts/py/regress_line.py｜實作缺陷｜main 版號的驗收判定選錯。`regress-acceptance.sh:52` 只去掉 `-rc.N`，傳出的 `--line` 是 `0.12.0-main.g<sha9>`；驗收檔標題解析出的版本線是 `0.12.0`（`regress_line.py` 的 `parse_semver`／`line_of`）。`applicable()`（約 :184-198）的同線比對不成立，`ver_key` 去後綴後 `0.12.0` 也不算較低線，於是退回舊線判定。重現：驗收檔有 0.11.0 的 `ACCEPTANCE FAIL` 與較新的 `0.12.0-main.g…` `ACCEPTANCE PASS`，`verdict <ID> --line 0.12.0-main.gabc123def` 回 FAIL，`regress-acceptance.sh:113` 因此不把該任務的新失敗計入 newfail。只修了 `int()` 例外；新增測試沒有涵蓋「main 線自身有判定」的情況。
- scripts/py/regress_line.py｜實作缺陷｜同一根因使 `pick_base`（約 :139、:148）、`regressed`、`flaky`（`same_line_rows` 約 :248 的 `line_of(v) != line`）在 main 部署上永遠比不到同線報告：`flaky` 取到 0 份而回 exit 1，時好時壞的腳本一律算新失敗；`regressed` 恆為無輸出。修法：`--line` 進入時正規化為 X.Y.Z（涵蓋 `verdict`／`base`／`regressed`／`flaky` 四個子命令），並補對應測試。

其餘部署路徑（`deploy-ommd.sh --main`、`deploy_main.py`、ci.yml `release-bin` 條件、pump 規則 1）讀碼未發現阻擋合併的缺陷。本輪只讀，未執行任何程式或測試。

**備註：**
- `regress-acceptance.sh:53-58` 的基準取 H 祖先中最新的正式版 tag；停止打 tag 後基準固定在最後一個正式版，需確認是否符合預期。
- `pump.sh` 規則 6b 的 `regress_ctl.py supersede`／`order` 不再帶並行槽紀錄，既有 `lines/v*` 槽不再跑回歸；`supersede` 只認 `-rc.N`，對 main 部署實際上不會停止任何回歸。
- `deploy_main.py` 與 ci.yml 把版號基底固定為 `0.12.0`，之後升版需手動改 ci.yml。
- `checks.md` 列的 `backlog.md:19`（openai-key）不在本 diff 的改動段落內。
