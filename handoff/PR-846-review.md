**Task ID:** PR-846-review
**From:** 推進器（review-start.sh，自動）
**To:** review（非常駐 tab）
**Background:** 任務 D-289 的 PR #846（swe 分支 `D-289-swe-20262462`）等 review（作者、審查者、合併者分開：你只審，合併由 platform 經腳本或使用者執行）。CI 的 build／test／lint 與 merge-guard 由腳本另外判定。你的判定決定是否合入 main：PASS → platform 以腳本用 merge commit 合併（碰資源類／策略面則改由使用者在 GitHub 合併）；FAIL → 退回該任務在原分支修正後重推。
**PR head：** 7b73c23842058fb1ea2c81f87aed5c13ad3a33e6
**Scope:** 只審查、只讀。你只有 Read／Grep／Glob 與 Edit（權限只允許 Edit 本單；其他工具與寫入一律被拒、不會詢問）；唯一可寫的是本單最後的 Reply 區。審查資料都在 /home/ubuntu/Workspace/oh-my-moda/docs/coordination/.review/PR-846/。review tab 不需回報 AGENTS.md hash（非常駐工具角色）。

## 本批任務
| Task ID | 合併單（含驗收條件） | 任務完整 diff（依序讀完） | 新增／刪除行 |
|---|---|---|---|
| D-289 | /home/ubuntu/Workspace/oh-my-moda/handoff/D-289-merge-platform.md | /home/ubuntu/Workspace/oh-my-moda/docs/coordination/.review/PR-846/PR.diff | 1378／8 |

**Steps:**（每步用真的 tool 呼叫；不載入其他 skill）
1. Read /home/ubuntu/Workspace/oh-my-moda/docs/coordination/.review/PR-846/checks.md 與 /home/ubuntu/Workspace/oh-my-moda/docs/coordination/.review/PR-846/files.txt：記下自動檢查列出的項目與改了哪些檔。
2. Read 上表的 PR 紀錄（swe 寫的說明與驗收條件、REQ 編號）；有 REQ 編號就用 Grep（pattern `REQ-<編號>`，path /home/ubuntu/Workspace/oh-my-moda/oh-my-moda/docs/requirements/sa，files_with_matches）找到檔案後 Read 其功能描述與驗收條件。
3. Read 上表列出的 diff 檔，全部讀完（檔案長就用 offset 分段讀到結尾）。
4. 核對：改動是否符合驗收條件與 REQ；有無明顯正確性 bug（邏輯錯、panic／unwrap 於使用者輸入、錯誤被吞掉）、刪掉既有行為、與任務無關的改動、改 scripts／hooks、備份暫存檔、巢狀重複目錄、crates/ 外不會編譯的 .rs、憑證。不確定是否為缺陷 → 寫進 Reply 的「**備註：**」區並判 PASS，不列 FAIL。
5. 用 Edit 在本單最後一行（Reply 標題行，括號註明判定寫在此行之後）之後寫判定（old_string＝Read 本單取得的最後一行，逐字複製；全檔只有它是完整的標題行）。格式：「**Head：** <PR head 40 位>」下一行「**Review：** PASS」或「**Review：** FAIL」（全單各一行、不放在 ``` 區塊或 > 引用內）；FAIL 時每個有問題的任務一行「- <TaskID>｜實作缺陷｜<理由>」或「- <TaskID>｜需求待釐清｜<理由>」（沒問題的任務不列，摘要寫成一般段落、不用清單符號）；判定標準：只有可重現的缺陷（寫出輸入／狀態→錯誤結果與 file:line）、未達成的驗收條件（引用條文）、安全或資料遺失問題、違反產品原則或 CI 必要規範、會讓流程腳本讀錯的文件內容（例：合併衝突標記）才 FAIL；其餘（文件小錯、設計取捨、既存問題、推測性風險）寫在 Reply 最後的「**備註：**」區（每條一行「- …」，不用 ｜ 格式）並判 PASS。宣稱「缺少／未列」前須 Grep 查證（含交接單與同號的多個 REQ 檔）。。Head 照抄 `7b73c23842058fb1ea2c81f87aed5c13ad3a33e6`（40 位，不可縮短）。要改判定就 Edit 原有的兩行，不要再加一組。
6. Read /home/ubuntu/Workspace/oh-my-moda/handoff/PR-846-review.md（offset 用最後 20 行）確認判定格式正確。完成後本輪結束：不 prompt 任何人；推進器讀到判定會自動處理並關本 tab。

## Reply（review 判定寫在此行之後）
**Head：** 7b73c23842058fb1ea2c81f87aed5c13ad3a33e6
**Review：** FAIL
- D-289｜實作缺陷｜靜態追程式碼所得（未執行）；前提：cwd 為 linked worktree w1（/abs/w1），w2（/abs/w2）為另一個 linked worktree。以下檔案位於 `worktree_access/`。(1) 包裝命令的目錄切換不還原，可繞過隔離：`env -C sub true; echo x > l_rel`（l_rel 為 w1 內指向 `../wtB/new.txt` 的連結；`sudo -D sub` 同類）→ 目標判為 `sub/l_rel` 而放行，實際寫入 w2/new.txt；`env -C /tmp true; touch l_rel` 同理。反向亦誤拒：`env -C /abs/w2 ls; echo x > f` 把 w1 的 f 判為 `/abs/w2/f`。原因：`bash_targets.rs:150-152` 把 `env -C` 寫進 `self.cwd`，只對該命令有效的目錄沿用到之後各段。違反 FR-189-19、FR-189-24。(2) 刪掉既有保護，寫入 w2：`cargo install --root /abs/w2 ripgrep`、`git bundle create /abs/w2/f HEAD`、`git diff --output /abs/w2/f`、`git config --file /abs/w2/f a.b c` 修正前拒絕（`is_write_command` 命中，第一個絕對 token 在 w2），現在 `write_targets` 為空而放行。原因：`bash_targets.rs:33`、`:35-52` 與 `bash_targets/scope.rs` 的 `push_output_option` 只列舉部分選項與子命令。(3) 刪掉既有保護：`cd /abs/w2 && git status`（`git log` 同類）修正前拒絕、現在放行，而 `git -C /abs/w2 status` 仍拒絕。違反 FR-189-25「指向主工作樹或另一個 linked worktree，一律拒絕，唯讀的 status、log 也一樣」及手動進入會話「指向其他 linked worktree 的仍擋」；`bash_targets.rs:280-283` 加 `bash_targets/cwd.rs` 的 `writes_cwd` 略過唯讀子命令，`bash_targets/tests.rs:251` 的斷言固定了此行為。(4) 本 worktree 的正常寫入被誤拒：`git reset --hard @{u}`、`git reset --hard HEAD@{1}`、`git checkout stash@{0} -- src/a.rs` → `cannot determine the write target`，修正前放行。原因：`bash_targets.rs:674-678` 把任何 `{` 都標為動態，但不含 `,`、`..` 的大括號不會展開。

**備註：**
- FR-189-25 對主工作樹的 git 攔截（`cd R && git status`、`git -C R …`、`GIT_DIR=`／`GIT_WORK_TREE=`）在本 PR 前即未由此路徑處理，屬既存問題；`GIT_WORK_TREE=/abs/w2 git clean -fdx` 修正前後都放行。
- FR-189-24 要求沿用 `permission/bash_files.rs` 的 `files()` 且 `$HOME`、`${HOME}` 可解析；本 PR 另寫解析器，並依 D-289-lead 的 fail-closed 裁決拒絕 `$HOME`。兩者不一致，需 lead／sa 對齊條文。
- `cd sub | cat; echo x > l_rel` 的管線段內 `cd` 也不還原，與第 (1) 點同類，建議一併處理。
- `case … in a) …;; esac` 的單邊 `)` 會使後續相對寫入 fail-closed。
- `install <w2>/a mine`、`touch -r <w2>/ref mine` 只讀 w2 仍被拒（修正前亦拒絕）。
- `/bin/rm`、`sed -i` 指向 w2 修正前後都不判定，屬既存問題。
- 第 (2) 點建議改為反向判定：git／cargo 非唯讀子命令的任何絕對路徑參數（含 `=` 後的值）都列入目標，避免逐一列舉。
