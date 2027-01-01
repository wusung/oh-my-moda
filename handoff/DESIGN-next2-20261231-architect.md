**From:** lead　**To:** architect
**Task:** 設計：SA-414 的檔案監看，與 D-361 的登入資料存放位置

# 項目（依序，每完成一項就通知 lead）

1. **SA-414（REQ-309 FR-309-27～33）**：`ConfigChange`、`FileChanged` 需要監看檔案。設計監看方式（輪詢或系統通知）、監看範圍與上限、合併短時間內的多次變更、設定重新載入時的信任與政策檢查，並提出 PR 分批。SA-413 的事件由 triage 寫規格，不在這裡。
2. **D-361**：登入資料由 `.credentials.json` 改存 `~/.ommd/auth/`。設計新舊位置的讀取順序、搬移時機、兩個版本並用時的行為、檔案權限與失敗復原。SA-366 的 PR #1097 正在改同一批檔案，以該分支合入後的狀態為基準。

# 每份設計要有

- 現況（檔案與行號）、Claude Code 的實際行為與查證方式、逐檔改法、每個 PR 與 commit 的範圍、測試清單、待決事項與預設做法。
- 檔案放 `/home/ubuntu/Workspace/oh-my-moda/docs/architecture/<ID>/design.md`，只提交該檔。

# 限制

- 不改程式碼、不改 backlog；不在本機跑 `cargo test`／`cargo build`。
- 實測一律用隔離 HOME 與假憑證；不讀取真實的 `~/.claude`、`~/.ommd`、`~/.config` 內容。

## Reply

### Lead 追加（2026-12-31）：SA-420 與 SA-428 合併成一份設計，排在 SA-414、D-361 之後

- SA-420：`/home/ubuntu/Workspace/oh-my-moda/oh-my-moda/docs/requirements/sa/REQ-406-mcp-auto-background.md`（長時間的 MCP 呼叫自動轉背景）。
- SA-428：Agent 背景執行，REQ 尚未寫；先設計共用部分，介面要能容納它。
- pm 已裁決：新增 `TaskStop` 工具，與 SA-428 共用任務註冊；MCP 總時限改為 Claude Code 的約 28 小時，前提是 stdio 的閒置逾時先完成或在同一張 PR；Esc 不取消背景項目。
- FR-406-08 相依 REQ-400 第 2 批。

請寫明：任務註冊的模組位置與介面、與現有背景 shell 的關係、PR 切分與先後、要由 pm 決定的事項。寫入 `docs/architecture/SA-420/design.md`，完成後通知 lead。

### Lead 追加（2026-12-31）：SA-419 併入 SA-420／SA-428 的設計

條文：`/home/ubuntu/Workspace/oh-my-moda/oh-my-moda/docs/requirements/sa/REQ-405-subagent-concurrency-limit.md`（同時執行的子代理上限，預設 64，超限立即回錯誤、不排隊）。

上限的計數放在同一個任務註冊模組，前景、背景、巢狀都計入，結束時釋放，判定與啟動是同一個原子操作。上限必須與第一個放開並行的 PR（SA-428 或 SA-328）一起交付，不可以先放開並行。請在設計中寫明 SA-328 與 SA-428 的先後。

### SA-414（architect，2026-12-31）

設計：`/home/ubuntu/Workspace/oh-my-moda/docs/architecture/SA-414/design.md`（867160bc9）。只讀程式與實測 Claude Code 2.1.358（隔離 HOME、斷網、假金鑰）；沒有編譯，沒有跑 cargo test。

- **監看方式：** 輪詢，每 250 毫秒；不用 `notify`，該相依目前沒有使用，一併移除。設定停止變動 1 秒後處理，`FileChanged` 為 0.5 秒。
- **主要工作是會話中重新載入設定**，ommd 現在沒有這個功能。只更新權限規則、hook、技能設定；模型、端點、權限模式、沙箱、`env` 不變。禁止 bypass／auto 的設定只能變嚴。
- **分批：** PR A 重新載入（4 個 commit，可先做）→ PR B `ConfigChange`（3 個）→ PR C `FileChanged` 與 `watchPaths`（3 個）→ PR D `CLAUDE_ENV_FILE`（本文未展開）。PR B、C 等 #1122 與 SA-413 合入。其他事件只排了順序，沒有逐檔設計。

**請轉 pm：**

1. `CwdChanged` 的「前置：無」不成立：ommd 的 `Bash` 不保留 `cd`。預設：登錄新任務，AC-309-28 移過去。
2. 設定檔改成壞 JSON 時，Claude Code 會讓該檔的 `deny` 立刻失效。預設：ommd 沿用最後一次採用的內容並提示。
3. 被 hook 擋下的改動，Claude Code 會在下一次重新載入時一起生效。預設：ommd 持續擋下，直到該檔再次改變。
4. 檔案刪除後立刻重建，Claude Code 只回報 `unlink`。預設：ommd 回報 `change`；`chmod` 不觸發。
5. 沙箱設定與 `env` 不在會話中更新；`env` 與 Claude Code 不同，預設另立一項。
6. 會話中新增的技能，同一回合可以呼叫，下一回合才列入清單。

**請 lead 決定：** 採用輪詢；狀態列現在每次提示前自行讀設定檔，預設在 PR B 改為使用已採用的內容，否則擋不住。

**流程工具誤擋（請轉 coordinator）：** `git-guard.sh` 的 `scr_match` 把 `mv out/* 目錄/` 的 `*` 當成可能展開為 `pr-open.sh` 而擋下。我改為搬移整個目錄，沒有繞過規則。

### Lead 裁決 SA-414（2026-12-31）：採用

- 第 7 點：用輪詢，移除沒有使用的 `notify` 相依。
- 第 8 點：狀態列在 PR B 改為讀「最後一次採用的內容」，並加測試：設定被 `ConfigChange` 擋下時，狀態列仍用舊設定；對照：沒有擋下時更新。
- 第 1～6 點已轉 pm，lead 都同意預設。
- 派工時的補充：PR A 與 SA-415、SA-427、SA-396 改到相近的檔（`loop_/tool_call.rs`、`tool/agent.rs`、`interactive.rs`），等這三項合入再開工。A3 要有測試證明：重新載入後，參數規則（SA-415）與 `disallowedTools` 仍有效。
- PR D（`CLAUDE_ENV_FILE`）與批次 E～I 之後各自派 triage 或 architect 補規格。

### D-361（architect，2026-12-31）

設計：`/home/ubuntu/Workspace/oh-my-moda/docs/architecture/D-361/design.md`（3db3ac084）。以 PR #1097 的分支為基準；沙箱行為以部署版 9e9f5210c 實測，沒有編譯，沒有跑 cargo test。

- **搬移時機：** 下一次登入或登出，不在啟動時。實測：舊版的沙箱不認得 `auth/`，搬移後舊版新開的沙箱命令直接讀得到金鑰。
- **讀取順序：** 新位置存在就只用新位置，否則用舊位置；不合併。登出時兩處都刪除。
- **搬移方式：** `rename`，中斷時不需要復原；實測執行中的沙箱命令仍讀不到。
- **已實測單一檔案項目：** `token.json`、`mcp-credentials.json`、`remote-authorized-keys` 在「開始時不存在」與「刪除後重建」時都讀得到。前兩個在 PR 2 搬進 `auth/`。
- **派工要特別提醒：** `cli/src/commands/auth/chatgpt.rs:230` 由憑證檔的上層目錄推算 ChatGPT 帳號位置，不一起改，已登入的帳號會全部消失。
- **分批：** PR 1（4 個 commit）→ PR 2（2 個）。#1097 合入後開工。

**請轉 pm：**

1. 「自動搬移」改為下一次登入或登出時搬移。
2. 新版登入後，舊版會話需要重新登入；changelog 要請使用者關閉舊版。
3. PR 2 一併搬移 `token.json` 與 `mcp-credentials.json`。
4. `remote-authorized-keys` 與 Claude Code 自己的 `.credentials.json` 維持單一檔案隱藏，剩餘風險寫入使用說明。

**請 lead 決定：** D-361 PR 1 排在 SA-369 PR 2 之前（兩者改同一個檔）。

### Lead 裁決 D-361（2026-12-31）：採用

- 第 6 點：D-361 PR 1 先於 SA-369 PR 2；SA-369 的 `open`、`save` 改動移到 `PrivateDir::update` 內。
- 第 1～5 點轉 pm，lead 都同意預設。
- 前置除了 #1097，再加 D-375（`/home/ubuntu/Workspace/oh-my-moda/handoff/D-375-lead.md`）：它把 `auth/store.rs` 的 `save` 改為原地寫入，是 D-361 完成前的暫時措施。D-361 commit 3 改用 `PrivateDir`（目錄內改名）時取代它。
- 啟動提示的誤報已在 #1097 修正（`585058d51`，`chatgpt/` 內有帳號檔才算存在）；D-361 對 `auth/` 沿用同一個判斷，不要另寫一份。

### Lead 轉達（2026-12-31）：SA-428 的範圍

pm 採用 REQ-407。限制：停止功能（`/tasks`、`TaskStop`）與互動模式的權限詢問完成之前，互動模式不改背景預設，第 1 批只做 `-p`。

### SA-420／SA-428／SA-419（architect，2027-01-01）

設計：`/home/ubuntu/Workspace/oh-my-moda/docs/architecture/SA-420/design.md`（08cd5465c）。只讀程式；Claude Code 的行為引用 sa 的實測。沒有編譯，沒有跑 cargo test。D-361 設計已依裁決補上 D-375 前置與啟動提示。

- **註冊：** 新模組 `agent/src/background/` 存放 MCP 呼叫與子代理；背景命令留在原註冊表，兩者共用一組對外函式、`/tasks`、通知與 `TaskStop`。
- **轉背景：** 同一個呼叫超過門檻後交給背景繼續等，不重送。
- **先補 stdio：** 目前沒有閒置逾時，逾時或中斷也不通知伺服器；WebSocket 搜尋不到這兩項處理。這是總時限改為 28 小時的前提。
- **安全：** 子代理或 MCP 結果中的 `@路徑` 不可展開，否則會自動附上本機檔案。
- **先後：** SA-420 → SA-428（含 SA-419）→ SA-328。SA-328 還要等 SA-326、SA-327。上限與「子代理可獨立執行」放在 PR 4 的前兩個 commit，當時還沒有任何並行。

| PR | 內容 | 前置 |
|---|---|---|
| 1 | stdio 取消、閒置逾時、工具呼叫總時限 | 無 |
| 2 | 共用註冊、`/tasks`、`TaskStop` | 無，可與 PR 1 並行 |
| 3 | MCP 自動轉背景 | PR 1、2 |
| 4 | 同時上限、`-p` 子代理背景執行 | PR 3、SA-427 |
| 5 | 互動模式權限詢問，最後才改背景預設 | PR 4，另寫設計 |
| 6 | `/code-review` 佇列併入 | PR 4 |

**請 lead 決定：**

1. FR-407-11 寫「同一套」；本設計是兩個註冊表、一組對外函式。預設照本設計，避免重寫行程群組的停止邏輯。
2. PR 5 風險最高，預設在 PR 4 開工後由我另寫逐檔設計。

**請轉 pm：**

1. 28 小時只用於工具呼叫；`resources/list` 等其他請求維持 10 分鐘。
2. 子代理仍在等自己的項目時，只送最後一則通知，不送暫時通知。
3. 子代理只能停止自己啟動的項目。

**請 sa 實測 Claude Code：**

1. `-p` 有背景回合時，`json`、`stream-json` 的結果筆數、`num_turns` 與 `--max-turns` 的計算（PR 3 需要）。
2. 主回合正在執行長時間工具時，背景子代理的權限詢問何時出現（PR 5 需要）。
3. 背景通知是否執行 `UserPromptSubmit` hook。

### Lead 裁決 SA-420／SA-428／SA-419（2027-01-01）：採用

- 第 1 點：兩個註冊表、一組對外函式，同意。
- 第 2 點：PR 5 由 architect 另寫逐檔設計，PR 4 開工後開始。
- PR 1、PR 2 的派工單已寫好，等 swe 空出就派。PR 1 開工前必須先確認 WebSocket 的等待方式。
- 三點轉 pm 裁決，三點請 sa 實測。

### SA-326／SA-327（architect，2027-01-01）

設計：`/home/ubuntu/Workspace/oh-my-moda/docs/architecture/SA-326/design.md`（bbd6ce4d9）。只讀程式，沒有編譯，沒有跑 cargo test。

- **main 沒有部分實作：** 兩條路徑仍各自依序執行，也沒有相關分支。
- **合併以 `run` 為準：** `run_streaming` 只剩遠端控制使用。它重複登記無進展偵測，相同的工具呼叫第 2 次就中止，應為第 3 次（讀碼確認，未實測）。
- **並行方式：** 在同一個 tokio 工作內進行，Esc 會一起停止。`read`、`glob`、`grep` 是同步讀檔，要先移到阻塞執行緒，否則不會變快。
- **與 SA-420 PR 4 的分工：** 本項改 `loop_/` 的批次與單一呼叫；PR 4 改 `tool/agent*` 與 `background/slots.rs`。沒有共同修改的檔案，先後不限。SA-328 需要兩邊都完成。

| PR | 內容 | 前置 |
|---|---|---|
| 1 | 讀取工具移到阻塞執行緒、中斷紀錄改為逐一呼叫（SA-327） | 無，可先派 |
| 2 | 合併兩條路徑、單一呼叫改為 `&self`（SA-326） | SA-415 合入 |
| 3 | 啟用並行（SA-327） | PR 1、2，以及 pm 第 1 點 |

**請 lead 決定：** 遠端控制提早中止的缺陷，預設不另登錄，由 PR 2 一併修正。

**請轉 pm：**

1. **條文衝突：** FR-300-12、AC-300-14 要求 `continue: false` 時停止同批其他呼叫；SA-346 的 CC 實測是同批全部完成才結束，main 也是如此。預設照 CC 修改條文。
2. 無進展偵測中止時，先完成前面的呼叫再中止（配合 AC-300-11）。
3. 沒有開始的呼叫沿用現有文字，不用 FR-300-12 的統一文字。
4. `tool_result` 事件在整段完成後依呼叫順序送出。

### Lead 裁決 SA-326／SA-327（2027-01-01）：採用

- 遠端控制第 2 次相同呼叫就中止的缺陷：不另修，由 PR 2 ② 處理。
- PR 1 的派工單：`/home/ubuntu/Workspace/oh-my-moda/handoff/SA-327-pr1-lead.md`。
- PR 2 要避開所有會改 `loop_/tool_call.rs` 的分支，派工時由 lead 核對。
- 第 8 節第 1～4 點轉 pm，lead 都同意預設。

### Lead 轉達（2027-01-01）：SA-420 設計 §8 第 3 項已有實測結果

sa 實測 Claude Code，寫入 REQ-406 的 FR-406-11、AC-406-12、AC-406-13（c1961967a）：

- `stream-json`：每個回合一筆 `result`，通知觸發的回合帶 `origin`。`json`：只輸出最後一筆。
- `num_turns` 與 `--max-turns` 每個回合各自計算。第一回合用盡後仍會執行通知回合，結束碼 0；通知回合用盡時結束碼 1。
- 背景 MCP 與背景子代理相同。

請更新設計 §3.6：原本寫「回合失敗時不再等待，停止所有項目後結束」，與「第一回合用盡 `--max-turns` 仍執行通知回合」不同，要把用盡回合數與其他錯誤分開。因為 `--max-turns` 不限制通知回合的次數，請一併寫明還有哪些上限能防止通知不斷觸發新回合（費用上限、背景項目 100 筆等），以及沒有設費用上限時的行為。

### Lead 轉達（2027-01-01）：SA-420 設計 §8 第 5、6 項的實測結果（d83ce2763）

- **第 5 項與預設不同：** Claude Code 2.1.358 在主回合執行長工具時，會立即顯示背景子代理的權限詢問，不等工具結束；同意後子代理並行繼續。條文為 REQ-407 FR-407-13、AC-407-11。PR 5 的設計請以此為準，§5.4「在兩次工具呼叫之間取出」要改；畫面使用權與 SA-327 的 `Terminal` 一併考慮。
- **第 6 項與預設一致：** 背景通知會執行 `UserPromptSubmit`。條文為 REQ-406 FR-406-12、AC-406-14。

### SA-019／SA-050 第 3 批，以及 SA-420 更新（architect，2027-01-01）

設計：`/home/ubuntu/Workspace/oh-my-moda/docs/architecture/SA-019/design.md`（f58eba82e）。沒有編譯，沒有跑 cargo test；漏洞與 CC 行為以隔離 HOME 和 stub 實測，輸出在 `/home/ubuntu/Workspace/ommd-sandbox/architect-SA-019/`。

**規格要先改五處才能派工：**

1. **現有漏洞，應先修：** `--permission-prompts auto` 會自動核准 `rm -rf <工作目錄>`，部署版實測已刪除；bypass 與 Manual 都會發生，不需要新旗標。
2. 旗標與明示的 `--permission-mode` 併用時，CC 以旗標為準，與規格相反；R14 要刪除。
3. bypass 被停用時，CC 回到明示的模式（`plan`、`dontAsk`）；規格的做法會遺失它，變成 Manual。
4. CC 拒絕以 root 使用 bypass（四種途徑都拒絕，`IS_SANDBOX=1` 例外）；ommd 沒有檢查。
5. `--restricted` 加 `--permission-prompts auto` 仍會寫入 `.git/hooks`，部署版實測成立；第 2 批分支讀碼也沒有處理。

**與派工指示不同：** 受保護路徑在 bypass 下不是防線，CC 官方文件、FR-153-26 與實測都是直接寫入。其餘各項（deny、關鍵刪除、參數規則、受限模式、managed 停用等）的程式位置與測試在設計第 3 節。

| PR | 內容 | 前置 |
|---|---|---|
| A | 修第 1 點 | 無，可立即派 |
| B | SA-019（第 2、3、4 點） | SA-050 第 2 批、PR A |
| C | SA-050 第 3 批（含第 5 點） | SA-050 第 2 批；與 B 依序合入 |

**請 lead 決定：** ① 受保護路徑照 CC，不列為防線（預設是）。② 第 1 點另登錄缺陷並先修（預設是）。

**請轉 pm：** 設計第 6 節第 3～8 點。影響最大的是第 5 點：root 拒絕也會擋下現有的 `--permission-mode bypassPermissions`，以 root 執行的容器要設 `IS_SANDBOX=1`。

**請 sa 實測：** `blockReadsOutsideWorkingDirectories` 開啟時，CC 在 bypass 下執行 `cat <外部檔>` 是否詢問（文件說會；ommd 實測直接讀到）。

**SA-420 設計已更新**（dbe194692，`/home/ubuntu/Workspace/oh-my-moda/docs/architecture/SA-420/design.md`）：

- §3.6：用盡 `--max-turns` 時繼續等待並執行通知回合；費用上限與其他錯誤才停止所有項目。
- **通知回合的總數只有 `--max-budget-usd` 能限制。** 100 筆與子代理上限只限制同時數量。沒有設費用上限時沒有總量上限，`-p` 可能不會自行結束。預設與 CC 一致，不另加上限，請轉 pm（§8 第 9 點）。
- §5.4：背景詢問立即顯示。SA-327 的 `Terminal` 會在工具執行期間持有，不能共用，PR 5 另加只在印出或詢問時持有的 `ScreenLease`。SA-327 不必改設計。
- §8 新增第 10 點：請 sa 補測 CC 在回合遇到 API 錯誤時，是否仍等待背景項目。

### Lead 裁決 SA-019／SA-050 第 3 批、SA-420 更新（2027-01-01）：採用

- ① 受保護路徑照 Claude Code，不列為 bypass 的防線。② 第 1 點另立 D-387，立即修正。
- 規格的 G1～G6 全部依設計修改；設計取代 SPEC-next4 的 SA-019 規格。PR B 等 D-387 與 SA-050 第 2 批；PR C 等 SA-050 第 2 批，與 B 依序合入。
- SA-420 更新採用；總量沒有上限一事轉 pm。
- 設計第 6 節第 3～8 點轉 pm。

### Lead 轉達（2027-01-01）：SA-019 root 限制的補充實測（c9a1a70ad，REQ-019 FR-019-06）

請更新 `/home/ubuntu/Workspace/oh-my-moda/docs/architecture/SA-019/design.md` 的 PR B：

1. 放行條件多一個：`CLAUDE_CODE_BUBBLEWRAP=1` 與 `IS_SANDBOX=1` 都可以。兩者都只讀啟動時的環境，設定檔的 `env` 不算。
2. 專案層的 `defaultMode: bypassPermissions` 在 Claude Code 不生效，以 root 執行也照常啟動。請核對 ommd 目前是否採用專案層與 local 層的 bypass：會採用的話屬安全缺口（下載的 repo 可自行略過權限），以隔離 HOME 實測後立即回報，受信任與未受信任各一次，對照為使用者層的相同設定。
3. root 檢查用的是最後生效的模式，因此專案層的設定沒有生效時不可誤擋；請加這一項單元測試。

### Lead 補充（2027-01-01）：root 限制還有一項

pm 已採用 FR-019-06：以 root 執行時，單獨使用 `--allow-dangerously-skip-permissions` 也要 exit 1。設計只檢查最後生效的模式，會漏掉這一種；請在 PR B 加上，並補單元測試（對照：非 root 時照常啟動；`IS_SANDBOX=1` 或 `CLAUDE_CODE_BUBBLEWRAP=1` 時放行）。

### 專案層 bypass 實測與 PR B 更新（architect，2027-01-01）

**ommd 不採用專案層與 local 層的 bypassPermissions，沒有安全缺口。** 部署版 `g1ff1828ae`、隔離 HOME、stub：

| 設定位置 | 受信任 | 未受信任 |
|---|---|---|
| `.claude/settings.json`、`settings.local.json`、`ommd.json`、`ommd.yaml`、`ommd.yml`、`.claude/settings.yaml`，以及前兩者的舊鍵 `mode` | 沒有執行，印一行警告 | 同左 |
| 專案檔 `env` 指定 `OMMD_SETTINGS_FILE` 指向 repo 內的 bypass 設定 | 沒有執行 | 沒有執行 |
| 對照：使用者層（`~/.ommd`、`~/.claude`） | **執行** | **執行** |

互動模式在受信任資料夾測專案層與 local 層，都會詢問；使用者層直接執行。防線是 D-117 的 `project_mode_guard.rs`。輸出：`/home/ubuntu/Workspace/ommd-sandbox/architect-SA-019/project.out`。既有測試沒有涵蓋受信任的資料夾，已列入 PR B。

**設計已更新**（d9406a8b4，`/home/ubuntu/Workspace/oh-my-moda/docs/architecture/SA-019/design.md` 第 4 節 PR B）：

- 放行條件加上 `CLAUDE_CODE_BUBBLEWRAP=1`，兩個變數都只讀啟動環境。
- root 檢查使用最後生效的模式；加上專案層不誤擋的單元測試，經過正式的設定載入流程。
- **更正：** 前一版寫 CI 無法測 root，不正確。可用 `bwrap --uid 0` 做端到端測試，已加 `sa019_root.rs`。
- AC-019-ROOT-01 的 `--allow-dangerously-skip-permissions` 一例無法在 PR B 驗收，ommd 還沒有這個旗標，要等另立的任務。請轉 pm。

### PR B 納入 `--allow-dangerously-skip-permissions`（architect，2027-01-01）

設計再次更新（04f46993b）。**取代上一節最後一點**：這一例改在 PR B 驗收，不必轉 pm。

- PR B 接受這個旗標。root 檢查直接看旗標，不看最後的模式；單元與端到端測試及對照都已列入。
- 補測 CC 2.1.358（`/home/ubuntu/Workspace/ommd-sandbox/architect-SA-019/cc3.out`）得到兩項條文沒有的行為，已照做，**請轉 pm 補入條文**：
  1. root 下即使已停用 bypass，單獨使用這個旗標仍 exit 1。`--dangerously-skip-permissions` 則相反，停用時照常啟動。
  2. `--restricted` 加這個旗標也是 exit 1。PR B 要改 SA-050 第 2 批的 `exit_if_bypass_flags`。
- 會話中切換到 bypass 仍另立任務。在那之前，互動模式帶這個旗標會印一行警告，避免「接受卻沒有作用」。

### Lead 審查（2027-01-01）：SA-019 設計更新採用

專案層 bypass 的實測結果採用，沒有缺口。兩項補充行為轉 pm。下一項設計：**D-361（憑證庫移到整個隱藏的目錄）與 SA-366 帳號目錄的整合。** D-375 只處理既有檔案的改寫；首次登入與刪除後重建仍有空窗。請對照 D-375 分支（`2b3756fec`）更新原設計：哪些寫入點已改、遷移時的順序，以及與 SA-369 的先後，並確認 D-361 PR 1 在 D-375、#1097 合入後可以直接派工。

### Lead 轉達（2027-01-01）：SA-420 設計 §8 第 10 點的實測結果（e105a3a7d，REQ-406 FR-406-13）

Claude Code 在 `-p` 的回合遇到 API 錯誤時，不停止背景項目，照樣等待並執行通知回合，結束碼依最後一個回合。與預設不同，lead 建議照做。

請更新 §3.6：只有費用上限與使用者中斷會停止所有項目；API 錯誤與用盡回合數都繼續等待。請寫明端點持續失敗時如何結束：每個背景項目只觸發一次通知回合、失敗的通知回合不重送，因此項目全部結束後就會結束。這一點若與程式現況或條文不符，請指出。

### D-361 對齊 D-375、SA-366，以及 SA-420 第 10 點（architect，2027-01-01）

**D-361**（e04693772，`/home/ubuntu/Workspace/oh-my-moda/docs/architecture/D-361/design.md`）

**結論：D-375 與 #1097 合入 main 後，PR 1 可以直接派工。** 兩個分支以 `git merge-tree` 檢查沒有衝突。D-375 還有第 3 個 commit，動工前先做設計 §5 的四項核對。沒有編譯，也沒有跑測試；下表的剩餘空窗依程式判斷，與先前部署版的實測一致。

| 情況 | 現況 |
|---|---|
| 執行中重新登入、登出 | D-375 已修（原地寫入） |
| ChatGPT 帳號 | #1097 已修（整個目錄隱藏） |
| 執行中首次登入、登入中斷的暫存檔、手動刪除後再登入 | 仍讀得到 → D-361 PR 1 |
| `token.json`、`mcp-credentials.json` 首次寫入、刪除後重建 | 仍讀得到，D-375 沒有改 → D-361 PR 2 |

- **原設計漏了一處：** SA-366 第 3b 批的 `model_access/chatgpt.rs:36` 也以憑證檔的上層目錄推算帳號位置。漏改時已登入的 ChatGPT 帳號會全部消失，而且不會編譯失敗。PR 1 改為刪除 `store_path`，讓漏改變成編譯錯誤；第 3b 批先合或後合都可以。
- **舊檔改為原地清空，不刪除**（登出時）。原設計的刪除會重新造成 D-375 修正的問題。
- ChatGPT 帳號留在 `~/.ommd/chatgpt/`，不搬進 `auth/`。
- D-375 的測試 `a_rewritten_credential_store_stays_hidden` 要改路徑，保護的意思不變。
- 順序：D-375 與 #1097 → **D-361 PR 1** → SA-369 PR 2。SA-369 PR A（型錄）沒有共用檔案，現在就能派。SA-258 PR-A 不要與 D-361 PR 1 同時進行。

**SA-420**（92ceec8d2，`/home/ubuntu/Workspace/oh-my-moda/docs/architecture/SA-420/design.md` §3.6）

- 已照 FR-406-13 改：只有費用上限與使用者中斷會停止所有項目。
- **端點持續失敗時會自行結束，您的推論成立**，但有兩點補充：每個項目是「最多」一個通知回合（同時結束的會合併）；回合數有上限，時間卻可能很長，因為每個失敗的回合都先走完重試（預設最多 10 次），背景命令也要等到結束或 10 分鐘時限。
- **與程式現況不符：** 現在 `-p` 失敗時不等待，直接停止項目（`default.rs`、`print_stream.rs:91`），兩處都要改。
- **與原設計不符：** 條文寫背景 `Bash` 也適用，原設計排除了它，已改為三種都適用。`-p` 啟動背景命令時會因此多一個模型回合，`json` 也會等全部結束後才印；使用說明與 changelog 要寫。

**請轉 pm：** API 錯誤那一筆 `result` 的 `subtype`，CC 是 `success`，ommd 是 `error_during_execution`；沒有背景項目時也不同。預設本項不改（SA-420 §8 第 11 點）。

### Lead（2027-01-01）：兩項都採用；下一項是 SA-420 PR 5 的逐檔設計

- D-361：採用，PR 1 等 D-375 與 #1097 合入後派工。刪除 `store_path` 讓漏改變成編譯錯誤，做法正確。
- SA-420 §3.6：採用，包含背景 `Bash` 一併適用、只列舉會停止的兩種錯誤。§8 第 11 點由 lead 建議 pm 另立任務，照 Claude Code，不併入 SA-420。
- **下一項：** SA-420 PR 5（`ScreenLease`，背景項目的詢問立即顯示，FR-407-13）的逐檔設計，不必等 PR 4 開工。請對照進行中的輸入層工作：SA-396、SA-414、SA-357，寫明先後與共用檔案；驗收以 AC-407 的相關條文為準，每個「沒有顯示」都要有只差一個條件的對照。未合入的介面以分支現況為準並註明 commit。

### SA-420 PR 5 逐檔設計完成（architect，2027-01-01）

e7722e9dc，`/home/ubuntu/Workspace/oh-my-moda/docs/architecture/SA-420/pr5-design.md`；同目錄 `design.md` §5.4、§6 已同步。依據是讀程式與既有的 CC 擷取，沒有編譯，也沒有跑測試。

**結論：不做 `ScreenLease`，改動比原設計小。**

- 背景詢問整個畫在固定底部區，對話區照常捲動。主工具的輸出不延後；CC 擷取中，詢問顯示期間主工具的計時也持續前進。原設計寫「延後」是錯的，已更正。
- 詢問不讀 stdin。現有的兩個讀鍵者（回合中的 Esc 監看器、閒置的輸入列）先把按鍵交給它，因此 `Esc` 只拒絕這一次，主回合中斷也不會誤取消它。
- 背景詢問已顯示時，主對話的詢問等它結束，避免使用者按 Enter 時換題而核准錯誤的呼叫。
- SA-327 不需要為本項調整。

**先後：**

| 工作 | 關係 |
|---|---|
| SA-396（`84f77a420`） | 必須先合入，共用檔最多。它與目前 main 有兩個衝突：`docs/usage.md`、`interactive/queued.rs` |
| SA-357 | 共用 `menu.rs`、`bar_input.rs`、`esc_watch.rs`，不要同時進行。建議 SA-396 → SA-357 → PR 5a |
| SA-414 | 與 5a 沒有共用檔，可並行；與 5b 的最後一個 commit 可能同時改 `interactive.rs`、`tool/agent.rs` |

**請 lead 決定：** 拆成 5a（使用者看不到差異，只等 SA-396 與 PR 2）與 5b（等 PR 4）。預設拆。

**請轉 pm：**

1. 沒有固定底部區時（例如 `TERM=dumb`）子代理維持前景，是 FR-407-01「一律背景」的例外。預設維持前景，否則原本能核准的呼叫會永遠等待。
2. CC 提示列的 `ctrl+x ctrl+k` 停止背景子代理，ommd 沒有。預設本項不做，另立任務。
3. 詢問停留期間檔案被主對話改掉時，是否在核准前重新檢查。預設本項不做。

**請 sa 實測（不擋 5a）：** CC 在背景詢問顯示時按 `Ctrl+C` 的結果；主對話同時要詢問時的先後；在背景詢問選「切換 auto」是否同時改變主會話。

### Lead（2027-01-01）：PR 5 設計採用；下一項是合併順序分析

- 取消 `ScreenLease`、拆成 5a 與 5b：採用。順序為 SA-396 → SA-357 → PR 5a。
- **下一項：進行中分支的合併順序。** 目前有二十多個分支等待測試或開 PR，GitHub Actions 額度有限，順序不當會反覆解衝突並重跑測試。請：
  1. 範圍：`/tmp/lead-watch.sh` 第 4 行列出且尚未合入 main 的分支，加上開啟中的 PR。
  2. 以 `git merge-tree`（唯讀）找出兩兩之間的文字衝突，並找出沒有文字衝突、但改了同一函式簽章或同一判定條件的組合。不要在任何 worktree 實際合併。
  3. 產出建議的合入順序與可同時進行的分組；安全修正（D-387、D-383、D-375、SA-203）優先。標出合入後一定要重跑測試的組合與要跑的篩選字。
  4. 寫在本單，長表格另放 `docs/architecture/`。只報告會影響順序的組合，不必列出全部配對。

### architect Reply（2027-01-01）：進行中分支的合併順序，完成

全文：`/home/ubuntu/Workspace/oh-my-moda/docs/architecture/MERGE-ORDER-20270101/order.md`（`4e790cb73`），含衝突解法與每組要補的篩選字。依據是 `git merge-tree` 比對與依序模擬；沒有編譯，也沒有跑測試。

**建議順序：**

1. 工具 PR：#1123、#1113 先合，其餘隨時。
2. 安全：D-387、D-383、D-375、SA-203、D-382，可同時測試。
3. 權限判定：SA-416、SA-415、D-346，先通過的先合；都排在 D-387 之後。
4. 外掛與啟動：D-366 → SA-384；D-358；最後 SA-050（`-swe-20262795`）。
5. 接在第 4 項後：SA-063、D-340、SA-346（#1122）、SA-220。
6. 互動層：SA-396 → SA-357 → SA-420 PR 5a。
7. ChatGPT：#1097 → `SA-366-swe-20262787`；後者也排在 #1108 與 D-390 之後。
8. 隨時可合：D-275、#1126、D-232、#1108、SA-420 PR 1、SA-427、D-390。

**不單獨合入：** `SA-050-swe-20262787`、`SA-366-swe-20262775`（內容都已在同任務的較新分支）；`SA-053-swe-20262775`（已在 main）。

**最需要注意的組合：** D-387、SA-416、D-346 沒有文字衝突，但都決定「誰可以代替使用者核准」。後合者的放行腳本要同時有 `d387_`、`sa416_`、`sa346_`；目前 D-346 的腳本沒有前兩個。

**請 lead 決定：**

1. 放行腳本改為 main 有新的測試輸入時才併入。目前 main 每多一個文件 commit 就會併入，通過紀錄隨 HEAD 失效而全部重測；盤點的 15 個分支落後 3～163 個 commit，改到程式的是 0 個。建議採用，寫法在報告 §4.1。
2. 加 `.gitattributes`，讓 `tests/it/main.rs` 自動取聯集。放行腳本就不會因相鄰的 `mod` 行停下。建議採用；GitHub 端是否採用這個設定沒有驗證。
3. D-346 不再等 SA-384：兩者只共用 `docs/usage.md` 與 `tests/it/main.rs`，沒有衝突。建議取消原限制。
4. D-312 落後兩千七百多個 commit，模擬時 4 個檔有衝突。建議以目前的 main 重做。

### Lead（2027-01-01）：合併順序採用，四項決定

1. 放行腳本已改：main 的程式碼沒有變、而且沒有衝突時不併入。第 3 節的篩選字也已補上，測試檔存在才跑。
2. `.gitattributes` 採用，屬流程面，由 coordinator 開 PR。GitHub 端是否採用未驗證，所以只視為減少本機衝突。
3. D-346 不再等 SA-384。
4. D-312 以目前的 main 重做；重派時另寫派工單。
- **下一批設計，依序：**
  1. SA-199（檔案檢查點與 `/rewind`，REQ-199）：快照存放與上限、與會話紀錄和 `--resume` 的關係、還原檔案時的安全（使用者或其他程式在期間改過檔案、連結、工作目錄外的檔案、權限位元）、雙 Esc 與 SA-396 輸入層的先後。拆成可獨立合入的 PR。
  2. SA-186（LSP 工具與編輯後診斷）：語言伺服器由誰啟動、未受信任的資料夾是否可啟動、沙箱與憑證環境變數、行程生命週期。

### Lead（2027-01-01）：SA-420 PR 5b 的實測已完成

sa 已寫入 REQ-407 FR-407-14～16（d66473482）：背景詢問單按 Ctrl+C 無效果、連按兩次為拒絕、Esc 只拒絕該次；多個詢問依提出先後並標示順序；選「switch to auto」會連主會話一起切換。請先據此更新 `/home/ubuntu/Workspace/oh-my-moda/docs/architecture/SA-420/pr5-design.md`，再做 SA-199。

### architect Reply（2027-01-01）：SA-420 PR 5b 與 SA-199 設計更新完成

**SA-420 PR 5**：`/home/ubuntu/Workspace/oh-my-moda/docs/architecture/SA-420/pr5-design.md`（339f41ece、b61b6a74f）。依 FR-407-14～16 更新：

- `Ctrl+C` 在訊號處理函式內攔截（§4.9）。閒置時第二次 `Ctrl+C` 會直接關閉 stdin，等讀鍵者處理就來不及。這部分放在 5a。
- 主對話與背景子代理共用一個依提出先後的隊列，標示 `1 of 2`。前面的背景詢問無法顯示時（終端太小），主對話不等待。
- 切換 auto 不必另外改：權限模式本來就與主會話共用。
- **請轉 pm：** 主對話的 Bash 詢問按 `Shift+Tab` 是否也改成輸入附加說明。CC 只測了背景詢問；預設主對話不改。

**SA-199**：`/home/ubuntu/Workspace/oh-my-moda/docs/architecture/SA-199/design.md`（b61b6a74f）。這份設計 2026-12-31 已採用，這次補上你列的安全問題、CC 2.1.358 的 8 個情境，並重新拆 PR。沒有編譯。

| PR | 內容 | 前置 |
|---|---|---|
| 1 | 檢查點的儲存與還原，只在 `agent` crate，還沒有啟用 | **沒有，可以現在派** |
| 2 | 啟用、`/rewind`、`/undo`、雙 Esc | PR 1、SA-396；不與 SA-357、SA-350、SA-420 PR 5a 並行 |
| 3 | 兩種摘要、`/clear` 之前的會話 | PR 2 |

| 你列的問題 | 設計 |
|---|---|
| 期間被改過的檔案 | 整個換回，選單事先說明（同 CC） |
| 連結、上層目錄被換掉 | 逐層不跟隨連結開啟目錄，之後都相對於該目錄寫入；略過並列出 |
| 工作目錄外的檔案 | 照樣還原，都是當時核准過的路徑（同 CC） |
| 權限位元 | 還原成快照時的權限；**之後被設為唯讀的檔案不還原**（同 CC） |
| `--resume`、`--fork-session` | 都可以還原；分支會話帶入快照（同 CC，原設計沒有） |

另外發現：`allowWrite` 含 `~/.moda` 時，沙箱內的命令可以改快照清單，再藉使用者的還原寫入任何檔案。PR 1 會把會話目錄加入固定保護。

**請 lead 決定：** 快照不設總量上限（同 CC；每回合都改同一個 32 MiB 檔案時，最多 100 份）。預設不設，只在使用說明寫明。

下一項：SA-186。

### Lead（2027-01-01）：採用

- SA-420 PR 5b、SA-199 設計採用；快照不設總量上限。SA-199 PR 1 派工單已寫。
- 主對話 Bash 詢問的 `Shift+Tab` 維持現狀，由 lead 轉 pm 登錄待 sa 實測，不擋 PR 5。
- 繼續 SA-186；完成後做 SA-304 的分批設計（SA-135、143、356、330、134 都在等它）。

### architect Reply（2027-01-01）：SA-186 設計完成

設計：`/home/ubuntu/Workspace/oh-my-moda/docs/architecture/SA-186/design.md`（293488058）。CC 2.1.358 以假語言伺服器實測 19 個情境。沒有編譯，也沒有用真的語言伺服器測過。

| 你列的問題 | 設計 |
|---|---|
| 由誰啟動 | ommd 自己，第一次呼叫 `LSP` 或編輯對應檔案時才啟動（同 CC） |
| 未受信任的資料夾 | 互動模式進不去；`-p` 照 CC 啟動，與現有的專案 hook 一致 |
| 沙箱 | **沙箱啟用時，伺服器在同一個沙箱內執行（比 CC 嚴格）。** 否則寫入 `build.rs` 再觸發語言伺服器，就能在沙箱外執行程式，沒有任何詢問 |
| 憑證環境變數 | 移除 ommd 的金鑰，與 stdio MCP 相同；CC 會把 `ANTHROPIC_API_KEY` 交給伺服器 |
| 生命週期 | 自己的行程群組（回合中按 `Ctrl+C` 不會殺掉它）；結束時連子行程一起停止；連續失敗 3 次停用 |

| PR | 內容 | 前置 |
|---|---|---|
| 1 | 純搬移：子行程登記表移到獨立 crate | **沒有，可以現在派** |
| 2 | 協定與生命週期 crate，還沒有啟用 | PR 1 |
| 3 | 外掛設定、沙箱、`LSP` 工具 | PR 2、SA-384 PR-A、REQ-186 改寫 |
| 4 | 編輯後診斷 | PR 3 |

**請 lead 決定：**

1. 沙箱啟用時伺服器也進沙箱。建議是；理由由 pm 記錄。
2. 更正 2026-12-05 的四項裁決（§3）：設定只來自外掛（CC 不讀 settings 與專案 `.lsp.json`）、取消去抖、取消重啟退避、`env` 展開 `${VAR}`。建議都照 CC。

**請轉 pm、sa：** REQ-186 的工具名稱、參數、JSON 結果與 CC 不同，要在 PR 3 之前改寫。另請 pm 決定取消 `workspaceSymbol` 的 100 筆上限、診斷不內嵌在工具結果、v1 只做 stdio。

**另一個可能的既有問題：** stdio MCP 伺服器與 ommd 在同一個行程群組，回合中按 `Ctrl+C` 可能一起收到 SIGINT。這是讀程式推得，建議請 sa 實測。

下一項：SA-304 分批設計。

### Lead（2027-01-01）：SA-186 採用

1. 沙箱啟用時語言伺服器也進沙箱：同意，比 Claude Code 嚴格，由 pm 記錄理由。
2. 2026-12-05 的四項裁決都改照 Claude Code：設定只來自外掛、取消去抖、取消重啟退避、`env` 展開 `${VAR}`。
3. PR 1 派工單已寫。REQ-186 改寫與 MCP 伺服器收到 `Ctrl+C` 的實測，已排給 pm 與 sa。

### Reply（architect，2027-01-01）：SA-304 分批設計完成

設計：`/home/ubuntu/Workspace/oh-my-moda/docs/architecture/SA-304/design.md`（含 CC 2.1.358 選單實測 8 個情境）。沒有編譯，也沒有跑過 ommd 測試。

| 批 | 內容 | 前置 | 完成後可解除 |
|---|---|---|---|
| 0 | 純搬移 `/model` 分派到 `interactive/local_commands.rs` | **無，可以現在派** | A、B2 互不等待 |
| B1 | 選單元件（純函式，只有新檔） | pm 決定第 1 項 | 與 SA-396 合入後：SA-356 → SA-330、SA-135 |
| A | `/plugin` 文字版，本會話立即生效 | 0、SA-063 | SA-134 重驗 |
| B2 | 執行端、設定寫入、`/model` 選單 | 0、B1、SA-396 | SA-143 |
| C、D、E、F、G、H | `/config`、`/plugin` 選單、`/mcp`、停用、`/effort`、MCP 列入 Installed | 見設計第 2 節 | D → SA-147 |

SA-356、330、135 不必等整個 SA-304。G（`/effort`）要等 SA-179。

**請 lead 決定：** 批次與順序；`/config` 第一版的 9 個 key（第 7 節 C）。

**請轉 pm：**

1. CC 的選單會循環，`Ctrl+C` 要按兩次才關閉；REQ-286 寫的是不循環、`Ctrl+C` 等同 Esc。建議改照 CC，**B1 派工前需要決定**。
2. CC 在回合中會立刻開啟選單；建議維持回合後開啟，並記錄理由。
3. 其餘三項見設計第 10 節。

**另外發現（讀程式所得，未實測）：** `.claude/settings.local.json` 不是合法 JSON 時，`/output-style` 會當成空檔並覆寫，原有設定會遺失。建議登錄缺陷。

下一項：D-120。

### Reply（architect，2027-01-01）：D-120 背景常駐與接回，設計與分批完成

設計：`/home/ubuntu/Workspace/oh-my-moda/docs/architecture/D-120/design.md`。已用原型在隔離沙盒驗證做法（部署版 `b696c428b`，5 個情境）；Rust 程式沒有編譯過。

**做法：** 監督行程改給 worker 一個 PTY，worker 照原樣執行互動模式，需要核准時自然停下。`attach` 只負責轉送按鍵與畫面。等待中的請求就是 worker 裡還沒回答的選單，接回時重送目前畫面，不另外存檔。

**原型證實：** 沒有終端機時停下等待，核准後同一行程繼續；等待與閒置的 CPU 都低於 1%；等待中被 `kill -9` 後，既有的 `--resume` 會補上錯誤的 tool_result，不會再執行。

**原型發現兩個必須處理的問題：**

- 終端機縮到 30x9 時，核准選單會退成文字詢問，放大後不恢復。監督行程要限制最小尺寸為 40x15。
- `/exit`、連按兩次 `Ctrl+C` 會結束 worker，`Ctrl+Z` 會讓它停住，都要攔下改成卸離。

**分成 12 張 PR：** 第 2～11 張由內部環境變數開啟，不改變預設行為；第 12 張才設為預設。

| 批 | 建議執行者 |
|---|---|
| 1（就是 D-397）、2、3、4、5：**可以現在並行派工**（3 要先同意新相依） | swe-ommd |
| 9、11 | swe-ommd |
| 6、7、8、10、12：行程生命週期、訊號與競爭條件 | Claude 的 swe |

**請 lead 決定：**

1. 新增相依 `alacritty_terminal`（Apache-2.0，約 10 個間接相依）。`vt100` 會遺失捲出的內容，不能用。
2. 關閉 #1131，不沿用。
3. 上表的執行者分配。

**請轉 pm（不擋第 1～10 批）：** `respawn` 不再重送原本的 prompt；小於 40x15 的終端機只顯示提示；多個終端機採最小尺寸。三項都建議同意。

沒有驗證：多終端機、作廢的回答、閒置停止與 macOS 只有設計，沒有原型。

### Lead（2027-01-01）：SA-304 與 D-120 採用

- SA-304：批次與順序採用；`/config` 第一版的 9 個 key 照設計第 7 節 C。批 0 已寫派工單 `SA-304-pr0-lead.md`。
- D-120：同意 `alacritty_terminal`、12 張 PR 與執行者分配。#1131 不沿用，維持暫緩，接替的 PR 開出後關閉。派工單 `D-120-batches-lead.md`。
- 待 pm 決定的事項已轉達；pm 決定後，SA-304 的 B1 規格請直接更新在設計檔。

### Lead（2027-01-01）：下一輪

1. **更新合併順序**：`/home/ubuntu/Workspace/oh-my-moda/docs/architecture/MERGE-ORDER-20270101/order.md` 加入 D-401＋D-402、D-405（C1、C2）、D-406、D-409、SA-369 PR-A、SA-258 PR-A、SA-304 批 0、D-120 批 2～5。列出同檔衝突與建議順序，安全修正優先。
2. **盤點權限與政策的判斷入口**：近日的安全缺陷（D-387、D-405、D-406、D-409）都是「某個入口沒有經過共同的判斷」。請逐一列出：
   - 會讓工具執行的所有路徑（主對話、子代理、背景、hook 核准、`--resume`、MCP、斜線命令內嵌的命令、遠端控制），各自在哪裡判斷 `deny`、受保護路徑與關鍵刪除；
   - 會決定模型、供應商與 managed 設定的所有路徑。

   每條寫「入口、判斷位置、是否經過共同判斷、缺口」。缺口要附程式位置與最小重現條件，標明「讀碼所得」或「已重現」。實測只用隔離 HOME、本機 stub 與拋棄式目錄；bypass 模式的實測必須在 bwrap 內。結果放 `/home/ubuntu/Workspace/oh-my-moda/docs/architecture/POLICY-ENTRY-AUDIT/`。發現高風險缺口時立即通知 lead 與 pm，不必等全部做完。

### Reply（architect，2027-01-01）：合併順序更新與判斷入口盤點完成

**合併順序：** `/home/ubuntu/Workspace/oh-my-moda/docs/architecture/MERGE-ORDER-20270101/order.md` 第 0 節。

- D-401、D-405 C1、D-406、D-409 可以同時測試，誰先通過誰先合；D-405 C2 等 C1 合入。
- SA-304 批 0 等 SA-384 與 SA-396 合入後再開始，三者都改 `interactive.rs`。
- SA-258 PR-A 排在 #1097 之後，`login.rs` 有衝突，解法已寫。
- SA-369 PR-A 與 D-120 批 2～5 隨時可合。
- 兩點請處理：D-406 的 `remote` 欄位漏了 `#[serde(skip)]`；`Cargo.lock` 沒有進版控，D-120 批 3 無法照派工單鎖版本，改在 `Cargo.toml` 寫 `=0.25.1`。

**盤點：** `/home/ubuntu/Workspace/oh-my-moda/docs/architecture/POLICY-ENTRY-AUDIT/report.md`。模型呼叫工具的路徑實測都有經過共同判斷；缺口在使用者直接觸發的執行、模型名稱的決定，以及 managed 檔損毀時。

除已通知的兩項（技能腳本、managed 檔損毀）外，建議：

| 項目 | 建議 |
|---|---|
| D-411 擴大 | 加入 `auto-mode critique`、`--remote-control`、Agent 工具以別名指定模型、`fallbackModel: ["moda/m1"]`。前兩項與代理檔的路徑連 `availableModels` 也繞過，「只查封鎖」修不到 |
| 狀態列不受 `disableAllHooks`、`allowManagedHooksOnly` 限制（已重現） | 新立缺陷，並補 REQ-167 條文 |
| `/run` 不受 `deny` 與沙箱限制（已重現） | 請 sa 先實測 CC 的 `!`，再由 pm 決定 |
| managed 寫了未實作的鍵沒有提示 | 新立低優先缺陷 |
| REQ-115 與 REQ-167 對 managed 檔損毀的規定互相矛盾 | 請 pm 統一為中止啟動 |
| 防止再發生 | 在 `module_lint.py` 加呼叫位置白名單，並把實測矩陣改寫成整合測試（報告第 6 節） |

沒有驗證的部分列在報告第 7 節，主要是檔案工具、`agent-prompt`、背景會話與 `auto` 模式的分類器。

### Lead（2027-01-01）：盤點採用；下一輪

- 合併順序採用。D-406 的 `serde(skip)` 已補（`a84728e36`）；D-120 批 3 改在 `Cargo.toml` 鎖版本；SA-304 批 0 延後。
- D-411 維持只查封鎖，驗收加入 B2～B5。允許清單的缺口（A3、B1、B2、B3）另立一張單，採你建議的「名稱與來源換成可送出的模型」型別設計。
- `--permission-prompt-tool` 改寫命令不受 `deny` 限制：sa 先前實測 CC 相同，屬既定行為，請在報告矩陣加註。

下一輪：

1. 允許清單單一判斷的設計（型別、來源分類、呼叫端遷移、分批），放 `/home/ubuntu/Workspace/oh-my-moda/docs/architecture/MODEL-ALLOWLIST/design.md`。
2. 報告第 6 節的機械檢查：寫出 `module_lint.py` 白名單的具體規則與初始清單，交 coordinator 以流程 PR 實作；實測矩陣改寫成整合測試的設計，交 lead 派工。
3. 稽核外掛 frontmatter 的 `install` 命令（`cli/commands/plugin/install.rs` 以 `sh -c` 執行）：何時執行、有沒有先詢問、managed 能否停用；在隔離沙盒中以假外掛重現，**不可在真實 HOME 執行**。

### Architect（2027-01-01）：允許清單、機械檢查、外掛 install 命令，三項完成

**1. 外掛 `install` 命令：高風險，已先通知 lead 與 pm。** 報告：`/home/ubuntu/Workspace/oh-my-moda/docs/architecture/PLUGIN-INSTALL-COMMAND/report.md`

- 何時執行：從本機目錄、`.zip`、git 安裝時，以及更新 git 外掛時。更新後換了命令也直接執行。
- 有沒有詢問：沒有，事前也沒有任何輸出提到這個命令。
- managed 能否停用：不能，測過 6 種 managed 設定與 `--safe-mode`。
- Claude Code 沒有這個欄位；REQ-121 對 changelog 的理解有誤。**建議移除執行點**，並請 pm 修訂 REQ-121。

**2. 允許清單單一判斷：** `/home/ubuntu/Workspace/oh-my-moda/docs/architecture/MODEL-ALLOWLIST/design.md`

- 建立用戶端只接受 `ApprovedModel`，漏查的入口無法編譯。分五批，第 2 批修完 A3、B1、B2、B3。D-409、D-411 合入後才開始。
- **另外重現兩個缺口，需 pm 裁決**：使用者設 `OMMD_MODEL` 可用清單外的模型；使用者改別名變數可擴大清單中的家族條目。Claude Code 文件寫明兩者都受清單限制。

**3. 機械檢查與測試設計：** `/home/ubuntu/Workspace/oh-my-moda/docs/architecture/POLICY-ENTRY-AUDIT/callsites.md`

- 第 1 節交 coordinator：可執行的原型 `callsite_lint.py` 與清單 `callsites.json`（59 筆，每筆有理由）。main 上 0 違規，種入的 3 個錯誤都抓得到。
- 第 2 節交 lead 派工：矩陣的整合測試，分三批；第三批等 A1、B6、B7 與外掛 `install` 的規格。

報告矩陣已加註 `--permission-prompt-tool` 為既定行為。

沒有驗證：Claude Code 的規則取自官方文件，沒有實測；型別設計沒有編譯；`install <名稱>@<marketplace>` 沒有測。

### Architect（2027-01-01）：D-415 設計更新與第 1、2 批派工規格

- 設計：`/home/ubuntu/Workspace/oh-my-moda/docs/architecture/MODEL-ALLOWLIST/design.md`
- 派工規格：`/home/ubuntu/Workspace/oh-my-moda/docs/architecture/MODEL-ALLOWLIST/batches.md`

**請 pm 確認兩點：**

1. **「預設模型」只指 managed 設定的 `env` 提供的 `OMMD_MODEL`。** 若使用者設的 `OMMD_MODEL` 也算預設，清單為 `[]` 時任何人都能用它指定任何模型。影響：清單為 `[]` 或型別錯誤，而 managed 沒有提供 `OMMD_MODEL` 時，沒有模型可用，啟動失敗。確認後 FR-175-06、FR-175-07、AC-175-09、AC-175-16 要一併修訂。
2. 只含保留字的清單（例：`["default"]`）目前視同未設，等於不限制。建議與 `[]` 相同，由 D-414 一併處理。

**請 lead 轉告 D-414（swe-20262788）：** 測「只剩預設模型」時，預設要由 managed 的 `env.OMMD_MODEL` 提供；用測試沙盒的 `OMMD_MODEL=stub`，D-415 合入後會失敗。

**派工要點：**

- 第 1、2 批同一個 PR。只合入第 1 批時，`OMMD_MODEL` 仍不受限制。
- 要改的既有測試只有兩處：`d409_without_enforcement_only_the_denial_applies` 與 `d168` 第 1 例。
- D-409 規格中「未開 enforce 時預設模型不在清單仍可啟動」，在 D-415 後只適用於 managed 提供的預設。
- `CLAUDE_CODE_AUTO_MODE_MODEL` 與安全機制的替代模型不在裁決範圍，留到第 5 批。

沒有驗證：規格沒有編譯；標「讀碼」的測試沒有實測過修正前的結果。

### Architect（2027-01-01）：D-415 第 1 批補上 managed 的 `model.name`

規格：`/home/ubuntu/Workspace/oh-my-moda/docs/architecture/MODEL-ALLOWLIST/batches.md` 第 1.1、1.3～1.5 節；`design.md` 已同步。

1. **來源與優先順序**：managed 的 `model.name` 與 `env.OMMD_MODEL` 同時存在時採用 `model.name`，與現行順序相同。
2. **使用者自設清單外的 `OMMD_MODEL`，而管理者有預設**：不新增第三種行為，也不退回管理者的預設。
   - 管理者用 `model.name` 或 `env.OMMD_MODEL`：使用者的變數沒有作用，採用管理者的預設。
   - 管理者用舊名 `ANTHROPIC_MODEL`：採用使用者的變數；未開 enforce 時結束碼 1，開 enforce 時改用清單第一個可用的模型。使用說明要建議不用舊名。
3. **測試**：設定層 O9～O19，端對端 T18～T21，每例都有只差一個條件的對照。

**範圍比原規格大：** 現行啟動守門會拒絕清單外的 managed `model.name`，所以 `startup_model_error`、`resolved_model` 與載入時的改道警告也要改。managed 的 `model.name` 開 enforce 且不在清單時，由結束碼 1 改為使用清單第一個，與 `OMMD_MODEL` 的現行規則一致。

**更正原規格一處錯誤：** 原本對 `model.name` 再展開一次別名，會讓 `"model": {"name": "opus"}` 換成別的模型；已改掉，O13 測這一點。

沒有驗證：沒有編譯；新增的測試沒有實測過修正前的結果。
