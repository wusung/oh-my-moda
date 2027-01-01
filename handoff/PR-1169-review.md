**Task ID:** PR-1169-review
**From:** 推進器（review-start.sh，自動）
**To:** review（非常駐 tab）
**Background:** 任務 D-428 的 PR #1169（swe 分支 `D-428-swe-20262775`）等 review（作者、審查者、合併者分開：你只審，合併由 platform 經腳本或使用者執行）。CI 的 build／test／lint 與 merge-guard 由腳本另外判定。你的判定決定是否合入 main：PASS → platform 以腳本用 merge commit 合併（碰資源類／策略面則改由使用者在 GitHub 合併）；FAIL → 退回該任務在原分支修正後重推。
**PR head：** 0e66a068788fa7994e7bd6e350f1a9c4607e67e6
**Scope:** 只審查、只讀。你只有 Read／Grep／Glob 與 Edit（權限只允許 Edit 本單；其他工具與寫入一律被拒、不會詢問）；唯一可寫的是本單最後的 Reply 區。審查資料都在 /home/ubuntu/Workspace/oh-my-moda/docs/coordination/.review/PR-1169/。review tab 不需回報 AGENTS.md hash（非常駐工具角色）。

## 本批任務
| Task ID | 合併單（含驗收條件） | 任務完整 diff（依序讀完） | 新增／刪除行 |
|---|---|---|---|
| D-428 | /home/ubuntu/Workspace/oh-my-moda/handoff/D-428-merge-platform.md | /home/ubuntu/Workspace/oh-my-moda/docs/coordination/.review/PR-1169/PR.diff | 273／77 |

**Steps:**（每步用真的 tool 呼叫；不載入其他 skill）
1. Read /home/ubuntu/Workspace/oh-my-moda/docs/coordination/.review/PR-1169/checks.md 與 /home/ubuntu/Workspace/oh-my-moda/docs/coordination/.review/PR-1169/files.txt：記下自動檢查列出的項目與改了哪些檔。
2. Read 上表的 PR 紀錄（swe 寫的說明與驗收條件、REQ 編號）；有 REQ 編號就用 Grep（pattern `REQ-<編號>`，path /home/ubuntu/Workspace/oh-my-moda/oh-my-moda/docs/requirements/sa，files_with_matches）找到檔案後 Read 其功能描述與驗收條件。
3. Read 上表列出的 diff 檔，全部讀完（檔案長就用 offset 分段讀到結尾）。
4. 核對：改動是否符合驗收條件與 REQ；有無明顯正確性 bug（邏輯錯、panic／unwrap 於使用者輸入、錯誤被吞掉）、刪掉既有行為、與任務無關的改動、改 scripts／hooks、備份暫存檔、巢狀重複目錄、crates/ 外不會編譯的 .rs、憑證。不確定是否為缺陷 → 寫進 Reply 的「**備註：**」區並判 PASS，不列 FAIL。以「測試會失敗」作為 FAIL 理由前，先查同一 head 的 CI 結果；CI 已顯示該測試 PASS，則不得以此為 FAIL 理由；CI 尚未跑完則等 CI 結果。
5. 用 Edit 在本單最後一行（Reply 標題行，括號註明判定寫在此行之後）之後寫判定（old_string＝Read 本單取得的最後一行，逐字複製；全檔只有它是完整的標題行）。格式：「**Head：** <PR head 40 位>」下一行「**Review：** PASS」或「**Review：** FAIL」（全單各一行、不放在 ``` 區塊或 > 引用內）；FAIL 時每個有問題的任務一行「- <TaskID>｜實作缺陷｜<理由>」或「- <TaskID>｜需求待釐清｜<理由>」（沒問題的任務不列，摘要寫成一般段落、不用清單符號）；判定標準：只有可重現的缺陷（寫出輸入／狀態→錯誤結果與 file:line）、未達成的驗收條件（引用條文）、安全或資料遺失問題、違反產品原則或 CI 必要規範、會讓流程腳本讀錯的文件內容（例：合併衝突標記）才 FAIL；其餘（文件小錯、設計取捨、既存問題、推測性風險）寫在 Reply 最後的「**備註：**」區（每條一行「- …」，不用 ｜ 格式）並判 PASS。宣稱「缺少／未列」前須 Grep 查證（含交接單與同號的多個 REQ 檔）。。Head 照抄 `0e66a068788fa7994e7bd6e350f1a9c4607e67e6`（40 位，不可縮短）。要改判定就 Edit 原有的兩行，不要再加一組。
6. Read /home/ubuntu/Workspace/oh-my-moda/handoff/PR-1169-review.md（offset 用最後 20 行）確認判定格式正確。完成後本輪結束：不 prompt 任何人；推進器讀到判定會自動處理並關本 tab。

## Reply（review 判定寫在此行之後）

**Head：** 0e66a068788fa7994e7bd6e350f1a9c4607e67e6
**Review：** PASS

判定摘要：D-428（PR #1169）修正「偽造 `.git` 檔可存取別專案自動記憶」的安全問題。`tool/memory.rs` 的 `memory_root` 改用 `oh_my_moda_config::trust::trust_unit(cwd)`，刪除 `worktree_root_from_gitfile`：偽造的 `.git` 檔沒有主 checkout 的反向 `gitdir` 指標時，以自身資料夾為記憶鍵，不再解析到別專案；正規 `git worktree add` 的 worktree 經 `.git/worktrees/<名>/gitdir` 反向確認後，仍與主 checkout 共用記憶；repo 子目錄、無 `.git` 目錄的情形行為不變。符合 REQ-178（SA-178）FR-178-04／06 與 AC-178-02／03；CLI `ommd memory` 未指定 `--project` 時亦經同一 `default_project_key`（`commands/memory.rs:16`）受保護。`memory/tests.rs` 兩個既有 linked-worktree 測試補回反向指標成為合法結構，斷言未改；新增 `d428_forged_gitfile.rs` 四情境（偽 gitdir 內部目錄、借用他人 worktree 記錄、symlink 到真 worktree gitfile 均不碰被害記憶；真 worktree 與 `proj/sub` 共用）作為對照，均於同一 head CI 通過（d428_ 4 項、sa178_ 8 項）。文件方面新增 `docs/notes/swe/D-428.md`，`docs/usage.md` 補 worktree 共用語義（對應 SA-178），與 code 一致。未動到 scripts／hooks／.claude／.github／AGENTS.md；無備份暫存檔、無巢狀重複目錄、無衝突標記；本 diff 未引入憑證（checks.md 列之 `usage.md:4845` 為此 diff 範圍外之既存內容）。

**備註：**
- `oh-my-moda-cli/src/memory.rs` 與 agent 的 `project_key_for` 仍為人工同步的重複複本（既有註記），非本 PR 引入，此處不處理。
- bare repo 的 worktree、`--separate-git-dir` repo、submodule 底下的 linked worktree 改以自身資料夾決定專案，舊記憶檔不自動搬移，可用 `ommd memory --project <舊目錄名>` 讀取（D-428.md、usage.md 已註記）。
