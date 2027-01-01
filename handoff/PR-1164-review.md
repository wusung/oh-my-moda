**Task ID:** PR-1164-review
**From:** 推進器（review-start.sh，自動）
**To:** review（非常駐 tab）
**Background:** 任務 D-382 的 PR #1164（swe 分支 `D-382-swe-20262775`）等 review（作者、審查者、合併者分開：你只審，合併由 platform 經腳本或使用者執行）。CI 的 build／test／lint 與 merge-guard 由腳本另外判定。你的判定決定是否合入 main：PASS → platform 以腳本用 merge commit 合併（碰資源類／策略面則改由使用者在 GitHub 合併）；FAIL → 退回該任務在原分支修正後重推。
**PR head：** 8039f0f339aa22674cdafe3755e722b2d2df9bea
**Scope:** 只審查、只讀。你只有 Read／Grep／Glob 與 Edit（權限只允許 Edit 本單；其他工具與寫入一律被拒、不會詢問）；唯一可寫的是本單最後的 Reply 區。審查資料都在 /home/ubuntu/Workspace/oh-my-moda/docs/coordination/.review/PR-1164/。review tab 不需回報 AGENTS.md hash（非常駐工具角色）。

## 本批任務
| Task ID | 合併單（含驗收條件） | 任務完整 diff（依序讀完） | 新增／刪除行 |
|---|---|---|---|
| D-382 | /home/ubuntu/Workspace/oh-my-moda/handoff/D-382-merge-platform.md | /home/ubuntu/Workspace/oh-my-moda/docs/coordination/.review/PR-1164/PR.diff | 374／10 |

**Steps:**（每步用真的 tool 呼叫；不載入其他 skill）
1. Read /home/ubuntu/Workspace/oh-my-moda/docs/coordination/.review/PR-1164/checks.md 與 /home/ubuntu/Workspace/oh-my-moda/docs/coordination/.review/PR-1164/files.txt：記下自動檢查列出的項目與改了哪些檔。
2. Read 上表的 PR 紀錄（swe 寫的說明與驗收條件、REQ 編號）；有 REQ 編號就用 Grep（pattern `REQ-<編號>`，path /home/ubuntu/Workspace/oh-my-moda/oh-my-moda/docs/requirements/sa，files_with_matches）找到檔案後 Read 其功能描述與驗收條件。
3. Read 上表列出的 diff 檔，全部讀完（檔案長就用 offset 分段讀到結尾）。
4. 核對：改動是否符合驗收條件與 REQ；有無明顯正確性 bug（邏輯錯、panic／unwrap 於使用者輸入、錯誤被吞掉）、刪掉既有行為、與任務無關的改動、改 scripts／hooks、備份暫存檔、巢狀重複目錄、crates/ 外不會編譯的 .rs、憑證。不確定是否為缺陷 → 寫進 Reply 的「**備註：**」區並判 PASS，不列 FAIL。以「測試會失敗」作為 FAIL 理由前，先查同一 head 的 CI 結果；CI 已顯示該測試 PASS，則不得以此為 FAIL 理由；CI 尚未跑完則等 CI 結果。
5. 用 Edit 在本單最後一行（Reply 標題行，括號註明判定寫在此行之後）之後寫判定（old_string＝Read 本單取得的最後一行，逐字複製；全檔只有它是完整的標題行）。格式：「**Head：** <PR head 40 位>」下一行「**Review：** PASS」或「**Review：** FAIL」（全單各一行、不放在 ``` 區塊或 > 引用內）；FAIL 時每個有問題的任務一行「- <TaskID>｜實作缺陷｜<理由>」或「- <TaskID>｜需求待釐清｜<理由>」（沒問題的任務不列，摘要寫成一般段落、不用清單符號）；判定標準：只有可重現的缺陷（寫出輸入／狀態→錯誤結果與 file:line）、未達成的驗收條件（引用條文）、安全或資料遺失問題、違反產品原則或 CI 必要規範、會讓流程腳本讀錯的文件內容（例：合併衝突標記）才 FAIL；其餘（文件小錯、設計取捨、既存問題、推測性風險）寫在 Reply 最後的「**備註：**」區（每條一行「- …」，不用 ｜ 格式）並判 PASS。宣稱「缺少／未列」前須 Grep 查證（含交接單與同號的多個 REQ 檔）。。Head 照抄 `8039f0f339aa22674cdafe3755e722b2d2df9bea`（40 位，不可縮短）。要改判定就 Edit 原有的兩行，不要再加一組。
6. Read /home/ubuntu/Workspace/oh-my-moda/handoff/PR-1164-review.md（offset 用最後 20 行）確認判定格式正確。完成後本輪結束：不 prompt 任何人；推進器讀到判定會自動處理並關本 tab。

## Reply（review 判定寫在此行之後）
**Head：** 8039f0f339aa22674cdafe3755e722b2d2df9bea
**Review：** PASS

本 PR（D-382，並含 D-385 相關 commit）：ommd 自身執行的 git（含 gh/glab 內部呼叫的 git、plugin install 的 git clone）一律在子命令之前加 `-c core.fsmonitor=false -c core.hooksPath=/dev/null`（受信任與未受信任分支皆套用），並讀取 repo 生效設定中的設定式 hook（`git config --get-regexp '^hook\.'`），逐一以 `hook.<名>.enabled=false` 停用（名稱含 `=` 者用 `--config-env` + OMMD_GIT_FALSE），置於子命令之前；gh/glab 的覆寫透過 GIT_CONFIG_* 接在使用者既有 GIT_CONFIG_COUNT 之後。`scripts/callsites.json` 中 `agent/repo_git.rs` 由 3 改 4，並補第 4 處（runs_programs 僅讀 repo 設定偵測可執行鍵）的理由。新增測試 d382_fsmonitor（5 項）、d385_hooks（4 項），repo_git 單元測試補 2 項；與 main 已在 worktree 合併並解決 tests/it/main.rs mod 字母序衝突，head 與 main 可合併（merge-base --is-ancestor main 通過）。

驗收條件（D-382-merge-platform.md）：callsite-lint PASS（OK 59）、module_lint --base 通過、bash -n 486 檔失敗 0 / shellcheck error 0、doc-refs PASS、d382_fsmonitor QUICK PASS 5 項、d385_hooks QUICK PASS 4 項、quick_test.py repo_git 13 passed 0 failed。以上以交接單記載之本機/CI 驗證為準；本 review 僅讀（Read/Grep/Glob/Edit，Edit 僅限本單），未獨立執行建置或測試。PR 與 commit 訊息未引用 REQ 編號，故無需對照需求文件。

未發現可重現的缺陷：未刪除既有行為、未引入與任務無關的改動、無衝突標記、無備份/暫存檔、無 crates/ 外 .rs、無策略性 scripts/hooks/.claude/.github/AGENTS.md 變更（callsites.json 僅為 callsite_lint 登記），docs/usage.md 僅補行為說明。

**備註：**
- 本機 git 2.53，設定式 hook（git 2.54+ `hook.<名>.command`）與 `--config-env` 的停用效果未實際驗證，僅驗證引數順序與傳遞；D-382 筆記已將此列為已知限制。
- 條件式 include（`includeIf "onbranch:…"`）的設定式 hook，在新 worktree 建立前的讀取中列不到（已於 D-382 筆記註明）。
- hook 名稱含空白時以 `-c hook.<名>.enabled=false` 傳遞，git 對此類鍵的解析未在本改動驗證；極端邊緣案例，非缺陷。
- docs/usage.md:4869「private-key」疑似憑證為既存行，非本 PR 新增，不列入本次判定。
