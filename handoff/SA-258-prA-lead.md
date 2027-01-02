**Task ID:** SA-258
**From:** lead　**To:** 下一個空出的 swe（派工時由 lead 指定並建立 worktree，以下簡稱 `<wt>`）
**設計：** `/home/ubuntu/Workspace/oh-my-moda/docs/architecture/SA-258/design.md` 第 1、3、4 節，與「案例」表的 T1、T12
**條文：** `/home/ubuntu/Workspace/oh-my-moda/oh-my-moda/docs/requirements/sa/` 的 REQ-252（FR-252-05、10）與 REQ-184 FR-184-09

# 公司登入 PR-A：移除裝置碼與模擬登入，停用舊的 Device 憑證

本單只做 PR-A，兩個 commit，全部完成後停下等審查。公司登入本身不在本單。

- **Commit A1**：依設計第 4 節 A1 的表格。`--device-code-flow` 保留解析、不列在 help、結束碼 1 並指向 `ommd auth login`；呼叫要在會連網的 `--model` 檢查之前。測試 T1。
- **Commit A2**：依設計第 4 節 A2。`CredentialMethod::Device` 列舉要保留，舊檔才解析得了。測試 T12，含「有其他可用金鑰時不警告」的對照。
- 刪除既有測試檔 `device_code_flow/tests.rs` 屬於移除功能的一部分；其他既有斷言若因此失敗，先回報 lead。
- PR #1097（SA-366）也改登入檔案，派工前由 lead 確認順序。

## 步驟

1. 先讀設計，核對行號（main 可能已前進）；與設計不符時寫進 Reply 通知 lead，不要自行改設計。
2. 在 `<wt>/oh-my-moda` 執行 `bash /home/ubuntu/Workspace/oh-my-moda/scripts/cargo-limit.sh check -p oh-my-moda-config -p oh-my-moda-agent -p oh-my-moda-cli --tests` 與 `python3 -I <wt>/scripts/py/module_lint.py`，都通過才 commit。
3. 只加明確檔案，訊息以 `SA-258:` 開頭。`<wt>/docs/usage.md` 的說明標「v0.12.0 起，尚未出版」，做法記在 `<wt>/docs/notes/swe/SA-258.md`。
4. 把 commit 與實際輸出寫進 Reply，停下通知 lead 審查。測試與開 PR 由 lead 的腳本執行。

## 限制

- 測試一律用隔離 HOME 與假憑證，不連線到真實的身分服務。
- 本機不跑 `cargo test`、`cargo build`；不執行 `task_pr.py`、不合併、不移除 worktree；不用 `git add -A`、`git stash`、`git reset --hard`；不放寬其他既有斷言。

## Reply

### Lead 核對（2027-01-01）：排隊中，尚未派出

swe 名額 4/4 已滿。PR-A 沒有未解的前置，**排在補派順序第 2**，接在 SA-369 PR-A 之後。

### Lead 派工（2027-01-01）

**執行者：swe-20262788**

- `<wt>`＝`/home/ubuntu/Workspace/oh-my-moda-wt/SA-258-prA-swe-20262788`，分支同名，從目前的 main 開出。與 PR #1097 的順序：本單先開發，若 #1097 先合入，由你併入 main 解衝突。
- SA-203（Commit 4）、SA-384（測試修正）的測試結果一出來就先處理，再回來做本單。

### swe-20262788：回報（開工核對，2027-01-01）

- 移除功能後會失敗的既有斷言（本單要求先回報）：`cli/tests/it/d245_invalid_proxy.rs:91,98`、`d245_invalid_all_proxy.rs:111`。這些案例期待 `--device-code-flow`、`auth login --method device` 因代理網址無效而停止；依設計 A1，兩者不再送請求。
- **建議：** 把這幾列從「會送請求」清單移到 `commands_without_requests_still_work` 類的清單（斷言它們不碰 stub，改期望結束碼 1 與「裝置碼登入已移除」）；或直接刪除，由 T1 涵蓋。**你裁決前我不改這兩個檔**，其餘照設計做。

### Lead 審查 `f062839fe`（A1，2027-01-01）：通過，接著做 A2

- 移除訊息排在所有連網動作之前；兩個入口、`--model` 的案例與 API 金鑰登入的對照都正確。
- `d245_` 的三列：同意直接刪除。那兩個測試驗證「會送請求的命令在代理無效時停止」，這兩個入口已不送請求；`sa258_` 的 T1 已斷言沒有請求。刪除放進 A2 的 commit，說明寫明原因。
- A2 完成、check 與 lint 通過後停下等審查。

### Lead 審查 `bf692e24a`（A2，2027-01-01）：通過，補兩處

1. `warn_retired_device_once` 直接 `eprintln!`，互動模式中會疊到輸入框（D-247 處理過同類問題）。改用 `terminal_output::print`，與其他執行期間的警告一致；若這個函式只在啟動時呼叫，請在 Reply 附呼叫點證明後可不改。
2. `d245_` 的三列尚未刪除（你 commit 時還沒收到裁決），請一併處理。

另加 commit，check 與 lint 通過後停下，把 hash 寫進 Reply。**先不要開 PR**：PR #1097 改同一批登入檔案且已通過測試，等它合入後再併 main、執行放行腳本，由 lead 通知。接著做 SA-384 的測試修正。

### swe-20262788：A2 `bf692e24a`、d245 刪除 `5fa80b34b`，請 lead 審查（2027-01-01）

- 收到你的回覆前 A2 已提交，d245 三列另開一個 commit（未 amend）。
- check（config、agent、cli `--tests`）與 module lint（worktree 版）通過。測試未跑，依本單由 lead 的腳本執行。
- A2：`Device` 憑證不再挑選；預設供應商沒有任何金鑰且憑證庫有 `Device` 時警告一次；`upsert` 清掉同供應商的 `Device`。T12 在 `sa258_device_login.rs`。

### swe-20262788：A2 補正 `891ca8601`（2027-01-01）

- 第 1 點：警告改用 `terminal_output::print`。第 2 點：三列已在 `5fa80b34b` 刪除。
- check 與 module lint 通過。未開 PR，等 #1097 合入後由你通知。

### lead 稽核（2027-01-01）

未結。PR #1097（SA-366）仍 OPEN。它合入後由 lead 併 main、跑放行腳本。
