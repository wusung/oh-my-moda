# 驗收回歸 78bf1e5c（/home/ubuntu/.cargo/bin/ommd 0.6.0-rc.3；2026-12-15 18:10:18；沙盒 /home/ubuntu/Workspace/ommd-sandbox/20261215-180243）
上一份：oh-my-moda/docs/bootstrap/regress-2cd2ab35.md。腳本：/home/ubuntu/Workspace/oh-my-moda/oh-my-moda/tests/acceptance（29 支）。

| Task | 結果 | PASS | FAIL | SKIP | 耗時 | 腳本 commit |
|---|---|---|---|---|---|---|
| CC-ALLTOOLS | 不在此版 | - | - | - | - | - |
| D-005 | PASS | 8 | 0 | 1 | 10s | c4333f48 |
| D-018 | FAIL | 1 | 5 | 0 | 1s | ff239639 |
| D-019 | PASS | 3 | 0 | 9 | 0s | f752a585 |
| D-023 | FAIL | 2 | 1 | 5 | 2s | fb349075 |
| SA-001 | FAIL | 1 | 6 | 0 | 3s | 46415645 |
| SA-011 | PASS | 6 | 0 | 0 | 29s | 7eac209b |
| SA-013 | PASS | 4 | 0 | 1 | 1s | 2f4f76d4 |
| SA-016 | FAIL | 0 | 6 | 1 | 0s | 4b58a20a |
| SA-018 | FAIL | 4 | 1 | 0 | 29s | dde2bac8 |
| SA-060 | 不在此版 | - | - | - | - | - |
| SA-060-swe-ommd-regex-defect | PASS | 2 | 0 | 2 | 1s | 06eccd6f |
| SA-061 | PASS | 4 | 0 | 0 | 11s | c2413f1d |
| SA-062 | FAIL | 2 | 5 | 0 | 22s | 9c171e70 |
| SA-063 | FAIL | 8 | 2 | 0 | 0s | ffba20a1 |
| SA-153 | FAIL | 6 | 9 | 1 | 123s | 1b244669 |
| SA-197 | FAIL | 1 | 9 | 3 | 2s | 61f9ea90 |
| SA-200 | FAIL | 2 | 1 | 6 | 2s | 55b9957f |
| SA-202 | FAIL | 0 | 5 | 4 | 50s | 885b993d |
| SA-203 | FAIL | 0 | 2 | 7 | 21s | 5d0c67d9 |
| SA-204 | FAIL | 0 | 13 | 3 | 138s | db896e90 |
| SA-205 | PASS | 2 | 0 | 1 | 5s | 972bb68b |
| SA-206 | PASS | 2 | 0 | 2 | 1s | 2524cbde |
| SA-206-swe-ommd-task-mismatch-defect | PASS | 0 | 0 | 2 | 0s | f752a585 |
| SA-207 | FAIL | 0 | 1 | 4 | 0s | 6044fb8f |
| SA-210 | FAIL | 2 | 2 | 9 | 2s | 8266b269 |
| SA-212 | PASS | 3 | 0 | 1 | 1s | 9ce04998 |
| SA-214 | 不在此版 | - | - | - | - | - |
| SA-248 | PASS | 0 | 0 | 3 | 0s | f752a585 |

## 失敗明細
### D-018（FAIL，exit 1）
```
cargo-gate：oh-my-moda 的 Rust 編譯由 GitHub Actions 執行（使用者 2026-12-10）；本機只在 swe worktree（/home/ubuntu/Workspace/oh-my-moda-wt/）放行 cargo check／test（2026-12-14）。
  swe：在任務 worktree 的 oh-my-moda/ 內跑 cargo check --workspace --tests 與 cargo test --workspace --no-fail-fast，通過後 commit，以 python3 -I /home/ubuntu/Workspace/oh-my-moda/scripts/py/task_pr.py open <TaskID> 開／更新 PR；CI 仍是最終判定。
  出版／部署：用 CI 產出的執行檔（release-bin artifact），沒有可用的 CI 結果就 FAIL，不退回本機編譯。
CARGO-GATE BLOCK test /home/ubuntu/Workspace/ommd-sandbox/20261215-180243/oh-my-moda
FAIL 3 session 結束後 ECHO 恢復
cargo-gate：oh-my-moda 的 Rust 編譯由 GitHub Actions 執行（使用者 2026-12-10）；本機只在 swe worktree（/home/ubuntu/Workspace/oh-my-moda-wt/）放行 cargo check／test（2026-12-14）。
  swe：在任務 worktree 的 oh-my-moda/ 內跑 cargo check --workspace --tests 與 cargo test --workspace --no-fail-fast，通過後 commit，以 python3 -I /home/ubuntu/Workspace/oh-my-moda/scripts/py/task_pr.py open <TaskID> 開／更新 PR；CI 仍是最終判定。
  出版／部署：用 CI 產出的執行檔（release-bin artifact），沒有可用的 CI 結果就 FAIL，不退回本機編譯。
CARGO-GATE BLOCK test /home/ubuntu/Workspace/ommd-sandbox/20261215-180243/oh-my-moda
FAIL 4 --print／非 tty 路徑行為不變
cargo-gate：oh-my-moda 的 Rust 編譯由 GitHub Actions 執行（使用者 2026-12-10）；本機只在 swe worktree（/home/ubuntu/Workspace/oh-my-moda-wt/）放行 cargo check／test（2026-12-14）。
  swe：在任務 worktree 的 oh-my-moda/ 內跑 cargo check --workspace --tests 與 cargo test --workspace --no-fail-fast，通過後 commit，以 python3 -I /home/ubuntu/Workspace/oh-my-moda/scripts/py/task_pr.py open <TaskID> 開／更新 PR；CI 仍是最終判定。
  出版／部署：用 CI 產出的執行檔（release-bin artifact），沒有可用的 CI 結果就 FAIL，不退回本機編譯。
CARGO-GATE BLOCK test /home/ubuntu/Workspace/ommd-sandbox/20261215-180243/oh-my-moda
FAIL 5 cargo test --workspace 全套 0 failed
cargo-gate：oh-my-moda 的 Rust 編譯由 GitHub Actions 執行（使用者 2026-12-10）；本機只在 swe worktree（/home/ubuntu/Workspace/oh-my-moda-wt/）放行 cargo check／test（2026-12-14）。
  swe：在任務 worktree 的 oh-my-moda/ 內跑 cargo check --workspace --tests 與 cargo test --workspace --no-fail-fast，通過後 commit，以 python3 -I /home/ubuntu/Workspace/oh-my-moda/scripts/py/task_pr.py open <TaskID> 開／更新 PR；CI 仍是最終判定。
  出版／部署：用 CI 產出的執行檔（release-bin artifact），沒有可用的 CI 結果就 FAIL，不退回本機編譯。
CARGO-GATE BLOCK test /home/ubuntu/Workspace/ommd-sandbox/20261215-180243/oh-my-moda
PASS 6 PTY 測試納入測試套件並在此環境可跑
```
（D-018 尚未驗收通過，不擋正式版）
### D-023（FAIL，exit 1）
```
[32m> [0m⏵⏵ (shift+tab to cycle) esc to interrupt 0 agents
Goodbye!
FAIL 1 未符合 AC-200-01 要求：未找到 ● Bash( 標頭或包含 Manual 模式
go
/exit
warning: 已從 ~/.claude/settings.json 讀取後備設定；請改用 ~/.ommd/settings.json（或 OMMD_SETTINGS_FILE 指定路徑）
ommd: warning: auto permission prompts are in effect (--permission-prompts auto): all tool calls are auto-approved; ommd has NO sandbox and NO path isolation — readable paths outside the cwd (including ~/.config/ credential paths) are NOT protected.
0.6.0-rc.3
Type /help for available commands.
╭────────────────────────────────────────────────────────────╮
│ Welcome to Claude Code!                                      │
│ Current directory: ~/Workspace/ommd-sandbox/20261215-180243         │
│ Model: NVIDIA-Nemotron-3-Super-120B-A12B                  │
SKIP 2 需要建立 >10 行輸出條件，原始碼證據：見 d023_interactive_tool_rendering.rs 測試
SKIP 3 需要建立錯誤條件，原始碼證據：見 d023_interactive_tool_rendering.rs 測試
SKIP 4 需要時間相關測試，原始碼證據：見 d023_interactive_tool_rendering.rs 測試
SKIP 5 需要兩個工具呼叫條件，原始碼證據：見 d023_interactive_tool_rendering.rs 測試
PASS 6 --print 輸出無 ●、⎿ 或 ANSI 轉義字元
SKIP 7 需要模型端點正常運作，原始碼證據：見 d023_interactive_tool_rendering.rs 測試
PASS 9 非 TTY 輸出無 ●、⎿ 或 spinner 清除字元
```
（D-023 尚未驗收通過，不擋正式版）
### SA-001（FAIL，exit 1）
```
warning: 已從 ~/.claude/settings.json 讀取後備設定；請改用 ~/.ommd/settings.json（或 OMMD_SETTINGS_FILE 指定路徑）
0.6.0-rc.3
Type /help for available commands.
╭────────────────────────────────────────────────────────────╮
│ Welcome to Claude Code!                                      │
│ Current directory: ~/Workspace/ommd-sandbox/20261215-180243         │
│ Model: NVIDIA-Nemotron-3-Super-120B-A12B                  │
╰────────────────────────────────────────────────────────────╯Suggestions:
  1. /help
  2. /exit
  3. /clear
  4. /config
  5. What is the status of my task?
  6. Show me the recent changes
Fetch the content of the URL 'https://httpbin.org/html' and extract the title
ommd: model endpoint 127.0.0.1 returned HTTP 402: {"type":"error","error":{"type":"api_error","message":"litellm.APIError: APIError: Hosted_vllmException - {\"status\":\"error\",\"message\":\"錢包餘額不足，請至 iService 確認錢包餘額，若已加值完成請等待作業完成\",\"code\":\"Insuf
Suggestions:
  1. /help
  2. /exit
  3. /clear
```
### SA-016（FAIL，exit 1）
```

For more information, try '--help'.
FAIL 4 偵錯日誌檔案 (--debug-file)
error: unexpected argument '--debug-file' found

  tip: a similar argument exists: '--agents-file'

Usage: ommd --agents-file [PROMPT]...

For more information, try '--help'.
FAIL 5 隱式啟用偵錯模式 (透過 --debug-file)：日誌檔案為空或不存在
FAIL 5 隱式啟用偵錯模式 (透過 --debug-file)：重試後日誌檔案仍為空或不存在
error: unexpected argument '--debug-file' found

  tip: a similar argument exists: '--agents-file'

Usage: ommd --agents-file [PROMPT]...

For more information, try '--help'.
SKIP 6 顯示偵錯模式狀態和過濾器設置：未知指令，無法測試
```
（SA-016 尚未驗收通過，不擋正式版）
### SA-018（FAIL，exit 1）
```
PASS 1 --verbose 產生了不同的輸出（可能包含更多細節）
PASS 2 --verbose 在互動模式中產生了不同的輸出（可能包含額外診斷資訊）
PASS 3 在幫助中找到顯示verbose狀態的相關說明
FAIL 4 --verbose 模式下，ommd 無預期回應
[2m2026-12-15T10:03:48.397113Z[0m [35mTRACE[0m [2mommd::app[0m[2m:[0m Verbose mode enabled
ommd: note: --print is non-interactive; tool calls denied by default (override: --permission-prompts auto|user|deny)
warning: 已從 ~/.claude/settings.json 讀取後備設定；請改用 ~/.ommd/settings.json（或 OMMD_SETTINGS_FILE 指定路徑）
[2m2026-12-15T10:03:48.418442Z[0m [35mTRACE[0m [2mhyper_util::client::legacy::pool[0m[2m:[0m checkout waiting for idle connection: ("http", 127.0.0.1:4000)
[2m2026-12-15T10:03:48.418471Z[0m [34mDEBUG[0m [2mreqwest::connect[0m[2m:[0m starting new connection: http://127.0.0.1:4000/
PASS 5 verbose模式輸出較長（正常：232 字元 vs verbose：4486 字元）
```
### SA-062（FAIL，exit 1）
```
No background sessions.
FAIL 2 logs succeeded but session not running
warning: 已從 ~/.claude/settings.json 讀取後備設定；請改用 ~/.ommd/settings.json（或 OMMD_SETTINGS_FILE 指定路徑）
No background sessions.
warning: 已從 ~/.claude/settings.json 讀取後備設定；請改用 ~/.ommd/settings.json（或 OMMD_SETTINGS_FILE 指定路徑）
Session not found: dummy1
FAIL 3a agents does not show stopped
warning: 已從 ~/.claude/settings.json 讀取後備設定；請改用 ~/.ommd/settings.json（或 OMMD_SETTINGS_FILE 指定路徑）
No background sessions.
warning: 已從 ~/.claude/settings.json 讀取後備設定；請改用 ~/.ommd/settings.json（或 OMMD_SETTINGS_FILE 指定路徑）
Session not found: dummy1
PASS 4a rm succeeded and session not listed
Error: session not found: dummy1
FAIL 4b --resume failed
warning: 已從 ~/.claude/settings.json 讀取後備設定；請改用 ~/.ommd/settings.json（或 OMMD_SETTINGS_FILE 指定路徑）
Respawned 0 sessions
PASS 5 respawn --all succeeded
warning: 已從 ~/.claude/settings.json 讀取後備設定；請改用 ~/.ommd/settings.json（或 OMMD_SETTINGS_FILE 指定路徑）
Session not found: nonexistent-id
FAIL 6 attach nonexistent-id succeeded unexpectedly
```
（SA-062 尚未驗收通過，不擋正式版）
### SA-063（FAIL，exit 1）
```
PASS 1 plugin list 退出碼 0
PASS 2 plugin install 子命令被接受（非 exit 2）
PASS 2 plugin disable 子命令被接受
PASS 2 plugin enable 子命令被接受
PASS 3 plugin validate 返回非零退出碼（1）
FAIL 3 錯誤輸出未顯示錯誤位置
Validating plugin: /home/ubuntu/Workspace/ommd-sandbox/20261215-180243/invalid.json
✗ Plugin '/home/ubuntu/Workspace/ommd-sandbox/20261215-180243/invalid.json' validation failed: plugin path /home/ubuntu/Workspace/ommd-sandbox/20261215-180243/invalid.json is a file but not a .zip archive
FAIL 4 plugin init 子命令不存在（exit 2）
PASS 5 plugin uninstall 子命令被接受（非 exit 2）
PASS 5a 外掛目錄已被移除
PASS 5b plugin list 不列出已卸載的外掛
```
（SA-063 尚未驗收通過，不擋正式版）
### SA-153（FAIL，exit 1）
```
FAIL 11 README 明示預設 deny 與 auto opt-in
# oh-my-moda (ommd)

**繁體中文** | [English](README.en.md)

oh-my-moda（ommd）是連接數位發展部數位產業署（moda）AI 算力平台的 CLI：以與 Claude Code 一致的操作方式，直接使用 moda 提供的模型，在終端機裡完成 coding 任務。

> **非官方版本**：ommd 是非官方專案，不是數位發展部、數位產業署或 Anthropic 的官方產品。

## 為什麼選擇 ommd

- **直接接上 moda AI 算力平台，隨插即用** — 以 moda 既有的平台與憑證運作，安裝後即可呼叫 moda 提供的模型，不需另外接線第三方服務。實測：`ommd --print "請只回答數字：1+1=?"` 輸出 `2`。
- **自由選擇 moda 提供的模型** — `ommd --list-models` 列出目前可用的模型（NVIDIA-Nemotron-3-Super-120B-A12B、gpt-oss-120b、Mistral-Large-3-675B-Instruct-2512、gemma-4-31B-it）；以 `--model <名稱>` 隨時切換，實測 `--model gemma-4-31B-it --print` 正常回覆。
- **熟悉的操作體驗** — 產品原則：以 Claude Code 為對標，不一致之處以 Claude Code 為準（2026-12-05 裁示）。互動式對話、斜線命令、`--print` 一次問答，熟悉 Claude Code 的人可以直接上手。

## 現況

開發階段。目前可用：`--print` 一次問答（BOOT-1 已驗收）、`--interactive` 互動對話、`--model`／`--list-models` 模型選擇。工具迴圈等更多功能開發中。

## 開發方式：以 moda API 自舉
```
### SA-197（FAIL，exit 1）
```
=== SA-197 scratchpad 驗收（bin=/home/ubuntu/.cargo/bin/ommd 沙盒=/home/ubuntu/Workspace/ommd-sandbox/20261215-180243 slug=-home-ubuntu-Workspace-ommd-sandbox-20261215-180243）===
FAIL 1 未建立 scratchpad（/tmp/ommd-1000/-home-ubuntu-Workspace-ommd-sandbox-20261215-180243/3c7f752b-0bb3-44ab-827b-837a4d209790/scratchpad）；session-id=3c7f752b-0bb3-44ab-827b-837a4d209790（session 檔 存在
FAIL 2 連續兩 session id 相同或缺失（3c7f752b-0bb3-44ab-827b-837a4d209790 / 3c7f752b-0bb3-44ab-827b-837a4d209790）
PASS 2b 不同 cwd 產生不同 slug（-home-ubuntu-Workspace-ommd-sandbox-20261215-180243 vs -tmp）
FAIL 3 OMMD_TMPDIR=/tmp/tmp.4uMNjCKm18 下未建立 scratchpad（session-id=3c7f752b-0bb3-44ab-827b-837a4d209790）
FAIL 3b 不可寫 OMMD_TMPDIR：未觀察到降級警告（exit=1）
SKIP 4 需既有 fake model 測試基建且模型端點正常才能觸發工具呼叫；且 scratchpad 功能未實作（見 #1），條件不可觸達
SKIP 5 需假 hook 基建且模型端點正常；且 scratchpad／OMMD_SCRATCHPAD_DIR 未實作（見 #1），條件不可觸達
FAIL 6 session 退出後 scratchpad 已不存在（/tmp/ommd-1000/-home-ubuntu-Workspace-ommd-sandbox-20261215-180243/3c7f752b-0bb3-44ab-827b-837a4d209790/scratchpad）
FAIL 7 symlink ommd-<uid>：未觀察到拒絕跟隨的警告
FAIL 8 OMMD_DEBUG 輸出未含 scratchpad 路徑／勿放交付物語意（system prompt 未注入）
FAIL 9 --help 不含 OMMD_TMPDIR／scratchpad 生命週期說明
SKIP 10 Windows 條件：Linux 沙盒不可直接測試；依 REQ 改為實作報告附路徑單元測試（hash 穩定性、分隔符）
FAIL 11 未觀察到 bare 模式系統 prompt 不注入的證據（scratchpad 功能未實作）
=== 結束（fail=1）===
```
（SA-197 尚未驗收通過，不擋正式版）
### SA-200（FAIL，exit 1）
```
╰────────────────────────────────────────────────────────────╯Suggestions:
  1. /help
  2. /exit
  3. /clear
  4. /config
  5. What is the status of my task?
  6. Show me the recent changes
> ⏵⏵ (shift+tab to cycle) esc to interrupt 0 agents
go
⠋ Thinking (0s)⠙ Thinking (0s)⠹ Thinking (0s)⠸ Thinking (0s)ommd: model endpoint 127.0.0.1 returned HTTP 402: {"type":"error","error":{"type":"api_error","message":"litellm.APIError: APIError: Hosted_vllmException - {\"status\":\"error\",\"message\":\"錢包餘額不足，請至 iService 確認錢包餘額，若已加值完成請等待作業完成\",\"code\":\"Insuf
Suggestions:
  1. /help
SKIP 2 需觸發產生 >10 行輸出的工具呼叫；本模型端點回 HTTP 400，未發生任何工具呼叫，條件不可觸達
SKIP 3 需觸發 is_error 工具結果；本模型端點回 HTTP 400，未發生任何工具呼叫，條件不可觸達
SKIP 4 需工具執行期間的動態指示；工具呼叫不可觸達，且時序/動態證據不宜以腳本斷言（改以原始碼證據，見驗收檔）
SKIP 5 需兩次工具呼叫；本模型端點回 HTTP 400，未發生任何工具呼叫，條件不可觸達
PASS 6 --print 輸出無 ●、⎿ 或 ANSI 轉義字元
SKIP 7 需連續 3 次工具呼叫；本模型端點回 HTTP 400，未發生任何工具呼叫，條件前提不成立（啟動警告行曾出現 auto-approved，但並無任何工具呼叫與逐次權限行）
SKIP 8 cargo test --workspace 為 platform 編譯測試，不在 QA 黑箱驗收範圍
PASS 9 非 TTY 輸出無 ●、⎿ 或 spinner 清除字元
```
（SA-200 尚未驗收通過，不擋正式版）
### SA-202（FAIL，exit 1）
```
FAIL 2 檔案未被正確修改
alpha
FAIL 2 未觀察到 Read 與 Edit/Write 呼叫
ommd: note: --print is non-interactive; tool calls denied by default (override: --permission-prompts auto|user|deny)
warning: 已從 ~/.claude/settings.json 讀取後備設定；請改用 ~/.ommd/settings.json（或 OMMD_SETTINGS_FILE 指定路徑）
{"claude_code_version":"0.6.0-rc.3","cwd":"/home/ubuntu/Workspace/ommd-sandbox/20261215-180243","model":"nim/nemotron-3.5-super-120b","session_id":"af79259d-85ce-4d05-a972-51e28ba57d3b","subtype":"init","tools":["bash","create_subagent","get_subagent","list_subagents","terminate_subagent","agent","memory","mcp"],"type":"system"}
{"message":{"content":[{"id":"call-4f190246-cf53-4b2e-ade9-fe359b7806d2","input":{"path":"/home/ubuntu/Workspace/ommd-sandbox/20261215-180243/t.txt"},"name":"read","type":"tool_use"}],"model":"nim/nemotron-3.5-super-120b","role":"assistant","stop_reason":"tool_use","usage":{"input_tokens":3540,"output_tokens":207}},"session_id":"af79259d-85ce-4d05-a972-51e28ba57d3b","type":"assistant"}
{"message":{"content":[{"content":"{\"content\":\"alpha\\n\"}","is_error":false,"tool_use_id":"call-4f190246-cf53-4b2e-ade9-fe359b7806d2","type":"tool_result"}],"role":"user"},"session_id":"af79259d-85ce-4d05-a972-51e28ba57d3b","type":"user"}
{"message":{"content":[{"id":"call-fd936ac3-9133-4685-a8b7-d0965b5fed46","input":{"new_string":"beta","old_string":"alpha","path":"/home/ubuntu/Workspace/ommd-sandbox/20261215-180243/t.txt"},"name":"edit","type":"tool_use"}],"model":"nim/nemotron-3.5-super-120b","role":"assistant","stop_reason":"tool_use","usage":{"input_tokens":3613,"output_tokens":96}},"session_id":"af79259d-85ce-4d05-a972-51e28ba57d3b","type":"assistant"}
{"message":{"content":[{"content":"Permission denied (deny) for tool edit: Edit file: /home/ubuntu/Workspace/ommd-sandbox/20261215-180243/t.txt: Manual mode: per-call approval required","is_error":false,"tool_use_id":"call-fd936ac3-9133-4685-a8b7-d0965b5fed46","type":"tool_result"}],"role":"user"},"session_id":"af79259d-85ce-4d05-a972-51e28ba57d3b","type":"user"}
{"message":{"content":[{"text":"檔案內容為 `alpha`，準備將其改為 `beta`（只改一處）。\n\n請確認是否同意進行此修改？","type":"text"}],"model":"nim/nemotron-3.5-super-120b","role":"assistant","stop_reason":"end_turn","usage":{"input_tokens":3751,"output_tokens":217}},"session_id":"af79259d-85ce-4d05-a972-51e28ba57d3b","type":"assistant"}
{"duration_api_ms":25285,"duration_ms":25285,"is_error":false,"num_turns":3,"result":"檔案內容為 `alpha`，準備將其改為 `beta`（只改一處）。\n\n請確認是否同意進行此修改？","session_id":"af79259d-85ce-4d05-a972-51e28ba57d3b","subtype":"success","total_cost_usd":0.0,"type":"result","usage":{"cache_creation_input_tokens":0,"cache_read_input_tokens":0,"input_tokens":10904,"output_tokens":520}}
SKIP 3 無法直接檢查系統提示，假設通過
SKIP 4 同上
FAIL 5 未看到 max-turns 錯誤訊息
timeout: failed to execute process: No such file or directory (os error 2)
FAIL 6 未看到 no progress 訊息
timeout: failed to execute process: No such file or directory (os error 2)
SKIP 7 無法在沙盒中執行 cargo test，假設通過
SKIP 8 參考性驗收，跳過
```
（SA-202 尚未驗收通過，不擋正式版）
### SA-203（FAIL，exit 1）
```
SKIP 1 --permission-mode flag not found in help (expected: feature not implemented)
FAIL 2 /plan command not found in help
SKIP 3 需要互動測試和模型參與，原始碼證據：見實作狀態
FAIL 4 ExitPlanMode 工具不存在於幫助中（預期：功能未實作）
SKIP 5 需要 plan mode 活動和 plansDirectory 設置，原始碼證據：見實作狀態
SKIP 6 -p 在 plan mode 下有返回但內容不明確
ommd: note: --print is non-interactive; tool calls denied by default (override: --permission-prompts auto|user|deny)
warning: 已從 ~/.claude/settings.json 讀取後備設定；請改用 ~/.ommd/settings.json（或 OMMD_SETTINGS_FILE 指定路徑）
SKIP 7 幫助中未找到 Shift+Tab 相關說明（可能因功能未實作）
SKIP 8 docs/usage.md 不存在
SKIP 9 由 platform 負責的回歸測試
```
（SA-203 尚未驗收通過，不擋正式版）
### SA-204（FAIL，exit 1）
```
ommd: note: --print is non-interactive; tool calls denied by default (override: --permission-prompts auto|user|deny)
FAIL 6a 檔案未被修改
foo bar baz
FAIL 6b --tools default 未觸發專用工具呼叫
ommd: note: --print is non-interactive; tool calls denied by default (override: --permission-prompts auto|user|deny)
{"claude_code_version":"0.6.0-rc.3","cwd":"/home/ubuntu/Workspace/ommd-sandbox/20261215-180243","model":"nim/nemotron-3.5-super-120b","session_id":"68402810-a446-40ce-b17d-7eb5c0299455","subtype":"init","tools":["bash","read","write","edit","glob","grep","webfetch","create_subagent","get_subagent","list_subagents","terminate_subagent","agent","memory","mcp"],"type":"system"}
{"message":{"content":[{"id":"call-491a2db5-15a8-49f6-83be-0d0aaefef9b5","input":{"command":"ls -la testfile2.txt 2>/dev/null || echo \"文件不在當前目錄，搜尋中...\"; find /home/ubuntu -name \"testfile2.txt\" 2>/dev/null | head -5"},"name":"bash","type":"tool_use"}],"model":"nim/nemotron-3.5-super-120b","role":"assistant","stop_reason":"tool_use","usage":{"input_tokens":3191,"output_tokens":149}},"session_id":"68402810-a446-40ce-b17d-7eb5c0299455","type":"assistant"}
{"message":{"content":[{"content":"Permission denied (deny) for tool bash: Execute bash command: ls -la testfile2.txt 2>/dev/null || echo \"文件不在當前目錄，搜尋中...\"; find /home/ubuntu -name \"testfile2.txt\" 2>/dev/null | head -5: Manual mode: per-call approval required","is_error":false,"tool_use_id":"call-491a2db5-15a8-49f6-83be-0d0aaefef9b5","type":"tool_result"}],"role":"user"},"session_id":"68402810-a446-40ce-b17d-7eb5c0299455","type":"user"}
{"message":{"content":[{"id":"call-2eb9fcad-9f37-42b9-8835-892b1e1db647","input":{"path":"/home/ubuntu","pattern":"**/testfile2.txt"},"name":"glob","type":"tool_use"}],"model":"nim/nemotron-3.5-super-120b","role":"assistant","stop_reason":"tool_use","usage":{"input_tokens":3357,"output_tokens":89}},"session_id":"68402810-a446-40ce-b17d-7eb5c0299455","type":"assistant"}
{"message":{"content":[{"content":"{\"files\":[\"testfile2.txt\"]}","is_error":false,"tool_use_id":"call-2eb9fcad-9f37-42b9-8835-892b1e1db647","type":"tool_result"}],"role":"user"},"session_id":"68402810-a446-40ce-b17d-7eb5c0299455","type":"user"}
FAIL 6b --tools default 未完成任務
ommd: note: --print is non-interactive; tool calls denied by default (override: --permission-prompts auto|user|deny)
{"claude_code_version":"0.6.0-rc.3","cwd":"/home/ubuntu/Workspace/ommd-sandbox/20261215-180243","model":"nim/nemotron-3.5-super-120b","session_id":"68402810-a446-40ce-b17d-7eb5c0299455","subtype":"init","tools":["bash","read","write","edit","glob","grep","webfetch","create_subagent","get_subagent","list_subagents","terminate_subagent","agent","memory","mcp"],"type":"system"}
{"message":{"content":[{"id":"call-491a2db5-15a8-49f6-83be-0d0aaefef9b5","input":{"command":"ls -la testfile2.txt 2>/dev/null || echo \"文件不在當前目錄，搜尋中...\"; find /home/ubuntu -name \"testfile2.txt\" 2>/dev/null | head -5"},"name":"bash","type":"tool_use"}],"model":"nim/nemotron-3.5-super-120b","role":"assistant","stop_reason":"tool_use","usage":{"input_tokens":3191,"output_tokens":149}},"session_id":"68402810-a446-40ce-b17d-7eb5c0299455","type":"assistant"}
{"message":{"content":[{"content":"Permission denied (deny) for tool bash: Execute bash command: ls -la testfile2.txt 2>/dev/null || echo \"文件不在當前目錄，搜尋中...\"; find /home/ubuntu -name \"testfile2.txt\" 2>/dev/null | head -5: Manual mode: per-call approval required","is_error":false,"tool_use_id":"call-491a2db5-15a8-49f6-83be-0d0aaefef9b5","type":"tool_result"}],"role":"user"},"session_id":"68402810-a446-40ce-b17d-7eb5c0299455","type":"user"}
{"message":{"content":[{"id":"call-2eb9fcad-9f37-42b9-8835-892b1e1db647","input":{"path":"/home/ubuntu","pattern":"**/testfile2.txt"},"name":"glob","type":"tool_use"}],"model":"nim/nemotron-3.5-super-120b","role":"assistant","stop_reason":"tool_use","usage":{"input_tokens":3357,"output_tokens":89}},"session_id":"68402810-a446-40ce-b17d-7eb5c0299455","type":"assistant"}
{"message":{"content":[{"content":"{\"files\":[\"testfile2.txt\"]}","is_error":false,"tool_use_id":"call-2eb9fcad-9f37-42b9-8835-892b1e1db647","type":"tool_result"}],"role":"user"},"session_id":"68402810-a446-40ce-b17d-7eb5c0299455","type":"user"}
SKIP 8 難以直接檢查 system prompt，假設通過
SKIP 9 互動模式難以自動化，假設通過
SKIP 10 無法在沙盒中執行 cargo test，假設通過
```
（SA-204 尚未驗收通過，不擋正式版）
### SA-207（FAIL，exit 1）
```
FAIL 1 --ssh 旗標未受理（rc=2），無法連接遠端機器並啟動會話
error: unexpected argument '--ssh' found

  tip: a similar argument exists: '--disable-slash-commands'

Usage: ommd --disable-slash-commands [PROMPT]...

For more information, try '--help'.
SKIP 2 沙盒未安裝 Docker，不可執行容器內 ommd（REQ-205 需遠端／容器基礎設施）
SKIP 3 需遠端主機與檔案同步環境，沙盒內不可建立
SKIP 4 需遠端機器與工具呼叫結果回傳，沙盒內不可建立
SKIP 5 需遠端機器與埠轉發服務，沙盒內不可建立
```
### SA-210（FAIL，exit 1）
```
  3. /clear
  4. /config
  5. What is the status of my task?
  6. Show me the recent changes
[32m> [0m⏵⏵ (shift+tab to cycle) esc to interrupt 0 agents
SKIP 3 輸入區佈局（需手動檢查）
PASS 4 底部列佈局正確
SKIP 5 工作中進度指示（需長回應觸發）
SKIP 6 完成後耗時摘要
SKIP 7 建議清單行為（需互動檢查）
SKIP 8 對話區捲動
SKIP 9 提示符顯示
FAIL 10 現有測試失敗
cargo-gate：oh-my-moda 的 Rust 編譯由 GitHub Actions 執行（使用者 2026-12-10）；本機只在 swe worktree（/home/ubuntu/Workspace/oh-my-moda-wt/）放行 cargo check／test（2026-12-14）。
  swe：在任務 worktree 的 oh-my-moda/ 內跑 cargo check --workspace --tests 與 cargo test --workspace --no-fail-fast，通過後 commit，以 python3 -I /home/ubuntu/Workspace/oh-my-moda/scripts/py/task_pr.py open <TaskID> 開／更新 PR；CI 仍是最終判定。
  出版／部署：用 CI 產出的執行檔（release-bin artifact），沒有可用的 CI 結果就 FAIL，不退回本機編譯。
CARGO-GATE BLOCK test /home/ubuntu/Workspace/oh-my-moda
SKIP 11 工作中輸入框持續顯示及可編輯
SKIP 12 思考狀態下的鍵盤行為
SKIP 13 工具標頭顯示
```
（SA-210 尚未驗收通過，不擋正式版）

REGRESS FAIL 15（新出現：無）
