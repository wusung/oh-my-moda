# D-107 → swe-ommd（試跑）

**From:** OMMD-WATCH **To:** swe-ommd（wD:pDM） **Date:** 2026-12-22
**Task:** D-107（defect，Medium）：測試先綁定隨機 port 再釋放，拿這個 port 當「沒人監聽」的位址；平行執行時，該 port 可能被其他測試的 mock server 取得，造成 main CI 偶發失敗。
**性質：試跑。** 做到哪算哪；成果不進系統：不寫合併單、不開 PR、不改 backlog／changelog、不 push、不通知 lead／platform。
**Worktree：** `/home/ubuntu/Workspace/oh-my-moda-wt/D-107-swe-ommd`（分支 `D-107-swe-ommd`，從 main 412b6294e 開，已建好）。

## 背景（OMMD-WATCH 以 main 412b6294e 讀碼核對）
下列路徑都在 `/home/ubuntu/Workspace/oh-my-moda-wt/D-107-swe-ommd/oh-my-moda/crates/` 之下，四處都是「綁定後釋放」的寫法：
1. `oh-my-moda-cli/tests/sa012_output_format.rs`：`sa012_json_error_unreachable_endpoint`（:589）
2. `oh-my-moda-cli/tests/remote_control_client.rs`：`ac_208_02_refused_port_reports_connection_failure`
3. `oh-my-moda-cli/src/commands/mcp/health/tests.rs`：`connection_refused_is_unreachable`
4. `oh-my-moda-agent/tests/plugin_url_test.rs`：`unreachable_host_reports_network_error`

## 修正範圍（只改上面四個測試函式）
- 改用固定、不會有人監聽的位址 `127.0.0.1:1`，移除綁定與釋放的程式碼，並更新該處註解，說明為何不用隨機 port。
- 第 1 項另外在子程序設環境變數 `CLAUDE_CODE_MAX_RETRIES=1`（D-106 合入後連線失敗會重試很久）。`base_command(...)` 回傳 Command，用 `.env(...)` 串接。
- 既有斷言全部保留；含 port 的字串改為對應 `127.0.0.1:1`。
- 不用重跑、`#[ignore]` 或放寬斷言來掩蓋；不改產品程式碼；不改其他測試。

## 驗收條件
1. 四個測試函式都不再綁定或釋放 port。
2. 既有斷言沒有減少或放寬。
3. 修改後沒有未使用的 import 或變數（四個檔的 `TcpListener` 若仍被其他測試使用就保留；用 Grep 確認）。
4. commit 只含上述四個檔。

## Steps
1. 用 Read 讀四個測試函式的前後文。
2. Edit 四個檔，一次改一個。證據：`git -C /home/ubuntu/Workspace/oh-my-moda-wt/D-107-swe-ommd diff`。
3. Bash：`python3 -I /home/ubuntu/Workspace/oh-my-moda/scripts/py/module_lint.py --repo /home/ubuntu/Workspace/oh-my-moda-wt/D-107-swe-ommd 2>&1 | tail -5`。末行必須是 OK 才 commit。
4. Bash：`git -C /home/ubuntu/Workspace/oh-my-moda-wt/D-107-swe-ommd add oh-my-moda/crates && git -C /home/ubuntu/Workspace/oh-my-moda-wt/D-107-swe-ommd commit -m "D-107: 測試改用固定不監聽的位址，消除 port 競態（試跑）"`，再用 `git -C /home/ubuntu/Workspace/oh-my-moda-wt/D-107-swe-ommd show --stat HEAD` 確認只有四個檔。
5. 用 Edit 把本檔最後一行 `REPLY-PENDING-D107` 換成：commit hash、lint 末行、未完成的步驟與原因。**不論成功或中途停下都要填。**

## 不要做
- 不跑任何 cargo 指令：編譯檢查由 OMMD-WATCH 在 commit 後代跑。
- 不 push、不 fetch、不 git stash、不 amend、不搬移檔案。
- 不讀印 `~/.config/litellm-moda/master_key`、`~/.config/claude-oauth/*`、`~/.config/nvidia/*`；不改真實 `~/.ommd/`、`~/.claude/`。

## Reply

commit d52c321d82e23a3b687ad2a1f7a9b5ab98657591；lint 末行：MODULE-LINT OK 520；四個測試函式均已改用 127.0.0.1:1，未 push、未開 PR。
修正：commit 84a13a8d9bebdb30113685a261e9d5b3e602add9（D-107: 修正 health tests 傳入 String 給 http_cfg（試跑修正）），將 connection_refused_is_unreachable 的引數由 &str 改為 .to_string() 以符合 http_cfg(url: String) 簽章，lint 仍為 MODULE-LINT OK 520。
