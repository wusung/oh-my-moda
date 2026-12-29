**Task ID:** PR-952-review
**From:** 推進器（review-start.sh，自動）
**To:** review（非常駐 tab）
**Background:** 任務 SA-353 的 PR #952（swe 分支 `SA-353-swe-20262583`）等 review（作者、審查者、合併者分開：你只審，合併由 platform 經腳本或使用者執行）。CI 的 build／test／lint 與 merge-guard 由腳本另外判定。你的判定決定是否合入 main：PASS → platform 以腳本用 merge commit 合併（碰資源類／策略面則改由使用者在 GitHub 合併）；FAIL → 退回該任務在原分支修正後重推。
**PR head：** a8cbb1eaf161eb948f9927d3e43968f2367459ec
**Scope:** 只審查、只讀。你只有 Read／Grep／Glob 與 Edit（權限只允許 Edit 本單；其他工具與寫入一律被拒、不會詢問）；唯一可寫的是本單最後的 Reply 區。審查資料都在 /home/ubuntu/Workspace/oh-my-moda/docs/coordination/.review/PR-952/。review tab 不需回報 AGENTS.md hash（非常駐工具角色）。

## 本批任務
| Task ID | 合併單（含驗收條件） | 任務完整 diff（依序讀完） | 新增／刪除行 |
|---|---|---|---|
| SA-353 | /home/ubuntu/Workspace/oh-my-moda/handoff/SA-353-merge-platform.md | /home/ubuntu/Workspace/oh-my-moda/docs/coordination/.review/PR-952/PR.part-00.diff /home/ubuntu/Workspace/oh-my-moda/docs/coordination/.review/PR-952/PR.part-01.diff | 1684／57 |

**Steps:**（每步用真的 tool 呼叫；不載入其他 skill）
1. Read /home/ubuntu/Workspace/oh-my-moda/docs/coordination/.review/PR-952/checks.md 與 /home/ubuntu/Workspace/oh-my-moda/docs/coordination/.review/PR-952/files.txt：記下自動檢查列出的項目與改了哪些檔。
2. Read 上表的 PR 紀錄（swe 寫的說明與驗收條件、REQ 編號）；有 REQ 編號就用 Grep（pattern `REQ-<編號>`，path /home/ubuntu/Workspace/oh-my-moda/oh-my-moda/docs/requirements/sa，files_with_matches）找到檔案後 Read 其功能描述與驗收條件。
3. Read 上表列出的 diff 檔，全部讀完（檔案長就用 offset 分段讀到結尾）。
4. 核對：改動是否符合驗收條件與 REQ；有無明顯正確性 bug（邏輯錯、panic／unwrap 於使用者輸入、錯誤被吞掉）、刪掉既有行為、與任務無關的改動、改 scripts／hooks、備份暫存檔、巢狀重複目錄、crates/ 外不會編譯的 .rs、憑證。不確定是否為缺陷 → 寫進 Reply 的「**備註：**」區並判 PASS，不列 FAIL。以「測試會失敗」作為 FAIL 理由前，先查同一 head 的 CI 結果；CI 已顯示該測試 PASS，則不得以此為 FAIL 理由；CI 尚未跑完則等 CI 結果。
5. 用 Edit 在本單最後一行（Reply 標題行，括號註明判定寫在此行之後）之後寫判定（old_string＝Read 本單取得的最後一行，逐字複製；全檔只有它是完整的標題行）。格式：「**Head：** <PR head 40 位>」下一行「**Review：** PASS」或「**Review：** FAIL」（全單各一行、不放在 ``` 區塊或 > 引用內）；FAIL 時每個有問題的任務一行「- <TaskID>｜實作缺陷｜<理由>」或「- <TaskID>｜需求待釐清｜<理由>」（沒問題的任務不列，摘要寫成一般段落、不用清單符號）；判定標準：只有可重現的缺陷（寫出輸入／狀態→錯誤結果與 file:line）、未達成的驗收條件（引用條文）、安全或資料遺失問題、違反產品原則或 CI 必要規範、會讓流程腳本讀錯的文件內容（例：合併衝突標記）才 FAIL；其餘（文件小錯、設計取捨、既存問題、推測性風險）寫在 Reply 最後的「**備註：**」區（每條一行「- …」，不用 ｜ 格式）並判 PASS。宣稱「缺少／未列」前須 Grep 查證（含交接單與同號的多個 REQ 檔）。。Head 照抄 `a8cbb1eaf161eb948f9927d3e43968f2367459ec`（40 位，不可縮短）。要改判定就 Edit 原有的兩行，不要再加一組。
6. Read /home/ubuntu/Workspace/oh-my-moda/handoff/PR-952-review.md（offset 用最後 20 行）確認判定格式正確。完成後本輪結束：不 prompt 任何人；推進器讀到判定會自動處理並關本 tab。

## Reply（review 判定寫在此行之後）
**Head：** a8cbb1eaf161eb948f9927d3e43968f2367459ec
**Review：** PASS

SA-353（PR #952）實作 REQ-073 FR-073-19：沙箱內可提交與操作分支（add、commit、branch、tag、stash、gc、status），但 `.git` 內會讓 git 執行其他程式的位置一律唯讀，包括 config、config.worktree、commondir、gitdir、hooks、worktrees/、modules/、objects/info/alternates，以及子模組工作目錄的 `.git` 檔；linked worktree 只開放主 git 目錄與 worktree 自己的目錄，且需通過 gitdir/commondir 回指等四項辨證條件；工作目錄外的 git 目錄以 Session 記憶保護（移走 refs 後仍不解除）；巢狀 repo 與子模組每個會話掃描一次、每個命令重新確認，且不跟隨符號連結。寫入被拒時的說明逐行判斷，受保護位置指出在沙箱外執行（allowWrite 不開放），其餘指出要從根目錄啟動。

單元測試（git_note、policy/git、policy、placeholder、session）與端到端整合測試（sa353_sandbox_git、sa353_sandbox_worktree）分別對應 AC-073-31～35 與 NFR-073-04，每條逃逸途徑的測試都註明「拿掉哪個保護，哪個斷言會失敗」。文件已同步更新 docs/usage.md 的 Git 目錄節，並新增 docs/notes/swe/SA-353.md 筆記與效能量測。

未改動 scripts／hooks／.claude／.github／AGENTS.md；無備份暫存檔、巢狀重複目錄、衝突標記或憑證；資源類／策略面路徑亦無。

備註：
- 合併單註明「暫緩合併：lead 要先從完整 CI 的 log 確認 sa353_ 沒有 SKIPPED 且全部通過」；本審查僅判斷 diff 內容與驗收條件相符性，不以 CI 狀態作為 FAIL 理由（CI 未跑完則由 lead 在合併前確認）。
- git_note 的受保護判斷僅依 `.git` 之後的路徑片段，不區分工作目錄是否為 repo/worktree 根目錄；在根目錄工作目錄寫入 `.git/worktrees/<名稱>/<項目>` 時，說明文字可能不精確，但寫入本身仍被 bwrap 唯讀掛載擋住，不影響安全，列為觀察而非缺陷。
