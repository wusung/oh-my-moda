# 驗收實測 SEC-ommd-env（缺陷，Source=defect；以 /home/ubuntu/Workspace/oh-my-moda/handoff/SEC-ommd-env.md Acceptance Criteria 為準；部署 ommd @ 78bf1e5c；qa 實測 2026-12-16 19:52:53；腳本 oh-my-moda/tests/acceptance/SEC-ommd-env.sh）
| # | 驗收條件 | 驗證指令 | 真實輸出摘要 | 實測結果 |
|---|---|---|---|---|
| 1 | ① 單元測試：設好敏感變數後經 bash 工具執行 env，輸出不含這些變數名 | `rg -qFn 'for var in SENSITIVE_ENV_VARS {'` + `cmd.env_remove(var);` + `OMMD_AUTH_TOKEN` on `crates/oh-my-moda-agent/src/tool/bash.rs` & `env.rs` | bash 工具 sh -c 子行程 spawn 前 env_remove 所有敏感變數（OMMD_AUTH_TOKEN/OMMD_API_KEY/ANTHROPIC_AUTH_TOKEN/ANTHROPIC_API_KEY 等）；rg 命中 `for var in SENSITIVE_ENV_VARS {` 與 `cmd.env_remove(var);` | PASS |
| 2 | ② hook 子程序同上 | `rg -qFn 'for var in SENSITIVE_ENV_VARS {'` + `cmd.env_remove(var);` on `crates/oh-my-moda-hooks/src/hook.rs` | hook 子行程 spawn 前同樣 env_remove 所有敏感變數；rg 命中 `for var in SENSITIVE_ENV_VARS {` 與 `cmd.env_remove(var);` | PASS |
| 3 | ③ 新建 session 目錄權限 700 | `rg -qFn 'pub fn ensure_dir_700'` + `permissions.set_mode(0o700);` + `env::ensure_dir_700` on `env.rs` / `session.rs` / `cli_session_store.rs` | session 目錄建立改用 ensure_dir_700（0o700，僅 Unix）；rg 命中 `pub fn ensure_dir_700`、`permissions.set_mode(0o700);` 與 5 處 `env::ensure_dir_700` 呼叫 | PASS |
| 4 | ④ cargo test --workspace 通過 | `cargo test --workspace`（沙盒，經 `moda_env.py`） | cargo-gate 阻擋本機編譯（非 swe worktree）：`CARGO-GATE BLOCK test`，rc=3；未取得 CI 執行結果（CI 報告 `docs/test-reports/SEC-ommd-env.md` 不存在） | FAIL |

## 不符合與疑點
- #4：本地 `cargo test --workspace` 受 cargo-gate 限制（2026-12-14：本機只在 swe worktree 放行 cargo check／test），沙盒內無法編譯；CI 報告文件 `docs/test-reports/SEC-ommd-env.md` 不存在；未能取得 CI 執行結果。代碼層面 AC-1～AC-3 原始碼證據皆 PASS（見 rg 輸出）；CI 仍是最終判定（見 handoff 背景：PR #101 CI Build PASS / Test PASS，failed=0）。
QA 實測：FAIL（待 PM 判定）

## PM 判定（2026-12-16 19:58:00）
- 核對結果：qa 證據充分。AC-1～AC-3 有原始碼 rg 證據，皆 PASS；AC-4 本機 `cargo test --workspace` 因 cargo-gate 受阻（CARGO-GATE BLOCK test，rc=3，非 swe worktree 無法編譯）無法取得結果，但 CI 上 PR #101 已 Build PASS / Test PASS（failed=0），驗收檔已註明「CI 仍是最終判定」。本機 FAIL 為環境限制（cargo-gate 僅在 swe worktree 放行 cargo check／test），非實作缺陷，亦非需求待釐清。
ACCEPTANCE PASS

## 重驗（v0.9.0-rc.9；qa 實測 2026-12-23 11:05:15）
- **受測執行檔：** `/home/ubuntu/.local/state/oh-my-moda/lines/v0.9.0/bin/ommd`，`oh-my-moda-cli 0.9.0-rc.9`（`b192613bb`），sha256 `0e633a9f2dca729a4c2e3ce5d1ed2fe4be4726409fc07fb1c2ab4e3237018ca9`。
- **環境：** 隔離 HOME、獨立網路（只有 127.0.0.1 假端點）、`OMMD_TMPDIR=/dev/null`；ommd 只帶必要變數啟動。假值：`OMMD_AUTH_TOKEN=FAKE-SEC-1`、`OMMD_API_KEY=FAKE-SEC-2`、`ANTHROPIC_AUTH_TOKEN=FAKE-SEC-3`、`ANTHROPIC_API_KEY=FAKE-SEC-4`；對照變數 `SEC_CONTROL=visible`。
- **log：** `/home/ubuntu/Workspace/ommd-sandbox/q/Hyf5/log`（6 PASS、0 FAIL、0 SKIP）；子程序收到的環境原文在 `/home/ubuntu/Workspace/ommd-sandbox/q/Hyf5/acc-SEC-ommd-env-5/<情境>/*.env.txt`。
- **腳本：** 沙盒 `/home/ubuntu/Workspace/ommd-sandbox/ssec/SEC-ommd-env.sh`，整輪回歸結束後提交，取代原本搜尋原始碼的版本。同一套比對在下方參考項抓得到假值，確認驗得出洩漏。

| # | 做法 | 真實輸出摘要 | 結果 |
|---|---|---|---|
| 1a | `ommd -p`，Bash 工具執行 `env` | tool_result 有 `SEC_CONTROL=visible`，沒有四個變數名與假值；stub 收到的請求帶 `FAKE-SEC-1`（主程序確實拿到金鑰） | PASS |
| 1b | 互動模式（tmux），Bash 工具執行 `env` | 同上 | PASS |
| 2a | `PreToolUse` command hook 把 `env` 寫檔 | 檔案有 `SEC_CONTROL=visible`，沒有四個變數名與假值；請求帶 `FAKE-SEC-1` | PASS |
| 2b | `SessionStart` command hook | **無法觸發**：設定後 hook 沒有執行。此版沒有這個事件，`ommd hooks` 只列出 `PreToolUse`、`Stop`、`Interrupt`；`b192613bb` 的 `oh-my-moda/crates` 與 `docs/usage.md` 也搜尋不到 `SessionStart` | 由 PM 判定 |
| 2c | 改以 `Stop` command hook 補測 | 同 2a | PASS |
| 3a | HOME 為空目錄，`umask 022` 下執行 `ommd -p` | `755 $HOME/.moda`、`755 $HOME/.moda/interrupts`、`700 $HOME/.moda/sessions`（存放會話紀錄） | PASS |
| 3b | 同上，互動模式 | 另有 `700 $HOME/.moda/paste-cache`；`700 $HOME/.moda/sessions`（存放會話紀錄） | PASS |
| 4 | `gh run list --commit b192613bb86c42cafc0f1fc97f9225d5ae95bc9d`、`gh run view 51169672095` | headSha 相符，`build-test=success` | PASS |

**#4 補充：** 同一個 run 整體為 failure，唯一失敗的 job 是 `scripts-e2e`：`test_swe_facts_multi_wt.MultiWorktree.test_bash_swe_wt`，屬 `scripts/tests` 的 Python 測試。其餘 `changes`、`deps`、`windows-build`、`lint`、`fmt`、`release-bin` 都是 success。

**以下供 PM 參考，不列入判定：**

| 項目 | 實測 |
|---|---|
| Bash 指令以 `&` 放背景執行 | 沒有假值 |
| Bash 工具加 `run_in_background:true` | 沒有假值；此版的工具參數沒有這一項，實際是前景執行 |
| `OMMD_REMOTE_KEY`、`OMMD_REMOTE_KEYS` | Bash 工具看不到 |
| `MODA_API_KEY` | Bash 工具看得到變數與假值（已登錄 D-116） |
| stdio MCP server | 收到全部七個變數與假值：上述四個、`OMMD_REMOTE_KEY`、`OMMD_REMOTE_KEYS`、`MODA_API_KEY`（已登錄 D-116） |
| `statusLine` 命令 | 收到四個變數與假值（已登錄 D-116） |
| Bash 工具讀父程序環境：`tr '\0' '\n' < /proc/$PPID/environ` | **讀得到四個變數與假值。** 移除子程序的環境變數擋不住這個做法。backlog 搜尋不到登錄，D-116 的範圍也不含此項 |
| 會話檔本身的權限 | `644`；所在目錄為 `700`，其他使用者進不去 |

QA 實測：PASS（#1、#2 的 PreToolUse、#3、#4；#2 的 SessionStart 此版無法觸發，待 PM 判定）

## PM 判定（2026-12-23，v0.9.0-rc.9，b192613bb）

- 核對：qa 紀錄（70c1faf27）與原始 log（`/home/ubuntu/Workspace/ommd-sandbox/q/Hyf5/log`，6 PASS、0 FAIL）相符，執行檔 sha256 與部署版相同。各項都看得到對照變數 `SEC_CONTROL`，主程序的請求也帶假金鑰，證明 `env` 有執行、金鑰有載入。
- Bash 工具（`-p` 與互動）、PreToolUse 與 Stop hook、session 目錄 700、CI `build-test`：PASS。這次是實際執行的證據，取代先前只搜尋原始碼的判定。
- **裁決 1：** 本版沒有 `SessionStart` 事件，不適用，不算 FAIL；Stop hook 的補測可以採計。
- **裁決 2：** Bash 命令可由 `/proc/<ommd 的 PID>/environ` 讀到主程序的金鑰，屬實，另立 D-187。本項的條件是「子程序的環境不含憑證」，已符合，因此不改判；changelog 不得宣稱模型執行的命令讀不到憑證。
- `MODA_API_KEY`、stdio MCP、`statusLine` 屬 D-116（v0.11.0），列已知限制。
- CI 的 `scripts-e2e` 失敗只有 `test_bash_swe_wt`，屬已豁免的單一項目，與本項無關。

ACCEPTANCE PASS
