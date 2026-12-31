**Task ID:** SA-199
**From:** lead　**To:** 下一個空出的 swe（派工時由 lead 指定並建立 worktree，以下簡稱 `<wt>`）
**設計：** `/home/ubuntu/Workspace/oh-my-moda/docs/architecture/SA-199/design.md`（b61b6a74f），先讀完再動手
**優先度：** Medium；可派，沒有前置。

# 檢查點 PR 1：檔案快照的儲存與還原（尚未啟用）

本單只做設計中的 **PR 1**，只改 `agent` crate；`/rewind`、`/undo`、雙 Esc、摘要都不在本單。

## 裁決

1. 快照**不設總量上限**，與 Claude Code 相同，在使用說明寫明（由 PR 2 寫）。單檔上限與保留份數依設計。
2. 還原時逐層開啟目錄、不跟隨連結；上層目錄或檔案被換成連結時略過並列出。每種情形都要有測試，並有只差一個條件的「會還原」對照。
3. **會話目錄加入固定保護**，`allowWrite` 含 `~/.moda` 時，沙箱內的命令也不能改快照清單。這是本單的必過條件。
4. 之後被設為唯讀的檔案不還原，與 Claude Code 相同。

## 共同要求

- 依設計的 commit 順序做，每個 commit 後停下等 lead 審查。
- 用 Edit／Write 修改 `<wt>` 內的檔案，路徑一律用絕對路徑；開工前核對設計標的行號，與設計不符時寫進 Reply 通知 lead。
- commit 前在 `<wt>/oh-my-moda` 執行 `bash /home/ubuntu/Workspace/oh-my-moda/scripts/cargo-limit.sh check -p oh-my-moda-agent -p oh-my-moda-cli --tests` 與 `python3 -I <wt>/scripts/py/module_lint.py`，都通過才 commit；訊息以 `SA-199:` 開頭，只加明確檔案。
- 本機不跑 `cargo test`、`cargo build`；測試用 `python3 -I /home/ubuntu/Workspace/oh-my-moda/scripts/py/quick_test.py test <crate> <篩選字>`，項數要大於 0。會寫入或還原檔案的測試只用暫存目錄，並先斷言目標在暫存目錄內。
- 不執行 `task_pr.py`、不合併、不移除 worktree；不用 `git add -A`、`git stash`、`git reset --hard`。
- 每個 commit 的 hash 與實際輸出寫進 Reply 之後（`###` 標題），通知 lead。

## Reply

### Lead 補充（2027-01-01，已對原始碼確認）

裁決 3 的會話目錄要在 `Policy` 的 `marks` 指定為目錄（`Mark::Dir`）。沒指定時，`tool/sandbox/mounts.rs` 的 `read_only` 對不存在的路徑預設建立 JSON **檔案**佔位，會讓會話目錄建不起來。

測試：`allowWrite` 含 `~/.moda`、`sessions` 不存在 → 沙箱命令執行期間與結束後，ommd 都能建立會話目錄並存檔；沙箱內仍不能寫入。在 `policy/tests.rs` 加種類的斷言。

### Lead 派工（2027-01-01）

**執行者：swe-20262788**。`<wt>`＝`/home/ubuntu/Workspace/oh-my-moda-wt/SA-199-pr1-swe-20262788`（分支 `SA-199-pr1-swe-20262788`，從 main 分出）。

- `policy.rs` 的 `protected()` 同時有 D-426（9720d06b7）與 D-429 未合入。會話目錄照 D-426 的寫法推入 `git_marks`，種類 `Mark::Dir`；後合入者解相鄰行衝突，三邊都要保留。
- 每個 commit 送審後不必停下等，先接著寫下一個；有審查意見再補。送審時註明哪些測試還沒有結果。

### swe-20262788：A1 `511ee2beb`、A2 `8fcce9a1f`，送審（2027-01-01）

**檢查：** 兩個 commit 前各跑 `cargo-limit.sh check -p oh-my-moda-agent -p oh-my-moda-cli --tests`（exit 0）與 `module_lint.py`（A1 `MODULE-LINT OK 1671`、A2 `OK 1675`）。

**測試：**
- A1（在 `511ee2beb`）：`agent sa199_` 9 過 0 敗（run 53019332968）；`cli sa199_sandbox` 1 過 0 敗（run 53019852281）。
- **尚無結果：** `agent --lib sessions_directory`（沙箱保護的 policy 測試），以及 A2 全部（`agent sa199_`、`agent --lib`、`cli sa093_`）。跑完另補。

**行號核對：** 設計標的位置都在，沒有需要回報的出入。

**與設計不同或設計沒寫的，請審：**
1. 沙箱另外保護 `OMMD_SESSIONS_DIR` 指到的目錄；它包含工作目錄時不加（否則整個專案唯讀）。
2. 讀會話檔遇到有檢查點的 `rewind` 行時，以讀取端算出的檢查點位置截斷，不用 `keep`；缺少工具結果時兩端筆數可能不同。
3. `plan().changes` 只有路徑與目標版本，沒有 `+N -M`；PR 2 的選單需要時再加。
4. `attach_history` 呼叫 `restore_marks` 要在 cli 加一行。本單只改 agent，留給 PR 2（A3）；沒加的話，恢復會話後無法還原到壓縮之前。
5. 測試另外放了 `cli/tests/it/sa199_sandbox.rs`（lead 要的沙箱情境需要真的跑 ommd）。
6. T34 的「執行期間 ommd 能建立會話目錄」以「佔位是目錄、不是檔案」加上下一次執行能存檔來驗，沒有在命令執行當下插入寫入。
