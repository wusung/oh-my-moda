**Task ID:** PR-909-review
**From:** 推進器（review-start.sh，自動）
**To:** review（非常駐 tab）
**Background:** 任務 D-280 的 PR #909（swe 分支 `D-280-swe-20262394`）等 review（作者、審查者、合併者分開：你只審，合併由 platform 經腳本或使用者執行）。CI 的 build／test／lint 與 merge-guard 由腳本另外判定。你的判定決定是否合入 main：PASS → platform 以腳本用 merge commit 合併（碰資源類／策略面則改由使用者在 GitHub 合併）；FAIL → 退回該任務在原分支修正後重推。
**PR head：** 328c197ca057a2605181c6936480f492c5922e21
**Scope:** 只審查、只讀。你只有 Read／Grep／Glob 與 Edit（權限只允許 Edit 本單；其他工具與寫入一律被拒、不會詢問）；唯一可寫的是本單最後的 Reply 區。審查資料都在 /home/ubuntu/Workspace/oh-my-moda/docs/coordination/.review/PR-909/。review tab 不需回報 AGENTS.md hash（非常駐工具角色）。

## 本批任務
| Task ID | 合併單（含驗收條件） | 任務完整 diff（依序讀完） | 新增／刪除行 |
|---|---|---|---|
| D-280 | /home/ubuntu/Workspace/oh-my-moda/handoff/D-280-merge-platform.md | /home/ubuntu/Workspace/oh-my-moda/docs/coordination/.review/PR-909/PR.diff | 337／59 |

**Steps:**（每步用真的 tool 呼叫；不載入其他 skill）
1. Read /home/ubuntu/Workspace/oh-my-moda/docs/coordination/.review/PR-909/checks.md 與 /home/ubuntu/Workspace/oh-my-moda/docs/coordination/.review/PR-909/files.txt：記下自動檢查列出的項目與改了哪些檔。
2. Read 上表的 PR 紀錄（swe 寫的說明與驗收條件、REQ 編號）；有 REQ 編號就用 Grep（pattern `REQ-<編號>`，path /home/ubuntu/Workspace/oh-my-moda/oh-my-moda/docs/requirements/sa，files_with_matches）找到檔案後 Read 其功能描述與驗收條件。
3. Read 上表列出的 diff 檔，全部讀完（檔案長就用 offset 分段讀到結尾）。
4. 核對：改動是否符合驗收條件與 REQ；有無明顯正確性 bug（邏輯錯、panic／unwrap 於使用者輸入、錯誤被吞掉）、刪掉既有行為、與任務無關的改動、改 scripts／hooks、備份暫存檔、巢狀重複目錄、crates/ 外不會編譯的 .rs、憑證。不確定是否為缺陷 → 寫進 Reply 的「**備註：**」區並判 PASS，不列 FAIL。
5. 用 Edit 在本單最後一行（Reply 標題行，括號註明判定寫在此行之後）之後寫判定（old_string＝Read 本單取得的最後一行，逐字複製；全檔只有它是完整的標題行）。格式：「**Head：** <PR head 40 位>」下一行「**Review：** PASS」或「**Review：** FAIL」（全單各一行、不放在 ``` 區塊或 > 引用內）；FAIL 時每個有問題的任務一行「- <TaskID>｜實作缺陷｜<理由>」或「- <TaskID>｜需求待釐清｜<理由>」（沒問題的任務不列，摘要寫成一般段落、不用清單符號）；判定標準：只有可重現的缺陷（寫出輸入／狀態→錯誤結果與 file:line）、未達成的驗收條件（引用條文）、安全或資料遺失問題、違反產品原則或 CI 必要規範、會讓流程腳本讀錯的文件內容（例：合併衝突標記）才 FAIL；其餘（文件小錯、設計取捨、既存問題、推測性風險）寫在 Reply 最後的「**備註：**」區（每條一行「- …」，不用 ｜ 格式）並判 PASS。宣稱「缺少／未列」前須 Grep 查證（含交接單與同號的多個 REQ 檔）。。Head 照抄 `328c197ca057a2605181c6936480f492c5922e21`（40 位，不可縮短）。要改判定就 Edit 原有的兩行，不要再加一組。
6. Read /home/ubuntu/Workspace/oh-my-moda/handoff/PR-909-review.md（offset 用最後 20 行）確認判定格式正確。完成後本輪結束：不 prompt 任何人；推進器讀到判定會自動處理並關本 tab。

## Reply（review 判定寫在此行之後）

**Head：** 328c197ca057a2605181c6936480f492c5922e21
**Review：** PASS

本單僅含 D-280 一個任務（PR #909，head 328c197ca057a2605181c6936480f492c5922e21），31 個檔案，+337/−59。逐一讀完 PR.diff 與合併單：新增 `oh-my-moda/crates/oh-my-moda-config/src/env/subprocess.rs` 三個單一入口（sensitive_command、sensitive_tokio_command、ommd_self_command），建立命令時即移除 SENSITIVE_ENV_VARS；HOME 依設定檔設定（D-145 行為保留）；ommd_self_command 不移除金鑰，僅供 daemon/respawn/attach 再啟動 ommd 自己。diff 中所有啟動外部程式的產品程式碼（code_review/git、clipboard、repo_git、skills.rs:283、proc_group taskkill、sandbox/availability、sandbox/bwrap、app 的 which/tmux、attach/daemon/respawn、browser、health、plugin install 的 sh、git_install、update 的 brew、ide、instance 的 herdr、statusline/exec 的 sh、shell 的 command/check_command/script、rm_guard/install、hooks spawn、mcp stdio connection）皆已改用上述單一入口；GH_TOKEN、GITHUB_TOKEN、SSH_AUTH_SOCK、GIT_* 與 credential helper 不變；--tmux 行為變更已寫進 docs/usage.md。無 scripts／hooks／.claude／.github／AGENTS.md 變動，無備份或暫存檔，無巢狀重複目錄，無合併衝突標記，無憑證，與 checks.md 自動檢查結果一致。doctor/checks.rs 雖被合併單提及但未在 diff 中變動，因該檔僅透過 `shell.command()`（已於本單轉為 sensitive_command）啟動 shell，不直接呼叫 `Command::new`，不構成未轉換的啟動點。

CI 防護方面，新增 `config/tests/it/d280_command_guard.rs` 掃描 `crates/*/src`（排除 build.rs 與 tests/），偵測直接呼叫 `Command::new`／`tokio::process::Command::new`，例外僅列 `subprocess.rs` 定義處；另斷言 `ommd_self_command(` 僅出現在 daemon.rs、respawn.rs、attach.rs 與 subprocess.rs，並已註冊進 `tests/it/main.rs`。`subprocess/tests.rs` 補充三項單元測試；`Cargo.toml` 追加 `tokio` 相依以支援 `sensitive_tokio_command`。文件方面，docs/usage.md 記載 v0.12.0 起外部程式不再繼承金鑰、--tmux 行為變更與例外；新增 docs/notes/swe/D-280.md 開發筆記。該單未引用任何 REQ 編號（經 Grep 交接單與 PR.diff 確認皆無 `REQ-\d+`），故無 REQ 驗收條件需另核；D-280 以任務 ID 自身追蹤。判定依據僅含可重現缺陷、未達成驗收條件、安全或資料遺失、產品原則或 CI 必要規範、會讓流程腳本讀錯的文件內容五項，本單無上列情況，故為 PASS。

**備註：**
- git_install.rs 現有 `use std::process::Command;` 與 rm_guard/install/tests.rs 新增同一 import，轉換後可能未用到，僅屬編譯警告等級，不影響正確性。
- shell.rs check_command 會執行兩次 remove_inherited_credentials（sensitive_command 建立時再經 clean_vars），屬重複但無害。
- cargo test 4 項既有失敗（d089_thinking、doctor、d106_default_retry、d115_redirect_key_guard）為 D-191 / model crate 舊問題，與本單無關，與合併單說明一致。
