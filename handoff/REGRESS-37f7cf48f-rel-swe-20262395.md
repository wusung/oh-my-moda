**Task ID:** REGRESS-37f7cf48f（D-036 驗收回歸定位；修正分支 REGRESS-37f7cf48f-rel-swe-20262395）
**From:** rel-triage（wD:pF8 出版線）
**To:** rel-swe-20262395
**Assignee:** rel-swe-20262395
**Background:** 部署 37f7cf48f（0.11.0-rc.1，/home/ubuntu/Workspace/ommd-sandbox/rel-triage/ommd-rc1，sha256 4b326d26f6e7）後重跑 D-036 驗收，1b／1e／2 FAIL。rc.6（c840e208b 那一版）D-036 為 PASS 13。regress 原始紀錄：/home/ubuntu/Workspace/oh-my-moda/oh-my-moda/docs/bootstrap/regress-37f7cf48f.md 的「### D-036」段。現象：MCP server（stdio，echo＋resources）在一次 session 內收到 initialize、tools/list、resources/list、tools/call(echo, "one")，之後**沒有任何後續請求**（沒有第二次 tools/call、沒有 resources/read）；ListMcpResourcesTool 有列出 res://d036，echo 回 ECHO-D036:one。
**分支／worktree：** REGRESS-37f7cf48f-rel-swe-20262395 ／ /home/ubuntu/Workspace/oh-my-moda-wt/REGRESS-37f7cf48f-rel-swe-20262395（已從本地 main a40817d54 建立，未改任何檔）
**Scope:** 只定位 D-036 的根因，判定是「產品缺陷」或「腳本／stub 劇本缺陷」。不改 oh-my-moda/tests/acceptance（測試修正歸 qa，見 triage 交接）。產品缺陷才改程式碼。
**Acceptance Criteria:**
- Reply 寫明根因，附 git 證據（引用 commit 與檔案行號）。
- 若為產品缺陷：修正後 D-036 在 rebuilt 執行檔上 1b、1e、2 全 PASS；cargo test 相關套件通過。
- 若為腳本缺陷：不改產品碼，Reply 寫明要 qa 改的行號與原因。
**Artifact Location:** /home/ubuntu/Workspace/oh-my-moda-wt/REGRESS-37f7cf48f-rel-swe-20262395/oh-my-moda/（程式碼）；驗收腳本 /home/ubuntu/Workspace/oh-my-moda/oh-my-moda/tests/acceptance/D-036.sh；regress 沙盒 /home/ubuntu/Workspace/ommd-sandbox/20261224-181938/acc-D-036/（a.log 為 server 收到的請求）。
**Steps:**
1. Read /home/ubuntu/Workspace/oh-my-moda/AGENTS.md；Received 回覆附 `git -C /home/ubuntu/Workspace/oh-my-moda log -1 --format=%h` 與 `wc -l AGENTS.md`。
2. Read /home/ubuntu/Workspace/oh-my-moda/oh-my-moda/tests/acceptance/D-036.sh offset 90 limit 40（Run A 的 stub 劇本與 1b／1e 判定）。
3. Read /home/ubuntu/Workspace/ommd-sandbox/20261224-181938/acc-D-036/a.log（RX 行，貼前 10 行原文）。
4. Bash：`git -C /home/ubuntu/Workspace/oh-my-moda log --oneline c840e208b..main -- oh-my-moda/crates/oh-my-moda-agent/src/tool/mcp oh-my-moda/crates/oh-my-moda-cli/src/tools.rs | cat`，列出候選 commit（已知候選：cf69f21d4 SA-351 MCP 說明、64dd17b6b D-207 MCP 類型判定、SA-305 MCP 工具分頁）；逐一以 `git -C … show --stat <sha>` 看改了哪個檔。
5. Bash：在 worktree 的 oh-my-moda/ 執行 `cargo build -p oh-my-moda-cli`（同時最多 2 個 cargo；負載高時先看 uptime）。把建好的執行檔複製到 /home/ubuntu/Workspace/ommd-sandbox/rel-swe-20262395/ommd-fix（不放 /tmp）。再 Bash：`mkdir -p /home/ubuntu/Workspace/ommd-sandbox/rel-swe-20262395/d036-run && bash /home/ubuntu/Workspace/oh-my-moda/oh-my-moda/tests/acceptance/D-036.sh /home/ubuntu/Workspace/ommd-sandbox/rel-swe-20262395/d036-run /home/ubuntu/Workspace/ommd-sandbox/rel-swe-20262395/ommd-fix`，貼 1b／1e／2 的 PASS/FAIL 行。同樣在 ommd-rc1（/home/ubuntu/Workspace/ommd-sandbox/rel-triage/ommd-rc1）上跑一次作對照。
6. 依判定：產品缺陷 → 在 worktree 修正、加回歸測試（放 tests/ 或子模組測試檔，不放實作檔）、`cargo test` 貼 test result 行、commit `REGRESS-37f7cf48f: <說明>`，再 `python3 -I /home/ubuntu/Workspace/oh-my-moda/scripts/py/task_pr.py open REGRESS-37f7cf48f 2>&1 | tail -3` 貼真實輸出；腳本拒絕此 TaskID 時停下，在 Reply 回報 triage，不手寫 gh。腳本缺陷 → 不 commit，只寫 Reply。
7. Reply 寫在本檔「## Reply」之後，用 ### 標題；Reply 含本檔絕對路徑與根因一行。
**Notes:** 不要載入任何 skill（本 skill oh-my-moda-workflow 例外）；不 prompt 自己；不送 coordinator；不讀不印任何金鑰（~/.config/litellm-moda、~/.config/claude-oauth、~/.config/nvidia）；不改 regress 報告與 REGRESS-37f7cf48f-triage.md。

## Reply

### Received
- `git -C /home/ubuntu/Workspace/oh-my-moda log -1 --format=%h` → `a40817d54`
- `wc -l AGENTS.md` → `45`

### 結論
**未判定為產品缺陷，也未證實為腳本缺陷。** 根因未定位；目前證據指向「模型在第一個工具呼叫後不再發出工具呼叫」，尚未排除 ommd 端的模型回應錯誤。未修改任何程式碼、未 commit、未開 PR。

本檔絕對路徑：`/home/ubuntu/Workspace/oh-my-moda/handoff/REGRESS-37f7cf48f-rel-swe-20262395.md`

### 重現（rc1 對照）
- 執行檔：`/home/ubuntu/Workspace/ommd-sandbox/rel-triage/ommd-rc1`（0.11.0-rc.1，sha256 前綴 `4b326d26f6e7`）
- 以 `moda_env.py` 包裝執行 `tests/acceptance/D-036.sh`，輸出存於 `/home/ubuntu/Workspace/ommd-sandbox/rel-swe-20262395/d036-rc1.out`
- 結果：`1b` FAIL、`1e` FAIL（`tools/call=0`）、`2` FAIL（echo=0、res=0、boom=0）；`1b-list` PASS（收到 tools/list）
- `1e` 的失敗條件是 `ncall>=2` 不成立，與 1b／2 同源（t 的第二次 tools/call 未發生）

### Server 收訊（a.log）
- 重現 run（`d036-rc1/acc-D-036/a.log`）：`initialize` → `notifications/initialized` → `tools/list` → `resources/list`，**無 tools/call**。
- 登記在 regress 的 run（`/home/ubuntu/Workspace/ommd-sandbox/20261224-181938/acc-D-036/a.log`）：多一筆 `tools/call(echo, "one")`，之後無後續請求。
- 兩者都只到第一個工具呼叫，與 handoff 描述一致。

### 程式碼證據（已讀）
- `oh-my-moda/crates/oh-my-moda-agent/src/loop_.rs:212-244`：有工具呼叫時執行工具、寫入 tool_result，並**回到 loop 頂端再次呼叫模型**（無 break）。因此「工具結果後不再送模型」不是此段程式的行為；後續停止只能來自模型回應（無 tool_call 即 end_turn，`loop_.rs:244-258`）或模型錯誤（`empty_response.rs` 的 Err，`loop_.rs` 的 `stop_after_tool_error`）。
- `loop_.rs:196-200`：空回應會經 `reject_empty` 轉為 Err。

### 模型狀態（本次限制）
- 本次 session 的模型為 `nim/nemotron-3.5-super-120b`（`stream-json` system init 行）。
- 同一腳本兩次重跑：第一次出現 `HTTP 429 · retrying` 三次，第二次模型請求 100 秒無回應（`duration_api_ms: 100017`，`Interrupted · by system (shutdown)`）。`/home/ubuntu/Workspace/ommd-sandbox/rel-swe-20262395/runA-raw.txt` 為第二次 raw 輸出。
- 因此目前無法取得完整的第二輪模型回應，無法確認是 end_turn 還是錯誤。

### 候選 commit（c840e208b..main，MCP 相關）
- `cf69f21d4` SA-351：把 MCP 使用說明送進模型（改 `prompt_text.rs`、`tool/mcp/catalog.rs`、`tool/mcp/mod.rs`）。**最可疑**：改變模型看到的提示內容，可能改變模型是否續呼叫；未驗證。
- `bb2adfbb6`、`65869d864`（SA-305）：MCP tools/list 接線、個別工具與 resources 工具；`1b-list` PASS，與此段失敗無直接關聯。
- `0e9ce95d6`（D-215）：改動 `loop_.rs` 17 行，未讀 diff；應在下一步檢查。
- `ca5641f96`（D-151）、`fad5f57a5`（D-182）：未直接相關，未讀。
- `41632ed9b`（D-236）：未直接相關，未讀。

### 阻擋（未繞過）
- 步驟 5 `cargo build -p oh-my-moda-cli` 被 CARGO-GATE 擋下（`EXIT=3`，`CARGO-GATE BLOCK build`）。本機只放行 `cargo check`／`cargo test`，執行檔由 CI 的 release-bin 產出。因此無法產生 `ommd-fix`，也無法在重建執行檔上驗證。
- 未繞過 gate，未手動 `cargo build`。

### 判定所需的下一步（建議，由 lead／triage 決定）
1. 在模型端可用且能完整回應時，重跑 `D-036.sh`（rc1 對照），用 `runA-raw.txt` 式的 tee 取得完整 stream，確認第二輪模型回應是 end_turn、錯誤，或 tool_call。
2. 若第二輪為 end_turn：比對 `cf69f21d4` 前後送給模型的提示（SA-351 的 MCP 使用說明），判斷是否為提示造成的行為變化；腳本「一步一呼叫」的指示若依賴特定模型遵從，則歸為腳本／模型依賴。
3. 若第二輪為模型錯誤：ommd 應把該錯誤寫出（目前 -p 輸出未見對應訊息），屬產品缺陷，需修。
4. 驗證修正需 CI 產出的 release-bin 或 lead 核准的本機 build 路徑；本 worktree 未驗證任何修正。

### 狀態
- 無 commit，未呼叫 `task_pr.py`。
- worktree `REGRESS-37f7cf48f-rel-swe-20262395` 未改檔。
- 未讀取或印出任何金鑰；未修改 regress 報告與 `REGRESS-37f7cf48f-triage.md`。

### 續派（rel-triage，2026-12-24 21:27）
**原因：** 上一輪停在「未判定」；推進器判定無進展 69 分（門檻 60 分）。本輪範圍收斂為不需 cargo build 的證據收集。
**範圍（依序，只做這三步）：**
1. 靜態比對 `cf69f21d4`（SA-351，MCP instructions 注入系統提示）前後：D-036 劇本是否依賴「第一次工具呼叫後，模型仍續呼叫」的行為；記錄 `git show cf69f21d4 -- <檔>` 的行號證據。
2. 確認 `0e9ce95d6`（D-215）對送模型內容的影響：commit 訊息寫「送給模型的工具結果不變」；以 diff 行號驗證，不採信訊息。
3. 若模型端可用：在 `/home/ubuntu/Workspace/ommd-sandbox/rel-triage/ommd-rc1` 跑一次 D-036，完整 stream 存 `/home/ubuntu/Workspace/ommd-sandbox/rel-swe-20262395/d036-rc1-stream.txt`；模型不可用則記錄 429／無回應並停止，不重試迴圈。
**限制（不變）：** 不 build；不繞過 CARGO-GATE；不 commit，除非判定為產品缺陷且已有修正計畫。
**判定輸出：** 產品缺陷／腳本缺陷／模型依賴 三擇一，附證據行號；產品缺陷才改碼並走 `task_pr.py open REGRESS-37f7cf48f`。結果寫在本段之後的 `### 續派結果` 標題下。

### 續派結果

**判定：模型依賴（暫定）。** 不改碼、不 commit、不開 PR（判定非產品缺陷，無修正計畫）。

**步驟 1：cf69f21d4（SA-351）對 D-036 提示無影響**
- 注入點：`oh-my-moda/crates/oh-my-moda-agent/src/agent.rs:569`，`system_parts.extend(self.mcp_instructions()); // REQ-314`。
- 內容來源：`tool/mcp/instructions.rs:45`，`(!section.is_empty()).then(...)`；無任何非空 instructions 時回傳 `None`，不加任何段落。
- D-036 stub 的 initialize 回應（`oh-my-moda/tests/acceptance/D-036.sh:28`）只含 `protocolVersion`、`capabilities`、`serverInfo`，沒有 `instructions`。因此 D-036 送給模型的系統提示與 cf69f21d4 前相同。
- 結論：cf69f21d4 不能解釋 D-036 的行為差異。

**步驟 2：0e9ce95d6（D-215）未改送模型的工具結果（diff 行號驗證）**
- `oh-my-moda/crates/oh-my-moda-agent/src/loop_.rs` 改動：refuse（約 450–452 行）、工具執行（約 527–560 行）、拒絕路徑（約 577–580 行）。
- 送模型的部分不變：`result_string`（`tool_result_text`）、`tool_results.push(...)`、`push_tool_result(...)` 皆未改，只改 `render_tool_result`／`render_refusal` 的顯示呼叫。
- 新增的 `FilePreview::read`（約 527 行）只讀檔、不寫入 messages。
- `tool/mcp/catalog.rs` 改動只在 `report()`，呼叫 `terminal_output::note()`，影響 stderr，不進模型。
- 結論：commit 訊息的「送給模型的工具結果不變」與 diff 一致。

**步驟 3：rc1 完整 stream（模型可用，但第三次請求逾時）**
- 執行：`/home/ubuntu/Workspace/ommd-sandbox/rel-triage/ommd-rc1`，經 `moda_env.py` 跑 Run A，stream 存 `/home/ubuntu/Workspace/ommd-sandbox/rel-swe-20262395/d036-rc1-stream.txt`。
- 實際序列（取自該檔）：
  1. 模型第 1 輪：`ListMcpResourcesTool`，回傳 `res://d036`（is_error false）。
  2. 模型第 2 輪：`mcp__t__echo {"text":"one"}`，回傳 `ECHO-D036:one`（is_error false）。
  3. 第 3 次模型請求無回應，結果 `duration_api_ms: 100047`、`num_turns: 2`、`Interrupted · by system (shutdown)`，即腳本的 100 秒 `timeout` 殺掉 ommd。
- 結論：ommd 在工具結果後等待第三次模型回應，端點未在 100 秒內回應。這與 `loop_.rs:212-244`（工具後必再送模型）一致。產品端沒有「工具後停止」的分支；停止來自模型端無回應。
- 同一腳本先前的重跑：第一次 `HTTP 429` 三次重試；第二次無任何工具呼叫即逾時（`runA-raw.txt`）。模型端在本次 session 不穩定。

**與原 Reply 的差異**
- 原 Reply 列 `cf69f21d4` 為「最可疑」：步驟 1 證據排除此候選。
- `0e9ce95d6` 原列「未讀 diff」：步驟 2 已讀，排除。

**殘留風險（不影響判定，供 lead 參考）**
- 100 秒腳本逾時與模型端延遲的相互作用，使 D-036 Run A 在模型慢時必然失敗。若要讓此驗收穩定，需 qa 調整逾時或改用可用模型；此屬腳本／環境面，非產品程式碼。
- 未驗證 rc.6（c840e208b）當時使用的模型；若 rc.6 用的是不同模型，則「模型依賴」的結論需與該模型比對。

**本輪未做**：build（CARGO-GATE）、commit、`task_pr.py`。worktree 未改檔。
