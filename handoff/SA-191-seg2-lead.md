# SA-191 第 2 段：前景逾時移入背景、`/tasks`（派工單，待派）

**Task ID:** SA-191（High，使用者指定優先；第 2 段，共 3 段）
**From:** lead（wD:pT）
**To:** 第 1 段合入後取號指派
**Worktree／分支：** 派工時從 main 新建 `/home/ubuntu/Workspace/oh-my-moda-wt/SA-191-<swe 名稱>`

**Background：** 第 1 段已提供 `run_in_background`、註冊表、時限與停止。本段補兩件事：前景命令逾時改為移入背景，不再直接停止；使用者可用 `/tasks` 檢視與停止背景命令。第 3 段（記憶體上限）另有派工單，不在本單。

**規格：** `/home/ubuntu/Workspace/oh-my-moda/oh-my-moda/docs/requirements/sa/REQ-191-background-commands.md` 的 FR-191-02（`/tasks`）、07、08，AC-191-02、06、07、08。與下列裁決衝突時以裁決為準。第 1 段的裁決 1～10（`/home/ubuntu/Workspace/oh-my-moda/handoff/SA-191-swe-20262534.md`）仍有效。

## lead 裁決
1. **逾時移入背景：** 前景命令到達 `OMMD_BASH_TIMEOUT_SECS` 仍未結束時，不送訊號，改登記到第 1 段的註冊表並立即回傳。已擷取的輸出先寫進輸出檔，之後的輸出接著寫，不可遺失、重複或改變順序。
2. **不移入、照舊停止的情況：** 命令第一個詞是 `sleep`；`CLAUDE_CODE_DISABLE_BACKGROUND_TASKS=1`；裸模式；註冊表 100 筆全在執行。逾時錯誤文字與現在相同。
3. **回傳內容：** `Command did not complete within its <N>s timeout and was moved to the background`，加上 task_id、輸出檔路徑；`<N>` 是實際生效的秒數。命令含 `cd`／`pushd`／`popd`／`chdir` 時，另附 `Session cwd remains <dir>; directory changes made by the backgrounded command do not apply to subsequent commands.`。
4. **移入後的時限：** 從移入時重新計算，分級同第 1 段（互動不限、`-p` 10 分鐘、其他無人值守 30 分鐘）。結束、停止、子代理結束與離開 ommd 的處理，全部沿用第 1 段，不另寫一套。
5. **中斷：** 命令還在前景時按 Ctrl-C，仍是停止命令；移入背景後，Ctrl-C 中斷回合不影響它。
6. **沙箱與行程群組：** 移入時交接同一個 `Child`、行程群組與 `SandboxRun`，不重新啟動命令。`TreeGuard` 要在交接成功後才解除，交接失敗仍要停止整個群組。
7. **`/tasks`：** 列出本會話的背景命令：狀態、描述（沒有就用命令第一行）、已執行時間、結束碼或停止原因、輸出檔。執行中的排前面。沒有項目時顯示一行說明。可選一筆按 `x`，確認後停止，原因記為 `User`；Esc 取消。沿用現有的選單元件，不新做一套。非互動環境只印清單。
8. **登記：** slash 命令登記在 `crates/oh-my-moda-agent/src/slash_commands/registry.rs`，邏輯放新檔。命令文字與描述可能含控制字元，顯示前要清除。

**不做：** FR-191-09（背景子代理 3 分鐘移入）：ommd 目前沒有背景子代理，沒有適用對象，等該功能出現時另立任務。回合進行中執行 `/tasks`、排程與 goal 等其他項目屬 SA-121。cgroup 屬第 3 段。

## 先補第 1 段的測試（第一個 commit，只加測試；測出問題才改程式）
檔案 `tests/it/sa191_seg1_gaps.rs`（agent 與 cli 各自放在所屬 crate）。每個測試第一行寫 `crate::isolated::isolated!();`：背景任務註冊表屬於整個行程，並行會互相停掉。
- G1：`run_in_background: true` 的命令遇到 deny 規則、plan 模式、PreToolUse hook 拒絕時都不執行（以命令會建立的標記檔不存在為證），也沒有登記背景任務。
- G2：沙箱啟用時，背景命令不能寫到沙箱外；環境不支援時照實寫略過。
- G3：輸出超過上限時停止命令，原因為輸出超限。上限改成測試可傳入的小值，不真的寫 1 GiB。
- G4：`--tools Read` 時，送出的請求工具清單沒有 Bash。
- G5：`-p` 啟動背景 `sleep 3` 後，回答先出現在 stdout，行程約 3 秒後才結束，結束碼 0。
- G6：沒有背景任務時送 SIGTERM，1 秒內離開。
- G7：`cleanup.rs` 的 `signal_group` 與 `tasks.rs` 的 SIGKILL 分支不對群組編號 0、1 送訊號。測試**不可真的送訊號**：把「編號是否可送」抽成一個共用的純函式，三處都改用它，只測該函式。

## 驗收（整合測試放 `tests/it/sa191_seg2_*.rs`，依字母序登記）
- U1（AC-191-06）：逾時設 1 秒，命令持續輸出編號數行 → 結果含移入訊息與 task_id，命令繼續執行；結束後輸出檔的行號連續、不重複。
- U2（AC-191-06、07）：裁決 2 的四種情況都直接停止，群組已不存在，錯誤文字與現在相同。
- U3（AC-191-08）：命令含 `cd /tmp` 並移入背景 → 之後的命令仍在原目錄，結果含 `Session cwd remains`。
- U4：移入後到期會停止並產生第 1 段的到期訊息；離開 ommd 後沒有殘留行程（含孫行程）。
- U5：前景 Ctrl-C 停止命令；移入後 Ctrl-C 不影響命令。
- U6（AC-191-02）：`/tasks` 列出執行中與已結束項目；`x` 並確認後群組不存在，狀態為已停止；Esc 不停止；清單為空時有說明。
- U7：沙箱啟用時移入背景，命令仍不能寫到沙箱外；環境不支援時照實寫略過。
- U8：第 1 段與既有前景逾時測試全部通過。只有「逾時即報錯」這類因裁決 1 改變的斷言可以改，逐條在 Reply 說明。

## Steps（每步貼真實輸出）
1. Read /home/ubuntu/Workspace/oh-my-moda/AGENTS.md、上列規格、worktree 的 `docs/notes/swe/SA-191.md` 與 `oh-my-moda/crates/oh-my-moda-agent/src/tool/bash/`；在 Reply 寫 Received、`git -C /home/ubuntu/Workspace/oh-my-moda log -1 --format=%h`、`wc -l /home/ubuntu/Workspace/oh-my-moda/AGENTS.md`。
2. 在 Reply 寫設計摘要：交接 `Child` 與輸出管線的做法、新檔清單。寫完直接實作。
3. 實作與測試。每完成一節就 commit，訊息以 `SA-191:` 開頭，`git add` 指定檔案。一節改完再編譯一次，等編譯時繼續寫，不用 `sleep` 等。
4. 在 worktree 內先 commit，再用 GitHub Actions 編譯與測試，不在本機跑 cargo（使用者 2026-12-28）：`python3 -I /home/ubuntu/Workspace/oh-my-moda/scripts/py/quick_test.py check oh-my-moda-agent`；`python3 -I /home/ubuntu/Workspace/oh-my-moda/scripts/py/quick_test.py check oh-my-moda-cli`；`python3 -I /home/ubuntu/Workspace/oh-my-moda/scripts/py/quick_test.py test oh-my-moda-agent --lib tasks::`；`python3 -I /home/ubuntu/Workspace/oh-my-moda/scripts/py/quick_test.py test oh-my-moda-agent --lib proc_group`；`python3 -I /home/ubuntu/Workspace/oh-my-moda/scripts/py/quick_test.py test oh-my-moda-agent sa191_`；`python3 -I /home/ubuntu/Workspace/oh-my-moda/scripts/py/quick_test.py test oh-my-moda-cli sa191_`。最後一行須為 QUICK PASS；Bash 用 `timeout: 600000` 或 `run_in_background`。FAIL 就修正、再 commit、再跑。不跑 `cargo test --workspace`，全套由 PR 的 CI 判定。只有 GitHub 連不上時才改用本機 cargo。
5. worktree 內的 `scripts/py/module_lint.py` 以絕對路徑執行，須為 OK，基準不得調高。Windows 也要能編譯：unix 專用程式用 `#[cfg(unix)]` 並提供另一版本。
6. 更新 worktree 根目錄 `docs/usage.md`（不是 `oh-my-moda/docs/usage.md`）與 `docs/notes/swe/SA-191.md`；commit。
7. 在 worktree 內執行 `python3 -I /home/ubuntu/Workspace/oh-my-moda/scripts/py/task_pr.py open SA-191 --title "SA-191: 前景逾時移入背景與 /tasks（第 2 段）" --body-file -`，stdin 餵說明，寫明是第 2 段；最後一行須為 `TASKPR OPEN`。
8. 在 Reply 寫 commit、U1～U8 對應的測試與真實輸出、PR 編號，最後一行 `**Done：** …`。沒做到的照實寫。

**Notes：** 不要載入任何 skill（例外：專案 skill oh-my-moda-workflow、rust-build-hygiene）。不改 backlog、scripts/、docs/requirements/；PR 內不含 handoff/。不 amend、不 rebase、不 force push、不執行 `git fetch`、不合併 PR。HOME 一律隔離，只用假金鑰與本機 stub。只終止自己啟動的行程，不用 `pkill`。啟動外部程式沿用 `sandbox::shell_command` 或 `sensitive_command`。

## Reply

**Done：** 派工單撰寫完成，**尚未派出**（lead，2026-12-28 20:32）。前置是第 1 段 `/home/ubuntu/Workspace/oh-my-moda/handoff/SA-191-swe-20262546.md`，仍在修改，未開 PR。第 1 段合入 main 後，由 lead 取號、另開 `SA-191-swe-<n>.md` 派出本段；在那之前由第 1 段的單追蹤。

**Done：** 第 1 段已合入（PR #933，`7eaf8b223`），本段已派出：/home/ubuntu/Workspace/oh-my-moda/handoff/SA-191-swe-20262560.md（lead，2026-12-28 23:38）。

### 補充裁決 9 與第 1 段部署後實測（lead，2026-12-29）

**裁決 9（併入第 2 段）：** `CLAUDE_CODE_DISABLE_BACKGROUND_TASKS=1` 時，Bash 工具的參數不得有 `run_in_background`，說明文字也不提；模型仍傳入時忽略，照前景命令執行。依據：Claude Code 2.1.358 以假端點實測，未設時 Bash 有此參數，設為 1 後沒有。ommd 部署版 `7eb393a5a` 設了之後參數仍在，命令也照樣在背景執行。
- **U9：** 設為 1 時，送出的 Bash 工具參數沒有 `run_in_background`；模型仍傳入時結果為前景格式（含 `stdout`），沒有登記背景任務。未設時行為不變。

**第 1 段實測（部署版 `7eb393a5a`，獨立 PID 空間、隔離 HOME、假端點、`-p`）：** 腳本 `/home/ubuntu/Workspace/oh-my-moda/handoff/backup/SA-191/lead-probe-bg.py`（不進 git）。

| 情況 | 結果 |
|---|---|
| 背景 `sleep 4.11; echo done > x` | 工具立即返回；回答 0.1 秒出現，4.3 秒結束，結束碼 0，檔案有產生 |
| `timeout: 1500`，命令含孫行程 | 到期停止，無殘留；下一個請求含 `Background command "long job" was stopped after reaching its background time limit` |
| 背景命令執行中送 SIGTERM | 0.05 秒離開，3 個行程都停止 |
| 只有前景命令時送 SIGTERM | 0.01 秒離開，無殘留 |
| deny 規則 `Bash(touch *)` | 未執行 |
| `--tools Read` | 工具清單沒有 Bash |
| `CLAUDE_CODE_DISABLE_BACKGROUND_TASKS=1` | **不符**，見裁決 9 |

未實測：互動模式、子代理結束時停止、輸出超過 1 GiB、10 分鐘預設時限。
