**Task ID:** D-417
**From:** lead（triage 擬稿）　**To:** swe-<n>
**優先度：** Low
**前置：等 D-414 合入 main 後才能派。**（目前未合入，分支 `D-414-swe-20262788`；以下 API 與行號以該分支為準，合入後重核。）
**Worktree：** `/home/ubuntu/Workspace/oh-my-moda-wt/D-417-swe-<n>`（`<wt>`，分支 `D-417-swe-<n>`，從合入 D-414 後的 main 建）

# managed 設定寫了 ommd 未實作的鍵沒有任何提示

規格：`/home/ubuntu/Workspace/oh-my-moda/handoff/SPEC-next6-20270101-triage.md` 的「D-417」一節。驗收（backlog）：啟動時對每個未實作的 managed 鍵警告一次（指名鍵），`-p` 走 stderr、stdout 不變，不中止啟動。

## 做法

1. 在 `config/src/managed_policy.rs` 的 `load` 內比對，警告放進 `Snapshot.warnings`。這樣啟動閘門（`cli/src/setup/managed_gate.rs` `exit_if_broken`）印一次，`doctor` 也列得出，不另寫輸出點。
2. 新增「ommd 會從 managed 讀取的鍵」清單（一行一筆、字母序）。**現有的 `KEYS` 表只列需要型別檢查的鍵，不可拿來當清單。**
3. 比對頂層鍵，以及 `permissions.*`、`sandbox.*` 的第一層。不在清單者每個警告一次：`managed 設定的 <鍵> 未實作，不會生效`。`$schema` 忽略。只印鍵名，控制字元跳脫。
4. 只在其他層讀取、managed 不讀的鍵（例：`strictKnownMarketplaces`、`extraKnownMarketplaces`、`blockedMarketplaces`，實作者要核對）同樣要警告。
5. 清單由實作者逐鍵核對讀取端（triage 未列舉）。Reply 附「鍵 → 讀取端 `檔案:行`」對照表。D-412 已合入時納入其鍵。

`managed_policy.rs` 分支上 171 行；清單過長時放子模組。

## 測試

先寫並確認修正前失敗。新檔 `cli/tests/it/d417_managed_unknown_keys.rs`（`main.rs` 依字母序登記），前綴 `d417_`；managed 檔用 `OMMD_MANAGED_SETTINGS_FILE` 指到暫存目錄。

- 未知鍵：`-p` 的 stderr 恰有一則指名警告、stdout 與沒有該鍵時相同、exit 0。
- 已實作的鍵：沒有警告。
- `permissions.nosuch` 警告／`permissions.deny` 不警告；`sandbox` 同樣一組。
- 同一會話有子代理時不重複警告。
- 鍵名含控制字元：輸出不含原始控制字元。

既有測試：managed 檔含未實作鍵且比對 stderr 全文的測試會失效，swe 以 `OMMD_MANAGED_SETTINGS_FILE` 搜尋後列清單。

## 限制與步驟

- 在 `<wt>/oh-my-moda` 執行 `bash /home/ubuntu/Workspace/oh-my-moda/scripts/cargo-limit.sh check -p oh-my-moda-config -p oh-my-moda-cli --tests` 與 `python3 -I <wt>/scripts/py/module_lint.py`，都通過才 commit（`D-417:`）。
- 本機不跑 `cargo test`／`cargo build`。commit 後：`python3 -I /home/ubuntu/Workspace/oh-my-moda/scripts/py/quick_test.py test oh-my-moda-cli d417_`（項數大於 0），另跑 `d414_`。隔離 HOME、127.0.0.1 stub、假金鑰；不寫真實 `/etc`。
- 不執行 `task_pr.py`、不合併、不移除 worktree；不用 `git add -A`、`git stash`、`git reset --hard`；不放寬既有斷言。
- `<wt>/oh-my-moda/docs/usage.md` 加說明（標「v0.12.0 起，尚未出版」）；做法記在 `<wt>/oh-my-moda/docs/notes/swe/D-417.md`。
- 結果寫在 `## Reply` 之後（`###` 標題），通知 lead，停下等審查。

## Reply

### Lead 更正（2027-01-01）：文件路徑

使用說明正本是 `<wt>/docs/usage.md`，筆記放 `<wt>/docs/notes/swe/`，都在 worktree 根目錄的 `docs/`。上文若寫 `<wt>/oh-my-moda/docs/usage.md` 或 `<wt>/oh-my-moda/docs/notes/`，以本節為準。

### Lead（2027-01-01）：規格採用，等 D-414 合入後派

### lead 稽核（2027-01-01）

未派。D-414 的 PR #1191 已開，尚未合入。
