**Task ID:** PR-1169-review
**From:** 推進器（review-start.sh，自動）
**To:** review（非常駐 tab）
**Background:** 任務 D-428 的 PR #1169（swe 分支 `D-428-swe-20262775`）等 review（作者、審查者、合併者分開：你只審，合併由 platform 經腳本或使用者執行）。CI 的 build／test／lint 與 merge-guard 由腳本另外判定。你的判定決定是否合入 main：PASS → platform 以腳本用 merge commit 合併（碰資源類／策略面則改由使用者在 GitHub 合併）；FAIL → 退回該任務在原分支修正後重推。
**PR head：** 3b290a3b98cc8e7447b184b1abc2098cc8be6b5a
**Scope:** 只審查、只讀。你只有 Read／Grep／Glob 與 Edit（權限只允許 Edit 本單；其他工具與寫入一律被拒、不會詢問）；唯一可寫的是本單最後的 Reply 區。審查資料都在 /home/ubuntu/Workspace/oh-my-moda/docs/coordination/.review/PR-1169/。review tab 不需回報 AGENTS.md hash（非常駐工具角色）。

## 本批任務
| Task ID | 合併單（含驗收條件） | 任務完整 diff（依序讀完） | 新增／刪除行 |
|---|---|---|---|
| D-428 | /home/ubuntu/Workspace/oh-my-moda/handoff/D-428-merge-platform.md | /home/ubuntu/Workspace/oh-my-moda/docs/coordination/.review/PR-1169/PR.diff | 285／77 |

**Steps:**（每步用真的 tool 呼叫；不載入其他 skill）
1. Read /home/ubuntu/Workspace/oh-my-moda/docs/coordination/.review/PR-1169/checks.md 與 /home/ubuntu/Workspace/oh-my-moda/docs/coordination/.review/PR-1169/files.txt：記下自動檢查列出的項目與改了哪些檔。
2. Read 上表的 PR 紀錄（swe 寫的說明與驗收條件、REQ 編號）；有 REQ 編號就用 Grep（pattern `REQ-<編號>`，path /home/ubuntu/Workspace/oh-my-moda/oh-my-moda/docs/requirements/sa，files_with_matches）找到檔案後 Read 其功能描述與驗收條件。
3. Read 上表列出的 diff 檔，全部讀完（檔案長就用 offset 分段讀到結尾）。
4. 核對：改動是否符合驗收條件與 REQ；有無明顯正確性 bug（邏輯錯、panic／unwrap 於使用者輸入、錯誤被吞掉）、刪掉既有行為、與任務無關的改動、改 scripts／hooks、備份暫存檔、巢狀重複目錄、crates/ 外不會編譯的 .rs、憑證。不確定是否為缺陷 → 寫進 Reply 的「**備註：**」區並判 PASS，不列 FAIL。以「測試會失敗」作為 FAIL 理由前，先查同一 head 的 CI 結果；CI 已顯示該測試 PASS，則不得以此為 FAIL 理由；CI 尚未跑完則等 CI 結果。
5. 用 Edit 在本單最後一行（Reply 標題行，括號註明判定寫在此行之後）之後寫判定（old_string＝Read 本單取得的最後一行，逐字複製；全檔只有它是完整的標題行）。格式：「**Head：** <PR head 40 位>」下一行「**Review：** PASS」或「**Review：** FAIL」（全單各一行、不放在 ``` 區塊或 > 引用內）；FAIL 時每個有問題的任務一行「- <TaskID>｜實作缺陷｜<理由>」或「- <TaskID>｜需求待釐清｜<理由>」（沒問題的任務不列，摘要寫成一般段落、不用清單符號）；判定標準：只有可重現的缺陷（寫出輸入／狀態→錯誤結果與 file:line）、未達成的驗收條件（引用條文）、安全或資料遺失問題、違反產品原則或 CI 必要規範、會讓流程腳本讀錯的文件內容（例：合併衝突標記）才 FAIL；其餘（文件小錯、設計取捨、既存問題、推測性風險）寫在 Reply 最後的「**備註：**」區（每條一行「- …」，不用 ｜ 格式）並判 PASS。宣稱「缺少／未列」前須 Grep 查證（含交接單與同號的多個 REQ 檔）。。Head 照抄 `3b290a3b98cc8e7447b184b1abc2098cc8be6b5a`（40 位，不可縮短）。要改判定就 Edit 原有的兩行，不要再加一組。
6. Read /home/ubuntu/Workspace/oh-my-moda/handoff/PR-1169-review.md（offset 用最後 20 行）確認判定格式正確。完成後本輪結束：不 prompt 任何人；推進器讀到判定會自動處理並關本 tab。

## Reply（review 判定寫在此行之後）
**Head：** 3b290a3b98cc8e7447b184b1abc2098cc8be6b5a
**Review：** PASS

PR #1169（head 3b290a3b98cc8e7447b184b1abc2098cc8be6b5a，任務 D-428，分支 D-428-swe-20262775）：偽造的 `.git` 檔案不再讓記憶指向別的專案；合法 worktree 與主 checkout 繼續共用記憶。

驗收條件：patrol.log 顯示 GitHub 對 head 3b290a3b98cc 回覆 mergeable MERGEABLE（2027-01-01 11:42:37），分支可與 main 合併；新增 d428_forged_gitfile.rs 包含 4 個 #[test]，對應 AC「4 項通過」。CI run 53075487104 的 quick_test 結果未在 patrol.log 出現，build/test/lint 由合併腳本另行判定；本審查不以「測試會失敗」作 FAIL 理由（無 CI 反證）。

正確性：memory.rs 現在以 `oh_my_moda_config::trust::trust_unit(cwd)` 決定記憶根目錄（trust.rs:76，git_root.rs::main_checkout）。偽造的 `.git` 檔不被跟隨：須同時滿足 `.git` 為正規檔、gitdir 指向的 admin 目錄位於 `worktrees/` 之下、且 admin/gitdir 的反向指標指回持有者資料夾，否則以該資料夾本身為專案根，不串到別專案。符號連結的 `.git` 以 `symlink_metadata` 判定，不視為正規檔，亦不跟隨。真正經 `git worktree add` 並雙向登記的 worktree，以及 repo 子目錄，仍共用主 checkout 記憶；memory/tests.rs 兩個 worktree 測試已補 admin/gitdir 反向指標並調整佈局，與新判定一致。

REQ-178／SA-178：docs/usage.md 增註 worktree 記憶共用規則（註記對應 SA-178），符合 FR-178-04 的 git 根導入語意。oh-my-moda-agent 已依賴 oh-my-moda-config（Cargo.toml:8），trust_unit 為 pub（lib.rs:60），引用可編譯。

清潔度：未改動 scripts／hooks／.claude／.github／AGENTS.md；無備份或暫存檔、無巢狀重複目錄、無 crates/ 外的 .rs、無衝突標記、無新增憑證。main.rs 只註冊 d428_forged_gitfile 模組並加入 TESTLIST 分隔註解（commit 07e207d154），不改既有行為。

**備註：**
- docs/usage.md:4867「private-key」疑似憑證（checks.md）為既存內容，本 diff 僅在第 5146 行附近增兩行，未觸碰，不列為本 PR 問題。
- quick_test run 53075487104 無 patrol.log CI 紀錄；該項由合併腳本另行判定，本審查僅就靜態內容判定 PASS。
