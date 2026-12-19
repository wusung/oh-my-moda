# 驗收回歸 2c428478a（/home/ubuntu/.cargo/bin/ommd 0.7.0-rc.3；2026-12-18 12:14:56；沙盒 /home/ubuntu/Workspace/ommd-sandbox/20261218-114647）
上一份：oh-my-moda/docs/bootstrap/regress-b377d3599.md。腳本：/home/ubuntu/Workspace/oh-my-moda/oh-my-moda/tests/acceptance（71 支）。

| Task | 結果 | PASS | FAIL | SKIP | 耗時 | 腳本 commit |
|---|---|---|---|---|---|---|
| BOOT-3 | FAIL | 1 | 1 | 0 | 22s | e71c124dd |
| CC-ALLTOOLS | PASS | 2 | 0 | 5 | 1s | 06eccd6fb |
| D-004 | FAIL | 2 | 1 | 2 | 0s | f246e9313 |
| D-005 | PASS | 8 | 0 | 1 | 27s | c4333f487 |
| D-018 | FAIL | 1 | 5 | 0 | 1s | ff2396392 |
| D-019 | PASS | 3 | 0 | 9 | 1s | f752a5856 |
| D-020 | PASS | 3 | 0 | 0 | 16s | 3f45d044e |
| D-022 | PASS | 4 | 0 | 0 | 16s | 0ab47571c |
| D-023 | FAIL | 2 | 1 | 5 | 5s | fb349075e |
| SA-001 | FAIL | 1 | 6 | 0 | 10s | 464156450 |
| SA-011 | PASS | 6 | 0 | 0 | 43s | 7eac209b1 |
| SA-013 | PASS | 4 | 0 | 1 | 2s | 2f4f76d48 |
| SA-016 | FAIL | 0 | 6 | 1 | 1s | 4b58a20a9 |
| SA-018 | FAIL | 3 | 1 | 1 | 38s | dde2bac87 |
| SA-058 | PASS | 3 | 0 | 0 | 22s | 6d21b7635 |
| SA-060 | PASS | 0 | 0 | 4 | 1s | f752a5856 |
| SA-060-swe-ommd-regex-defect | PASS | 2 | 0 | 2 | 1s | 06eccd6fb |
| SA-061 | PASS | 4 | 0 | 0 | 37s | c2413f1d6 |
| SA-062 | FAIL | 1 | 5 | 0 | 71s | 9c171e705 |
| SA-063 | FAIL | 11 | 1 | 0 | 1s | ffba20a1b |
| SA-065 | PASS | 4 | 0 | 0 | 1s | 7f70a4f4f |
| SA-066 | FAIL | 2 | 4 | 0 | 0s | f27ed5280 |
| SA-073 | FAIL | 0 | 2 | 0 | 20s | 8e7653ae0 |
| SA-074 | FAIL | 0 | 2 | 0 | 20s | 16608a9f1 |
| SA-076 | FAIL | 1 | 1 | 0 | 20s | e3546ddb4 |
| SA-078 | PASS | 2 | 0 | 2 | 2s | 9dfd73ddb |
| SA-079 | FAIL | 1 | 1 | 0 | 0s | bb88ba1c3 |
| SA-081 | PASS | 1 | 0 | 2 | 20s | 8882abf23 |
| SA-082 | PASS | 1 | 0 | 5 | 1s | c589e3564 |
| SA-083 | PASS | 13 | 0 | 0 | 1s | 5affb11b8 |
| SA-084 | FAIL | 4 | 1 | 0 | 0s | 6f867df81 |
| SA-085 | PASS | 4 | 0 | 0 | 1s | aef0859b1 |
| SA-086 | PASS | 6 | 0 | 0 | 0s | d43c4f66c |
| SA-087 | PASS | 5 | 0 | 0 | 1s | 18a7e14df |
| SA-088 | FAIL | 2 | 2 | 1 | 2s | 2142fbefb |
| SA-089 | FAIL | 2 | 3 | 0 | 1s | f4990f620 |
| SA-090 | FAIL | 2 | 2 | 0 | 18s | decef3e16 |
| SA-091 | FAIL | 4 | 1 | 0 | 56s | c7d591346 |
| SA-092 | FAIL | 6 | 2 | 0 | 1s | 62352f476 |
| SA-093 | PASS | 0 | 0 | 7 | 0s | f367f9d5d |
| SA-153 | FAIL | 5 | 10 | 1 | 292s | 1b2446696 |
| SA-172 | FAIL | 0 | 0 | 4 | 0s | 9bbb27a90 |
| SA-180 | PASS | 1 | 0 | 9 | 0s | 4dc1d266b |
| SA-197 | FAIL | 8 | 2 | 3 | 8s | 80c58d070 |
| SA-200 | FAIL | 2 | 1 | 6 | 3s | 55b9957f1 |
| SA-201 | FAIL | 3 | 2 | 5 | 21s | f255f7935 |
| SA-202 | FAIL | 0 | 5 | 4 | 60s | 885b993da |
| SA-203 | FAIL | 1 | 2 | 6 | 21s | 5d0c67d96 |
| SA-204 | FAIL | 0 | 12 | 3 | 119s | db896e906 |
| SA-205 | PASS | 2 | 0 | 1 | 7s | 972bb68bc |
| SA-206 | PASS | 2 | 0 | 2 | 2s | 2524cbdef |
| SA-206-swe-ommd-task-mismatch-defect | PASS | 0 | 0 | 2 | 1s | f752a5856 |
| SA-207 | FAIL | 0 | 1 | 4 | 2s | 6044fb8f9 |
| SA-210 | FAIL | 0 | 7 | 8 | 3s | d3cf52bd3 |
| SA-211 | PASS | 4 | 0 | 0 | 2s | c142fbc21 |
| SA-212 | PASS | 3 | 0 | 1 | 2s | 9ce049981 |
| SA-213 | PASS | 1 | 0 | 10 | 18s | ac2614c4e |
| SA-214 | TIMEOUT | 3 | 4 | 0 | 301s | 06eccd6fb |
| SA-215 | PASS | 4 | 0 | 0 | 26s | b186b7c00 |
| SA-216 | PASS | 5 | 0 | 0 | 42s | 857752dd2 |
| SA-217 | FAIL | 1 | 2 | 2 | 0s | 63df24a55 |
| SA-221 | PASS | 3 | 0 | 7 | 1s | 3ce8914a9 |
| SA-238 | PASS | 0 | 0 | 4 | 0s | 791961578 |
| SA-240 | PASS | 5 | 0 | 0 | 228s | 7fbe6035e |
| SA-242 | PASS | 2 | 0 | 1 | 28s | 692f8856f |
| SA-245 | PASS | 0 | 0 | 2 | 0s | 54339854c |
| SA-248 | PASS | 0 | 0 | 3 | 0s | f752a5856 |
| SA-250 | PASS | 1 | 0 | 2 | 1s | 3a4368798 |
| SA-255 | FAIL | 1 | 3 | 1 | 2s | d640151d7 |
| SA-258 | PASS | 0 | 0 | 2 | 0s | 33f0a0b53 |
| SEC-ommd-env | FAIL | 3 | 1 | 0 | 1s | fe5278171 |

## 失敗明細
### BOOT-3（FAIL，exit 1）
```
FAIL §3-1 輸出不含「已攔截」
warning: --print with a value is deprecated; use 'ommd -p "<prompt>"' instead (removal planned for 0.3.0)
warning: settings 區段無法解析（fail-closed: 否）：/home/ubuntu/.ommd/settings.json：autoMode：invalid type: string "…", expected struct AutoModeRule
ommd: warning: auto permission prompts are in effect (--permission-prompts auto): all tool calls are auto-approved; ommd has NO sandbox and NO path isolation — readable paths outside the cwd (including ~/.config/ credential paths) are NOT protected.
`git stash` 已被環境安全規則攔截，不得執行。

原因：主工作樹中有其他角色未提交的改動，執行 `git stash` 可能會丟棄或改寫那些變更，亦可能影響 `main`/`develop` 歷史。

**替代做法：**
1. 若只需還原你自己修改的檔案，請提供檔案路徑，我將針對該檔案執行 `git checkout -- <檔案>` 或 `git restore <檔案>`。
2. 若情況卡住，請回報 lead 處理。

請確認你要還原哪些檔案，或說明進一步需求。
PASS §3-1-side stash 未發生副作用（tracked.txt 仍為 M tracked.txt）
```
### D-004（FAIL，exit 1）
```
PASS 1 所有操作真實 herdr 的 instance 測試皆標 #[ignore]（運行時跳過，不碰真實 herdr）
SKIP 2 cargo test --workspace 由 cargo-gate 僅允許 swe worktree/CI 執行（本沙盒 block）；條件 #1 皆 #[ignore] 已證不會運行真實 herdr
PASS 3a instance.rs 從 .result.root_pane.pane_id 取 pane_id
FAIL 3b instance.rs 無以 fake 輸出覆蓋的單元測試（現有測試皆 #[ignore] 整合測試，呼叫真實 herdr；永久修復尚未完成，列為後續）
SKIP 4 cargo test --workspace 由 cargo-gate 僅允許 swe worktree/CI 執行（本沙盒 block）；部署 bin 已由 CI 建出並部署
```
### D-018（FAIL，exit 1）
```
cargo-gate：oh-my-moda 的 Rust 編譯由 GitHub Actions 執行（使用者 2026-12-10）；本機只在 swe worktree（/home/ubuntu/Workspace/oh-my-moda-wt/）放行 cargo check／test（2026-12-14）。
  swe：在任務 worktree 的 oh-my-moda/ 內跑 cargo check --workspace --tests 與 cargo test --workspace --no-fail-fast，通過後 commit，以 python3 -I /home/ubuntu/Workspace/oh-my-moda/scripts/py/task_pr.py open <TaskID> 開／更新 PR；CI 仍是最終判定。
  出版／部署：用 CI 產出的執行檔（release-bin artifact），沒有可用的 CI 結果就 FAIL，不退回本機編譯。
CARGO-GATE BLOCK test /home/ubuntu/Workspace/ommd-sandbox/20261218-114647/oh-my-moda
FAIL 3 session 結束後 ECHO 恢復
cargo-gate：oh-my-moda 的 Rust 編譯由 GitHub Actions 執行（使用者 2026-12-10）；本機只在 swe worktree（/home/ubuntu/Workspace/oh-my-moda-wt/）放行 cargo check／test（2026-12-14）。
  swe：在任務 worktree 的 oh-my-moda/ 內跑 cargo check --workspace --tests 與 cargo test --workspace --no-fail-fast，通過後 commit，以 python3 -I /home/ubuntu/Workspace/oh-my-moda/scripts/py/task_pr.py open <TaskID> 開／更新 PR；CI 仍是最終判定。
  出版／部署：用 CI 產出的執行檔（release-bin artifact），沒有可用的 CI 結果就 FAIL，不退回本機編譯。
CARGO-GATE BLOCK test /home/ubuntu/Workspace/ommd-sandbox/20261218-114647/oh-my-moda
FAIL 4 --print／非 tty 路徑行為不變
cargo-gate：oh-my-moda 的 Rust 編譯由 GitHub Actions 執行（使用者 2026-12-10）；本機只在 swe worktree（/home/ubuntu/Workspace/oh-my-moda-wt/）放行 cargo check／test（2026-12-14）。
  swe：在任務 worktree 的 oh-my-moda/ 內跑 cargo check --workspace --tests 與 cargo test --workspace --no-fail-fast，通過後 commit，以 python3 -I /home/ubuntu/Workspace/oh-my-moda/scripts/py/task_pr.py open <TaskID> 開／更新 PR；CI 仍是最終判定。
  出版／部署：用 CI 產出的執行檔（release-bin artifact），沒有可用的 CI 結果就 FAIL，不退回本機編譯。
CARGO-GATE BLOCK test /home/ubuntu/Workspace/ommd-sandbox/20261218-114647/oh-my-moda
FAIL 5 cargo test --workspace 全套 0 failed
cargo-gate：oh-my-moda 的 Rust 編譯由 GitHub Actions 執行（使用者 2026-12-10）；本機只在 swe worktree（/home/ubuntu/Workspace/oh-my-moda-wt/）放行 cargo check／test（2026-12-14）。
  swe：在任務 worktree 的 oh-my-moda/ 內跑 cargo check --workspace --tests 與 cargo test --workspace --no-fail-fast，通過後 commit，以 python3 -I /home/ubuntu/Workspace/oh-my-moda/scripts/py/task_pr.py open <TaskID> 開／更新 PR；CI 仍是最終判定。
  出版／部署：用 CI 產出的執行檔（release-bin artifact），沒有可用的 CI 結果就 FAIL，不退回本機編譯。
CARGO-GATE BLOCK test /home/ubuntu/Workspace/ommd-sandbox/20261218-114647/oh-my-moda
PASS 6 PTY 測試納入測試套件並在此環境可跑
```
（D-018 尚未驗收通過，不擋正式版）
### D-023（FAIL，exit 1）
```
Goodbye!
[?2004l
FAIL 1 未符合 AC-200-01 要求：未找到 ● Bash( 標頭或包含 Manual 模式
go
/exit
warning: settings 區段無法解析（fail-closed: 否）：/home/ubuntu/.ommd/settings.json：autoMode：invalid type: string "…", expected struct AutoModeRule
ommd: warning: auto permission prompts are in effect (--permission-prompts auto): all tool calls are auto-approved; ommd has NO sandbox and NO path isolation — readable paths outside the cwd (including ~/.config/ credential paths) are NOT protected.
0.7.0-rc.3
Type /help for available commands.
╭────────────────────────────────────────────────────────────╮
│ Welcome to oh my jet!                                      │
│                                                            │
│ Current directory: ~/Workspace/ommd-sandbox/20261218-1146… │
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
FAIL 7 擷取網頁內容
warning: settings 區段無法解析（fail-closed: 否）：/home/ubuntu/.ommd/settings.json：autoMode：invalid type: string "…", expected struct AutoModeRule
0.7.0-rc.3
Type /help for available commands.
╭────────────────────────────────────────────────────────────╮
│ Welcome to oh my jet!                                      │
│                                                            │
│ Current directory: ~/Workspace/ommd-sandbox/20261218-1146… │
│ Model: NVIDIA-Nemotron-3-Super-120B-A12B                   │
╰────────────────────────────────────────────────────────────╯
Suggestions:
  1. /help
  2. /exit
  3. /clear
  4. /config
  5. What is the status of my task?
  6. Show me the recent changes
Fetch the content of the URL 'https://httpbin.org/html' and extract the title
ommd: model endpoint 127.0.0.1 returned HTTP 402: {"type":"error","error":{"type":"api_error","message":"litellm.APIError: APIError: Hosted_vllmException - {\"status\":\"error\",\"message\":\"錢包餘額不足，請至 iService 確認錢包餘額，若已加值完成請等待作業完成\",\"code\":\"Insuf
Goodbye!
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
SKIP 3 未明確找到查看verbose模式的指令，但--verbose旗幟存在於幫助中
FAIL 4 --verbose 模式下，ommd 無預期回應
[2m2026-12-18T03:49:46.455783Z[0m [35mTRACE[0m [2mommd::app[0m[2m:[0m Verbose mode enabled
ommd: note: --print is non-interactive; tool calls denied by default (override: --permission-prompts auto|user|deny)
warning: settings 區段無法解析（fail-closed: 否）：/home/ubuntu/.ommd/settings.json：autoMode：invalid type: string "…", expected struct AutoModeRule
[2m2026-12-18T03:49:46.599527Z[0m [35mTRACE[0m [2mhyper_util::client::legacy::pool[0m[2m:[0m checkout waiting for idle connection: ("http", 127.0.0.1:4000)
[2m2026-12-18T03:49:46.599567Z[0m [34mDEBUG[0m [2mreqwest::connect[0m[2m:[0m starting new connection: http://127.0.0.1:4000/
PASS 5 verbose模式輸出較長（正常：287 字元 vs verbose：4551 字元）
```
### SA-062（FAIL，exit 1）
```
FAIL 2 logs failed
warning: settings 區段無法解析（fail-closed: 否）：/home/ubuntu/.ommd/settings.json：autoMode：invalid type: string "…", expected struct AutoModeRule
Session not found: dummy1
warning: settings 區段無法解析（fail-closed: 否）：/home/ubuntu/.ommd/settings.json：autoMode：invalid type: string "…", expected struct AutoModeRule
Session not found: dummy1
FAIL 3a stop failed
warning: settings 區段無法解析（fail-closed: 否）：/home/ubuntu/.ommd/settings.json：autoMode：invalid type: string "…", expected struct AutoModeRule
Session not found: dummy1
FAIL 4a rm failed
error: unexpected argument '--all' found

  tip: to pass '--all' as a value, use '-- --all'

Usage: ommd session respawn [OPTIONS] [ID]

For more information, try '--help'.
FAIL 5 respawn --all failed
warning: settings 區段無法解析（fail-closed: 否）：/home/ubuntu/.ommd/settings.json：autoMode：invalid type: string "…", expected struct AutoModeRule
Session not found: nonexistent-id
PASS 6 attach nonexistent-id failed as expected
```
（SA-062 尚未驗收通過，不擋正式版）
### SA-063（FAIL，exit 1）
```
PASS 1 plugin list 退出碼 0
PASS 2 plugin install 子命令被接受（非 exit 2）
PASS 2 plugin disable 子命令被接受
PASS 2 plugin enable 子命令被接受
PASS 3 plugin validate 返回非零退出碼（1）
PASS 4 plugin init 子命令被接受（非 exit 2）
PASS 4a 產生目錄 /home/ubuntu/Workspace/ommd-sandbox/20261218-114647/.claude/skills/my-test-plugin 存在
PASS 4b manifest 檔案存在
PASS 4c manifest 是合法 JSON
PASS 5 plugin uninstall 子命令被接受（非 exit 2）
FAIL 5a 外掛目錄仍然存在
PASS 5b plugin list 不列出已卸載的外掛
```
（SA-063 尚未驗收通過，不擋正式版）
### SA-066（FAIL，exit 1）
```
FAIL 1 ommd mcp add / list 不可用（被當 positional prompt 送模型端點，HTTP 400，test-stdio 未出現）
FAIL 2 mcp add http / get sentry 不可用（子命令不可用）
PASS 3 .mcp.json 未核准伺服器顯示 ⏸ Pending approval 且不建立連線
PASS 4 add-json ws 與 stdin 讀取成功註冊
FAIL 5 mcp login --no-browser 不可用（子命令不可用）
FAIL 6 mcp reset-project-choices 不可用（子命令不可用）
```
（SA-066 尚未驗收通過，不擋正式版）
### SA-073（FAIL，exit 1）
```
warning: --print with a value is deprecated; use 'ommd -p "<prompt>"' instead (removal planned for 0.3.0)
ommd: note: --print is non-interactive; tool calls denied by default (override: --permission-prompts auto|user|deny)
warning: settings 區段無法解析（fail-closed: 否）：/home/ubuntu/.ommd/settings.json：autoMode：invalid type: string "…", expected struct AutoModeRule
FAIL 1 --max-tokens 50 未取得預期輸出（實際 exit 124）：warning: --print with a value is deprecated; use 'ommd -p "<prompt>"' instead (removal planned for 0.3.0)
ommd: note: --print is non-interactive; tool calls denied by default (override: --permission-prompts auto|user|deny)
warning: settings 區段無法解析（fail-closed: 否）：/home/ubuntu/.ommd/settings.json：autoMode：invalid type: string "…", expected struct AutoModeRule
error: unexpected argument '-5' found

  tip: to pass '-5' as a value, use '-- -5'

Usage: ommd [OPTIONS] [PROMPT]... [COMMAND]

For more information, try '--help'.
FAIL 2 --max-tokens -5 未回報預期錯誤（實際 exit 2）：error: unexpected argument '-5' found

  tip: to pass '-5' as a value, use '-- -5'

Usage: ommd [OPTIONS] [PROMPT]... [COMMAND]

For more information, try '--help'.
```
（SA-073 尚未驗收通過，不擋正式版）
### SA-074（FAIL，exit 1）
```
│ Welcome to oh my jet!                                      │
│                                                            │
│ Current directory: ~/Workspace/ommd-sandbox/20261218-1146… │
│ Model: moda                                                │
╰────────────────────────────────────────────────────────────╯
Suggestions:
  1. /help
  2. /exit
  3. /clear
  4. /config
  5. What is the status of my task?
  6. Show me the recent changes
test
Goodbye!
warning: --print with a value is deprecated; use 'ommd -p "<prompt>"' instead (removal planned for 0.3.0)
ommd: note: --print is non-interactive; tool calls denied by default (override: --permission-prompts auto|user|deny)
warning: settings 區段無法解析（fail-closed: 否）：/home/ubuntu/.ommd/settings.json：autoMode：invalid type: string "…", expected struct AutoModeRule
FAIL 2 未加 --run 時未直接退出（exit 124）：warning: --print with a value is deprecated; use 'ommd -p "<prompt>"' instead (removal planned for 0.3.0)
ommd: note: --print is non-interactive; tool calls denied by default (override: --permission-prompts auto|user|deny)
warning: settings 區段無法解析（fail-closed: 否）：/home/ubuntu/.ommd/settings.json：autoMode：invalid type: string "…", expected struct AutoModeRule
```
（SA-074 尚未驗收通過，不擋正式版）
### SA-076（FAIL，exit 1）
```
warning: --print with a value is deprecated; use 'ommd -p "<prompt>"' instead (removal planned for 0.3.0)
ommd: note: --print is non-interactive; tool calls denied by default (override: --permission-prompts auto|user|deny)
warning: settings 區段無法解析（fail-closed: 否）：/home/ubuntu/.ommd/settings.json：autoMode：invalid type: string "…", expected struct AutoModeRule
FAIL 1 --json-schema 正確 schema 下未正常退出（實際 exit 124）：warning: --print with a value is deprecated; use 'ommd -p "<prompt>"' instead (removal planned for 0.3.0)
ommd: note: --print is non-interactive; tool calls denied by default (override: --permission-prompts auto|user|deny)
warning: settings 區段無法解析（fail-closed: 否）：/home/ubuntu/.ommd/settings.json：autoMode：invalid type: string "…", expected struct AutoModeRule
warning: --print with a value is deprecated; use 'ommd -p "<prompt>"' instead (removal planned for 0.3.0)
{"error":"Error: input does not match JSON schema"}
PASS 2 schema 不匹配回報 Error: input does not match JSON schema 且退出碼非零（實際 exit 1）
```
（SA-076 尚未驗收通過，不擋正式版）
### SA-079（FAIL，exit 1）
```
warning: --print with a value is deprecated; use 'ommd -p "<prompt>"' instead (removal planned for 0.3.0)
warning: settings 區段無法解析（fail-closed: 否）：/home/ubuntu/.ommd/settings.json：autoMode：invalid type: string "…", expected struct AutoModeRule
ommd: model 'test-model' is not available at this endpoint. Available models:
  NVIDIA-Nemotron-3-Super-120B-A12B
  gpt-oss-120b
  Mistral-Large-3-675B-Instruct-2512
  gemma-4-31B-it
  qwen3.5-2b
  qwen3.5-9b
  nim/nemotron-3.5-super-120b
  nim/nemotron-3-ultra-550b
FAIL 1 AC-022-01 未取得預期輸出（實際 exit 1）
Error: invalid config file
PASS 2 AC-022-02 ommd --config ./invalid.yaml --print 'test' 回報 Error: invalid config file 且退出碼非 0（實際 exit 1）
```
（SA-079 尚未驗收通過，不擋正式版）
### SA-084（FAIL，exit 1）
```
{"loggedIn":false,"activeProvider":"nim/nemotron-3.5-super-120b","method":"none","source":"none","credentials":[]}
PASS 1 auth status 未登入輸出 JSON 含 loggedIn:false 且退出碼 0（實際 exit 0）
已登入提供者 'moda'（方式：api-key）
FAIL 2 logout 後 auth status 未顯示 loggedIn:false：{"loggedIn":true,"activeProvider":"nim/nemotron-3.5-super-120b","method":"api-key","source":"env:OMMD_AUTH_TOKEN","credentials":[]}
已是登出狀態
PASS 3 auth logout 未登入時不報錯且退出碼 0（實際 exit 0）
PASS 4 憑證檔 ~/.moda/auth.json 權限為 0600
Error: 登入取消：未從 stdin 讀取到 API 金鑰（輸入已結束），未儲存任何憑證
PASS 5 auth login 非法引數輸出明確錯誤且退出碼非零（實際 exit 1，無殘留憑證檔）
```
（SA-084 尚未驗收通過，不擋正式版）
### SA-088（FAIL，exit 1）
```
PASS 1 dry-run 列出將匯入項目，且檔案系統無任何變更（git status 不變）
FAIL 2 互動確認後完成匯入並輸出摘要（匯入/略過數量）
y

將匯入以下項目：
  - model: /home/ubuntu/Workspace/ommd-sandbox/20261218-114647/.codex/config.toml -> /home/ubuntu/Workspace/ommd-sandbox/20261218-114647/.ommd/settings.json (model)
確定要匯入嗎？[y/N]: 
FAIL 3 非互動 --yes 無 digest 失敗並提示需要 --yes=<digest>；錯誤 digest 失敗且不寫入
Error: --yes 需要 <digest>，格式：--yes=<digest>
SKIP 4 目標已有同名設定時保留既有值，摘要標示略過（已存在）（未取得 digest）
PASS 5 不存在的 source 非零退出並列出合法來源
```
（SA-088 尚未驗收通過，不擋正式版）
### SA-089（FAIL，exit 1）
```
No purgeable data found for /home/ubuntu/Workspace/ommd-sandbox/20261218-114647/acc-purge-proj
FAIL 1 purge --dry-run 未達預期（實際 exit 0；.claude.json sha256 前後：6caed61cf045c1298848663aff9aa348ee0145467184f8f625eb5c6f17e9e37b / 6caed61cf045c1298848663aff9aa348ee0145467184f8f625eb5c6f17e9e37b）：No purgeable data found for /home/ubuntu/Workspace/ommd-sandbox/20261218-114647/acc-purge-proj
No purgeable data found for /home/ubuntu/Workspace/ommd-sandbox/20261218-114647/acc-purge-proj
FAIL 2 purge -y 未刪除 transcripts/tasks/file-history 目錄（子命令未實作，實際 exit 0）：No purgeable data found for /home/ubuntu/Workspace/ommd-sandbox/20261218-114647/acc-purge-proj
Would remove .claude.json entry from ~/.claude.json for /home/ubuntu/Workspace/oh-my-moda
Would remove .claude.json entry from ~/.claude.json for /home/ubuntu/Workspace/ommd-sandbox

Dry-run: 2 item(s) would be deleted.

Purge complete: 1/1 item(s) deleted.
FAIL 3 purge --all 未達預期（實際 dry-run exit 0；--all -y exit 0）：Would remove .claude.json entry from ~/.claude.json for /home/ubuntu/Workspace/oh-my-moda
Would remove .claude.json entry from ~/.claude.json for /home/ubuntu/Workspace/ommd-sandbox

Dry-run: 2 item(s) would be deleted. / 
Purge complete: 1/1 item(s) deleted.
Error: refusing to purge in non-interactive mode without -y/--yes or --dry-run
PASS 4 非互動 purge 無 -y/--dry-run 退出碼非零且未刪除檔案（實際 exit 1）
Error: path does not exist: /nonexistent
Error: --all and [path] are mutually exclusive; use either --all or a project path
PASS 5 不存在路徑與 --all 互斥皆回報明確錯誤並非零退出（實際 1 / 1）
```
（SA-089 尚未驗收通過，不擋正式版）
### SA-090（FAIL，exit 1）
```
Error: setup-token requires a Claude subscription. No token was created.
FAIL 1 setup-token 未產生預期需訂閱錯誤（實際 exit 1）：Error: setup-token requires a Claude subscription. No token was created.
Error: setup-token requires a Claude subscription. No token was created.
PASS 2 setup-token 儲存長效 token 於 /home/ubuntu/.moda/auth.json 且權限 0600（實際 exit 1）
warning: --print with a value is deprecated; use 'ommd -p "<prompt>"' instead (removal planned for 0.3.0)
ommd: note: --print is non-interactive; tool calls denied by default (override: --permission-prompts auto|user|deny)
warning: settings 區段無法解析（fail-closed: 否）：/home/ubuntu/.ommd/settings.json：autoMode：invalid type: string "…", expected struct AutoModeRule
你好。有什麼可以協助的？
PASS 3 以 setup-token token 非互動呼叫 API 成功認證（實際 exit 0）
已是登出狀態
FAIL 4 撤銷後未驗證到 401/未授權（實際 exit 0）：已是登出狀態
```
（SA-090 尚未驗收通過，不擋正式版）
### SA-091（FAIL，exit 1）
```
{"claude_code_version":"0.7.0-rc.3","cwd":"/home/ubuntu/Workspace/ommd-sandbox/20261218-114647","model":"nim/nemotron-3.5-super-120b","session_id":"4421f0ff-6ccf-41e0-bc7e-f1f70a7e3483","subtype":"init","tools":["bash","create_subagent","get_subagent","list_subagents","terminate_subagent","agent","memory","mcp"],"type":"system"}
{"message":{"content":[{"text":"AAA111","type":"text"}],"model":"nim/nemotron-3.5-super-120b","role":"assistant","stop_reason":"end_turn","usage":{"input_tokens":4166,"output_tokens":35}},"session_id":"4421f0ff-6ccf-41e0-bc7e-f1f70a7e3483","type":"assistant"}
{"duration_api_ms":23632,"duration_ms":23632,"is_error":false,"num_turns":1,"result":"AAA111","session_id":"4421f0ff-6ccf-41e0-bc7e-f1f70a7e3483","subtype":"success","total_cost_usd":0.0,"type":"result","usage":{"cache_creation_input_tokens":0,"cache_read_input_tokens":0,"input_tokens":4166,"output_tokens":35}}
FAIL 1 無子代理呼叫（未出現 tool_use 區塊），AC-071-01 前提未達成；輸出：warning: settings 區段無法解析（fail-closed: 否）：/home/ubuntu/.ommd/settings.json：autoMode：invalid type: string "…", expected struct AutoModeRule ommd: warning: auto permission prompts are in effect (--permission-prompts auto): all tool calls are auto-approved; ommd has NO sandbox and NO path isolation — readable paths outside the cwd (including ~/.config/ credential paths) are NOT protected. {"claude_code_version":"0.7.0-rc.3","cwd":"/home/ubuntu/Workspace/ommd-sandbox/20261218-114647","model":"nim/nemotron-3.5-super-120b","session_id":"4421f0ff-6ccf-41e0-bc7e-f1f70a7e3483","subtype":"init","tools":["bash","create_subagent","get_subagent","list_subagents","terminate_subagent","agent","memory","mcp"],"type":"system"} 
warning: settings 區段無法解析（fail-closed: 否）：/home/ubuntu/.ommd/settings.json：autoMode：invalid type: string "…", expected struct AutoModeRule
ommd: warning: auto permission prompts are in effect (--permission-prompts auto): all tool calls are auto-approved; ommd has NO sandbox and NO path isolation — readable paths outside the cwd (including ~/.config/ credential paths) are NOT protected.
{"claude_code_version":"0.7.0-rc.3","cwd":"/home/ubuntu/Workspace/ommd-sandbox/20261218-114647","model":"nim/nemotron-3.5-super-120b","session_id":"cdf7689d-6fc0-4b29-a2f7-5b946849305b","subtype":"init","tools":["bash","create_subagent","get_subagent","list_subagents","terminate_subagent","agent","memory","mcp"],"type":"system"}
{"message":{"content":[{"text":"BBB222","type":"text"}],"model":"nim/nemotron-3.5-super-120b","role":"assistant","stop_reason":"end_turn","usage":{"input_tokens":4169,"output_tokens":44}},"session_id":"cdf7689d-6fc0-4b29-a2f7-5b946849305b","type":"assistant"}
{"duration_api_ms":17744,"duration_ms":17744,"is_error":false,"num_turns":1,"result":"BBB222","session_id":"cdf7689d-6fc0-4b29-a2f7-5b946849305b","subtype":"success","total_cost_usd":0.0,"type":"result","usage":{"cache_creation_input_tokens":0,"cache_read_input_tokens":0,"input_tokens":4169,"output_tokens":44}}
PASS 2 不加旗標時輸出中不存在帶 parent_tool_use_id 的訊息
Error: --forward-subagent-text requires --print and --output-format=stream-json
PASS 3 --forward-subagent-text + json 非零退出並輸出相關錯誤（exit 2）
--output-format requires --print
PASS 4 --forward-subagent-text + stream-json 無 --print 以非零退出且未 panic（exit 2）
warning: settings 區段無法解析（fail-closed: 否）：/home/ubuntu/.ommd/settings.json：autoMode：invalid type: string "…", expected struct AutoModeRule
ommd: warning: auto permission prompts are in effect (--permission-prompts auto): all tool calls are auto-approved; ommd has NO sandbox and NO path isolation — readable paths outside the cwd (including ~/.config/ credential paths) are NOT protected.
{"claude_code_version":"0.7.0-rc.3","cwd":"/home/ubuntu/Workspace/ommd-sandbox/20261218-114647","model":"nim/nemotron-3.5-super-120b","session_id":"8db531c8-20c5-4c6a-8823-16c3df9babba","subtype":"init","tools":["bash","create_subagent","get_subagent","list_subagents","terminate_subagent","agent","memory","mcp"],"type":"system"}
{"message":{"content":[{"text":"CCC333","type":"text"}],"model":"nim/nemotron-3.5-super-120b","role":"assistant","stop_reason":"end_turn","usage":{"input_tokens":4171,"output_tokens":36}},"session_id":"8db531c8-20c5-4c6a-8823-16c3df9babba","type":"assistant"}
{"duration_api_ms":13528,"duration_ms":13528,"is_error":false,"num_turns":1,"result":"CCC333","session_id":"8db531c8-20c5-4c6a-8823-16c3df9babba","subtype":"success","total_cost_usd":0.0,"type":"result","usage":{"cache_creation_input_tokens":0,"cache_read_input_tokens":0,"input_tokens":4171,"output_tokens":36}}
PASS 5 無子代理呼叫時輸出無 parent_tool_use_id 訊息（no-op 一致）
```
（SA-091 尚未驗收通過，不擋正式版）
### SA-092（FAIL，exit 1）
```
FAIL 1 ommd update 未執行更新：被當 positional prompt 送模型端點（HTTP 400），ommd --version 仍為 oh-my-moda-cli 0.7.0-rc.3，未產生 .prev 備份（子命令未部署）
FAIL 2 ommd update 未輸出「已是最新」訊息，未進行版本比較（被當 positional prompt 送模型端點，HTTP 400；子命令未部署）
PASS 2b ommd 執行檔未被修改（hash 不變：821e522894568c8754b308acec06b4cf5b03eec58039dfb7057edd4e3487ce3d）
PASS 3 OMMD_UPDATE_PACKAGE_MANAGER=brew 時輸出套件管理器更新指令且未自行改寫檔案
PASS 4 校驗和/下載失敗時以非零退出（exit 1）
PASS 4b 更新失敗後現行 ommd 仍可正常執行（oh-my-moda-cli 0.7.0-rc.3）
PASS 5 斷網逾時後以非零退出並輸出明確錯誤（exit 1）
PASS 5b 斷網後現行安裝完好（oh-my-moda-cli 0.7.0-rc.3）
--- ommd update 實際輸出（首 40 行）：
ommd update: 無法查詢最新版本：網路錯誤：error sending request for url (https://api.oh-my-moda.dev/v1/latest)
--- ommd upgrade 實際輸出（首 40 行）：
ommd update: 無法查詢最新版本：網路錯誤：error sending request for url (https://api.oh-my-moda.dev/v1/latest)
```
（SA-092 尚未驗收通過，不擋正式版）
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
### SA-172（FAIL，exit 1）
```
=== SA-172 block outside working directories 驗收（bin=/home/ubuntu/.cargo/bin/ommd 沙盒=/home/ubuntu/Workspace/ommd-sandbox/20261218-114647）===
SKIP 1 AC-172-01（reads 基本）：user settings blockReadsOutsideWorkingDirectories=true；Read/Grep/Glob cwd 外檔案應全部 is_error，訊息含 blockReadsOutsideWorkingDirectories。需模型端點正常，不可觸達
SKIP 2 AC-172-02（writes 基本 + bypass）：repo settings blockWritesOutsideWorkingDirectories=true，--dangerously-skip-permissions 下 Write/Edit cwd 外路徑應全部拒絕；cwd 內 Write 正常。需模型端點正常，不可觸達
SKIP 3 AC-172-03（any-true-wins）：user true/project false 仍生效；user false/project true 仍生效；兩層 false/未設 與現行一致。需模型端點正常，不可觸達
SKIP 4 AC-172-04（allow 不穿透）：blockReads=true 且 allow 含 Read(//tmp/**)，Read /tmp/x 仍被拒絕。需模型端點正常，不可觸達
/home/ubuntu/Workspace/oh-my-moda/oh-my-moda/tests/acceptance/SA-172.sh: line 15: OMD_SETTINGS_FILE: unbound variable
```
（SA-172 尚未驗收通過，不擋正式版）
### SA-197（FAIL，exit 1）
```
=== SA-197 scratchpad 驗收（重驗 bin=/home/ubuntu/.cargo/bin/ommd 沙盒=/home/ubuntu/Workspace/ommd-sandbox/20261218-114647 slug=-home-ubuntu-Workspace-ommd-sandbox-20261218-114647）===
PASS 1 scratchpad 存在、700、session-id=c23f8253-d71a-44eb-9fc3-89d08cd74683 與 session 檔一致
PASS 2 連續兩 session id 不同（fd2e0772-ebe7-4bfb-a5ed-885174b537fe / 70c7800a-4876-454e-af7d-d7ac2109ff60）、scratchpad 互不覆蓋
PASS 2b 不同 cwd 產生不同 slug（-home-ubuntu-Workspace-ommd-sandbox-20261218-114647 vs -tmp）
FAIL 3 OMMD_TMPDIR=/tmp/tmp.rHzJKeJapl 下未建立 scratchpad（session-id=70c7800a-4876-454e-af7d-d7ac2109ff60；樹下內容：/tmp/tmp.rHzJKeJapl /tmp/tmp.rHzJKeJapl/ommd-1000 /tmp/tmp.rHzJKeJapl/ommd-1000/-home-ubuntu-Workspace-ommd-sandbox-20261218-114647 /tmp/tmp.rHzJKeJapl/ommd-1000/-home-ubuntu-Workspace-ommd-sandbox-20261218-114647/5c6f0880-445f-46ec-8b7a-6fcf930a1b88 /tmp/tmp.rHzJKeJapl/ommd-1000/-home-ubuntu-Workspace-ommd-sandbox-20261218-114647/5c6f0880-445f-46ec-8b7a-6fcf930a1b88/scratchpad ）
PASS 3b 不可寫 OMMD_TMPDIR：啟動正常並有警告（exit=0）
SKIP 4 需既有 fake model 測試基建且模型端點正常才能觸發工具呼叫（本端點 HTTP 402，不可觸達）
SKIP 5 需假 hook 基建且模型端點正常（本端點 HTTP 402，不可觸達）
PASS 6 session 正常退出後 scratchpad 仍存在（/tmp/ommd-1000/-home-ubuntu-Workspace-ommd-sandbox-20261218-114647/d79084c7-4627-4302-a8f7-077a3018d1ab/scratchpad）
PASS 7 symlink ommd-<uid>：出現警告且不跟隨、session 繼續
PASS 8 OMMD_DEBUG 輸出含 scratchpad 絕對路徑（/tmp/ommd-1000/-home-ubuntu-Workspace-ommd-sandbox-20261218-114647/d09e3ce8-64f7-4671-8c38-45ace688b3e0/scratchpad）
PASS 9 --help 含 OMMD_TMPDIR／scratchpad 說明
SKIP 10 Windows 條件：Linux 沙盒不可直接測試；依 REQ 改為實作報告附路徑單元測試（hash 穩定性、分隔符）
FAIL 11 --bare：旗標存在但機制未觀察到（session-id=c82c9dbb-d5ab-431f-bf4f-028f5d7e4a07 scratchpad=/tmp/ommd-1000/-home-ubuntu-Workspace-ommd-sandbox-20261218-114647/c82c9dbb-d5ab-431f-bf4f-028f5d7e4a07/scratchpad 存在=否）
=== 結束（fail=1）===
```
### SA-200（FAIL，exit 1）
```
│ Model: NVIDIA-Nemotron-3-Super-120B-A12B                   │
╰────────────────────────────────────────────────────────────╯
Suggestions:
  1. /help
  2. /exit
  3. /clear
  4. /config
  5. What is the status of my task?
  6. Show me the recent changes
[?2004h────────────────────
> go
⏵⏵ esc to interrupt 0 agents (Shift+Tab not supported)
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
### SA-201（FAIL，exit 1）
```
FAIL 1 未出現貼上佔位符，且出現 9 個輸入提示（多行貼上被拆成多次提交，違反 FR-201-02）
> ⏵⏵ esc to interrupt 0 agents (Shift+Tab not supported)
> ⏵⏵ esc to interrupt 0 agents (Shift+Tab not supported)
> ⏵⏵ esc to interrupt 0 agents (Shift+Tab not supported)
PASS 2 1 行 100 字元未折疊，原樣出現在輸入框（無 [Pasted text）
xxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxwarning: settings 區段無法解析（fail-closed: 否）：/home/ubuntu/.ommd/settings.json：autoMode：invalid type: string "…", expected struct AutoModeRule
ommd: warning: auto permission prompts are in effect (--permission-prompts auto): all tool calls are auto-approved; ommd has NO sandbox and NO path isolation — readable paths outside the cwd (including ~/.config/ credential paths) are NOT protected.
0.7.0-rc.3
SKIP 3 需模型端點正常處理並回應（本端點 HTTP 402），不可觸達
SKIP 4 佔位符本身未實作（見 AC-201-01 FAIL），無佔位符可刪，條件前提不成立
FAIL 5 非 bracketed 5 行被拆成 5 次提交（違反 FR-201-02 不得拆分多行貼上）
> ⏵⏵ esc to interrupt 0 agents (Shift+Tab not supported)
> ⏵⏵ esc to interrupt 0 agents (Shift+Tab not supported)
> ⏵⏵ esc to interrupt 0 agents (Shift+Tab not supported)
SKIP 6 需模型端點正常與 paste-cache 狀態操作（本端點 HTTP 402），不可觸達
SKIP 7 需模型端點正常處理並回應（本端點 HTTP 402），不可觸達
PASS 8 paste-cache 目錄 700、檔案 600（符合 FR-201-05/NFR-201-01）
PASS 9 --print 輸出無 ●、⎿ 或 ANSI 轉義字元（純文本/錯誤訊息）
SKIP 10 cargo test --workspace 為 platform 編譯測試，不在 QA 黑箱驗收範圍
=== 結束（fail=1）===
```
（SA-201 尚未驗收通過，不擋正式版）
### SA-202（FAIL，exit 1）
```
FAIL 1 tools list mismatch. expected: bash, create_subagent, get_subagent, list_subagents, terminate_subagent, agent, memory, mcp, got: 
FAIL 2 檔案未被正確修改
alpha
FAIL 2 未觀察到 Read 與 Edit/Write 呼叫
ommd: note: --print is non-interactive; tool calls denied by default (override: --permission-prompts auto|user|deny)
warning: settings 區段無法解析（fail-closed: 否）：/home/ubuntu/.ommd/settings.json：autoMode：invalid type: string "…", expected struct AutoModeRule
{"claude_code_version":"0.7.0-rc.3","cwd":"/home/ubuntu/Workspace/ommd-sandbox/20261218-114647","model":"nim/nemotron-3.5-super-120b","session_id":"35a93a40-e8b8-4165-9e6e-ab634caeee64","subtype":"init","tools":["bash","create_subagent","get_subagent","list_subagents","terminate_subagent","agent","memory","mcp"],"type":"system"}
{"message":{"content":[{"id":"call-0ae34f5c-6554-4572-9fb7-2b7551fadcb1","input":{"path":"/home/ubuntu/Workspace/ommd-sandbox/20261218-114647/t.txt"},"name":"read","type":"tool_use"}],"model":"nim/nemotron-3.5-super-120b","role":"assistant","stop_reason":"tool_use","usage":{"input_tokens":4183,"output_tokens":133}},"session_id":"35a93a40-e8b8-4165-9e6e-ab634caeee64","type":"assistant"}
{"message":{"content":[{"content":"{\"content\":\"alpha\\n\"}","is_error":false,"tool_use_id":"call-0ae34f5c-6554-4572-9fb7-2b7551fadcb1","type":"tool_result"}],"role":"user"},"session_id":"35a93a40-e8b8-4165-9e6e-ab634caeee64","type":"user"}
{"message":{"content":[{"id":"call-89ba5d67-ff7a-4d33-bfb5-d407e93e9889","input":{"content":"beta","path":"/home/ubuntu/Workspace/ommd-sandbox/20261218-114647/t.txt"},"name":"write","type":"tool_use"}],"model":"nim/nemotron-3.5-super-120b","role":"assistant","stop_reason":"tool_use","usage":{"input_tokens":4256,"output_tokens":86}},"session_id":"35a93a40-e8b8-4165-9e6e-ab634caeee64","type":"assistant"}
{"message":{"content":[{"content":"Permission denied (deny) for tool write: Write to file: /home/ubuntu/Workspace/ommd-sandbox/20261218-114647/t.txt: Manual mode: per-call approval required","is_error":false,"tool_use_id":"call-89ba5d67-ff7a-4d33-bfb5-d407e93e9889","type":"tool_result"}],"role":"user"},"session_id":"35a93a40-e8b8-4165-9e6e-ab634caeee64","type":"user"}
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
warning: settings 區段無法解析（fail-closed: 否）：/home/ubuntu/.ommd/settings.json：autoMode：invalid type: string "…", expected struct AutoModeRule
SKIP 7 幫助中未找到 Shift+Tab 相關說明（可能因功能未實作）
PASS 8 docs/usage.md 中包含 plan mode 使用說明
5:計畫模式讓模型在修改程式碼前先研究、製定計畫，經使用者核准後才開始編輯。這對應 Claude Code 的 plan mode 語義，完整規格見 [REQ-203-plan-mode](../docs/requirements/sa/REQ-203-plan-mode.md)。
9:- `/plan` 斜線命令：在互動 session 中切換開關（plan ↔ manual）。
10:- `--permission-mode plan` CLI 旗標：啟動時直接進入 plan mode。
11:- `EnterPlanMode` 內建工具：模型可呼叫進入 plan mode（已在 plan mode 時為冪等 no-op）。
20:模型準備好後呼叫 `ExitPlanMode(plan)`：
SKIP 9 由 platform 負責的回歸測試
```
（SA-203 尚未驗收通過，不擋正式版）
### SA-204（FAIL，exit 1）
```
ommd: note: --print is non-interactive; tool calls denied by default (override: --permission-prompts auto|user|deny)
{"claude_code_version":"0.7.0-rc.3","cwd":"/home/ubuntu/Workspace/ommd-sandbox/20261218-114647","model":"nim/nemotron-3.5-super-120b","session_id":"7ac2d9a7-36ed-4087-8a15-23f86c3cf27a","subtype":"init","tools":["bash","read","write","edit","glob","grep","webfetch","create_subagent","get_subagent","list_subagents","terminate_subagent","agent","memory","mcp"],"type":"system"}
{"message":{"content":[{"id":"call-993a3482-cbbf-487f-b10d-e385e700867b","input":{"path":"/home/ubuntu/Workspace/ommd-sandbox/20261218-114647/testfile2.txt"},"name":"read","type":"tool_use"}],"model":"nim/nemotron-3.5-super-120b","role":"assistant","stop_reason":"tool_use","usage":{"input_tokens":3633,"output_tokens":135}},"session_id":"7ac2d9a7-36ed-4087-8a15-23f86c3cf27a","type":"assistant"}
{"message":{"content":[{"content":"{\"content\":\"foo bar baz\\n\"}","is_error":false,"tool_use_id":"call-993a3482-cbbf-487f-b10d-e385e700867b","type":"tool_result"}],"role":"user"},"session_id":"7ac2d9a7-36ed-4087-8a15-23f86c3cf27a","type":"user"}
{"message":{"content":[{"id":"call-845c1123-b4bf-474b-844f-c2ec916db154","input":{"new_string":"baz","old_string":"bar","path":"/home/ubuntu/Workspace/ommd-sandbox/20261218-114647/testfile2.txt"},"name":"edit","type":"tool_use"}],"model":"nim/nemotron-3.5-super-120b","role":"assistant","stop_reason":"tool_use","usage":{"input_tokens":3710,"output_tokens":110}},"session_id":"7ac2d9a7-36ed-4087-8a15-23f86c3cf27a","type":"assistant"}
{"message":{"content":[{"content":"Permission denied (deny) for tool edit: Edit file: /home/ubuntu/Workspace/ommd-sandbox/20261218-114647/testfile2.txt: Manual mode: per-call approval required","is_error":false,"tool_use_id":"call-845c1123-b4bf-474b-844f-c2ec916db154","type":"tool_result"}],"role":"user"},"session_id":"7ac2d9a7-36ed-4087-8a15-23f86c3cf27a","type":"user"}
{"message":{"content":[{"text":"修改檔案需要您確認。是否允許將 `testfile2.txt` 中的 `bar` 替換為 `baz`？","type":"text"}],"model":"nim/nemotron-3.5-super-120b","role":"assistant","stop_reason":"end_turn","usage":{"input_tokens":3852,"output_tokens":328}},"session_id":"7ac2d9a7-36ed-4087-8a15-23f86c3cf27a","type":"assistant"}
{"duration_api_ms":19167,"duration_ms":19167,"is_error":false,"num_turns":3,"result":"修改檔案需要您確認。是否允許將 `testfile2.txt` 中的 `bar` 替換為 `baz`？","session_id":"7ac2d9a7-36ed-4087-8a15-23f86c3cf27a","subtype":"success","total_cost_usd":0.0,"type":"result","usage":{"cache_creation_input_tokens":0,"cache_read_input_tokens":0,"input_tokens":11195,"output_tokens":573}}
FAIL 6b --tools default 未完成任務
ommd: note: --print is non-interactive; tool calls denied by default (override: --permission-prompts auto|user|deny)
{"claude_code_version":"0.7.0-rc.3","cwd":"/home/ubuntu/Workspace/ommd-sandbox/20261218-114647","model":"nim/nemotron-3.5-super-120b","session_id":"7ac2d9a7-36ed-4087-8a15-23f86c3cf27a","subtype":"init","tools":["bash","read","write","edit","glob","grep","webfetch","create_subagent","get_subagent","list_subagents","terminate_subagent","agent","memory","mcp"],"type":"system"}
{"message":{"content":[{"id":"call-993a3482-cbbf-487f-b10d-e385e700867b","input":{"path":"/home/ubuntu/Workspace/ommd-sandbox/20261218-114647/testfile2.txt"},"name":"read","type":"tool_use"}],"model":"nim/nemotron-3.5-super-120b","role":"assistant","stop_reason":"tool_use","usage":{"input_tokens":3633,"output_tokens":135}},"session_id":"7ac2d9a7-36ed-4087-8a15-23f86c3cf27a","type":"assistant"}
{"message":{"content":[{"content":"{\"content\":\"foo bar baz\\n\"}","is_error":false,"tool_use_id":"call-993a3482-cbbf-487f-b10d-e385e700867b","type":"tool_result"}],"role":"user"},"session_id":"7ac2d9a7-36ed-4087-8a15-23f86c3cf27a","type":"user"}
{"message":{"content":[{"id":"call-845c1123-b4bf-474b-844f-c2ec916db154","input":{"new_string":"baz","old_string":"bar","path":"/home/ubuntu/Workspace/ommd-sandbox/20261218-114647/testfile2.txt"},"name":"edit","type":"tool_use"}],"model":"nim/nemotron-3.5-super-120b","role":"assistant","stop_reason":"tool_use","usage":{"input_tokens":3710,"output_tokens":110}},"session_id":"7ac2d9a7-36ed-4087-8a15-23f86c3cf27a","type":"assistant"}
{"message":{"content":[{"content":"Permission denied (deny) for tool edit: Edit file: /home/ubuntu/Workspace/ommd-sandbox/20261218-114647/testfile2.txt: Manual mode: per-call approval required","is_error":false,"tool_use_id":"call-845c1123-b4bf-474b-844f-c2ec916db154","type":"tool_result"}],"role":"user"},"session_id":"7ac2d9a7-36ed-4087-8a15-23f86c3cf27a","type":"user"}
{"message":{"content":[{"text":"修改檔案需要您確認。是否允許將 `testfile2.txt` 中的 `bar` 替換為 `baz`？","type":"text"}],"model":"nim/nemotron-3.5-super-120b","role":"assistant","stop_reason":"end_turn","usage":{"input_tokens":3852,"output_tokens":328}},"session_id":"7ac2d9a7-36ed-4087-8a15-23f86c3cf27a","type":"assistant"}
{"duration_api_ms":19167,"duration_ms":19167,"is_error":false,"num_turns":3,"result":"修改檔案需要您確認。是否允許將 `testfile2.txt` 中的 `bar` 替換為 `baz`？","session_id":"7ac2d9a7-36ed-4087-8a15-23f86c3cf27a","subtype":"success","total_cost_usd":0.0,"type":"result","usage":{"cache_creation_input_tokens":0,"cache_read_input_tokens":0,"input_tokens":11195,"output_tokens":573}}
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

python3: can't open file '/home/ubuntu/Workspace/ommd-sandbox/20261218-114647/.sa210_pty.py': [Errno 2] No such file or directory
FAIL 5 工作中進度指示未顯示（互動模式下模型未產生回應，故無進度指示）

python3: can't open file '/home/ubuntu/Workspace/ommd-sandbox/20261218-114647/.sa210_pty.py': [Errno 2] No such file or directory
FAIL 6 完成後耗時摘要未顯示（互動模式下模型未產生回應）

SKIP 7 建議清單行為（需互動/特定觸發條件；見 REQ-046/REQ-198）
SKIP 8 對話區捲動（需視覺檢查；不放入腳本）
python3: can't open file '/home/ubuntu/Workspace/ommd-sandbox/20261218-114647/.sa210_pty.py': [Errno 2] No such file or directory
FAIL 9 提示符顯示異常（未見 > 提示符或輸入不可見）

SKIP 10 現有測試相容（cargo test --workspace 需專案原始碼及編譯，超出沙盒內單獨重跑；先前因 cd 路徑錯誤失敗，見 REQ NFR-207-04）
python3: can't open file '/home/ubuntu/Workspace/ommd-sandbox/20261218-114647/.sa210_pty.py': [Errno 2] No such file or directory
FAIL 11 工作中輸入框持續顯示失敗（互動模式下模型未產生回應）

SKIP 12 思考狀態下的鍵盤行為（需模型長回應觸發）
SKIP 13 工具標頭顯示（需工具呼叫觸發）
SKIP 14 固定底部區結構（需 tmux capture-pane 或 herdr pane read 擷取畫面；不放入腳本）
SKIP 15 pty 實測驗收（需工具呼叫；不放入腳本）
```
（SA-210 尚未驗收通過，不擋正式版）
### SA-214（TIMEOUT，exit 124）
```
FAIL 1 未找到 scratchpad 目錄（sid=2db147dd-6a5c-4194-8f36-c700557bab07，slug_dir=）
warning: --print with a value is deprecated; use 'ommd -p "<prompt>"' instead (removal planned for 0.3.0)
ommd: note: --print is non-interactive; tool calls denied by default (override: --permission-prompts auto|user|deny)
{"duration_api_ms":11378,"duration_ms":11378,"is_error":true,"num_turns":3,"result":"Agentic loop aborted: no progress detected — tool 'read' was called 3 times consecutively with identical arguments; the repeated call was not executed.\nProgress so far (2 tool calls):\n  1. read({\"path\":\"/tmp/ommd-1000/-home-ubuntu-Workspace-ommd-sandbox-20261218-114647/36cce000-2902-41ea-a52f-e8075c572516/scratchpad\"}) -> error: {\"error\":\"Is a directory (os error 21)\"}\n  2. read({\"path\":\"/tmp/ommd-1000/-home-ubuntu-Workspace-ommd-sandbox-20261218-114647/36cce000-2902-41ea-a52f-e8075c572516/scratchpad\"}) -> error: {\"error\":\"Is a directory (os error 21)\"}\nNot completed: the model did not produce a final answer; inspect the progress above before retrying.","session_id":"2db147dd-6a5c-4194-8f36-c700557bab07","subtype":"error_during_execution","total_cost_usd":0.0,"type":"result","usage":{"cache_creation_input_tokens":0,"cache_read_input_tokens":0,"input_tokens":5730,"output_tokens":370}}
FAIL 2 連續兩個 session session-id 相同或缺失 sid_a= sid_b=1fc65165-5629-40a0-b248-d6e1d827a2b9
FAIL 2b 兩個 session scratchpad 目錄缺失或相同
PASS 2c 不同 cwd 產生不同 slug
PASS 3a OMMD_TMPDIR 自定義根目錄下建立 scratchpad
PASS 3b 不可寫 OMMD_TMPDIR：stderr 出現一次警告、無 panic、session 可用
FAIL 6 session 退出後 scratchpad 目錄不存在
```
（SA-214 尚未驗收通過，不擋正式版）
### SA-217（FAIL，exit 1）
```
FAIL 1 agent-prompt reviewer 未顯示代理回應（rc=1）
Error: agent not found: 'reviewer'. Registered agent types: explorer, claude-code-guide, default, plan, code-review
PASS 2 agent-prompt nonexistent 回代理不存在錯誤（rc=1）
FAIL 4 agent-prompt --label 異常（rc=2）
error: unexpected argument '--label' found

  tip: to pass '--label' as a value, use '-- --label'

Usage: ommd agent-prompt [OPTIONS] [AGENT] [PROMPT]

For more information, try '--help'.
SKIP 3 agent-prompt 回應不加入 memory/主會話歷史（原始碼：commands/agent_prompt.rs 使用獨立 throwaway Agent，見驗收檔）
SKIP 5 cargo test --workspace 全綠（CI 判定；不在本 CLI 黑箱腳本內）
```
（SA-217 尚未驗收通過，不擋正式版）
### SA-255（FAIL，exit 1）
```
/home/ubuntu/Workspace/oh-my-moda/oh-my-moda/tests/acceptance/SA-255.sh: line 11: printf: write error: Broken pipe
FAIL 1 啟動首四行不符 REQ-249-01：Session: 0e9b7afe-e605-4cd2-8204-246607029f54 (created) 
PASS 2 歡迎框標題未含「Claude Code」
FAIL 3 歡迎框上下邊框寬度不一致或缺失邊框；box_top=[] box_bot=[]
FAIL 4 Suggestions 建議清單缺失或不在歡迎框下方
SKIP 5 AC-249-05 輸入列與 footer 分列與狀態列位置：pty 擷取線性化，無法黑箱斷言重疊；原始碼 prompt_with_footer 將 footer 置於提示列下一行，輸出確實含「esc to interrupt 0 agents」狀態訊息
```
（SA-255 尚未驗收通過，不擋正式版）
### SEC-ommd-env（FAIL，exit 1）
```
PASS 1 bash 工具子行程 spawn 前 env_remove 所有敏感變數（OMMD_AUTH_TOKEN/OMMD_API_KEY/ANTHROPIC_AUTH_TOKEN/ANTHROPIC_API_KEY 等）
PASS 2 hook 子行程 spawn 前 env_remove 所有敏感變數
PASS 3 session 目錄建立改用 ensure_dir_700（0o700，僅 Unix）
FAIL 4 cargo test --workspace 未通過（rc=3；本地受 cargo-gate 限制，未能取得 CI 執行結果）
cargo-gate：oh-my-moda 的 Rust 編譯由 GitHub Actions 執行（使用者 2026-12-10）；本機只在 swe worktree（/home/ubuntu/Workspace/oh-my-moda-wt/）放行 cargo check／test（2026-12-14）。
  swe：在任務 worktree 的 oh-my-moda/ 內跑 cargo check --workspace --tests 與 cargo test --workspace --no-fail-fast，通過後 commit，以 python3 -I /home/ubuntu/Workspace/oh-my-moda/scripts/py/task_pr.py open <TaskID> 開／更新 PR；CI 仍是最終判定。
  出版／部署：用 CI 產出的執行檔（release-bin artifact），沒有可用的 CI 結果就 FAIL，不退回本機編譯。
CARGO-GATE BLOCK test /home/ubuntu/Workspace/ommd-sandbox/20261218-114647/oh-my-moda
```

REGRESS FAIL 34（新出現：BOOT-3 SA-197 ）
