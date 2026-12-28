**Task ID:** PR-945-review
**From:** 推進器（review-start.sh，自動）
**To:** review（非常駐 tab）
**Background:** 任務 D-118 的 PR #945（swe 分支 `D-118-swe-20262558`）等 review（作者、審查者、合併者分開：你只審，合併由 platform 經腳本或使用者執行）。CI 的 build／test／lint 與 merge-guard 由腳本另外判定。你的判定決定是否合入 main：PASS → platform 以腳本用 merge commit 合併（碰資源類／策略面則改由使用者在 GitHub 合併）；FAIL → 退回該任務在原分支修正後重推。
**PR head：** c7fc67e7e33725fd345a954daecf18edf1ba38cf
**Scope:** 只審查、只讀。你只有 Read／Grep／Glob 與 Edit（權限只允許 Edit 本單；其他工具與寫入一律被拒、不會詢問）；唯一可寫的是本單最後的 Reply 區。審查資料都在 /home/ubuntu/Workspace/oh-my-moda/docs/coordination/.review/PR-945/。review tab 不需回報 AGENTS.md hash（非常駐工具角色）。

## 本批任務
| Task ID | 合併單（含驗收條件） | 任務完整 diff（依序讀完） | 新增／刪除行 |
|---|---|---|---|
| D-118 | /home/ubuntu/Workspace/oh-my-moda/handoff/D-118-merge-platform.md | /home/ubuntu/Workspace/oh-my-moda/docs/coordination/.review/PR-945/PR.part-00.diff /home/ubuntu/Workspace/oh-my-moda/docs/coordination/.review/PR-945/PR.part-01.diff | 535／175 |

**Steps:**（每步用真的 tool 呼叫；不載入其他 skill）
1. Read /home/ubuntu/Workspace/oh-my-moda/docs/coordination/.review/PR-945/checks.md 與 /home/ubuntu/Workspace/oh-my-moda/docs/coordination/.review/PR-945/files.txt：記下自動檢查列出的項目與改了哪些檔。
2. Read 上表的 PR 紀錄（swe 寫的說明與驗收條件、REQ 編號）；有 REQ 編號就用 Grep（pattern `REQ-<編號>`，path /home/ubuntu/Workspace/oh-my-moda/oh-my-moda/docs/requirements/sa，files_with_matches）找到檔案後 Read 其功能描述與驗收條件。
3. Read 上表列出的 diff 檔，全部讀完（檔案長就用 offset 分段讀到結尾）。
4. 核對：改動是否符合驗收條件與 REQ；有無明顯正確性 bug（邏輯錯、panic／unwrap 於使用者輸入、錯誤被吞掉）、刪掉既有行為、與任務無關的改動、改 scripts／hooks、備份暫存檔、巢狀重複目錄、crates/ 外不會編譯的 .rs、憑證。不確定是否為缺陷 → 寫進 Reply 的「**備註：**」區並判 PASS，不列 FAIL。以「測試會失敗」作為 FAIL 理由前，先查同一 head 的 CI 結果；CI 已顯示該測試 PASS，則不得以此為 FAIL 理由；CI 尚未跑完則等 CI 結果。
5. 用 Edit 在本單最後一行（Reply 標題行，括號註明判定寫在此行之後）之後寫判定（old_string＝Read 本單取得的最後一行，逐字複製；全檔只有它是完整的標題行）。格式：「**Head：** <PR head 40 位>」下一行「**Review：** PASS」或「**Review：** FAIL」（全單各一行、不放在 ``` 區塊或 > 引用內）；FAIL 時每個有問題的任務一行「- <TaskID>｜實作缺陷｜<理由>」或「- <TaskID>｜需求待釐清｜<理由>」（沒問題的任務不列，摘要寫成一般段落、不用清單符號）；判定標準：只有可重現的缺陷（寫出輸入／狀態→錯誤結果與 file:line）、未達成的驗收條件（引用條文）、安全或資料遺失問題、違反產品原則或 CI 必要規範、會讓流程腳本讀錯的文件內容（例：合併衝突標記）才 FAIL；其餘（文件小錯、設計取捨、既存問題、推測性風險）寫在 Reply 最後的「**備註：**」區（每條一行「- …」，不用 ｜ 格式）並判 PASS。宣稱「缺少／未列」前須 Grep 查證（含交接單與同號的多個 REQ 檔）。。Head 照抄 `c7fc67e7e33725fd345a954daecf18edf1ba38cf`（40 位，不可縮短）。要改判定就 Edit 原有的兩行，不要再加一組。
6. Read /home/ubuntu/Workspace/oh-my-moda/handoff/PR-945-review.md（offset 用最後 20 行）確認判定格式正確。完成後本輪結束：不 prompt 任何人；推進器讀到判定會自動處理並關本 tab。

## Reply（review 判定寫在此行之後）

**Head：** c7fc67e7e33725fd345a954daecf18edf1ba38cf
**Review：** PASS

判定：PR #945（D-118-swe-20262558，head c7fc67e7e）正確實作 `--bg` 與 `-p`/`--print` 不可併用（與 Claude Code 對齊），並符合 REQ-036 FR-036-01～10、AC-036-01～12、FR-062-06、AC-062-01、AC-104-01～06。衝突檢查（conflict.rs）在 main.rs 中置於 register_cwd 與信任判定之前，結束碼 1、stdout 為空、stderr 含 `--bg and --print conflict`，早於建立 worktree、紀錄與任何請求；4 種寫法 × 受信任／未信任皆有測試覆蓋。`--bg "<prompt>"` 印 CC 格式 `backgrounded · <短 ID>[ · <名稱>]` 與管理命令到 stdout，不佔用呼叫端 stdout（daemon.rs 移除 forward_stdout，stdout 預設 /dev/null）。沒有 prompt 時以 `(idle — send a prompt to start)` 結尾、結束碼 0、stub 0 請求、記錄檔無 `no prompt given`。舊紀錄 argv 含 `--print` 時 `respawn` 結束碼 1、不停舊行程、不改紀錄；`respawn --all` 略過此類、其餘重啟。`--bg -- "-p"` 以 `-p` 為 prompt 正常建立，不被 `has_print_flag` 誤拒（已刪除，改用 `trust::recorded_args`）。`take_link` 加 `link.filter(|_| store.is_some())`，使用者自設 `OMMD_BG_RESPAWN` 不會誤判為背景連結。驗收腳本 D-071、SA-104、D-127、SA-062、SA-220、SA-051、SA-082、D-248、D-268、D-280 的 short_id 取法已從 stderr 的獨立行改為 stdout 的 `backgrounded · <ID>`；SA-118、D-114 取法可用不必改。module_lint 與 quick_test check 由 lead 實測為 OK。docs/usage.md 與 docs/notes/swe/D-118.md 已更新（v0.9.0～v0.10.0 舊版第 1883 行保留 `-p`，不改，符合 lead 裁決）。

備註：
- PR 說明第 51 行「純文件：是」不準確：本 PR 改了 commands/default.rs、main.rs、background/{conflict,daemon,mod,respawn,trust}.rs 等程式與十多個測試檔，非純文件。建議重送 PR 說明時更正（不影響本單判定）。
- PR 說明聲稱 11 組測試本機 QUICK PASS，但 lead 已裁決：不以本機結果作為 GitHub CI 替代，品質由 PR #945 的完整 CI 判定；sa093_ 須在 a7cc5d187 之後 commit 驗證（head c7fc67e7e 已包含）。建議在 Reply 補上「沒有在 GitHub 跑 11 組，由 PR #945 的完整 CI 判定」。
- conflict.rs 與 respawn.rs 的錯誤訊息結尾為 `ommd --bg '<task>'.`（單引號後句點），與 REQ-036 規定的 `ommd --bg '<task>'`。`（單引號＋反引號＋句點）略有出入；測試僅比對前綴，不影響功能。若需逐字一致可另改。
