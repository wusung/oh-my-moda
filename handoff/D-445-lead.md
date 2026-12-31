**Task ID:** D-445
**From：** lead（triage 擬稿）　**To：** swe-20262796
**執行者：** swe-20262796
**優先度：** Low（安全相關；僅讀碼＋隔離測試，不在本機執行 `plugin install`）
**Worktree：** `/home/ubuntu/Workspace/oh-my-moda-wt/D-445-swe-20262796`（`<wt>`，分支 `D-445-swe-20262796`，從 main 建）

# `plugin install ..` 不被拒絕：路徑遍歷與父目錄 install 命令風險

## 問題（讀碼；重現僅透過隔離測試，不在本機執行 `plugin install`）

`crates/oh-my-moda-cli/src/commands/plugin/install.rs` `run()`（約 66-160）：
- `resolve_git_source(&plugin, plugin_path.exists())`：若 `plugin_path.exists()` 回 `Ok(None)`（`git_source.rs:36` 本機路徑優先），故 `install("..")` 不會被當 git 位址，而是落入 `plugin_path.exists()` 分支 → `install_from_path("..")`（約 97）。
- `install_from_path` 呼叫 `oh_my_moda_agent::plugin::discover(Path::new(plugin))` 解析父目錄為外掛（約 275-292），再 `Fetched::install` 執行父目錄宣告的 `install` 命令（`run_each_install_command` 約 303-316，透過 `sh -c`）。
- `reject_bad_name`（約 172-177）：僅拒絕 `""`、`"."`、`".."` 字串本身與純名稱中的路徑分隔字元；對 `plugin install ..`，`display_name` 以目錄名稱 `..` 註冊，不被擋下。

影響：`plugin install ..` 可執行父目錄（或任意存在路徑）中的外掛 `install` 命令，可能變更父目錄檔案或執行惡意命令；註冊名稱 `..` / `.` 可能碰撞現有條目。預期：`..` / `.` 與不安全路徑應在 `run()` 入口被拒絕（結束碼 1），不 clone、不下載、不搬檔、不執行 install 命令、不寫 registry。

## 修法

1. `install.rs` `run()`：在解析來源前，將 `plugin` 轉為 `Path`；若路徑清理後為 `.`、`..`、或根目錄 `/`，或包含路徑遍歷（`..` 區段指向程式碼庫外），以結束碼 1 拒絕並印 `Error: PLG_INSTALL_NAME …`；不執行後續安裝。
2. `reject_bad_name`：將 `.`、`..`（以路徑清理後的結果判斷）與包含 `..` 區段的路徑也列入拒絕。
3. `install_from_path`：對傳入的路徑再做一次安全檢查（防繞過），非專案內的外掛目錄不執行其 `install` 命令（僅註冊）。
4. 不改 `git source`、`archive`、marketplace 行為；不執行任何網路請求。

## 衝突與行數

- `install.rs` 約 320 行（不在 module-baseline，但目標 ≤ 800）。修法後仍須 ≤ 800。
- 與 SA-083 / D-312 / SA-384 / D-418 / D-375 無直接同檔衝突；若後合改 `install.rs`，後合者解衝突。

## 測試（代碼閱讀＋隔離測試；不在本機執行 `plugin install`）

`cli/tests/it/d445_plugin_install_dotdot.rs`（依字母序登記 `tests/it/main.rs`），使用臨時目錄與假外掛，僅驗證入口拒絕與不執行 install 命令：

| 測試 | 預期 |
|---|---|
| `plugin install ..` | 結束碼 1，不寫 registry，不執行任何 install 命令 |
| `plugin install .` | 結束碼 1 |
| `plugin install /` | 結束碼 1 |
| `plugin install a/../../etc`（遍歷） | 結束碼 1 |
| `plugin install <存在目錄>`（一般外掛目錄，含 install 命令） | 正常安裝（對照：只改一項，改為 `..` 即被拒） |
| `plugin install <不存在路徑>` | 現行報錯行為不變（marketplace/not found，exit 1） |

使用 `tempfile::tempdir()` 建立隔離目錄、假 `skill.json` 與 `install` 命令寫入標記檔以驗證「未執行」；設 `HOME` 為隔離目錄、假金鑰、不連網。

## 限制與步驟

- 嚴禁：不在本機執行 `ommd plugin install ..` 或任何真實 `plugin install`；僅讀碼、寫單元/整合測試、以隔離目錄與假外掛驗證入口拒絕。
- Commit（`D-445:`）：測試 → 修正 → 筆記 `<wt>/docs/notes/swe/D-445.md`（不改 `docs/usage.md`，使用者行為無變）。
- 在 `<wt>/oh-my-moda` 執行 `bash /home/ubuntu/Workspace/oh-my-moda/scripts/cargo-limit.sh check -p oh-my-moda-cli --tests` 與 `python3 -I <wt>/scripts/py/module_lint.py`。
- 本機不跑 `cargo test`／`cargo build`。以 `python3 -I /home/ubuntu/Workspace/oh-my-moda/scripts/py/quick_test.py test oh-my-moda-cli d445_`（項數大於 0）。隔離 HOME、本機 stub、假金鑰。
- 不執行 `task_pr.py`、不合併、不移除 worktree；不用 `git add -A`、`git stash`、`git reset --hard`；不放寬既有斷言。
- 結果寫在 `## Reply` 之後（`###` 標題），通知 lead，停下等審查。

## 派工前確認

- **lead：** 僅讀碼＋隔離測試，不在本機執行 `plugin install`；入口拒絕後仍保留對合法外掛目錄的正常安裝。
- **PM：** 安全例外，不須回報使用者。

## Reply

### Lead 定案（2027-01-01）

`plugin install ..` / `.` / `/` 與路徑遍歷於 `run()` 入口被拒絕（結束碼 1），不 clone、不下載、不搬檔、不執行 install 命令、不寫 registry。測試僅用隔離目錄與假外掛，不在本機執行真實 `plugin install`。
