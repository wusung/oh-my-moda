**Task ID:** PR-1131-review
**From:** 推進器（review-start.sh，自動）
**To:** review（非常駐 tab）
**Background:** 任務 D-120 的 PR #1131（swe 分支 `D-120-swe-20262799`）等 review（作者、審查者、合併者分開：你只審，合併由 platform 經腳本或使用者執行）。CI 的 build／test／lint 與 merge-guard 由腳本另外判定。你的判定決定是否合入 main：PASS → platform 以腳本用 merge commit 合併（碰資源類／策略面則改由使用者在 GitHub 合併）；FAIL → 退回該任務在原分支修正後重推。
**PR head：** 6f4aeb91a328795389e16bb9308a0c5f6a9ed408
**Scope:** 只審查、只讀。你只有 Read／Grep／Glob 與 Edit（權限只允許 Edit 本單；其他工具與寫入一律被拒、不會詢問）；唯一可寫的是本單最後的 Reply 區。審查資料都在 /home/ubuntu/Workspace/oh-my-moda/docs/coordination/.review/PR-1131/。review tab 不需回報 AGENTS.md hash（非常駐工具角色）。

## 本批任務
| Task ID | 合併單（含驗收條件） | 任務完整 diff（依序讀完） | 新增／刪除行 |
|---|---|---|---|
| D-120 | /home/ubuntu/Workspace/oh-my-moda/handoff/D-120-merge-platform.md | /home/ubuntu/Workspace/oh-my-moda/docs/coordination/.review/PR-1131/PR.diff | 721／53 |

**Steps:**（每步用真的 tool 呼叫；不載入其他 skill）
1. Read /home/ubuntu/Workspace/oh-my-moda/docs/coordination/.review/PR-1131/checks.md 與 /home/ubuntu/Workspace/oh-my-moda/docs/coordination/.review/PR-1131/files.txt：記下自動檢查列出的項目與改了哪些檔。
2. Read 上表的 PR 紀錄（swe 寫的說明與驗收條件、REQ 編號）；有 REQ 編號就用 Grep（pattern `REQ-<編號>`，path /home/ubuntu/Workspace/oh-my-moda/oh-my-moda/docs/requirements/sa，files_with_matches）找到檔案後 Read 其功能描述與驗收條件。
3. Read 上表列出的 diff 檔，全部讀完（檔案長就用 offset 分段讀到結尾）。
4. 核對：改動是否符合驗收條件與 REQ；有無明顯正確性 bug（邏輯錯、panic／unwrap 於使用者輸入、錯誤被吞掉）、刪掉既有行為、與任務無關的改動、改 scripts／hooks、備份暫存檔、巢狀重複目錄、crates/ 外不會編譯的 .rs、憑證。不確定是否為缺陷 → 寫進 Reply 的「**備註：**」區並判 PASS，不列 FAIL。以「測試會失敗」作為 FAIL 理由前，先查同一 head 的 CI 結果；CI 已顯示該測試 PASS，則不得以此為 FAIL 理由；CI 尚未跑完則等 CI 結果。
5. 用 Edit 在本單最後一行（Reply 標題行，括號註明判定寫在此行之後）之後寫判定（old_string＝Read 本單取得的最後一行，逐字複製；全檔只有它是完整的標題行）。格式：「**Head：** <PR head 40 位>」下一行「**Review：** PASS」或「**Review：** FAIL」（全單各一行、不放在 ``` 區塊或 > 引用內）；FAIL 時每個有問題的任務一行「- <TaskID>｜實作缺陷｜<理由>」或「- <TaskID>｜需求待釐清｜<理由>」（沒問題的任務不列，摘要寫成一般段落、不用清單符號）；判定標準：只有可重現的缺陷（寫出輸入／狀態→錯誤結果與 file:line）、未達成的驗收條件（引用條文）、安全或資料遺失問題、違反產品原則或 CI 必要規範、會讓流程腳本讀錯的文件內容（例：合併衝突標記）才 FAIL；其餘（文件小錯、設計取捨、既存問題、推測性風險）寫在 Reply 最後的「**備註：**」區（每條一行「- …」，不用 ｜ 格式）並判 PASS。宣稱「缺少／未列」前須 Grep 查證（含交接單與同號的多個 REQ 檔）。。Head 照抄 `6f4aeb91a328795389e16bb9308a0c5f6a9ed408`（40 位，不可縮短）。要改判定就 Edit 原有的兩行，不要再加一組。
6. Read /home/ubuntu/Workspace/oh-my-moda/handoff/PR-1131-review.md（offset 用最後 20 行）確認判定格式正確。完成後本輪結束：不 prompt 任何人；推進器讀到判定會自動處理並關本 tab。

## Reply（review 判定寫在此行之後）

**Head：** 6f4aeb91a328795389e16bb9308a0c5f6a9ed408
**Review：** FAIL
- D-120｜實作缺陷｜Windows `cargo build --workspace` 編譯失敗：`oh-my-moda/crates/oh-my-moda-cli/src/commands/background/ipc.rs:346` `use tokio::net::unix::OwnedWriteHalf;` 與 `:347` `use tokio::net::UnixListener;` 未以 `#[cfg(unix)]` 保護，而 `oh-my-moda/crates/oh-my-moda-cli/src/commands/background/mod.rs` 以 `pub(crate) mod ipc;` 無條件註冊該模組；在 windows-latest 上執行 `cargo build --workspace`（`.github/workflows/ci.yml:664-666`）會以 unresolved import（E0432）中斷編譯。輸入：windows-latest 上 `cargo build --workspace`；錯誤結果：`tokio::net::unix` / `UnixListener` 找不到，編譯中斷（ipc.rs:346-347）。與提交訊息宣稱「加 cfg(unix) 讓 Windows 編譯」不符；`#[cfg(test)]` 中的 `ipc_socket_path_is_under_store_dir` 同樣引用僅 unix 存在的 `IpcServer`，Windows `cargo test` 也會編譯失敗。

**備註：**
- 本 diff 已修正先前退回的缺陷（以 Read 到的 diff 為準，非依 D-120.md 陳述）：IpcServer `bind`/`serve` 複用同一 listener（不再重複 bind）；`attach` 以 `is_alive()` 門檻後才嘗試 IPC，否則退化 `--resume`（attach.rs）；`--bg` 無論有無 prompt 皆進入 `background_run`，含 prompt 時執行完即退出、純 idle 才常駐（default.rs `run` 中以 `args.background` 優先分支；background_run 於 default.rs:843 起，初始 prompt 退出分支於 default.rs:897-914）；`BgIpc::new()` 與 `background_run` 以 `trust::link(LinkKind::Worker)` 判定背景行程，不再讀已被 `take_link()` 移除的 `OMMD_BG_WORKER`（launch_paths.rs:21 在啟動時已讀入 LINK）；`attach` 僅在建立 IPC 連線時才檢查終端機，不再 `follow_log` 阻塞；單元測試以 `ends_with(IPC_SUFFIX)` 斷言；`PermissionsExt` 已加 `#[cfg(unix)]`。D-120.md「2027-01-01 swe-20262823 重驗仍 FAIL」段落描述的是前一版狀態，不反映本 head。
- 合併單驗收條件（AC-036-13～25）以本單為準：初始 prompt 結束後行程退出並記為 `exited`（default.rs:897-914），僅純 idle（無 prompt）常駐等待 IPC（AC-036-25）；此與 REQ-036 AC-036-13「`--bg "hello"` 回覆後行程仍駐留為 idle、第二個 prompt pid 不變」在初始 prompt 情形上相牴，若 lead 採 REQ-036 細條，需再改 default.rs 初始 prompt 分支。
- `default.rs` 新增匯入 `IpcClient`、`IpcMsg` 未用；`ipc.rs` pub(crate) `exchange` 未用：僅為編譯警告，CI 未設 `-D warnings`，不阻礙建議，建議重推時移除。
- `attach.rs` `resume_conversation` 不再透過 `link_child` 傳遞 `ATTACH_ENV`/`STORE_ENV`、safe-mode 與信任旗標，--resume 子行程將走一般信任判定；行為收斂，未列於驗收條件，備註於此。
