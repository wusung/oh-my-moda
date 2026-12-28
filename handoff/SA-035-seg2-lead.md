# SA-035 第 2 段：`--agent` 套用到主會話，並補修第 1 段（派工單，待派）

**Task ID:** SA-035（High；第 2 段，共 2 段）
**From:** lead（wD:pT）
**To:** swe-N（派出時取號指派）
**停放（lead 裁決）：** NIM 限流，等名額；順序在 SA-191 第 2、3 段之後
**Worktree／分支：** 派工時從最新 main 新建 `/home/ubuntu/Workspace/oh-my-moda-wt/SA-035-<swe 名稱>`，不沿用第 1 段的分支。

**Background：** 第 1 段（PR #924，`b7d10d8f8`）已合入 `--agents` 的判讀、驗證與錯誤訊息。lead 核對後有 4 點要補修，併在本段一次做完。本段另外讓 `--agent` 與設定鍵 `agent` 真正套用到主會話。

**規格：** `/home/ubuntu/Workspace/oh-my-moda/oh-my-moda/docs/requirements/sa/REQ-035-agent.md` 的 FR-035-05、06、07、09。與下列裁決衝突時以裁決為準。

## A. 補修第 1 段（先做，單獨 commit）

1. **舊格式要能用。** 陣列、含 `name` 的單一物件目前只印棄用警告，`definitions.rs` 回 `Deprecated`，代理沒有登記。OQ-1 裁決 B 是舊格式保留一個 minor，所以要照常登記，再印一次 deprecation，exit 0。解析沿用 `subagent.rs` 既有的 `load_agent_types_from_json`，不另寫一套。`-p`、互動模式與 `agent-prompt` 子命令都適用。`docs/usage.md` 的「不登記代理」改成實際行為。
2. **欄位型別照 Claude Code 2.1.358（lead 實測）：**

   | 欄位 | 規則 | 不符時的訊息 |
   |---|---|---|
   | `memory` | 列舉 `user`、`project`、`local` | `Invalid option: expected one of "user"\|"project"\|"local"` |
   | `mcpServers` | 陣列 | 同現有的型別錯誤格式，expected array |
   | `autoCompactWindow` | 數字，≥ 100000 | `Too small: expected number to be >=100000` |
   | `effort` | 字串或數字 | `Invalid input` |
   | `permissionMode` | 列舉 `acceptEdits`、`auto`、`bypassPermissions`、`default`、`dontAsk`、`plan` | `Invalid option: expected one of …`（依此順序） |
   | `isolation` | 列舉 `worktree`、`remote` | `Invalid option: expected one of "worktree"\|"remote"` |
   | `maxTurns` | 數字，> 0 | `Too small: expected number to be >0` |
   | `model` | 非空字串 | `Model cannot be empty` |
   | `hooks` | 物件 | expected record |

   同一代理有多個錯誤時的順序：tools、disallowedTools、model、effort、permissionMode、mcpServers、hooks、maxTurns、autoCompactWindow、skills、initialPrompt、memory、background、omitClaudeMd、isolation。

   表中的 `\|` 是表格跳脫，實際輸出為 `|`。
3. **`agent-prompt` 子命令遇到無效的 `--agents` 要 exit 1，不送請求**（NFR-035-01）。現在只印警告，代理是內建類型時仍會送出。`sa217_agent_prompt::broken_agents_payload_still_fails` 的斷言改成對應的新訊息，不可刪除該測試。
4. **`docs/usage.md`** 第 1012～1015 行與第 1042～1045 行重複，刪掉一份；`definitions.rs` 的錯誤輸出結尾多一個空行，移除。

## B. 本段功能

FR-035-05、06、07、09。選擇與套用邏輯放 agent crate 新模組（例：`crates/oh-my-moda-agent/src/subagent/session_agent.rs`），`-p` 與互動模式呼叫同一個函式（NFR-035-04）。

## lead 裁決

- **OQ-3（實測）：`--model` 優先於代理的 `model`。** 同時給時用 `--model`，代理的提示與工具限制照常套用。
- **OQ-4：互動模式不套用 `permissionMode`**，與 `-p` 一致。Claude Code 的互動模式尚未實測，PR 說明照實寫「未套用」。
- **OQ-6（實測，`--resume <id>`；`--continue` 未測，照同一規則）：**
  - 原代理仍可用（這次又給了相同的 `--agents`）：自動沿用該代理的提示、工具與模型，不必再給 `--agent`，無警告。會話紀錄要存代理名稱。
  - 原代理不在了：exit 0，stderr 一行警告，工具改回預設；模型與系統提示沿用該會話原本的值。警告原文：
    `This session was running agent '<name>', which is no longer available (no agent by that name in <cwd>). Continuing with the default tools and system prompt — the agent's tool restrictions no longer apply. To restore it, re-create the agent, or resume with an explicit --agent <name>.`
    這句寫著 default system prompt，但 Claude Code 實際送出的系統提示仍是原代理的。照實際行為做，文字照抄。
  - 行內 `--agents` 無效（JSON 壞掉或欄位錯）：不報驗證錯誤，視為沒給，exit 0。
  - `--agents` 指向的檔案無效：exit 1，不送請求。
- **OQ-2：** 代理的 `model` 對不到時 exit 1 並列出可用模型。只在該代理被使用時檢查；`--model` 已覆蓋時不檢查代理的 `model`。

對照腳本與結果來源：`/home/ubuntu/Workspace/oh-my-moda/handoff/backup/SA-035-cc-oq-probe.py`（lead 用，swe 不必執行）。

## 驗收（整合測試，名稱含編號，放 `crates/<crate>/tests/it/` 並依字母序登記）

- AC-035-02、03、09、10～16、20，依 REQ 原文。AC-035-10 的 `-p` 與互動模式都要測。
- B1：陣列與單一物件兩種舊格式，代理出現在 init `agents` 且可用 `--agent` 選用，deprecation 只印一次。
- B2：A 節第 2 點表格每一列各一個無效值，比對訊息原文；另測一個多重錯誤的順序。
- B3：`agent-prompt` 搭配內建代理與無效 `--agents`，exit 1 且假 API 沒收到請求。
- B4（OQ-3）：`--model` 與代理 `model` 並存，請求的 `model` 是 `--model` 的值，系統提示仍含代理提示。
- B5（OQ-6）：上列四種 resume 情況，各檢查 exit code、stderr 與請求內容。

斷言要檢查假 API 收到的請求內容，或 exit code 加 stderr 原文，不可只檢查有輸出。

## 編譯、測試與完工

1. worktree 內先 commit，再執行（Bash timeout 600000 或 run_in_background）：
   - `python3 -I /home/ubuntu/Workspace/oh-my-moda/scripts/py/quick_test.py check <crate>`
   - `python3 -I /home/ubuntu/Workspace/oh-my-moda/scripts/py/quick_test.py test <crate> [--lib] <過濾>`
   最後一行須為 `QUICK PASS`。不在本機跑 cargo，不跑 `cargo test --workspace`。只有連不上 GitHub 時才用本機 cargo。
2. worktree 根目錄 `python3 -I scripts/py/module_lint.py` 為 OK，baseline 不得調高。
3. 更新 `docs/usage.md` 與 `docs/notes/swe/SA-035.md`（都在 worktree 根目錄的 `docs/`）。
4. `git diff --name-only main...HEAD` 不得有 `handoff/`。
5. `python3 -I /home/ubuntu/Workspace/oh-my-moda/scripts/py/task_pr.py open SA-035 --title "SA-035 第 2 段：--agent 套用到主會話" --body-file -`，最後一行須為 `TASKPR OPEN`。PR 說明附「AC 編號 → 測試名」對照表。
6. 在本單 Reply 貼 commit、PR 編號與測試真實輸出。

**不做：** `/agents` 指令、`.claude/agents/` 檔案載入（SA-381）；不改 backlog、REQ、`docs/acceptance/`；不合併 PR、不直接執行 `gh`；不載入 skill（例外：oh-my-moda-workflow、rust-build-hygiene）；不讀取、不印出憑證。

## Reply

**Done：** 本單是第 2 段的規格，已派出，執行單為 /home/ubuntu/Workspace/oh-my-moda/handoff/SA-035-swe-20262556.md（swe-20262556）。進度與審查意見都記在執行單，本單結案（lead，2026-12-29 00:57）。

00:55 查核：swe-20262556 執行中；最新 commit `938637662`，另有未提交的修改（拆檔、審查意見、resume 支援），尚未開 PR。
