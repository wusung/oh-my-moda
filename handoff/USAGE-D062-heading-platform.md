**Task ID:** USAGE-D062-heading（v0.8.0-rc.10 usage.md 教學段落補 Task ID）
**From:** PM
**To:** platform（wD:pZ）
**Assignee:** platform
**Background:**
- v0.8.0-rc.10（部署 a099376c0）的 changelog 已寫入 main（96a4144dd），列有 `D-062: Grep 工具遇到非 UTF-8 檔案不再整次搜尋失敗…（OMMD-UTF8-ERROR）`。
- `python3 -I /home/ubuntu/Workspace/oh-my-moda/scripts/py/announce.py v0.8.0-rc.10 --dry-run` 回 `ANNOUNCE FAIL main:docs/usage.md 沒有使用方式教學段落：D-062`，【版本更新】送不出去。
- 原因：D-062 是 OMMD-UTF8-ERROR 的出版載具（原 ID 不符 release.sh 的 Task ID 格式，見 backlog D-062 列）。教學段落已存在：`/home/ubuntu/Workspace/oh-my-moda/docs/usage.md` 的 `### Grep 工具搜尋非 UTF-8 檔案（OMMD-UTF8-ERROR）`（約第 1516 行），但標題與內文都沒有 `D-062`。
- usage.md 由 platform 撰寫；PM 只改 changelog。

**Scope:**
1. 該段標題改為 `### Grep 工具搜尋非 UTF-8 檔案（D-062 / OMMD-UTF8-ERROR）`，段末 `（對應 OMMD-UTF8-ERROR）` 改為 `（對應 D-062 / OMMD-UTF8-ERROR）`。
2. 內容不變；只改 `docs/usage.md`，不得改 changelog。

**Acceptance Criteria:**
- `python3 -I /home/ubuntu/Workspace/oh-my-moda/scripts/py/announce.py v0.8.0-rc.10 --dry-run 2>&1 | tail -3` 回 `ANNOUNCE OK v0.8.0-rc.10 → wD:p12（dry-run，未送出）`，使用方式教學中 D-062 連到上述段落。
- 貼出 `rg -n "D-062|OMMD-UTF8-ERROR" /home/ubuntu/Workspace/oh-my-moda/docs/usage.md` 的真實輸出。

**Steps:**
1. Read `/home/ubuntu/Workspace/oh-my-moda/docs/usage.md` 第 1510～1530 行，用 Edit 修改（old_string 從 Read 輸出逐字複製）。
2. Bash 執行上述兩條驗收指令，貼真實輸出。
3. `git -C /home/ubuntu/Workspace/oh-my-moda commit -m "usage: Grep 非 UTF-8 段落補 D-062" -- docs/usage.md`，貼 `git log -1 --stat`。
4. 在本單 Reply 寫 commit hash，並以 herdr 回 PM（pane 依 reference/roles.md）。【版本更新】由 PM 以 announce.py 送出；platform 不得自行送 wD:p12。

## Reply
**commit：** 74fb2f3f2772dd6252ac4bad2c95ee91ef46b26c（`usage: Grep 非 UTF-8 段落補 D-062`，只改 docs/usage.md，2 insertions／2 deletions）
- `rg -n "D-062|OMMD-UTF8-ERROR" /home/ubuntu/Workspace/oh-my-moda/docs/usage.md`：
  - `1516:### Grep 工具搜尋非 UTF-8 檔案（D-062 / OMMD-UTF8-ERROR）`
  - `1525:（對應 D-062 / OMMD-UTF8-ERROR）`
- announce dry-run 最後一行：`ANNOUNCE OK v0.8.0-rc.10 → wD:p12（dry-run，未送出）`；使用方式教學含「Grep 工具搜尋非 UTF-8 檔案（D-062 / OMMD-UTF8-ERROR）」（D-062）。
- 未改 changelog；未送 wD:p12。
**Done：** 2026-12-20 13:13
