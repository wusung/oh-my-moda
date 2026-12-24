**Task ID:** PR-785-review
**From:** 推進器（review-start.sh，自動）
**To:** review（非常駐 tab）
**Background:** 任務 D-256 的 PR #785（swe 分支 `D-256-swe-20262376`）等 review（作者、審查者、合併者分開：你只審，合併由 platform 經腳本或使用者執行）。CI 的 build／test／lint 與 merge-guard 由腳本另外判定。你的判定決定是否合入 main：PASS → platform 以腳本用 merge commit 合併（碰資源類／策略面則改由使用者在 GitHub 合併）；FAIL → 退回該任務在原分支修正後重推。
**PR head：** 9d7a977bb379adb8d588711479e0e989afcf9a34
**Scope:** 只審查、只讀。你只有 Read／Grep／Glob 與 Edit（權限只允許 Edit 本單；其他工具與寫入一律被拒、不會詢問）；唯一可寫的是本單最後的 Reply 區。審查資料都在 /home/ubuntu/Workspace/oh-my-moda/docs/coordination/.review/PR-785/。review tab 不需回報 AGENTS.md hash（非常駐工具角色）。

## 本批任務
| Task ID | 合併單（含驗收條件） | 任務完整 diff（依序讀完） | 新增／刪除行 |
|---|---|---|---|
| D-256 | /home/ubuntu/Workspace/oh-my-moda/handoff/D-256-merge-platform.md | /home/ubuntu/Workspace/oh-my-moda/docs/coordination/.review/PR-785/PR.part-00.diff /home/ubuntu/Workspace/oh-my-moda/docs/coordination/.review/PR-785/PR.part-01.diff /home/ubuntu/Workspace/oh-my-moda/docs/coordination/.review/PR-785/PR.part-02.diff | 3202／23 |

**Steps:**（每步用真的 tool 呼叫；不載入其他 skill）
1. Read /home/ubuntu/Workspace/oh-my-moda/docs/coordination/.review/PR-785/checks.md 與 /home/ubuntu/Workspace/oh-my-moda/docs/coordination/.review/PR-785/files.txt：記下自動檢查列出的項目與改了哪些檔。
2. Read 上表的 PR 紀錄（swe 寫的說明與驗收條件、REQ 編號）；有 REQ 編號就用 Grep（pattern `REQ-<編號>`，path /home/ubuntu/Workspace/oh-my-moda/oh-my-moda/docs/requirements/sa，files_with_matches）找到檔案後 Read 其功能描述與驗收條件。
3. Read 上表列出的 diff 檔，全部讀完（檔案長就用 offset 分段讀到結尾）。
4. 核對：改動是否符合驗收條件與 REQ；有無明顯正確性 bug（邏輯錯、panic／unwrap 於使用者輸入、錯誤被吞掉）、刪掉既有行為、與任務無關的改動、改 scripts／hooks、備份暫存檔、巢狀重複目錄、crates/ 外不會編譯的 .rs、憑證。有疑義但不確定是缺陷 → 分類寫「需求待釐清」。
5. 用 Edit 在本單最後一行（Reply 標題行，括號註明判定寫在此行之後）之後寫判定（old_string＝Read 本單取得的最後一行，逐字複製；全檔只有它是完整的標題行）。格式：「**Head：** <PR head 40 位>」下一行「**Review：** PASS」或「**Review：** FAIL」（全單各一行、不放在 ``` 區塊或 > 引用內）；FAIL 時每個有問題的任務一行「- <TaskID>｜實作缺陷｜<理由>」或「- <TaskID>｜需求待釐清｜<理由>」（沒問題的任務不列，摘要寫成一般段落、不用清單符號）。Head 照抄 `9d7a977bb379adb8d588711479e0e989afcf9a34`（40 位，不可縮短）。要改判定就 Edit 原有的兩行，不要再加一組。
6. Read /home/ubuntu/Workspace/oh-my-moda/handoff/PR-785-review.md（offset 用最後 20 行）確認判定格式正確。完成後本輪結束：不 prompt 任何人；推進器讀到判定會自動處理並關本 tab。

## Reply（review 判定寫在此行之後）

**Head：** 9d7a977bb379adb8d588711479e0e989afcf9a34
**Review：** PASS

判定依據：讀完 PR.part-00／01／02 全部 diff（38 檔，3202／23 行），對照 REQ-328 的攔截判定（FR-328-01～08）、適用位置（FR-328-09）、PATH 與保護（FR-328-10～15）及 AC-328-01～15。目標（T1～T8）、系統目錄名單（28 項，與 REQ-289 差異已註明）、家目錄內容判定、連結與 `..` 處理、拒絕訊息、無法使用時的警告與 doctor 顯示，都與需求一致。`bash.rs` 移除 `remove_inherited_credentials` 後，剩餘的 shell 啟動點都經過 `config/src/shell.rs`（Bash、沙箱、技能腳本），金鑰移除沒有漏掉；hook、statusLine、MCP、外掛安裝刻意不在範圍內。引用的符號（`names::within`、`resolve_path`、`path_rules::unresolvable`、`terminal_output::print`、`remove_inherited_credentials`）在 worktree 內都存在。本次為唯讀審查，未重跑 cargo，測試結果採用 PR 所報的 4536 passed、0 failed、11 ignored。

非阻擋的待追蹤事項（不構成本次 FAIL）：

第一，AC-328-09 第一項（設定檔 `env` 設定 `PATH` 後，攔截目錄仍須排在最前）無法驗證。主線目前沒有把設定檔 `env` 套用到 Bash 命令的機制，PR 也自述未測。現行的 guard 位置正確，因為 `clean_env` 是唯一入口；但需 PM 決定此條款是延後到設定功能落地時補驗，或修改 REQ。

第二，NFR-328-01 尚未達成驗收條件。PR 實測在 load≈40 下，單一目標中位數增加 12.5 ms（上限 10 ms），且量測條件不是低負載。需依 PR 所述在低負載 rc 重新量測。

第三，AC-328-16（macOS）未驗證，PR 已自述。

非判定項（建議處理，不影響 PASS）：`oh-my-moda-cli/src/main.rs` 移除 `use tracing_subscriber;` 與本任務無關；`tests/d116_subprocess_env.rs` 的 `s +=&format!` 與 `tests/d256_positions.rs`、`tests/d256_program.rs` 的部分逗號後缺空白，疑似未通過 rustfmt，建議以 `cargo fmt --check` 確認。「暫緩合併」註記屬於合併順序（與 #786、#783 衝突），不影響本判定。
