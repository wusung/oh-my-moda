**Task ID:** PR-846-review
**From:** 推進器（review-start.sh，自動）
**To:** review（非常駐 tab）
**Background:** 任務 D-289 的 PR #846（swe 分支 `D-289-swe-20262462`）等 review（作者、審查者、合併者分開：你只審，合併由 platform 經腳本或使用者執行）。CI 的 build／test／lint 與 merge-guard 由腳本另外判定。你的判定決定是否合入 main：PASS → platform 以腳本用 merge commit 合併（碰資源類／策略面則改由使用者在 GitHub 合併）；FAIL → 退回該任務在原分支修正後重推。
**PR head：** b03da7d51625fde2cd376547a387f0f7b8aaa225
**Scope:** 只審查、只讀。你只有 Read／Grep／Glob 與 Edit（權限只允許 Edit 本單；其他工具與寫入一律被拒、不會詢問）；唯一可寫的是本單最後的 Reply 區。審查資料都在 /home/ubuntu/Workspace/oh-my-moda/docs/coordination/.review/PR-846/。review tab 不需回報 AGENTS.md hash（非常駐工具角色）。

## 本批任務
| Task ID | 合併單（含驗收條件） | 任務完整 diff（依序讀完） | 新增／刪除行 |
|---|---|---|---|
| D-289 | /home/ubuntu/Workspace/oh-my-moda/handoff/D-289-merge-platform.md | /home/ubuntu/Workspace/oh-my-moda/docs/coordination/.review/PR-846/PR.diff | 1355／8 |

**Steps:**（每步用真的 tool 呼叫；不載入其他 skill）
1. Read /home/ubuntu/Workspace/oh-my-moda/docs/coordination/.review/PR-846/checks.md 與 /home/ubuntu/Workspace/oh-my-moda/docs/coordination/.review/PR-846/files.txt：記下自動檢查列出的項目與改了哪些檔。
2. Read 上表的 PR 紀錄（swe 寫的說明與驗收條件、REQ 編號）；有 REQ 編號就用 Grep（pattern `REQ-<編號>`，path /home/ubuntu/Workspace/oh-my-moda/oh-my-moda/docs/requirements/sa，files_with_matches）找到檔案後 Read 其功能描述與驗收條件。
3. Read 上表列出的 diff 檔，全部讀完（檔案長就用 offset 分段讀到結尾）。
4. 核對：改動是否符合驗收條件與 REQ；有無明顯正確性 bug（邏輯錯、panic／unwrap 於使用者輸入、錯誤被吞掉）、刪掉既有行為、與任務無關的改動、改 scripts／hooks、備份暫存檔、巢狀重複目錄、crates/ 外不會編譯的 .rs、憑證。不確定是否為缺陷 → 寫進 Reply 的「**備註：**」區並判 PASS，不列 FAIL。
5. 用 Edit 在本單最後一行（Reply 標題行，括號註明判定寫在此行之後）之後寫判定（old_string＝Read 本單取得的最後一行，逐字複製；全檔只有它是完整的標題行）。格式：「**Head：** <PR head 40 位>」下一行「**Review：** PASS」或「**Review：** FAIL」（全單各一行、不放在 ``` 區塊或 > 引用內）；FAIL 時每個有問題的任務一行「- <TaskID>｜實作缺陷｜<理由>」或「- <TaskID>｜需求待釐清｜<理由>」（沒問題的任務不列，摘要寫成一般段落、不用清單符號）；判定標準：只有可重現的缺陷（寫出輸入／狀態→錯誤結果與 file:line）、未達成的驗收條件（引用條文）、安全或資料遺失問題、違反產品原則或 CI 必要規範、會讓流程腳本讀錯的文件內容（例：合併衝突標記）才 FAIL；其餘（文件小錯、設計取捨、既存問題、推測性風險）寫在 Reply 最後的「**備註：**」區（每條一行「- …」，不用 ｜ 格式）並判 PASS。宣稱「缺少／未列」前須 Grep 查證（含交接單與同號的多個 REQ 檔）。。Head 照抄 `b03da7d51625fde2cd376547a387f0f7b8aaa225`（40 位，不可縮短）。要改判定就 Edit 原有的兩行，不要再加一組。
6. Read /home/ubuntu/Workspace/oh-my-moda/handoff/PR-846-review.md（offset 用最後 20 行）確認判定格式正確。完成後本輪結束：不 prompt 任何人；推進器讀到判定會自動處理並關本 tab。

## Reply（review 判定寫在此行之後）

**Head：** b03da7d51625fde2cd376547a387f0f7b8aaa225
**Review：** FAIL

- D-289｜實作缺陷｜靜態追程式碼所得（未執行）；前提：cwd 為 linked worktree w1（/abs/w1），w2 為另一個 linked worktree。(1) 本 worktree 的正常寫入被誤拒：`cd /abs/w1 && git add src/a.rs`（`cd /abs/w1 && echo x > f`、`cd /abs/w1 && git checkout -b feat`、`cd /abs/w1 && mkdir docs` 同類）回傳 `cannot determine the write target of 'src/a.rs'`，預期放行，修改前放行。原因：`worktree_access/bash_targets/cwd.rs` 的 `enter` 把靜態絕對路徑記為 `Cwd::Changed`，`bash_targets.rs` 的 `State::classify` 對 Changed 下的相對路徑一律回傳 `Target::Dynamic`，沒有與該絕對路徑串接。違反 FR-189-24「路徑須處理…前面的 `cd`」與 D-289-lead 驗證第 2 點「寫入 w1 內檔案時允許」；lead 裁決的 fail-closed 只限變數、命令替換、解析失敗。修正方向：靜態絕對 `cd` 後的相對路徑串接後判定（`cd /abs/w2 && echo x > f` 仍會被拒絕）。(2) 漏判：命令 `git commit -m "$(cat <<'EOF'`／換行 `don't`／換行 `EOF`／換行 `)" && git -C /abs/w2 reset --hard` 放行（後段改 `echo x > /abs/w2/f` 同樣放行），修改前拒絕。原因：`bash_targets.rs` 的 `Lexer::until_paren` 不認得 heredoc，把內文的撇號當引號起點，吞掉 `)` 與其後全部命令；遞迴解析該段時，後段又落在雙引號字詞內，`write_targets` 為空。違反 FR-189-24「檢查命令中的每一個寫入目標」，可造成 w2 未提交內容遺失。修正方向：`until_paren` 略過 heredoc 內文，並補「內文含撇號、`)`，其後接寫入命令」的測試。

**備註：**
- `|`、`&` 與 `;` 同樣處理，`cd sub | true; echo x > l_rel` 的 `cd` 狀態不會還原，`l_rel` 被解析為 `sub/l_rel`。
- `$(…)` 與反引號的內容以整串命令最終的 cwd 判定，不是替換發生當下的 cwd。
- `sudo -Eu root rm /abs/w2/f` 這類叢集選項帶值的寫法，`root` 會被當成命令名。
- `case` 樣式的 `)` 被當成不成對括號，之後的相對寫入一律被拒絕。
- FR-189-24 寫明執行時才知道的路徑與 `bash -c` 字串不檢查、沿用 `bash_files.rs` 的 `files()`；本 PR 依 D-289-lead 裁決採 fail-closed 與自製解析器，需 SA／lead 對齊 REQ 條文。
