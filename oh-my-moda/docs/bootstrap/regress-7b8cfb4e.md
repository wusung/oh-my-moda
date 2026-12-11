# 驗收回歸 7b8cfb4e（/home/ubuntu/.cargo/bin/ommd 0.5.0-rc.1；2026-12-12 07:17:15；沙盒 /home/ubuntu/Workspace/ommd-sandbox/20261212-071651）
上一份：oh-my-moda/docs/bootstrap/regress-d7467374.md。腳本：/home/ubuntu/Workspace/oh-my-moda/oh-my-moda/tests/acceptance（21 支）。

| Task | 結果 | PASS | FAIL | SKIP | 耗時 | 腳本 commit |
|---|---|---|---|---|---|---|
| D-005 | FAIL | 7 | 1 | 1 | 1s | 2476e1cb |
| D-018 | FAIL | 1 | 5 | 0 | 1s | ff239639 |
| D-023 | FAIL | 2 | 1 | 5 | 2s | fb349075 |
| SA-001 | FAIL | 0 | 7 | 0 | 1s | 46415645 |
| SA-011 | PASS | 6 | 0 | 0 | 0s | 7eac209b |
| SA-013 | PASS | 4 | 0 | 1 | 0s | 2f4f76d4 |
| SA-016 | FAIL | 0 | 6 | 1 | 0s | 4b58a20a |
| SA-018 | FAIL | 4 | 1 | 0 | 1s | dde2bac8 |
| SA-061 | PASS | 4 | 0 | 0 | 0s | c2413f1d |
| SA-062 | FAIL | 2 | 5 | 0 | 1s | 9c171e70 |
| SA-063 | FAIL | 8 | 2 | 0 | 1s | ffba20a1 |
| SA-153 | FAIL | 5 | 10 | 1 | 1s | 1b244669 |
| SA-200 | FAIL | 2 | 1 | 6 | 2s | 373009e0 |
| SA-202 | FAIL | 0 | 5 | 4 | 1s | 885b993d |
| SA-203 | FAIL | 0 | 2 | 7 | 0s | 5d0c67d9 |
| SA-204 | FAIL | 0 | 18 | 3 | 1s | db896e90 |
| SA-205 | PASS | 2 | 0 | 1 | 5s | 972bb68b |
| SA-206 | PASS | 2 | 0 | 2 | 1s | 2524cbde |
| SA-207 | FAIL | 2 | 1 | 1 | 0s | 5a9fa540 |
| SA-210 | FAIL | 2 | 2 | 9 | 3s | 8266b269 |
| SA-212 | PASS | 3 | 0 | 1 | 0s | 9ce04998 |

## 失敗明細
### D-005（FAIL，exit 1）
```
PASS 1 --settings flag accepted
PASS 1 --setting-sources flag accepted
FAIL 2 cargo test --workspace 失敗
cargo-gate：oh-my-moda 的 Rust 編譯一律由 GitHub Actions 執行（使用者 2026-12-10），本機不跑 cargo build／check／test／install／clippy。
  swe：改完直接 commit，在任務 worktree 內以 python3 -I /home/ubuntu/Workspace/oh-my-moda/scripts/py/task_pr.py open <TaskID> 開／更新 PR；build、test、clippy 由 CI 判定，失敗會寫退回單（<ID>-verify-fail.md）再修。
  出版／部署：用 CI 產出的執行檔（release-bin artifact），沒有可用的 CI 結果就 FAIL，不退回本機編譯。
CARGO-GATE BLOCK test /home/ubuntu/Workspace/oh-my-moda/oh-my-moda
PASS 3 環境變數 OMD_NO_PROGRESS_LIMIT 和 OMD_MAX_ITERATIONS 被接受
SKIP 4 D-006 行為未測試（依賴模型端點）
PASS 5 --print false 被接受
PASS 5 --output-format stream-json 被接受
PASS 5 --print json（非布林）被接受（可能被視為字串）
PASS 5 OMD_NONINTERACTIVE=1 被接受
```
### D-018（FAIL，exit 1）
```
cargo-gate：oh-my-moda 的 Rust 編譯一律由 GitHub Actions 執行（使用者 2026-12-10），本機不跑 cargo build／check／test／install／clippy。
  swe：改完直接 commit，在任務 worktree 內以 python3 -I /home/ubuntu/Workspace/oh-my-moda/scripts/py/task_pr.py open <TaskID> 開／更新 PR；build、test、clippy 由 CI 判定，失敗會寫退回單（<ID>-verify-fail.md）再修。
  出版／部署：用 CI 產出的執行檔（release-bin artifact），沒有可用的 CI 結果就 FAIL，不退回本機編譯。
CARGO-GATE BLOCK test /home/ubuntu/Workspace/ommd-sandbox/20261212-071651/oh-my-moda
FAIL 3 session 結束後 ECHO 恢復
cargo-gate：oh-my-moda 的 Rust 編譯一律由 GitHub Actions 執行（使用者 2026-12-10），本機不跑 cargo build／check／test／install／clippy。
  swe：改完直接 commit，在任務 worktree 內以 python3 -I /home/ubuntu/Workspace/oh-my-moda/scripts/py/task_pr.py open <TaskID> 開／更新 PR；build、test、clippy 由 CI 判定，失敗會寫退回單（<ID>-verify-fail.md）再修。
  出版／部署：用 CI 產出的執行檔（release-bin artifact），沒有可用的 CI 結果就 FAIL，不退回本機編譯。
CARGO-GATE BLOCK test /home/ubuntu/Workspace/ommd-sandbox/20261212-071651/oh-my-moda
FAIL 4 --print／非 tty 路徑行為不變
cargo-gate：oh-my-moda 的 Rust 編譯一律由 GitHub Actions 執行（使用者 2026-12-10），本機不跑 cargo build／check／test／install／clippy。
  swe：改完直接 commit，在任務 worktree 內以 python3 -I /home/ubuntu/Workspace/oh-my-moda/scripts/py/task_pr.py open <TaskID> 開／更新 PR；build、test、clippy 由 CI 判定，失敗會寫退回單（<ID>-verify-fail.md）再修。
  出版／部署：用 CI 產出的執行檔（release-bin artifact），沒有可用的 CI 結果就 FAIL，不退回本機編譯。
CARGO-GATE BLOCK test /home/ubuntu/Workspace/ommd-sandbox/20261212-071651/oh-my-moda
FAIL 5 cargo test --workspace 全套 0 failed
cargo-gate：oh-my-moda 的 Rust 編譯一律由 GitHub Actions 執行（使用者 2026-12-10），本機不跑 cargo build／check／test／install／clippy。
  swe：改完直接 commit，在任務 worktree 內以 python3 -I /home/ubuntu/Workspace/oh-my-moda/scripts/py/task_pr.py open <TaskID> 開／更新 PR；build、test、clippy 由 CI 判定，失敗會寫退回單（<ID>-verify-fail.md）再修。
  出版／部署：用 CI 產出的執行檔（release-bin artifact），沒有可用的 CI 結果就 FAIL，不退回本機編譯。
CARGO-GATE BLOCK test /home/ubuntu/Workspace/ommd-sandbox/20261212-071651/oh-my-moda
PASS 6 PTY 測試納入測試套件並在此環境可跑
```
（D-018 尚未驗收通過，不擋正式版）
### D-023（FAIL，exit 1）
```
go
/exit
warning: 已從 ~/.claude/settings.json 讀取後備設定；請改用 ~/.ommd/settings.json（或 OMMD_SETTINGS_FILE 指定路徑）
warning: settings model "opus" 是內建別名，但環境變數 OMMD_DEFAULT_OPUS_MODEL 未設定；以原字面值送出
ommd: warning: auto permission prompts are in effect (--permission-prompts auto): all tool calls are auto-approved; ommd has NO sandbox and NO path isolation — readable paths outside the cwd (including ~/.config/ credential paths) are NOT protected.
ommd: no API key configured for model endpoint host 127.0.0.1: set model.api_key, OMMD_AUTH_TOKEN or OMMD_API_KEY
FAIL 1 未符合 AC-200-01 要求：未找到 ● Bash( 標頭或包含 Manual 模式
go
/exit
warning: 已從 ~/.claude/settings.json 讀取後備設定；請改用 ~/.ommd/settings.json（或 OMMD_SETTINGS_FILE 指定路徑）
warning: settings model "opus" 是內建別名，但環境變數 OMMD_DEFAULT_OPUS_MODEL 未設定；以原字面值送出
ommd: warning: auto permission prompts are in effect (--permission-prompts auto): all tool calls are auto-approved; ommd has NO sandbox and NO path isolation — readable paths outside the cwd (including ~/.config/ credential paths) are NOT protected.
ommd: no API key configured for model endpoint host 127.0.0.1: set model.api_key, OMMD_AUTH_TOKEN or OMMD_API_KEY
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
FAIL 3 編輯檔案
warning: 已從 ~/.claude/settings.json 讀取後備設定；請改用 ~/.ommd/settings.json（或 OMMD_SETTINGS_FILE 指定路徑）
warning: settings model "opus" 是內建別名，但環境變數 OMMD_DEFAULT_OPUS_MODEL 未設定；以原字面值送出
ommd: no API key configured for model endpoint host 127.0.0.1: set model.api_key, OMMD_AUTH_TOKEN or OMMD_API_KEY
FAIL 4 執行系統指令
warning: 已從 ~/.claude/settings.json 讀取後備設定；請改用 ~/.ommd/settings.json（或 OMMD_SETTINGS_FILE 指定路徑）
warning: settings model "opus" 是內建別名，但環境變數 OMMD_DEFAULT_OPUS_MODEL 未設定；以原字面值送出
ommd: no API key configured for model endpoint host 127.0.0.1: set model.api_key, OMMD_AUTH_TOKEN or OMMD_API_KEY
FAIL 5 列出匹配的檔案路徑
warning: 已從 ~/.claude/settings.json 讀取後備設定；請改用 ~/.ommd/settings.json（或 OMMD_SETTINGS_FILE 指定路徑）
warning: settings model "opus" 是內建別名，但環境變數 OMMD_DEFAULT_OPUS_MODEL 未設定；以原字面值送出
ommd: no API key configured for model endpoint host 127.0.0.1: set model.api_key, OMMD_AUTH_TOKEN or OMMD_API_KEY
FAIL 6 找到包含關鍵字的行
warning: 已從 ~/.claude/settings.json 讀取後備設定；請改用 ~/.ommd/settings.json（或 OMMD_SETTINGS_FILE 指定路徑）
warning: settings model "opus" 是內建別名，但環境變數 OMMD_DEFAULT_OPUS_MODEL 未設定；以原字面值送出
ommd: no API key configured for model endpoint host 127.0.0.1: set model.api_key, OMMD_AUTH_TOKEN or OMMD_API_KEY
FAIL 7 擷取網頁內容
warning: 已從 ~/.claude/settings.json 讀取後備設定；請改用 ~/.ommd/settings.json（或 OMMD_SETTINGS_FILE 指定路徑）
warning: settings model "opus" 是內建別名，但環境變數 OMMD_DEFAULT_OPUS_MODEL 未設定；以原字面值送出
ommd: no API key configured for model endpoint host 127.0.0.1: set model.api_key, OMMD_AUTH_TOKEN or OMMD_API_KEY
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
[2m2026-12-11T23:16:59.262112Z[0m [35mTRACE[0m [2mommd::app[0m[2m:[0m Verbose mode enabled
ommd: note: --print is non-interactive; tool calls denied by default (override: --permission-prompts auto|user|deny)
warning: 已從 ~/.claude/settings.json 讀取後備設定；請改用 ~/.ommd/settings.json（或 OMMD_SETTINGS_FILE 指定路徑）
warning: settings model "opus" 是內建別名，但環境變數 OMMD_DEFAULT_OPUS_MODEL 未設定；以原字面值送出
warning: settings model "opus" 是內建別名，但環境變數 OMMD_DEFAULT_OPUS_MODEL 未設定；以原字面值送出
PASS 5 verbose模式輸出較長（正常：484 字元 vs verbose：583 字元）
```
### SA-062（FAIL，exit 1）
```
warning: settings model "opus" 是內建別名，但環境變數 OMMD_DEFAULT_OPUS_MODEL 未設定；以原字面值送出
Session not found: dummy1
FAIL 3a agents does not show stopped
warning: 已從 ~/.claude/settings.json 讀取後備設定；請改用 ~/.ommd/settings.json（或 OMMD_SETTINGS_FILE 指定路徑）
warning: settings model "opus" 是內建別名，但環境變數 OMMD_DEFAULT_OPUS_MODEL 未設定；以原字面值送出
No background sessions.
warning: 已從 ~/.claude/settings.json 讀取後備設定；請改用 ~/.ommd/settings.json（或 OMMD_SETTINGS_FILE 指定路徑）
warning: settings model "opus" 是內建別名，但環境變數 OMMD_DEFAULT_OPUS_MODEL 未設定；以原字面值送出
Session not found: dummy1
PASS 4a rm succeeded and session not listed
Error: session not found: dummy1
FAIL 4b --resume failed
warning: 已從 ~/.claude/settings.json 讀取後備設定；請改用 ~/.ommd/settings.json（或 OMMD_SETTINGS_FILE 指定路徑）
warning: settings model "opus" 是內建別名，但環境變數 OMMD_DEFAULT_OPUS_MODEL 未設定；以原字面值送出
Respawned 0 sessions
PASS 5 respawn --all succeeded
warning: 已從 ~/.claude/settings.json 讀取後備設定；請改用 ~/.ommd/settings.json（或 OMMD_SETTINGS_FILE 指定路徑）
warning: settings model "opus" 是內建別名，但環境變數 OMMD_DEFAULT_OPUS_MODEL 未設定；以原字面值送出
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
Validating plugin: /home/ubuntu/Workspace/ommd-sandbox/20261212-071651/invalid.json
✗ Plugin '/home/ubuntu/Workspace/ommd-sandbox/20261212-071651/invalid.json' validation failed: plugin path /home/ubuntu/Workspace/ommd-sandbox/20261212-071651/invalid.json is a file but not a .zip archive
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
（SA-153 尚未驗收通過，不擋正式版）
### SA-200（FAIL，exit 1）
```
/exit
warning: 已從 ~/.claude/settings.json 讀取後備設定；請改用 ~/.ommd/settings.json（或 OMMD_SETTINGS_FILE 指定路徑）
warning: settings model "opus" 是內建別名，但環境變數 OMMD_DEFAULT_OPUS_MODEL 未設定；以原字面值送出
ommd: warning: auto permission prompts are in effect (--permission-prompts auto): all tool calls are auto-approved; ommd has NO sandbox and NO path isolation — readable paths outside the cwd (including ~/.config/ credential paths) are NOT protected.
ommd: no API key configured for model endpoint host 127.0.0.1: set model.api_key, OMMD_AUTH_TOKEN or OMMD_API_KEY
FAIL 1 未符合 AC-200-01 要求：未找到 ● Bash( 標頭或包含 Manual 模式
go
/exit
warning: 已從 ~/.claude/settings.json 讀取後備設定；請改用 ~/.ommd/settings.json（或 OMMD_SETTINGS_FILE 指定路徑）
warning: settings model "opus" 是內建別名，但環境變數 OMMD_DEFAULT_OPUS_MODEL 未設定；以原字面值送出
ommd: warning: auto permission prompts are in effect (--permission-prompts auto): all tool calls are auto-approved; ommd has NO sandbox and NO path isolation — readable paths outside the cwd (including ~/.config/ credential paths) are NOT protected.
ommd: no API key configured for model endpoint host 127.0.0.1: set model.api_key, OMMD_AUTH_TOKEN or OMMD_API_KEY
SKIP 2 需要建立 >10 行輸出條件，原始碼證據：見 d023_interactive_tool_rendering.rs 測試
SKIP 3 需要建立錯誤條件，原始碼證據：見 d023_interactive_tool_rendering.rs 測試
SKIP 4 需要時間相關測試，原始碼證據：見 d023_interactive_tool_rendering.rs 測試
SKIP 5 需要兩個工具呼叫條件，原始碼證據：見 d023_interactive_tool_rendering.rs 測試
PASS 6 --print 輸出無 ●、⎿ 或 ANSI 轉義字元
SKIP 7 需要模型端點正常運作，原始碼證據：見 d023_interactive_tool_rendering.rs 測試
SKIP 8 由 platform 負責的編譯測試
PASS 9 非 TTY 輸出無 ●、⎿ 或 spinner 清除字元
```
（SA-200 尚未驗收通過，不擋正式版）
### SA-202（FAIL，exit 1）
```
FAIL 1 tools list mismatch. expected: bash, create_subagent, get_subagent, list_subagents, terminate_subagent, agent, memory, mcp, got: 
FAIL 2 檔案未被正確修改
alpha
FAIL 2 未觀察到 Read 與 Edit/Write 呼叫
ommd: note: --print is non-interactive; tool calls denied by default (override: --permission-prompts auto|user|deny)
warning: 已從 ~/.claude/settings.json 讀取後備設定；請改用 ~/.ommd/settings.json（或 OMMD_SETTINGS_FILE 指定路徑）
warning: settings model "opus" 是內建別名，但環境變數 OMMD_DEFAULT_OPUS_MODEL 未設定；以原字面值送出
warning: settings model "opus" 是內建別名，但環境變數 OMMD_DEFAULT_OPUS_MODEL 未設定；以原字面值送出
{"claude_code_version":"0.5.0-rc.1","cwd":"/home/ubuntu/Workspace/ommd-sandbox/20261212-071651","model":"opus","session_id":"e42d6adf-824f-4c8e-84a3-cde6de26abfe","subtype":"init","tools":["bash","create_subagent","get_subagent","list_subagents","terminate_subagent","agent","memory","mcp"],"type":"system"}
{"duration_api_ms":19,"duration_ms":19,"is_error":true,"num_turns":0,"result":"no API key configured for model endpoint host 127.0.0.1: set model.api_key, OMMD_AUTH_TOKEN or OMMD_API_KEY","session_id":"e42d6adf-824f-4c8e-84a3-cde6de26abfe","subtype":"error_during_execution","total_cost_usd":0.0,"type":"result","usage":{"cache_creation_input_tokens":0,"cache_read_input_tokens":0,"input_tokens":0,"output_tokens":0}}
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
warning: settings model "opus" 是內建別名，但環境變數 OMMD_DEFAULT_OPUS_MODEL 未設定；以原字面值送出
warning: settings model "opus" 是內建別名，但環境變數 OMMD_DEFAULT_OPUS_MODEL 未設定；以原字面值送出
ommd: no API key configured for model endpoint host 127.0.0.1: set model.api_key, OMMD_AUTH_TOKEN or OMMD_API_KEY
SKIP 7 幫助中未找到 Shift+Tab 相關說明（可能因功能未實作）
SKIP 8 docs/usage.md 不存在
SKIP 9 由 platform 負責的回歸測試
```
（SA-203 尚未驗收通過，不擋正式版）
### SA-204（FAIL，exit 1）
```
FAIL 5 exit code 不為 2，實際 0
FAIL 5 stderr 未列出有效名稱
ommd: note: --print is non-interactive; tool calls denied by default (override: --permission-prompts auto|user|deny)
ommd: no API key configured for model endpoint host 127.0.0.1: set model.api_key, OMMD_AUTH_TOKEN or OMMD_API_KEY
FAIL 6a 預設模式未完成任務
ommd: note: --print is non-interactive; tool calls denied by default (override: --permission-prompts auto|user|deny)
ommd: no API key configured for model endpoint host 127.0.0.1: set model.api_key, OMMD_AUTH_TOKEN or OMMD_API_KEY
FAIL 6a 檔案未被修改
foo bar baz
FAIL 6b --tools default 未觸發專用工具呼叫
ommd: note: --print is non-interactive; tool calls denied by default (override: --permission-prompts auto|user|deny)
{"claude_code_version":"0.5.0-rc.1","cwd":"/home/ubuntu/Workspace/ommd-sandbox/20261212-071651","model":"moda","session_id":"5a282d3d-1316-4200-a4c7-2ef24a916796","subtype":"init","tools":["bash","read","write","edit","glob","grep","webfetch","create_subagent","get_subagent","list_subagents","terminate_subagent","agent","memory","mcp"],"type":"system"}
{"duration_api_ms":20,"duration_ms":20,"is_error":true,"num_turns":0,"result":"no API key configured for model endpoint host 127.0.0.1: set model.api_key, OMMD_AUTH_TOKEN or OMMD_API_KEY","session_id":"5a282d3d-1316-4200-a4c7-2ef24a916796","subtype":"error_during_execution","total_cost_usd":0.0,"type":"result","usage":{"cache_creation_input_tokens":0,"cache_read_input_tokens":0,"input_tokens":0,"output_tokens":0}}
FAIL 6b --tools default 未完成任務
ommd: note: --print is non-interactive; tool calls denied by default (override: --permission-prompts auto|user|deny)
{"claude_code_version":"0.5.0-rc.1","cwd":"/home/ubuntu/Workspace/ommd-sandbox/20261212-071651","model":"moda","session_id":"5a282d3d-1316-4200-a4c7-2ef24a916796","subtype":"init","tools":["bash","read","write","edit","glob","grep","webfetch","create_subagent","get_subagent","list_subagents","terminate_subagent","agent","memory","mcp"],"type":"system"}
{"duration_api_ms":20,"duration_ms":20,"is_error":true,"num_turns":0,"result":"no API key configured for model endpoint host 127.0.0.1: set model.api_key, OMMD_AUTH_TOKEN or OMMD_API_KEY","session_id":"5a282d3d-1316-4200-a4c7-2ef24a916796","subtype":"error_during_execution","total_cost_usd":0.0,"type":"result","usage":{"cache_creation_input_tokens":0,"cache_read_input_tokens":0,"input_tokens":0,"output_tokens":0}}
SKIP 8 難以直接檢查 system prompt，假設通過
SKIP 9 互動模式難以自動化，假設通過
SKIP 10 無法在沙盒中執行 cargo test，假設通過
```
（SA-204 尚未驗收通過，不擋正式版）
### SA-207（FAIL，exit 1）
```
PASS 1 cloud session created with ID: f32f4a85-109b-4844-a60a-83eb0419a24c
FAIL 2 failed to attach to existing session
warning: --print with a value is deprecated; use 'ommd -p "<prompt>"' instead (removal planned for 0.3.0)
Cloud 功能: 正在透過 session ID 附加至雲端會話: f32f4a85-109b-4844-a60a-83eb0419a24c
Session: f32f4a85-109b-4844-a60a-83eb0419a24c (loaded for cloud)
ommd: note: --print is non-interactive; tool calls denied by default (override: --permission-prompts auto|user|deny)
ommd: no API key configured for model endpoint host 127.0.0.1: set model.api_key, OMMD_AUTH_TOKEN or OMMD_API_KEY
SKIP 3 attachment via URL (requires real cloud URL)
Cloud 功能: 正在建立新雲端會話，說明: invalid-session-id
PASS 4 invalid session ID properly rejected with error message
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
cargo-gate：oh-my-moda 的 Rust 編譯一律由 GitHub Actions 執行（使用者 2026-12-10），本機不跑 cargo build／check／test／install／clippy。
  swe：改完直接 commit，在任務 worktree 內以 python3 -I /home/ubuntu/Workspace/oh-my-moda/scripts/py/task_pr.py open <TaskID> 開／更新 PR；build、test、clippy 由 CI 判定，失敗會寫退回單（<ID>-verify-fail.md）再修。
  出版／部署：用 CI 產出的執行檔（release-bin artifact），沒有可用的 CI 結果就 FAIL，不退回本機編譯。
CARGO-GATE BLOCK test /home/ubuntu/Workspace/oh-my-moda
SKIP 11 工作中輸入框持續顯示及可編輯
SKIP 12 思考狀態下的鍵盤行為
SKIP 13 工具標頭顯示
```
（SA-210 尚未驗收通過，不擋正式版）

REGRESS FAIL 15（新出現：D-005 ）
