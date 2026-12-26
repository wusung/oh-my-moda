**Task ID:** PR-736-review
**From:** 推進器（review-start.sh，自動）
**To:** review（非常駐 tab）
**Background:** 任務 D-225 的 PR #736（swe 分支 `D-225-swe-20262343`）等 review（作者、審查者、合併者分開：你只審，合併由 platform 經腳本或使用者執行）。CI 的 build／test／lint 與 merge-guard 由腳本另外判定。你的判定決定是否合入 main：PASS → platform 以腳本用 merge commit 合併（碰資源類／策略面則改由使用者在 GitHub 合併）；FAIL → 退回該任務在原分支修正後重推。
**PR head：** 28031cf84fc3dd0b28fe57dc2e2a329081b9fad2
**Scope:** 只審查、只讀。你只有 Read／Grep／Glob 與 Edit（權限只允許 Edit 本單；其他工具與寫入一律被拒、不會詢問）；唯一可寫的是本單最後的 Reply 區。審查資料都在 /home/ubuntu/Workspace/oh-my-moda/docs/coordination/.review/PR-736/。review tab 不需回報 AGENTS.md hash（非常駐工具角色）。

## 本批任務
| Task ID | 合併單（含驗收條件） | 任務完整 diff（依序讀完） | 新增／刪除行 |
|---|---|---|---|
| D-225 | /home/ubuntu/Workspace/oh-my-moda/handoff/D-225-merge-platform.md | /home/ubuntu/Workspace/oh-my-moda/docs/coordination/.review/PR-736/PR.part-00.diff /home/ubuntu/Workspace/oh-my-moda/docs/coordination/.review/PR-736/PR.part-01.diff /home/ubuntu/Workspace/oh-my-moda/docs/coordination/.review/PR-736/PR.part-02.diff /home/ubuntu/Workspace/oh-my-moda/docs/coordination/.review/PR-736/PR.part-03.diff /home/ubuntu/Workspace/oh-my-moda/docs/coordination/.review/PR-736/PR.part-04.diff /home/ubuntu/Workspace/oh-my-moda/docs/coordination/.review/PR-736/PR.part-05.diff | 5721／473 |

**Steps:**（每步用真的 tool 呼叫；不載入其他 skill）
1. Read /home/ubuntu/Workspace/oh-my-moda/docs/coordination/.review/PR-736/checks.md 與 /home/ubuntu/Workspace/oh-my-moda/docs/coordination/.review/PR-736/files.txt：記下自動檢查列出的項目與改了哪些檔。
2. Read 上表的 PR 紀錄（swe 寫的說明與驗收條件、REQ 編號）；有 REQ 編號就用 Grep（pattern `REQ-<編號>`，path /home/ubuntu/Workspace/oh-my-moda/oh-my-moda/docs/requirements/sa，files_with_matches）找到檔案後 Read 其功能描述與驗收條件。
3. Read 上表列出的 diff 檔，全部讀完（檔案長就用 offset 分段讀到結尾）。
4. 核對：改動是否符合驗收條件與 REQ；有無明顯正確性 bug（邏輯錯、panic／unwrap 於使用者輸入、錯誤被吞掉）、刪掉既有行為、與任務無關的改動、改 scripts／hooks、備份暫存檔、巢狀重複目錄、crates/ 外不會編譯的 .rs、憑證。不確定是否為缺陷 → 寫進 Reply 的「**備註：**」區並判 PASS，不列 FAIL。
5. 用 Edit 在本單最後一行（Reply 標題行，括號註明判定寫在此行之後）之後寫判定（old_string＝Read 本單取得的最後一行，逐字複製；全檔只有它是完整的標題行）。格式：「**Head：** <PR head 40 位>」下一行「**Review：** PASS」或「**Review：** FAIL」（全單各一行、不放在 ``` 區塊或 > 引用內）；FAIL 時每個有問題的任務一行「- <TaskID>｜實作缺陷｜<理由>」或「- <TaskID>｜需求待釐清｜<理由>」（沒問題的任務不列，摘要寫成一般段落、不用清單符號）；判定標準：只有可重現的缺陷（寫出輸入／狀態→錯誤結果與 file:line）、未達成的驗收條件（引用條文）、安全或資料遺失問題、違反產品原則或 CI 必要規範、會讓流程腳本讀錯的文件內容（例：合併衝突標記）才 FAIL；其餘（文件小錯、設計取捨、既存問題、推測性風險）寫在 Reply 最後的「**備註：**」區（每條一行「- …」，不用 ｜ 格式）並判 PASS。宣稱「缺少／未列」前須 Grep 查證（含交接單與同號的多個 REQ 檔）。。Head 照抄 `28031cf84fc3dd0b28fe57dc2e2a329081b9fad2`（40 位，不可縮短）。要改判定就 Edit 原有的兩行，不要再加一組。
6. Read /home/ubuntu/Workspace/oh-my-moda/handoff/PR-736-review.md（offset 用最後 20 行）確認判定格式正確。完成後本輪結束：不 prompt 任何人；推進器讀到判定會自動處理並關本 tab。

## Reply（review 判定寫在此行之後）
**Head：** 28031cf84fc3dd0b28fe57dc2e2a329081b9fad2
**Review：** PASS

已讀完 6 份 diff，對照 REQ-320，並抽查 worktree 中的設定檔 env 合併、唯讀判定與 shell 呼叫端。未找到會漏擋、誤放行或資料遺失的可重現缺陷；本次為靜態審查，未執行任何命令或測試。有一項已知的驗收缺口（備註第一條），依 lead 2026-12-26 的裁示不阻擋本 PR。

**備註：**
- 驗收缺口，PM 標 Deployed 前須處理：REQ-304 FR-304-03、AC-304-19（選用 bash）與 REQ-320 FR-320-09「REQ-304 的唯讀判定採用相同條件」尚未實作。重現：沒有任何規則、default 模式 `-p` 執行 `[[ -f a.txt && 1 -lt 2 ]] && ls`，AC 要求執行，現況詢問而不執行。原因：`oh-my-moda/crates/oh-my-moda-config/src/permission/readonly/syntax.rs:170` 拒絕任何帶 `heading` 的命令，`[[ … ]]` 現在帶 `Heading::Condition`；`permission/readonly/tests/syntax.rs:82-85` 仍只斷言詢問。行為偏嚴，不會誤放行。
- 上一條的裁決紀錄彼此不一致：backlog D-225 列與 REQ-304（2026-12-24，PM）寫明由 D-225 驗收；`handoff/D-225-verify-fail.md:57`（2026-12-26，lead）寫「是否納入屬 PM 判定、不阻擋 #736」。PM 須擇一：另立任務補做，或修改 AC-304-19 的歸屬。
- `docs/usage.md` 的「不需要規則的命令」段落把 `[[ … ]]` 列入，並寫「單獨執行時，屬於唯讀的寫法免詢問」；`[[ … ]]` 單獨執行且沒有規則時目前一律詢問，文件應寫明此例外。
- `oh-my-moda/crates/oh-my-moda-config/src/shell/project_env.rs` 的 `is_blocked` 只用於 debug log。FR-320-05 目前成立，是因為 `settings_env/merge.rs:38` 整段忽略專案層與 local 層的 `env`；SA-320 開放專案層時須把這份清單併入實際的阻擋清單，否則 `BASH_FUNC_*` 會生效。

