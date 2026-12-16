**Task ID:** PR-251-review
**From:** 推進器（review-start.sh，自動）
**To:** review（非常駐 tab）
**Background:** 任務 MAIN-CI-fail-41b923d90cb2 的 PR #251（swe 分支 `MAIN-CI-fail-41b923d90cb2-swe-20261559`）等 review（作者、審查者、合併者分開：你只審，合併由 platform 經腳本或使用者執行）。CI 的 build／test／lint 與 merge-guard 由腳本另外判定。你的判定決定是否合入 main：PASS → platform 以腳本用 merge commit 合併（碰資源類／策略面則改由使用者在 GitHub 合併）；FAIL → 退回該任務在原分支修正後重推。
**PR head：** d51e41801d39902e8d30e8aa6aae35bff4c140c1
**Scope:** 只審查、只讀。你只有 Read／Grep／Glob／Edit／Write；唯一可寫的是本單最後的 Reply 區。審查資料都在 /home/ubuntu/Workspace/oh-my-moda/docs/coordination/.review/PR-251/。review tab 不需回報 AGENTS.md hash（非常駐工具角色）。

## 本批任務
| Task ID | 合併單（含驗收條件） | 任務完整 diff（依序讀完） | 新增／刪除行 |
|---|---|---|---|
| MAIN-CI-fail-41b923d90cb2 | /home/ubuntu/Workspace/oh-my-moda/handoff/MAIN-CI-fail-41b923d90cb2-merge-platform.md | /home/ubuntu/Workspace/oh-my-moda/docs/coordination/.review/PR-251/PR.diff | 5／0 |

**Steps:**（每步用真的 tool 呼叫；不載入其他 skill）
1. Read /home/ubuntu/Workspace/oh-my-moda/docs/coordination/.review/PR-251/checks.md 與 /home/ubuntu/Workspace/oh-my-moda/docs/coordination/.review/PR-251/files.txt：記下自動檢查列出的項目與改了哪些檔。
2. Read 上表的 PR 紀錄（swe 寫的說明與驗收條件、REQ 編號）；有 REQ 編號就用 Grep（pattern `REQ-<編號>`，path /home/ubuntu/Workspace/oh-my-moda/oh-my-moda/docs/requirements/sa，files_with_matches）找到檔案後 Read 其功能描述與驗收條件。
3. Read 上表列出的 diff 檔，全部讀完（檔案長就用 offset 分段讀到結尾）。
4. 核對：改動是否符合驗收條件與 REQ；有無明顯正確性 bug（邏輯錯、panic／unwrap 於使用者輸入、錯誤被吞掉）、刪掉既有行為、與任務無關的改動、改 scripts／hooks、備份暫存檔、巢狀重複目錄、crates/ 外不會編譯的 .rs、憑證。有疑義但不確定是缺陷 → 分類寫「需求待釐清」。
5. 用 Edit 在本單最後一行（Reply 標題行，括號註明判定寫在此行之後）之後寫判定（old_string＝Read 本單取得的最後一行，逐字複製；全檔只有它是完整的標題行）。格式：「**Head：** <PR head 40 位>」下一行「**Review：** PASS」或「**Review：** FAIL」（全單各一行、不放在 ``` 區塊或 > 引用內）；FAIL 時每個有問題的任務一行「- <TaskID>｜實作缺陷｜<理由>」或「- <TaskID>｜需求待釐清｜<理由>」（沒問題的任務不列，摘要寫成一般段落、不用清單符號）。Head 照抄 `d51e41801d39902e8d30e8aa6aae35bff4c140c1`（40 位，不可縮短）。要改判定就 Edit 原有的兩行，不要再加一組。
6. Read /home/ubuntu/Workspace/oh-my-moda/handoff/PR-251-review.md（offset 用最後 20 行）確認判定格式正確。完成後本輪結束：不 prompt 任何人；推進器讀到判定會自動處理並關本 tab。

## Reply（review 判定寫在此行之後）

**Head：** d51e41801d39902e8d30e8aa6aae35bff4c140c1
**Review：** PASS

本 PR 僅異動 docs/notes/swe/MAIN-CI-fail-41b923d90cb2.md（5 行插入，0 刪除），為純文件的 swe 筆記，未觸碰 crates/、scripts／hooks／.claude／.github／AGENTS.md，亦無備份暫存檔、巢狀重複目錄、衝突標記或憑證，與 checks.md 自動檢查所列全部一致。PR 說明已標 `**純文件：** 是`，符合 merge-guard 對無 crates/ 程式碼變動之純文件任務的說明要求。

實體缺陷（args.rs 802 行 > FILE_MAX=800，CI lint FAIL）已於 main 經 SA-250 修正：args.rs 已壓至 775 行（≤ 800）、`commands/args/`（mod.rs／agent_prompt.rs／forward_subagent.rs）已存在、`module_lint.py --report` 輸出 `MODULE-LINT OK 204` 且 args.rs 不在違規列表；此 worktree 於 main 之上無獨立提交（`git rev-list --count main..HEAD` = 0，`git diff main HEAD -- crates/` 無差異），本輪無程式碼異動屬預期。筆記內容準確：`cargo check --workspace --tests` exit 0；`cargo test --workspace --no-fail-fast` 唯 `sa201_paste_collapse.rs` 2 個 PTY bracketed-paste 失敗（`prompt never appeared`／`expected exactly one model submission, got 0`），為 pre-existing、與 args.rs 無關且未動。未發現正確性缺陷、未刪除既有行為、無與任務無關的改動。判定 PASS，可由 platform 以 merge commit 合併入 main。
