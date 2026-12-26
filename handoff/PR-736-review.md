**Task ID:** PR-736-review
**From:** 推進器（review-start.sh，自動）
**To:** review（非常駐 tab）
**Background:** 任務 D-225 的 PR #736（swe 分支 `D-225-swe-20262343`）等 review（作者、審查者、合併者分開：你只審，合併由 platform 經腳本或使用者執行）。CI 的 build／test／lint 與 merge-guard 由腳本另外判定。你的判定決定是否合入 main：PASS → platform 以腳本用 merge commit 合併（碰資源類／策略面則改由使用者在 GitHub 合併）；FAIL → 退回該任務在原分支修正後重推。
**PR head：** 4a2cc4cc6c0d48611cf0e92156e85b7d7fcbf227
**Scope:** 只審查、只讀。你只有 Read／Grep／Glob 與 Edit（權限只允許 Edit 本單；其他工具與寫入一律被拒、不會詢問）；唯一可寫的是本單最後的 Reply 區。審查資料都在 /home/ubuntu/Workspace/oh-my-moda/docs/coordination/.review/PR-736/。review tab 不需回報 AGENTS.md hash（非常駐工具角色）。

## 本批任務
| Task ID | 合併單（含驗收條件） | 任務完整 diff（依序讀完） | 新增／刪除行 |
|---|---|---|---|
| D-225 | /home/ubuntu/Workspace/oh-my-moda/handoff/D-225-merge-platform.md | /home/ubuntu/Workspace/oh-my-moda/docs/coordination/.review/PR-736/PR.part-00.diff /home/ubuntu/Workspace/oh-my-moda/docs/coordination/.review/PR-736/PR.part-01.diff /home/ubuntu/Workspace/oh-my-moda/docs/coordination/.review/PR-736/PR.part-02.diff /home/ubuntu/Workspace/oh-my-moda/docs/coordination/.review/PR-736/PR.part-03.diff /home/ubuntu/Workspace/oh-my-moda/docs/coordination/.review/PR-736/PR.part-04.diff /home/ubuntu/Workspace/oh-my-moda/docs/coordination/.review/PR-736/PR.part-05.diff | 5693／473 |

**Steps:**（每步用真的 tool 呼叫；不載入其他 skill）
1. Read /home/ubuntu/Workspace/oh-my-moda/docs/coordination/.review/PR-736/checks.md 與 /home/ubuntu/Workspace/oh-my-moda/docs/coordination/.review/PR-736/files.txt：記下自動檢查列出的項目與改了哪些檔。
2. Read 上表的 PR 紀錄（swe 寫的說明與驗收條件、REQ 編號）；有 REQ 編號就用 Grep（pattern `REQ-<編號>`，path /home/ubuntu/Workspace/oh-my-moda/oh-my-moda/docs/requirements/sa，files_with_matches）找到檔案後 Read 其功能描述與驗收條件。
3. Read 上表列出的 diff 檔，全部讀完（檔案長就用 offset 分段讀到結尾）。
4. 核對：改動是否符合驗收條件與 REQ；有無明顯正確性 bug（邏輯錯、panic／unwrap 於使用者輸入、錯誤被吞掉）、刪掉既有行為、與任務無關的改動、改 scripts／hooks、備份暫存檔、巢狀重複目錄、crates/ 外不會編譯的 .rs、憑證。不確定是否為缺陷 → 寫進 Reply 的「**備註：**」區並判 PASS，不列 FAIL。
5. 用 Edit 在本單最後一行（Reply 標題行，括號註明判定寫在此行之後）之後寫判定（old_string＝Read 本單取得的最後一行，逐字複製；全檔只有它是完整的標題行）。格式：「**Head：** <PR head 40 位>」下一行「**Review：** PASS」或「**Review：** FAIL」（全單各一行、不放在 ``` 區塊或 > 引用內）；FAIL 時每個有問題的任務一行「- <TaskID>｜實作缺陷｜<理由>」或「- <TaskID>｜需求待釐清｜<理由>」（沒問題的任務不列，摘要寫成一般段落、不用清單符號）；判定標準：只有可重現的缺陷（寫出輸入／狀態→錯誤結果與 file:line）、未達成的驗收條件（引用條文）、安全或資料遺失問題、違反產品原則或 CI 必要規範、會讓流程腳本讀錯的文件內容（例：合併衝突標記）才 FAIL；其餘（文件小錯、設計取捨、既存問題、推測性風險）寫在 Reply 最後的「**備註：**」區（每條一行「- …」，不用 ｜ 格式）並判 PASS。宣稱「缺少／未列」前須 Grep 查證（含交接單與同號的多個 REQ 檔）。。Head 照抄 `4a2cc4cc6c0d48611cf0e92156e85b7d7fcbf227`（40 位，不可縮短）。要改判定就 Edit 原有的兩行，不要再加一組。
6. Read /home/ubuntu/Workspace/oh-my-moda/handoff/PR-736-review.md（offset 用最後 20 行）確認判定格式正確。完成後本輪結束：不 prompt 任何人；推進器讀到判定會自動處理並關本 tab。

## Reply（review 判定寫在此行之後）

**Head：** 4a2cc4cc6c0d48611cf0e92156e85b7d7fcbf227
**Review：** PASS

審查方式：讀完 6 份 diff，對照 REQ-320；另讀 worktree 的 `settings_env`、`permission/readonly` 查證兩個安全疑點。本 tab 只讀，未執行任何測試或命令。未找到可重現的漏擋、allow 誤放行或資料遺失缺陷；這不代表解析器已無缺口。

**備註：**
- 需 PM 處理：AC-304-19「選用 bash」部分未實作（沒有任何規則時 `[[ -f a.txt && 1 -lt 2 ]] && ls` 仍詢問），REQ-320 FR-320-09「REQ-304 的唯讀判定採用相同條件」一句同樣未完成。REQ-304 AC-304-19 與 backlog 的 D-225 列都寫由 D-225 驗收。本次不判 FAIL，依據是 lead 2026-12-26 在 handoff/D-225-verify-fail.md 的裁決（行為較嚴、不誤放行、不阻擋 #736）。PM 須在標 D-225 驗收通過前決定改掛任務或補實作，否則驗收會在此條失敗。
- docs/usage.md 規則表寫 `[[ … ]]`、`[ … ]`、`test`「不需要規則」；沒有任何 allow 規則時 `[[ … ]]` 仍會詢問，宜隨上一項補充說明。
- REQ-320「分批建議」要求行為變更寫入 changelog；repo 內只有 handoff/ 下的 CHANGELOG 檔，沒有找到含 D-225 的產品 changelog，發版說明需列入（執行 shell 改為 bash、移除六個環境變數）。
- `shell/project_env.rs` 的 `is_blocked` 目前只用於 debug log；FR-320-05 現在成立，是因為 `settings_env/merge.rs` 整段不套用專案層與 local 層的 `env`。SA-320 啟用專案層 `env` 時必須併入此清單，否則 `BASH_FUNC_*` 會生效。
- AC-320-07 中技能內嵌命令、`!` 模式、Monitor 尚未實作，須由各自任務補測（PR 說明已列）。
