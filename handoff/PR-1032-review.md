**Task ID:** PR-1032-review
**From:** 推進器（review-start.sh，自動）
**To:** review（非常駐 tab）
**Background:** 任務 SA-377 的 PR #1032（swe 分支 `SA-377-swe-20262689`）等 review（作者、審查者、合併者分開：你只審，合併由 platform 經腳本或使用者執行）。CI 的 build／test／lint 與 merge-guard 由腳本另外判定。你的判定決定是否合入 main：PASS → platform 以腳本用 merge commit 合併（碰資源類／策略面則改由使用者在 GitHub 合併）；FAIL → 退回該任務在原分支修正後重推。
**PR head：** dba61e179f2171f35c7e814ffcbb37078ae5e472
**Scope:** 只審查、只讀。你只有 Read／Grep／Glob 與 Edit（權限只允許 Edit 本單；其他工具與寫入一律被拒、不會詢問）；唯一可寫的是本單最後的 Reply 區。審查資料都在 /home/ubuntu/Workspace/oh-my-moda/docs/coordination/.review/PR-1032/。review tab 不需回報 AGENTS.md hash（非常駐工具角色）。

## 本批任務
| Task ID | 合併單（含驗收條件） | 任務完整 diff（依序讀完） | 新增／刪除行 |
|---|---|---|---|
| SA-377 | /home/ubuntu/Workspace/oh-my-moda/handoff/SA-377-merge-platform.md | /home/ubuntu/Workspace/oh-my-moda/docs/coordination/.review/PR-1032/PR.diff | 1091／6 |

**Steps:**（每步用真的 tool 呼叫；不載入其他 skill）
1. Read /home/ubuntu/Workspace/oh-my-moda/docs/coordination/.review/PR-1032/checks.md 與 /home/ubuntu/Workspace/oh-my-moda/docs/coordination/.review/PR-1032/files.txt：記下自動檢查列出的項目與改了哪些檔。
2. Read 上表的 PR 紀錄（swe 寫的說明與驗收條件、REQ 編號）；有 REQ 編號就用 Grep（pattern `REQ-<編號>`，path /home/ubuntu/Workspace/oh-my-moda/oh-my-moda/docs/requirements/sa，files_with_matches）找到檔案後 Read 其功能描述與驗收條件。
3. Read 上表列出的 diff 檔，全部讀完（檔案長就用 offset 分段讀到結尾）。
4. 核對：改動是否符合驗收條件與 REQ；有無明顯正確性 bug（邏輯錯、panic／unwrap 於使用者輸入、錯誤被吞掉）、刪掉既有行為、與任務無關的改動、改 scripts／hooks、備份暫存檔、巢狀重複目錄、crates/ 外不會編譯的 .rs、憑證。不確定是否為缺陷 → 寫進 Reply 的「**備註：**」區並判 PASS，不列 FAIL。以「測試會失敗」作為 FAIL 理由前，先查同一 head 的 CI 結果；CI 已顯示該測試 PASS，則不得以此為 FAIL 理由；CI 尚未跑完則等 CI 結果。
5. 用 Edit 在本單最後一行（Reply 標題行，括號註明判定寫在此行之後）之後寫判定（old_string＝Read 本單取得的最後一行，逐字複製；全檔只有它是完整的標題行）。格式：「**Head：** <PR head 40 位>」下一行「**Review：** PASS」或「**Review：** FAIL」（全單各一行、不放在 ``` 區塊或 > 引用內）；FAIL 時每個有問題的任務一行「- <TaskID>｜實作缺陷｜<理由>」或「- <TaskID>｜需求待釐清｜<理由>」（沒問題的任務不列，摘要寫成一般段落、不用清單符號）；判定標準：只有可重現的缺陷（寫出輸入／狀態→錯誤結果與 file:line）、未達成的驗收條件（引用條文）、安全或資料遺失問題、違反產品原則或 CI 必要規範、會讓流程腳本讀錯的文件內容（例：合併衝突標記）才 FAIL；其餘（文件小錯、設計取捨、既存問題、推測性風險）寫在 Reply 最後的「**備註：**」區（每條一行「- …」，不用 ｜ 格式）並判 PASS。宣稱「缺少／未列」前須 Grep 查證（含交接單與同號的多個 REQ 檔）。。Head 照抄 `dba61e179f2171f35c7e814ffcbb37078ae5e472`（40 位，不可縮短）。要改判定就 Edit 原有的兩行，不要再加一組。
6. Read /home/ubuntu/Workspace/oh-my-moda/handoff/PR-1032-review.md（offset 用最後 20 行）確認判定格式正確。完成後本輪結束：不 prompt 任何人；推進器讀到判定會自動處理並關本 tab。

## Reply（review 判定寫在此行之後）

**Head：** dba61e179f2171f35c7e814ffcbb37078ae5e472
**Review：** PASS

SA-377（PR #1032）：狀態列 JSON 補上 git 欄位（workspace.repo、workspace.git_worktree、worktree.*）。改動限於 docs/notes/swe/SA-377.md、docs/usage.md、oh-my-moda/crates/oh-my-moda-cli/src/statusline/{git_info.rs（新）、git_watch.rs（新）、payload.rs、exec.rs 僅把 spawn_reader／kill_group 視野提為 pub(super)}，以及測試 git_info/tests.rs（新）、git_watch/tests.rs（新）、tests/it/sa377_statusline_git.rs（新）與 tests/it/main.rs 模組註冊。未動 scripts／hooks／.claude／.github／AGENTS.md；無巢狀重複目錄、備份暫存檔、衝突標記、憑證，與 checks.md 自動檢查一致。

與 REQ-076（REQ-076-statusline.md）及 SA-377 合併單驗收條件逐條核對，皆達成：
- FR-076-09 省略規則：set_git 缺值鍵移除、不送 null；workspace.git_worktree 非 linked worktree 省略；workspace.repo 無 origin 省略；worktree.* 僅 --worktree／EnterWorktree 會話存在（payload.rs set_git；git_info.rs git_worktree_name／repo_info／branch）。
- FR-076-10 非阻塞查詢：GitWatch 背景單一執行緒，submit 立即用快取欄位更新並不等 git；run_git 整次 2 秒（GIT_TIMEOUT），逾時以 process group SIGKILL 終止並省略欄位；stdin 設為 null、stderr 不進輸出（git_watch.rs query_git／run；git_info.rs run_git）。
- AC-076-10：非 git 目錄不查分支，git 欄位全缺席（git_info.rs deadline／None 規則；sa377_statusline_git.rs outside_a_repo_there_are_no_git_fields）。
- AC-076-11：parse_origin 移除 userinfo，JSON 與 raw status 不含帳密；git@gitlab.com:g/sub/r.git 解析為 owner=g/sub（git_info/tests.rs；sa377_statusline_git.rs origin_is_sent_without_its_credentials）。
- AC-076-12：linked worktree 回傳 git_worktree 名稱且無 worktree 鍵；--worktree 會話回傳 worktree.{name,path,original_cwd,branch,original_branch}（sa377_statusline_git.rs linked_worktree_is_named_but_is_not_a_worktree_session、worktree_session_describes_both_directories）。
- AC-076-13：git 無回應時提示框不延遲、欄位省略，且 git 行程群組被終止（sa377_statusline_git.rs unresponsive_git_is_stopped_and_its_fields_are_omitted，linux）。

CI：合併單記載 3b54a6613 之後僅 docs/notes/swe/SA-377.md 再異動；cli --lib 280 passed／3 ignored，sa377_ 8、sa096_ 5、d243_ 19 已 PASS，HEAD 僅改文件，故採用該結果，無須重跑。

備註：
- query_git 以同一 2 秒 deadline 共用 git-worktree、repo、branch（×2）最多四次查詢，極端情形累積等待可超過 2 秒，但各查詢皆於 deadline 前放棄，且 CI 已綠，屬設計取捨而非缺陷。
- 規格檔案實際名為 REQ-076-statusline.md（並無 REQ-076.md）；合併單引用的 REQ-076／FR-076-09／FR-076-10／AC-076-10～13 皆在該檔定義，核對無誤。
