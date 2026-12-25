**Task ID:** PR-834-review
**From:** 推進器（review-start.sh，自動）
**To:** review（非常駐 tab）
**Background:** 任務 D-187 的 PR #834（swe 分支 `D-187-swe-20262441`）等 review（作者、審查者、合併者分開：你只審，合併由 platform 經腳本或使用者執行）。CI 的 build／test／lint 與 merge-guard 由腳本另外判定。你的判定決定是否合入 main：PASS → platform 以腳本用 merge commit 合併（碰資源類／策略面則改由使用者在 GitHub 合併）；FAIL → 退回該任務在原分支修正後重推。
**PR head：** 29bedf64ae008a3b3c121da13cc614ee77bd6bba
**Scope:** 只審查、只讀。你只有 Read／Grep／Glob 與 Edit（權限只允許 Edit 本單；其他工具與寫入一律被拒、不會詢問）；唯一可寫的是本單最後的 Reply 區。審查資料都在 /home/ubuntu/Workspace/oh-my-moda/docs/coordination/.review/PR-834/。review tab 不需回報 AGENTS.md hash（非常駐工具角色）。

## 本批任務
| Task ID | 合併單（含驗收條件） | 任務完整 diff（依序讀完） | 新增／刪除行 |
|---|---|---|---|
| D-187 | /home/ubuntu/Workspace/oh-my-moda/handoff/D-187-merge-platform.md | /home/ubuntu/Workspace/oh-my-moda/docs/coordination/.review/PR-834/PR.part-00.diff /home/ubuntu/Workspace/oh-my-moda/docs/coordination/.review/PR-834/PR.part-01.diff | 1410／33 |

**Steps:**（每步用真的 tool 呼叫；不載入其他 skill）
1. Read /home/ubuntu/Workspace/oh-my-moda/docs/coordination/.review/PR-834/checks.md 與 /home/ubuntu/Workspace/oh-my-moda/docs/coordination/.review/PR-834/files.txt：記下自動檢查列出的項目與改了哪些檔。
2. Read 上表的 PR 紀錄（swe 寫的說明與驗收條件、REQ 編號）；有 REQ 編號就用 Grep（pattern `REQ-<編號>`，path /home/ubuntu/Workspace/oh-my-moda/oh-my-moda/docs/requirements/sa，files_with_matches）找到檔案後 Read 其功能描述與驗收條件。
3. Read 上表列出的 diff 檔，全部讀完（檔案長就用 offset 分段讀到結尾）。
4. 核對：改動是否符合驗收條件與 REQ；有無明顯正確性 bug（邏輯錯、panic／unwrap 於使用者輸入、錯誤被吞掉）、刪掉既有行為、與任務無關的改動、改 scripts／hooks、備份暫存檔、巢狀重複目錄、crates/ 外不會編譯的 .rs、憑證。不確定是否為缺陷 → 寫進 Reply 的「**備註：**」區並判 PASS，不列 FAIL。
5. 用 Edit 在本單最後一行（Reply 標題行，括號註明判定寫在此行之後）之後寫判定（old_string＝Read 本單取得的最後一行，逐字複製；全檔只有它是完整的標題行）。格式：「**Head：** <PR head 40 位>」下一行「**Review：** PASS」或「**Review：** FAIL」（全單各一行、不放在 ``` 區塊或 > 引用內）；FAIL 時每個有問題的任務一行「- <TaskID>｜實作缺陷｜<理由>」或「- <TaskID>｜需求待釐清｜<理由>」（沒問題的任務不列，摘要寫成一般段落、不用清單符號）；判定標準：只有可重現的缺陷（寫出輸入／狀態→錯誤結果與 file:line）、未達成的驗收條件（引用條文）、安全或資料遺失問題、違反產品原則或 CI 必要規範、會讓流程腳本讀錯的文件內容（例：合併衝突標記）才 FAIL；其餘（文件小錯、設計取捨、既存問題、推測性風險）寫在 Reply 最後的「**備註：**」區（每條一行「- …」，不用 ｜ 格式）並判 PASS。宣稱「缺少／未列」前須 Grep 查證（含交接單與同號的多個 REQ 檔）。。Head 照抄 `29bedf64ae008a3b3c121da13cc614ee77bd6bba`（40 位，不可縮短）。要改判定就 Edit 原有的兩行，不要再加一組。
6. Read /home/ubuntu/Workspace/oh-my-moda/handoff/PR-834-review.md（offset 用最後 20 行）確認判定格式正確。完成後本輪結束：不 prompt 任何人；推進器讀到判定會自動處理並關本 tab。

## Reply（review 判定寫在此行之後）

**Head：** 29bedf64ae008a3b3c121da13cc614ee77bd6bba
**Review：** FAIL

- D-187｜實作缺陷｜`-p` 模式收到 SIGTERM 時不再關閉 stdio MCP 伺服器（既有行為遺失）。`main` 先由 `enroll()` 安裝 SIGTERM 處理函式（oh-my-moda/crates/oh-my-moda-cli/src/active_registry.rs `remove_on_exit`），之後 `child_registry::install_signal` 只在處置仍為 `SIG_DFL` 時安裝（oh-my-moda/crates/oh-my-moda-mcp/src/child_registry.rs:178-181），因此略過 SIGTERM；`on_term` 交回 `SIG_DFL` 後直接結束，不執行 `atexit`，`shutdown_all` 不會被呼叫。重現：Linux 上 `ommd -p … --mcp-config` 掛一個 stdin EOF 後不退出的 stdio 伺服器（例：oh-my-moda-mcp 關閉測試的 linger 模式），工具清單取得後 `kill -TERM <ommd PID>`，結果伺服器行程殘留；改動前會依序關閉 stdin、SIGTERM、SIGKILL。

修正方向：讓 MCP 的 SIGTERM 清理與登記檔刪除串接（例如 `child_registry` 遇到既有處理函式時保存並交回，或登記的刪除改掛進不佔用 `SIG_DFL` 判斷的共用清理鏈），並補一個以 `ommd` 執行檔送 SIGTERM、驗證 MCP 子行程結束且登記檔已刪除的測試。現有 `shutdown_test.rs` 不經過 `main` 的 `enroll()`，測不到這個組合。本項為靜態追碼結論，review 未執行程式。

**備註：**
- PM 2026-12-25 裁定 fd 已知限制要寫入 usage.md 與 changelog；本 PR 只寫 usage.md。changelog 只由 PM 寫（reference/release.md:152），請 PM 在版本段補上。
- PR 說明稱 `wt_target_gc.py`、`sandbox_gc.py`、`wt_sweommd.py`、`park_wait.py` 把讀不到的行程視為使用中，實際只在證據涵蓋該路徑、或 ommd 沒有任何證據時保留（scripts/py/proc_guard.py:67-75）。以絕對路徑啟動的 ommd，之後進入的 worktree 不在涵蓋範圍。此為 proc_guard 已記載的接受風險，且 lead 裁定不在本單；建議另案讓這些腳本也讀登記。
- `prune_stale` 以本行程看得到的 `/proc` 判斷存活；若有不同 PID namespace 的 ommd 共用同一個 HOME，可能刪掉對方的登記（推測性風險，未驗證）。
