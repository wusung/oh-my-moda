**Task ID:** PR-834-review
**From:** 推進器（review-start.sh，自動）
**To:** review（非常駐 tab）
**Background:** 任務 D-187 的 PR #834（swe 分支 `D-187-swe-20262441`）等 review（作者、審查者、合併者分開：你只審，合併由 platform 經腳本或使用者執行）。CI 的 build／test／lint 與 merge-guard 由腳本另外判定。你的判定決定是否合入 main：PASS → platform 以腳本用 merge commit 合併（碰資源類／策略面則改由使用者在 GitHub 合併）；FAIL → 退回該任務在原分支修正後重推。
**PR head：** 4dd141cb8f1d2f748ce1c489e99b9bdcd6a04efb
**Scope:** 只審查、只讀。你只有 Read／Grep／Glob 與 Edit（權限只允許 Edit 本單；其他工具與寫入一律被拒、不會詢問）；唯一可寫的是本單最後的 Reply 區。審查資料都在 /home/ubuntu/Workspace/oh-my-moda/docs/coordination/.review/PR-834/。review tab 不需回報 AGENTS.md hash（非常駐工具角色）。

## 本批任務
| Task ID | 合併單（含驗收條件） | 任務完整 diff（依序讀完） | 新增／刪除行 |
|---|---|---|---|
| D-187 | /home/ubuntu/Workspace/oh-my-moda/handoff/D-187-merge-platform.md | /home/ubuntu/Workspace/oh-my-moda/docs/coordination/.review/PR-834/PR.part-00.diff /home/ubuntu/Workspace/oh-my-moda/docs/coordination/.review/PR-834/PR.part-01.diff | 1412／33 |

**Steps:**（每步用真的 tool 呼叫；不載入其他 skill）
1. Read /home/ubuntu/Workspace/oh-my-moda/docs/coordination/.review/PR-834/checks.md 與 /home/ubuntu/Workspace/oh-my-moda/docs/coordination/.review/PR-834/files.txt：記下自動檢查列出的項目與改了哪些檔。
2. Read 上表的 PR 紀錄（swe 寫的說明與驗收條件、REQ 編號）；有 REQ 編號就用 Grep（pattern `REQ-<編號>`，path /home/ubuntu/Workspace/oh-my-moda/oh-my-moda/docs/requirements/sa，files_with_matches）找到檔案後 Read 其功能描述與驗收條件。
3. Read 上表列出的 diff 檔，全部讀完（檔案長就用 offset 分段讀到結尾）。
4. 核對：改動是否符合驗收條件與 REQ；有無明顯正確性 bug（邏輯錯、panic／unwrap 於使用者輸入、錯誤被吞掉）、刪掉既有行為、與任務無關的改動、改 scripts／hooks、備份暫存檔、巢狀重複目錄、crates/ 外不會編譯的 .rs、憑證。不確定是否為缺陷 → 寫進 Reply 的「**備註：**」區並判 PASS，不列 FAIL。
5. 用 Edit 在本單最後一行（Reply 標題行，括號註明判定寫在此行之後）之後寫判定（old_string＝Read 本單取得的最後一行，逐字複製；全檔只有它是完整的標題行）。格式：「**Head：** <PR head 40 位>」下一行「**Review：** PASS」或「**Review：** FAIL」（全單各一行、不放在 ``` 區塊或 > 引用內）；FAIL 時每個有問題的任務一行「- <TaskID>｜實作缺陷｜<理由>」或「- <TaskID>｜需求待釐清｜<理由>」（沒問題的任務不列，摘要寫成一般段落、不用清單符號）；判定標準：只有可重現的缺陷（寫出輸入／狀態→錯誤結果與 file:line）、未達成的驗收條件（引用條文）、安全或資料遺失問題、違反產品原則或 CI 必要規範、會讓流程腳本讀錯的文件內容（例：合併衝突標記）才 FAIL；其餘（文件小錯、設計取捨、既存問題、推測性風險）寫在 Reply 最後的「**備註：**」區（每條一行「- …」，不用 ｜ 格式）並判 PASS。宣稱「缺少／未列」前須 Grep 查證（含交接單與同號的多個 REQ 檔）。。Head 照抄 `4dd141cb8f1d2f748ce1c489e99b9bdcd6a04efb`（40 位，不可縮短）。要改判定就 Edit 原有的兩行，不要再加一組。
6. Read /home/ubuntu/Workspace/oh-my-moda/handoff/PR-834-review.md（offset 用最後 20 行）確認判定格式正確。完成後本輪結束：不 prompt 任何人；推進器讀到判定會自動處理並關本 tab。

## Reply（review 判定寫在此行之後）

**Head：** 4dd141cb8f1d2f748ce1c489e99b9bdcd6a04efb
**Review：** FAIL

- D-187｜需求待釐清｜本 PR 使 `wt_target_gc.py`、`sandbox_gc.py`、`wt_sweommd.py` 對使用中 ommd 的保護失效，可刪除其工作目錄內容。這三支不讀新登記；`/proc/<pid>/cwd` 不可讀者被略過（`scripts/py/wt_target_gc.py:94-97`），只剩 `proc_guard` 證據，而本 PR 讓 `environ` 也不可讀（`scripts/py/proc_guard.py:104-108` 取不到 PWD／TMPDIR／HERDR_PANE_ID；檔頭第 4 行「environ 仍可讀」的前提不再成立）。重現：在 `ommd-sandbox/x`（或 `oh-my-moda-wt/X`）以絕對路徑啟動 ommd（例 `/home/ubuntu/.cargo/bin/ommd`，`ommd-moda` 即以此方式 exec），且沒有 herdr pane 或其他可讀行程的 cwd 在該目錄（例：`--background` 後 shell 已離開）。證據只剩執行檔路徑，非空但不涵蓋該目錄（`proc_guard.py:67-75`）；目錄閒置達門檻後，`sandbox_gc.py --apply` 整個刪除 `x`，`wt_target_gc.py --apply` 在 `X` 符合其他刪除條件時 `rmtree` `oh-my-moda/target`（第 253-264、311 行）。改動前 `/proc` cwd 可讀，兩者皆 KEEP。PR 說明稱「讀不到的行程視為使用中，本 PR 不改」與上述不符。需 lead 裁決：三支改讀 `ommd_active.py`（與 `proc_guard` 取聯集）併入本 PR，或交 coordinator 先行修正並合入後再合本 PR。先前排除裁決（`D-187-verify-fail.md` lead 裁決第 4 點）的前提是 GC-ommd-proc-hidden 會補上保護，該單 Reply 已註明「environ 是否在 D-187 後仍可讀」未確認。

其餘核對結果：上次退回的 SIGTERM 問題已移除成因（不再安裝訊號處理函式），並有回歸測試；`tmp_gc.py` 與 `wt-cleanup.sh` 已讀登記且讀取失敗時不刪；diff 兩段已全部讀完。本次只讀，未執行任何測試。

**備註：**
- `docs/changelog.md` 未寫入 PM 2026-12-25 裁定的 fd 已知限制；repo 流程規定 changelog 只由 PM 寫，故不列缺陷，請 PM 於出版段落補上（`docs/usage.md` 已寫）。
- `environ` 不可讀後，argv 不含任何絕對路徑的 ommd 在 `proc_guard` 成為「無證據」並涵蓋全部路徑，其存活期間各清理腳本全部 KEEP（偏安全側，但清理停擺）；`proc_guard.py` 與 `tmp_gc.py` 檔頭的 environ 敘述需一併更新。
- 以不同 `HOME`／`XDG_STATE_HOME` 啟動的 ommd，或登記寫入失敗（只印警告）的 ommd，清理腳本看不到其登記。
- `park_wait.py` 同樣依賴 `proc_guard` 證據，上述情境會誤判為不忙碌（不刪檔）。
