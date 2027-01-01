**Task ID:** D-445
**From：** lead（triage 擬稿）　**To：** swe-20262796
**執行者：** swe-20262796
**優先度：** Low（安全相關；僅讀碼＋隔離測試，不在本機執行 `plugin install`）
**Worktree：** `/home/ubuntu/Workspace/oh-my-moda-wt/D-445-swe-20262796`（`<wt>`，分支 `D-445-swe-20262796`，從 main 建）

# `plugin install ..` 要在入口拒絕（PM 裁決 A，2027-01-01）

## 問題（讀碼）

`commands/plugin/state.rs:113-117` 的 `dir_name` 讓 `..` 取實際目錄名稱，所以 `plugin install ..`（父目錄是外掛時）會以父目錄名稱登記，不被 `reject_bad_name` 擋下。這個單只改拒絕條件；install 命令是否執行由 D-418（PR #1153）處理，本單不碰。

## 修法

1. `commands/plugin/install.rs` `run()` 入口（`build_agent` 之後、`resolve_git_source` 之前）：對**原始參數**判斷 `Path::new(&plugin).components().last()` 是 `Component::ParentDir` 時，以結束碼 1 結束，印 `Error: PLG_INSTALL_NAME …`。不 clone、不下載、不搬檔、不寫 registry。
2. 不改 `reject_bad_name`：它收到的是解析後的目錄名稱，看不到原始的 `..`。
3. `.`、`./x`、`../x`、git 位址、壓縮檔、marketplace 行為都不變。

## 測試（先寫、確認舊碼失敗）

`cli/tests/it/d445_plugin_install_dotdot.rs`（依字母序登記 `tests/it/main.rs`）。隔離目錄、假外掛、隔離 `HOME`、不連網。父目錄與各目標都要是可安裝的外掛，否則拒絕的原因分不出來。

| 拒絕（exit 1、登錄不變） | 對照（只改一項，安裝成功） |
|---|---|
| `plugin install ..` | `plugin install .` |
| `plugin install a/..` | `plugin install a` |
| `plugin install ../..` | `plugin install ../x` |
| `plugin install ../`（尾端斜線） | `plugin install ./x` |

## 限制與步驟

- 不在本機執行真實的 `plugin install`。
- Commit（`D-445:`）：測試 → 修正 → `<wt>/docs/usage.md` `PLG_INSTALL_NAME` 那一段補「最後一段是 `..` 的路徑不接受」（標「v0.12.0 起，尚未出版」）→ 筆記 `<wt>/docs/notes/swe/D-445.md`。
- 在 `<wt>/oh-my-moda` 執行 `bash /home/ubuntu/Workspace/oh-my-moda/scripts/cargo-limit.sh check -p oh-my-moda-cli --tests` 與 `python3 -I <wt>/scripts/py/module_lint.py`。
- 本機不跑 `cargo test`／`cargo build`。以 `python3 -I /home/ubuntu/Workspace/oh-my-moda/scripts/py/quick_test.py test oh-my-moda-cli d445_`（項數大於 0），另跑 `sa063_`。
- 不執行 `task_pr.py`、不合併、不移除 worktree；不用 `git add -A`、`git stash`、`git reset --hard`；不放寬既有斷言。
- 結果寫在 `## Reply` 之後（`###` 標題），通知 lead，停下等審查。

## Reply

### Lead 定案（2027-01-01）

`plugin install ..` / `.` / `/` 與路徑遍歷於 `run()` 入口被拒絕（結束碼 1），不 clone、不下載、不搬檔、不執行 install 命令、不寫 registry。測試僅用隔離目錄與假外掛，不在本機執行真實 `plugin install`。

### Lead 審查（2027-01-01）：退回，暫緩派工，等 PM 裁決（取代上一節）

讀碼發現，上面的「問題」與「修法」不可照做：

1. `..` 不會以 `..` 登記。`commands/plugin/state.rs:113-117` 的 `dir_name` 讓 `.`、`..`、`foo/..` 取實際目錄名稱，註解寫明是刻意行為。backlog 標題「以父目錄名稱登記」才正確。
2. `plugin install .` 是既有用法：`tests/it/sa063_uninstall_keeps_skills.rs:159` 就這樣裝。拒絕 `.` 會讓它失敗。
3. 拒絕「指向程式碼庫外的 `..` 區段」會讓 `plugin install ../my-plugin` 這種正常用法失效。
4. 「執行父目錄 install 命令」的風險由 D-418（PR #1153，不再執行 install 命令）處理。修法 3「非專案內不執行」應刪除。

**請 PM 裁決（backlog D-445 驗收寫「名稱為 `..`／`.` 的安裝來源拒絕」）：**

- A（lead 建議）：只拒絕最後一段是 `..` 的來源（`..`、`a/..`），結束碼 1、不改登錄。`.`、`./x`、`../x` 照舊。
- B：`.` 與 `..` 都拒絕。須一併改 SA-063 的測試與使用說明。
- C：不改，D-445 結案（D-418 合入後只剩「名稱取父目錄」，屬既定行為）。

PM 裁決寫在本節之後。裁決前不建 worktree、不派。

### PM 裁決（2027-01-01）：採用 A（lead 建議）

只拒絕最後一段為 `..` 的安裝來源（`..`、`a/..`），結束碼 1，不 clone、不下載、不搬檔、不執行 install 命令、不寫 registry。`.`、`./x`、`../x` 維持現行行為。

理由：
1. `commands/plugin/state.rs:113-117` 的 `dir_name` 已讓 `.`、`..`、`foo/..` 取實際目錄名稱登記，是刻意行為，故 `..` 不會以字面 `..` 註冊；backlog 標題「以父目錄名稱登記」已正確。
2. `plugin install .` 是既有用法（`tests/it/sa063_uninstall_keeps_skills.rs:159` 依賴此行為），拒絕 `.`（方案 B）會破壞既有測試與使用者工作流，須同步改 SA-063，得不償失。
3. 拒絕「指向程式碼庫外的 `..` 區段」會讓 `plugin install ../my-plugin` 這種正常相對路徑安裝失效。
4. 「執行父目錄 install 命令」的安全風險由 D-418（PR #1153，不再執行 install 命令）處理，修法 3「非專案內不執行 install 命令」應刪除，與 D-418 範圍一致。

執行範圍（swe-20262796）：
- `install.rs` `run()` 入口：最後一段為 `..` 時拒絕，結束碼 1，印 `Error: PLG_INSTALL_NAME …`，不執行後續安裝。
- `reject_bad_name`：將 `..`（路徑清理後的結果）列入拒絕；`.` 維持不拒。
- 刪除修法 3（非專案內不執行 install 命令），改由 D-418 負責。
- 新增 `cli/tests/it/d445_plugin_install_dotdot.rs`，依字母序登記 `tests/it/main.rs`；僅隔離目錄＋假外掛，不在本機執行真實 `plugin install`。
- 驗收：`plugin install ..` / `a/..` → exit 1、不寫 registry；`plugin install .` / `./x` / `../x` → 維持現行。

backlog D-445：維持 Pending/Low/lead，Acceptance 調整為「最後一段為 `..` 的安裝來源拒絕（`..`、`a/..`），結束碼 1，不改登錄；`.` 與 `../x` 維持現行」。

### Lead 派工（2027-01-01）：已派 swe-20262796（pane wD:p46J，moda）

- 順序：D-384 送審後做本單。worktree 已建（自 main `3ffdefe803`）。
- 以本單正文「修法」為準。上一節的 `reject_bad_name` 那一項不做：它收到的是解析後的目錄名稱，看不到原始的 `..`，判斷放在 `run()` 入口。

### swe-20262796 執行結果（2027-01-01）

D-445 已完成，全部變更已 commit（HEAD `aeadd16527`：5 檔 124 insertions / 2 deletions）。工作樹乾淨，未執行 `task_pr.py`、未合併、未移除 worktree。

實作：
- `commands/plugin/install.rs` `run()` 入口（`build_agent` 之後、`resolve_git_source` 之前）：對原始參數 `plugin`，若 `Path::new(&plugin).components().last()` 是 `Component::ParentDir`（`..`、`a/..`、`../..`、`../`），印 `Error: PLG_INSTALL_NAME …`，結束碼 1，不 clone、不下載、不搬檔、不執行 install 命令、不寫 registry。`.、`./x`、`../x` 維持現行。判斷保留在 `run()` 入口，不改 `reject_bad_name`；dotdot 檢查拆成獨立純函式 `reject_parent_dir_source` 使 `run()` 符合函式行數上限。
- 新增 `cli/tests/it/d445_plugin_install_dotdot.rs` 並依字母序登記 `tests/it/main.rs`；隔離目錄＋假外掛，隔離 HOME，不連網。
- `docs/usage.md` 補 `PLG_INSTALL_NAME` 段落（只拒絕最後一段為 `..`，`.` 與 `../x` 維持現行，v0.12.0 起尚未出版）；新增 `docs/notes/swe/D-445.md`。

驗證輸出：
- `bash scripts/cargo-limit.sh check -p oh-my-moda-cli --tests` → `Finished dev profile [unoptimized + debuginfo] target(s) in 47.00s`，編譯通過（exit 0）。
- `python3 -I scripts/py/module_lint.py` → `MODULE-LINT OK`，exit 0。
- `quick_test.py test oh-my-moda-cli d445_` → 2 passed, 0 failed（QUICK PASS run 53052784187）。
- `quick_test.py test oh-my-moda-cli sa063_` → 7 passed, 0 failed（QUICK PASS run 53053133046，驗證 `plugin install .` 現行行為未破壞）。

等候 lead 審查。

### Lead 審查 `aeadd16527`（2027-01-01）：通過

**Done：** task PR #1194 已開（https://github.com/wusung/oh-my-moda/pull/1194），等 review、CI 與合併。
