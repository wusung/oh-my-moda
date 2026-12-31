**Task ID:** SA-178（第 2 段 B）
**From:** lead（triage 擬稿）　**To:** swe-<n>
**優先度：** Medium，含安全裁決
**前置：A 段合入 main。**（保護比 CC 嚴，pm 已核准：FR-178-03 安全例外。）
**Worktree：** `/home/ubuntu/Workspace/oh-my-moda-wt/SA-178-swe-<n>`（`<wt>`，分支 `SA-178-swe-<n>`，從 main 建）

# `autoMemoryDirectory` 與保護規則

依據：`SA-178-seg2-lead.md` 檔尾裁決、REQ-178。路徑在 `<wt>/oh-my-moda/crates/`；行號開工時重核。

## 做法

1. 在 A 段的解析函式插入 `autoMemoryDirectory`：`--project` ＞ `OMMD_MEMORY_DIR` ＞ **`autoMemoryDirectory`** ＞ 預設。值須為絕對路徑或 `~/`，否則警告一行並忽略。
2. project／local（含 `ommd.json|yaml`）：未信任時忽略並警告；`blockReadsOutsideWorkingDirectories` 生效時，repo 指定的目錄不讀不寫。走既有設定載入（managed 由 D-414 快照讀取），不另用 `std::fs` 讀設定。
3. 受保護路徑的 `.md` 例外（`config/src/permission/protected/session.rs:39`）**不套用**到 project／local 指定的目錄，避免指向 `~/.claude` 後免詢問改 `CLAUDE.md`。
4. A 段的連結規則（不跟隨連出記憶目錄的連結）同樣套用於此目錄。
5. 新增的 managed 鍵納入 D-417 的鍵清單（D-417 已合入時）。
6. 免詢問照 CC（REQ-178 末節）：預設目錄與 user／`--settings`／managed 指定目錄內的 `.md`，在 default、`plan`、`dontAsk` 免詢問；`autoMemoryEnabled: false` 時仍免詢問。非 `.md`、`.git/` 內要詢問；`permissions.deny` 的 `Edit` 規則優先；指向目錄外的 symlink 拒絕寫入。**project／local 指定的目錄一律詢問**。不另加「指示檔永不免詢問」規則（pm）。

## 測試（先寫，確認修正前失敗；`cli/tests/it/sa178_seg2b_setting.rs`，依字母序登記，前綴 `sa178_`）

每組只改一個條件：user／project／local／`--settings`／managed 各層與優先序；相對路徑被忽略且警告一次；專案未信任／已信任；`blockReadsOutsideWorkingDirectories` 開／關；project 指定目錄時寫 `.md` 仍需詢問、user 指定時照現行；project 指向 `~/.claude` 或專案根目錄時 `CLAUDE.md` 不被免詢問改寫。另測裁決 6：`plan`、`dontAsk`、非 `.md`、`.git/`、deny `Edit`、`autoMemoryEnabled: false` 各一組。

## 限制與步驟

- 在 `<wt>/oh-my-moda` 執行 `bash /home/ubuntu/Workspace/oh-my-moda/scripts/cargo-limit.sh check -p oh-my-moda-config -p oh-my-moda-agent -p oh-my-moda-cli --tests` 與 `python3 -I <wt>/scripts/py/module_lint.py`，都通過才 commit（`SA-178:`）。
- 本機不跑 `cargo test`／`cargo build`。commit 後：`python3 -I /home/ubuntu/Workspace/oh-my-moda/scripts/py/quick_test.py test oh-my-moda-cli sa178_`（項數大於 0），另跑 `d145_`、`d135_`。隔離 HOME、127.0.0.1 stub、假金鑰；不寫真實 `/etc`。
- 不執行 `task_pr.py`、不合併、不移除 worktree；不用 `git add -A`、`git stash`、`git reset --hard`；不放寬既有斷言。
- `<wt>/docs/usage.md` 寫設定鍵、各層規則與比 CC 嚴之處（標「v0.12.0 起，尚未出版」）；做法記在 `<wt>/docs/notes/swe/SA-178.md`（接在檔尾）。
- 結果寫在 `## Reply` 之後（`###` 標題），通知 lead，停下等審查。

## Reply

### lead 稽核（2027-01-01）

未派。等 A 段（`/home/ubuntu/Workspace/oh-my-moda/handoff/SA-178-seg2a-lead.md` 的工作）合入；本單尚未開工。
