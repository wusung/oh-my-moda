**Task ID:** 待 pm 指派（來源：D-156 回歸調查）
**From:** rel-triage　**To:** pm　**日期:** 2027-01-01

# 缺陷單：`-p` 組系統提示時同步執行 git，期間不處理 SIGINT／SIGTERM

**建議優先度：** P2（需 git 慢，且訊號只送到 ommd 的 PID，例如程式化停止或 CI）。
**需求：** REQ-109 FR-109-10、AC-109-09（`-p` 收 SIGINT 或 SIGTERM，行程結束且沒有殘留子程序）。條文未定時限。

## 現象

git 返回前 ommd 不結束；git 沒有逾時，延遲沒有上限。只對 ommd 的 PID 送訊號時，git 子行程不會一起結束；ommd 被 SIGKILL 後 git 成為孤兒。

終端機 Ctrl+C（送到整個行程群組，以 `killpg` 模擬）不受影響。

## 最小重現

1. 在 `PATH` 前放假 `git`：參數含 `status` 時先 `sleep 10`，再呼叫 `/usr/bin/git`。
2. 隔離 HOME、本機掛住的 stub、假金鑰，執行 `ommd --permission-prompts auto --print "run the command"`（外層要有逾時）。
3. 假 git 進入 `status` 後 0.3 秒，執行 `kill -INT <ommd pid>`。
4. ommd 約 9.8 秒後才結束，stub 沒收到任何 POST。

實測版本 `gcb0316f5d`：送 PID 的 SIGINT（git 與非 git 目錄）、SIGTERM 各 5 次，全部超過 3 秒（9.75～9.95 秒）；送行程群組 10 次全部 0.25 秒內。不注入慢 git 時，400 次沒有超過 0.13 秒。

## 根因

| 位置（`oh-my-moda/crates/`） | 內容 |
|---|---|
| `oh-my-moda-agent/src/environment_injection.rs` `git_output`、`git_dirty` | 同步 `std::process::Command::output()`，無逾時 |
| `oh-my-moda-agent/src/agent.rs:627` | 組系統提示時呼叫 `capture_environment()` |
| `oh-my-moda-agent/src/agent/loop_setup.rs` `new_loop` | async 函式直接走上述同步路徑 |
| `oh-my-moda-cli/src/turn_interrupt.rs:150-163` | 訊號處理器只設旗標，回合 future 讓出後才輪詢得到 |

`repo_git.rs:119` 的 `git config` 檢查與 `agent.rs:636` 的 `git ls-files` 讀碼看來同為同步呼叫（未單獨實測）。

**修法方向：** 改用 `tokio::process`，加 `kill_on_drop(true)` 與逾時。

## 驗收建議

以上述假 git 重現：送 PID 的 SIGINT、SIGTERM 後行程在數秒內結束，且沒有殘留 git 子行程。對照：不注入慢 git 時行為不變。

## 限制

- 原先回歸的「100 次 16 次逾時」沒有自然重現；當時 git 因主機忙碌變慢是推定。
- 原紀錄前 3 筆寫「turn 進行中」，與本根因不完全相符，未能解釋。
- 讀碼推定、未實測：互動模式按 Esc 同樣被延遲；回合正常完成時，同步區段收到的訊號可能被忽略。

**證據：** `/home/ubuntu/Workspace/ommd-sandbox/rc-d156-d114-20270101/`（`out/groups.txt`、`out/groups2.txt`、`out/inj-term.txt`、`probe.py`、`shim/git`）。

## Reply

**產出物位置**：缺陷調查與登錄已完成，無新程式碼；產品缺陷已登錄 backlog（D-422）。
**確認收到**：pm 已收 rel-triage D-156-git-signal-pm，2027-01-01。
**Done：** D-156 確認為產品缺陷（P2）— `-p` 組系統提示時同步執行 git 期間不處理 SIGINT/SIGTERM，延遲無上限，僅送 ommd PID 時 git 子行程遺留。缺陷已登錄為 D-422（backlog In Progress / Medium / swe-20262792，PR #1162 已開；驗收 REQ-109 AC-109-09：慢 git 下對 PID 送 SIGINT/SIGTERM 數秒內結束且無殘留 git，正常 git 行為不變）。回歸單 D-156（Deployed / Medium / lead）維持，等 v0.11.0 rc 部署後重驗＋PM 判定。本調查單不另派 swe，結案。
