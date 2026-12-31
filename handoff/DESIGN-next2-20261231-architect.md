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
