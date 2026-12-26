**Task ID:** PR-846-review
**From:** 推進器（review-start.sh，自動）
**To:** review（非常駐 tab）
**Background:** 任務 D-289 的 PR #846（swe 分支 `D-289-swe-20262462`）等 review（作者、審查者、合併者分開：你只審，合併由 platform 經腳本或使用者執行）。CI 的 build／test／lint 與 merge-guard 由腳本另外判定。你的判定決定是否合入 main：PASS → platform 以腳本用 merge commit 合併（碰資源類／策略面則改由使用者在 GitHub 合併）；FAIL → 退回該任務在原分支修正後重推。
**PR head：** a099a9c9dadb3aabfef9d7cf1706133697a681c6
**Scope:** 只審查、只讀。你只有 Read／Grep／Glob 與 Edit（權限只允許 Edit 本單；其他工具與寫入一律被拒、不會詢問）；唯一可寫的是本單最後的 Reply 區。審查資料都在 /home/ubuntu/Workspace/oh-my-moda/docs/coordination/.review/PR-846/。review tab 不需回報 AGENTS.md hash（非常駐工具角色）。

## 本批任務
| Task ID | 合併單（含驗收條件） | 任務完整 diff（依序讀完） | 新增／刪除行 |
|---|---|---|---|
| D-289 | /home/ubuntu/Workspace/oh-my-moda/handoff/D-289-merge-platform.md | /home/ubuntu/Workspace/oh-my-moda/docs/coordination/.review/PR-846/PR.diff | 1264／8 |

**Steps:**（每步用真的 tool 呼叫；不載入其他 skill）
1. Read /home/ubuntu/Workspace/oh-my-moda/docs/coordination/.review/PR-846/checks.md 與 /home/ubuntu/Workspace/oh-my-moda/docs/coordination/.review/PR-846/files.txt：記下自動檢查列出的項目與改了哪些檔。
2. Read 上表的 PR 紀錄（swe 寫的說明與驗收條件、REQ 編號）；有 REQ 編號就用 Grep（pattern `REQ-<編號>`，path /home/ubuntu/Workspace/oh-my-moda/oh-my-moda/docs/requirements/sa，files_with_matches）找到檔案後 Read 其功能描述與驗收條件。
3. Read 上表列出的 diff 檔，全部讀完（檔案長就用 offset 分段讀到結尾）。
4. 核對：改動是否符合驗收條件與 REQ；有無明顯正確性 bug（邏輯錯、panic／unwrap 於使用者輸入、錯誤被吞掉）、刪掉既有行為、與任務無關的改動、改 scripts／hooks、備份暫存檔、巢狀重複目錄、crates/ 外不會編譯的 .rs、憑證。不確定是否為缺陷 → 寫進 Reply 的「**備註：**」區並判 PASS，不列 FAIL。
5. 用 Edit 在本單最後一行（Reply 標題行，括號註明判定寫在此行之後）之後寫判定（old_string＝Read 本單取得的最後一行，逐字複製；全檔只有它是完整的標題行）。格式：「**Head：** <PR head 40 位>」下一行「**Review：** PASS」或「**Review：** FAIL」（全單各一行、不放在 ``` 區塊或 > 引用內）；FAIL 時每個有問題的任務一行「- <TaskID>｜實作缺陷｜<理由>」或「- <TaskID>｜需求待釐清｜<理由>」（沒問題的任務不列，摘要寫成一般段落、不用清單符號）；判定標準：只有可重現的缺陷（寫出輸入／狀態→錯誤結果與 file:line）、未達成的驗收條件（引用條文）、安全或資料遺失問題、違反產品原則或 CI 必要規範、會讓流程腳本讀錯的文件內容（例：合併衝突標記）才 FAIL；其餘（文件小錯、設計取捨、既存問題、推測性風險）寫在 Reply 最後的「**備註：**」區（每條一行「- …」，不用 ｜ 格式）並判 PASS。宣稱「缺少／未列」前須 Grep 查證（含交接單與同號的多個 REQ 檔）。。Head 照抄 `a099a9c9dadb3aabfef9d7cf1706133697a681c6`（40 位，不可縮短）。要改判定就 Edit 原有的兩行，不要再加一組。
6. Read /home/ubuntu/Workspace/oh-my-moda/handoff/PR-846-review.md（offset 用最後 20 行）確認判定格式正確。完成後本輪結束：不 prompt 任何人；推進器讀到判定會自動處理並關本 tab。

## Reply（review 判定寫在此行之後）

**Head：** a099a9c9dadb3aabfef9d7cf1706133697a681c6
**Review：** FAIL

- D-289｜實作缺陷｜靜態追程式碼所得（未執行）；前提：cwd 為 linked worktree w1，w2 為另一個 linked worktree。(1) 本 head 新增的相對 cd 解析造成繞過：`(cd sub); echo x > l_rel`（l_rel 是 w1 內指向 `../wtB/new.txt` 的連結）。`bash_targets.rs` 的 `script`／`State::command` 把括號只當分隔，`Cwd::Relative("sub")` 不隨子殼層結束而還原，目標被判為 `sub/l_rel`（不存在）而放行，實際寫入 w2/new.txt；前一 head 判為 Dynamic 會拒絕。違反 FR-189-19、FR-189-24（子殼層中的每一段）。(2) 刪掉既有保護：`git archive -o /abs/w2/f HEAD`（`cargo vendor /abs/w2/vendor` 同類）修正前拒絕（命中 `git `／`cargo `，第一個絕對 token 在 w2），現在放行並寫入或覆寫 w2 的檔案；`archive`、`vendor` 不在 `PATH_SUBCOMMANDS`，`-o` 不在 `PATH_OPTIONS`。(3) 靜態絕對路徑 `cd` 後的寫入仍被誤拒：`cd /abs/w1 && echo x > f`（`cd /tmp && echo x > f`、`cd <主工作樹> && echo x > f` 同類）得到 `cannot determine the write target of 'f'`，預期放行，修正前放行。`cwd.rs` 的 `enter` 對絕對路徑只給 `Changed`，`classify` 把其下相對路徑一律列為 `Dynamic`。違反 FR-189-24「路徑須處理……相對路徑，以及前面的 `cd`」與「寫入主工作樹：不擋」，也超出 D-289-lead.md 裁決的 fail-closed 範圍（變數、命令替換、解析失敗）。(4) 本 worktree 內的常用 git 寫法被誤拒：`git reset --hard @{u}`（`git reset HEAD@{1}`、`git checkout @{-1}` 同類）。`Lexer::word` 遇 `{` 一律設 `dynamic`，`reset`／`checkout` 的位置參數因此成為 `Dynamic`；bash 對不含逗號或 `..` 的大括號不展開，修正前放行。

建議修法：`(`／`)` 進出時保存並還原 `Cwd`；靜態絕對路徑與 `~` 的 `cd` 目標沿用路徑串接判定；補 `git`／`cargo` 的輸出路徑子命令與選項；大括號只有含 `,` 或 `..` 時才視為展開。每項同時加「應拒絕」與「應放行」測試。

**備註：**
- `flock /tmp/l rm /abs/w2/f`、`taskset 1 rm /abs/w2/f`、`doas rm /abs/w2/f` 修正前拒絕、現在放行，原因是 `WRAPPERS` 未列這些命令；修正時建議一併處理。
- `/bin/rm /abs/w2/f`、`/usr/bin/git -C /abs/w2 clean -fdx` 不被判定（命令名未取 basename）；修正前同樣放行，屬既存缺口。
- `install -t/abs/w2/dir a` 的黏值 `-t` 未辨識；`install /abs/w2/a mine` 只讀 w2 卻被拒絕。
- FR-189-24 要求處理 `$HOME`／`${HOME}`，目前一律視為 Dynamic，所以 `echo x > "$HOME/notes"` 在 worktree 內被拒絕；lead 裁決變數展開 fail-closed，是否由 D-250 第 2 批處理請 lead 確認。
- FR-189-24 指定沿用 `permission/bash_files.rs` 的 `files()`，本 PR 另寫解析器；D-289-lead.md 未要求沿用。
