# 驗收回歸 8c0ebc370（/home/ubuntu/.cargo/bin/ommd 0.8.0-rc.5；2026-12-20 07:19:52；沙盒 /home/ubuntu/Workspace/ommd-sandbox/20261220-064619）
上一份：oh-my-moda/docs/bootstrap/regress-ad6ab4dfb.md。腳本：/home/ubuntu/Workspace/oh-my-moda/oh-my-moda/tests/acceptance（114 支）。

| Task | 結果 | PASS | FAIL | SKIP | 耗時 | 腳本 commit |
|---|---|---|---|---|---|---|
| BOOT-3 | PASS | 1 | 0 | 0 | 13s | 3f8f6215d |
| CC-ALLTOOLS | PASS | 2 | 0 | 5 | 1s | 06eccd6fb |
| D-004 | PASS | 3 | 0 | 2 | 1s | ba0214dea |
| D-005 | PASS | 8 | 0 | 1 | 11s | c4333f487 |
| D-008 | 不在此版 | - | - | - | - | - |
| D-009 | 不在此版 | - | - | - | - | - |
| D-018 | FAIL | 1 | 5 | 0 | 1s | ff2396392 |
| D-019 | PASS | 3 | 0 | 9 | 0s | f752a5856 |
| D-020 | PASS | 3 | 0 | 0 | 16s | 3f45d044e |
| D-021 | 不在此版 | - | - | - | - | - |
| D-022 | PASS | 4 | 0 | 0 | 63s | 0ab47571c |
| D-023 | FAIL | 2 | 1 | 5 | 5s | fb349075e |
| D-025 | PASS | 1 | 0 | 2 | 1s | 1bade792a |
| D-026 | FAIL | 2 | 1 | 3 | 2s | a35d82f90 |
| D-027 | PASS | 10 | 0 | 2 | 7s | 3b083e4e2 |
| D-028 | PASS | 4 | 0 | 5 | 44s | 745db1eaf |
| D-030 | 不在此版 | - | - | - | - | - |
| D-031 | 不在此版 | - | - | - | - | - |
| OMMD-UTF8-ERROR | 不在此版 | - | - | - | - | - |
| SA-001 | FAIL | 1 | 6 | 0 | 5s | 464156450 |
| SA-008 | PASS | 7 | 0 | 0 | 43s | 2f0f9ba47 |
| SA-011 | PASS | 6 | 0 | 0 | 30s | 7eac209b1 |
| SA-013 | PASS | 4 | 0 | 1 | 3s | 2f4f76d48 |
| SA-016 | FAIL | 0 | 6 | 1 | 2s | 4b58a20a9 |
| SA-018 | FAIL | 3 | 1 | 1 | 20s | dde2bac87 |
| SA-058 | PASS | 3 | 0 | 0 | 14s | 6d21b7635 |
| SA-060 | FAIL | 0 | 4 | 0 | 1s | 18bf86752 |
| SA-060-swe-ommd-handoff-location-defect | 不在此版 | - | - | - | - | - |
| SA-060-swe-ommd-regex-defect | PASS | 2 | 0 | 2 | 0s | 06eccd6fb |
| SA-060-swe-ommd-verify-fail | 不在此版 | - | - | - | - | - |
| SA-061 | PASS | 4 | 0 | 0 | 17s | c2413f1d6 |
| SA-062 | FAIL | 1 | 5 | 0 | 22s | 9c171e705 |
| SA-063 | FAIL | 11 | 1 | 0 | 4s | ffba20a1b |
| SA-065 | PASS | 4 | 0 | 0 | 2s | 7f70a4f4f |
| SA-066 | FAIL | 2 | 4 | 0 | 3s | f27ed5280 |
| SA-067 | 不在此版 | - | - | - | - | - |
| SA-073 | FAIL | 0 | 2 | 0 | 5s | 8e7653ae0 |
| SA-074 | PASS | 2 | 0 | 0 | 5s | 2b45eba1a |
| SA-076 | PASS | 2 | 0 | 0 | 6s | e3546ddb4 |
| SA-078 | PASS | 2 | 0 | 2 | 4s | 380802482 |
| SA-079 | FAIL | 1 | 1 | 0 | 3s | bb88ba1c3 |
| SA-081 | PASS | 1 | 0 | 2 | 7s | 8882abf23 |
| SA-082 | PASS | 1 | 0 | 5 | 3s | c589e3564 |
| SA-083 | PASS | 13 | 0 | 0 | 5s | 5affb11b8 |
| SA-084 | FAIL | 4 | 1 | 0 | 2s | 6f867df81 |
| SA-085 | PASS | 4 | 0 | 0 | 1s | aef0859b1 |
| SA-086 | PASS | 6 | 0 | 0 | 1s | d43c4f66c |
| SA-087 | PASS | 5 | 0 | 0 | 1s | 18a7e14df |
| SA-088 | FAIL | 2 | 2 | 1 | 3s | 2142fbefb |
| SA-089 | PASS | 5 | 0 | 0 | 1s | feef20f08 |
| SA-090 | PASS | 4 | 0 | 0 | 4s | afe3cbd00 |
| SA-091 | FAIL | 4 | 1 | 0 | 10s | c7d591346 |
| SA-092 | FAIL | 6 | 2 | 0 | 1s | 62352f476 |
| SA-093 | FAIL | 2 | 5 | 0 | 288s | de63fec85 |
| SA-094 | PASS | 2 | 0 | 6 | 3s | adb9f1ffb |
| SA-095 | FAIL | 5 | 1 | 0 | 37s | b450bd0a3 |
| SA-096 | PASS | 0 | 0 | 6 | 1s | 21ffe2766 |
| SA-097 | PASS | 1 | 0 | 5 | 1s | e47ebe32a |
| SA-098 | PASS | 1 | 0 | 6 | 0s | 3621f7fbc |
| SA-099 | PASS | 4 | 0 | 1 | 1s | 2f0f9ba47 |
| SA-100 | PASS | 1 | 0 | 4 | 0s | 09c4bbb0e |
| SA-101 | PASS | 5 | 0 | 0 | 4s | 5facff4da |
| SA-102 | FAIL | 0 | 3 | 1 | 0s | 2a92cff08 |
| SA-103 | PASS | 6 | 0 | 0 | 12s | f24a73637 |
| SA-104 | PASS | 1 | 0 | 5 | 1s | eb0a02faa |
| SA-107 | PASS | 2 | 0 | 2 | 11s | 3f8f6215d |
| SA-110 | PASS | 0 | 0 | 9 | 1s | bef524670 |
| SA-111 | PASS | 2 | 0 | 3 | 6s | 78ba39ec5 |
| SA-113 | PASS | 11 | 0 | 0 | 0s | cc62cffc3 |
| SA-117 | PASS | 3 | 0 | 0 | 0s | 570233128 |
| SA-118 | PASS | 1 | 0 | 5 | 1s | 5569db636 |
| SA-121 | 不在此版 | - | - | - | - | - |
| SA-124 | 不在此版 | - | - | - | - | - |
| SA-137 | FAIL | 5 | 1 | 0 | 14s | fb0ae04eb |
| SA-153 | FAIL | 5 | 10 | 1 | 87s | 1b2446696 |
| SA-172 | PASS | 10 | 0 | 4 | 70s | 376d3c51b |
| SA-176 | FAIL | 7 | 5 | 3 | 4s | 9b12a3496 |
| SA-180 | FAIL | 7 | 3 | 0 | 235s | ddb9c5b28 |
| SA-196 | FAIL | 9 | 7 | 1 | 108s | 993c80283 |
| SA-197 | FAIL | 9 | 1 | 3 | 8s | 80c58d070 |
| SA-200 | FAIL | 2 | 1 | 6 | 3s | 55b9957f1 |
| SA-201 | FAIL | 4 | 1 | 5 | 22s | f255f7935 |
| SA-202 | FAIL | 0 | 5 | 4 | 25s | 885b993da |
| SA-203 | FAIL | 2 | 2 | 5 | 11s | 5d0c67d96 |
| SA-204 | FAIL | 0 | 12 | 3 | 75s | db896e906 |
| SA-205 | PASS | 2 | 0 | 1 | 5s | 972bb68bc |
| SA-206 | PASS | 2 | 0 | 2 | 1s | 2524cbdef |
| SA-206-swe-ommd-task-mismatch-defect | PASS | 0 | 0 | 2 | 0s | f752a5856 |
| SA-207 | FAIL | 0 | 1 | 4 | 1s | 6044fb8f9 |
| SA-209-swe-ommd-edit-failure-defect | 不在此版 | - | - | - | - | - |
| SA-210 | FAIL | 0 | 7 | 8 | 1s | d3cf52bd3 |
| SA-211 | PASS | 4 | 0 | 0 | 1s | c142fbc21 |
| SA-212 | PASS | 6 | 0 | 0 | 0s | 999d1c8b9 |
| SA-213 | PASS | 1 | 0 | 10 | 5s | ac2614c4e |
| SA-214 | FAIL | 6 | 5 | 3 | 214s | 06eccd6fb |
| SA-215 | PASS | 4 | 0 | 0 | 6s | b186b7c00 |
| SA-216 | PASS | 5 | 0 | 0 | 15s | 857752dd2 |
| SA-217 | FAIL | 1 | 2 | 2 | 1s | 63df24a55 |
| SA-221 | PASS | 3 | 0 | 7 | 1s | 380802482 |
| SA-238 | PASS | 0 | 0 | 4 | 0s | 791961578 |
| SA-240 | PASS | 5 | 0 | 0 | 100s | 7fbe6035e |
| SA-242 | PASS | 2 | 0 | 1 | 13s | 692f8856f |
| SA-245 | PASS | 0 | 0 | 2 | 1s | 672df9867 |
| SA-248 | PASS | 0 | 0 | 3 | 0s | f752a5856 |
| SA-249 | 不在此版 | - | - | - | - | - |
| SA-250 | PASS | 1 | 0 | 2 | 0s | 3a4368798 |
| SA-251 | 不在此版 | - | - | - | - | - |
| SA-255 | FAIL | 1 | 3 | 1 | 2s | d640151d7 |
| SA-258 | PASS | 0 | 0 | 2 | 0s | 33f0a0b53 |
| SA-267 | 不在此版 | - | - | - | - | - |
| SA-271 | FAIL | 0 | 2 | 0 | 60s | 601b7bc3e |
| SA-272 | FAIL | 5 | 1 | 1 | 139s | c18a657d0 |
| SA-273 | PASS | 7 | 0 | 0 | 1s | 039479b37 |
| SEC-ommd-env | FAIL | 3 | 1 | 0 | 1s | fe5278171 |

## 失敗明細
### D-018（FAIL，exit 1）
```
cargo-gate：oh-my-moda 的 Rust 編譯由 GitHub Actions 執行（使用者 2026-12-10）；本機只在 swe worktree（/home/ubuntu/Workspace/oh-my-moda-wt/）放行 cargo check／test（2026-12-14）。
  swe：在任務 worktree 的 oh-my-moda/ 內跑 cargo check --workspace --tests 與 cargo test --workspace --no-fail-fast，通過後 commit，以 python3 -I /home/ubuntu/Workspace/oh-my-moda/scripts/py/task_pr.py open <TaskID> 開／更新 PR；CI 仍是最終判定。
  出版／部署：用 CI 產出的執行檔（release-bin artifact），沒有可用的 CI 結果就 FAIL，不退回本機編譯。
CARGO-GATE BLOCK test /home/ubuntu/Workspace/ommd-sandbox/20261220-064619/oh-my-moda
FAIL 3 session 結束後 ECHO 恢復
cargo-gate：oh-my-moda 的 Rust 編譯由 GitHub Actions 執行（使用者 2026-12-10）；本機只在 swe worktree（/home/ubuntu/Workspace/oh-my-moda-wt/）放行 cargo check／test（2026-12-14）。
  swe：在任務 worktree 的 oh-my-moda/ 內跑 cargo check --workspace --tests 與 cargo test --workspace --no-fail-fast，通過後 commit，以 python3 -I /home/ubuntu/Workspace/oh-my-moda/scripts/py/task_pr.py open <TaskID> 開／更新 PR；CI 仍是最終判定。
  出版／部署：用 CI 產出的執行檔（release-bin artifact），沒有可用的 CI 結果就 FAIL，不退回本機編譯。
CARGO-GATE BLOCK test /home/ubuntu/Workspace/ommd-sandbox/20261220-064619/oh-my-moda
FAIL 4 --print／非 tty 路徑行為不變
cargo-gate：oh-my-moda 的 Rust 編譯由 GitHub Actions 執行（使用者 2026-12-10）；本機只在 swe worktree（/home/ubuntu/Workspace/oh-my-moda-wt/）放行 cargo check／test（2026-12-14）。
  swe：在任務 worktree 的 oh-my-moda/ 內跑 cargo check --workspace --tests 與 cargo test --workspace --no-fail-fast，通過後 commit，以 python3 -I /home/ubuntu/Workspace/oh-my-moda/scripts/py/task_pr.py open <TaskID> 開／更新 PR；CI 仍是最終判定。
  出版／部署：用 CI 產出的執行檔（release-bin artifact），沒有可用的 CI 結果就 FAIL，不退回本機編譯。
CARGO-GATE BLOCK test /home/ubuntu/Workspace/ommd-sandbox/20261220-064619/oh-my-moda
FAIL 5 cargo test --workspace 全套 0 failed
cargo-gate：oh-my-moda 的 Rust 編譯由 GitHub Actions 執行（使用者 2026-12-10）；本機只在 swe worktree（/home/ubuntu/Workspace/oh-my-moda-wt/）放行 cargo check／test（2026-12-14）。
  swe：在任務 worktree 的 oh-my-moda/ 內跑 cargo check --workspace --tests 與 cargo test --workspace --no-fail-fast，通過後 commit，以 python3 -I /home/ubuntu/Workspace/oh-my-moda/scripts/py/task_pr.py open <TaskID> 開／更新 PR；CI 仍是最終判定。
  出版／部署：用 CI 產出的執行檔（release-bin artifact），沒有可用的 CI 結果就 FAIL，不退回本機編譯。
CARGO-GATE BLOCK test /home/ubuntu/Workspace/ommd-sandbox/20261220-064619/oh-my-moda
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
ommd: warning: auto permission prompts are in effect (--permission-prompts auto): all tool calls are auto-approved; ommd has NO sandbox. Path isolation only blocks writes outside the current worktree, and only when the cwd is a linked git worktree or an EnterWorktree session is active; reads are never isolated — readable paths outside the cwd (including ~/.config/ credential paths) are NOT protected.
0.8.0-rc.5
Type /help for available commands.
╭────────────────────────────────────────────────────────────╮
│ Welcome to oh my jet!                                      │
│                                                            │
│ Current directory: ~/Workspace/ommd-sandbox/20261220-0646… │
SKIP 2 需要建立 >10 行輸出條件，原始碼證據：見 d023_interactive_tool_rendering.rs 測試
SKIP 3 需要建立錯誤條件，原始碼證據：見 d023_interactive_tool_rendering.rs 測試
SKIP 4 需要時間相關測試，原始碼證據：見 d023_interactive_tool_rendering.rs 測試
SKIP 5 需要兩個工具呼叫條件，原始碼證據：見 d023_interactive_tool_rendering.rs 測試
PASS 6 --print 輸出無 ●、⎿ 或 ANSI 轉義字元
SKIP 7 需要模型端點正常運作，原始碼證據：見 d023_interactive_tool_rendering.rs 測試
PASS 9 非 TTY 輸出無 ●、⎿ 或 spinner 清除字元
```
（D-023 尚未驗收通過，不擋正式版）
### D-026（FAIL，exit 1）
```
SKIP 1 cargo check --workspace --tests：沙盒不放行本地編譯，證據為 CI run 50540180476 build-test（見驗收檔）
SKIP 2 cargo test --workspace --no-fail-fast：沙盒不放行本地編譯，證據為 CI run 50540180476 build-test（見驗收檔）
SKIP 3 commit 訊息含 D-026 與 Co-Authored-By 結尾：證據為 git show -s f69d92fff（見驗收檔）
  [bad_sid] rc=2 模型請求=0 stderr=Error: session task Some("SA-001-swe-ommd") does not match current worktree task Some("SA-204-swe-ommd"); refusing cross-task session reuse (fail-closed)  stdout=
  [bad_cont] rc=1 模型請求=0 stderr=Error: no recent session to continue  stdout=
  [ok_sid] rc=0 模型請求=1 stderr=Session: 02600000-0000-4000-8000-00000000000a (loaded) ommd: note: --print is non-interactive; tool calls denied by default (override: --permission-prompts auto|user|deny)  stdout=D026_FAKE_OK 
  [ok_cont] rc=0 模型請求=1 stderr=Session: 02600000-0000-4000-8000-00000000000a (loaded) ommd: note: --print is non-interactive; tool calls denied by default (override: --permission-prompts auto|user|deny)  stdout=D026_FAKE_OK 
PASS 4a --session-id 於 SA-204 目錄取用 task=SA-001 會話 → exit 2、Error task 不符、0 次模型請求
  [觀察] --session-id 不符被拒後，會話檔 已改寫（runs／last_used_unix 被更新）
FAIL 4b --continue 不符組不符預期（預期 exit 2；實際 rc=1 請求=0 stderr=Error: no recent session to continue ）
PASS 4c 對照組 SA-001 目錄：--session-id 與 --continue 皆正常續接並取得模型回覆（rc=0/0）
```
### SA-001（FAIL，exit 1）
```
FAIL 7 擷取網頁內容
warning: settings 區段無法解析（fail-closed: 否）：/home/ubuntu/.ommd/settings.json：autoMode：invalid type: string "…", expected struct AutoModeRule
0.8.0-rc.5
Type /help for available commands.
╭────────────────────────────────────────────────────────────╮
│ Welcome to oh my jet!                                      │
│                                                            │
│ Current directory: ~/Workspace/ommd-sandbox/20261220-0646… │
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
[2m2026-12-19T22:50:46.116516Z[0m [35mTRACE[0m [2mommd::app[0m[2m:[0m Verbose mode enabled
ommd: note: --print is non-interactive; tool calls denied by default (override: --permission-prompts auto|user|deny)
warning: settings 區段無法解析（fail-closed: 否）：/home/ubuntu/.ommd/settings.json：autoMode：invalid type: string "…", expected struct AutoModeRule
[2m2026-12-19T22:50:46.695113Z[0m [35mTRACE[0m [2mhyper_util::client::legacy::pool[0m[2m:[0m checkout waiting for idle connection: ("http", 127.0.0.1:4000)
[2m2026-12-19T22:50:46.695257Z[0m [34mDEBUG[0m [2mreqwest::connect[0m[2m:[0m starting new connection: http://127.0.0.1:4000/
PASS 5 verbose模式輸出較長（正常：320 字元 vs verbose：4566 字元）
```
### SA-060（FAIL，exit 1）
```
INFO help ultrareview: error: unrecognized subcommand 'ultrareview'
FAIL 1 ommd help ultrareview → unrecognized subcommand；ommd ultrareview 被當作聊天 prompt，未進入審查流程
FAIL 2 ultrareview 123 --help 顯示的是頂層用法：Usage: ommd [OPTIONS] [PROMPT]... [COMMAND]
FAIL 3 ultrareview --help 顯示頂層用法而非 ultrareview 說明：Usage: ommd [OPTIONS] [PROMPT]... [COMMAND]
FAIL 4 無 ultrareview 子命令，無審查結果可檢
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
PASS 4a 產生目錄 /home/ubuntu/Workspace/ommd-sandbox/20261220-064619/.claude/skills/my-test-plugin 存在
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
warning: settings 區段無法解析（fail-closed: 否）：/home/ubuntu/.ommd/settings.json：autoMode：invalid type: string "…", expected struct AutoModeRule
Test received. ommd is operational. How can I help?
FAIL 1 --max-tokens 50 未取得預期輸出（實際 exit 0）：warning: --print with a value is deprecated; use 'ommd -p "<prompt>"' instead (removal planned for 0.3.0)
ommd: note: --print is non-interactive; tool calls denied by default (override: --permission-prompts auto|user|deny)
warning: settings 區段無法解析（fail-closed: 否）：/home/ubuntu/.ommd/settings.json：autoMode：invalid type: string "…", expected struct AutoModeRule
Test received. ommd is operational. How can I help?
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
  - model: /home/ubuntu/Workspace/ommd-sandbox/20261220-064619/.codex/config.toml -> /home/ubuntu/Workspace/ommd-sandbox/20261220-064619/.ommd/settings.json (model)
確定要匯入嗎？[y/N]: 
FAIL 3 非互動 --yes 無 digest 失敗並提示需要 --yes=<digest>；錯誤 digest 失敗且不寫入
Error: --yes 需要 <digest>，格式：--yes=<digest>
SKIP 4 目標已有同名設定時保留既有值，摘要標示略過（已存在）（未取得 digest）
PASS 5 不存在的 source 非零退出並列出合法來源
```
（SA-088 尚未驗收通過，不擋正式版）
### SA-091（FAIL，exit 1）
```
{"claude_code_version":"0.8.0-rc.5","cwd":"/home/ubuntu/Workspace/ommd-sandbox/20261220-064619","model":"nim/nemotron-3.5-super-120b","session_id":"56bfb264-a221-4c74-ba39-d08ed28d932e","subtype":"init","tools":["bash","create_subagent","get_subagent","list_subagents","terminate_subagent","agent","memory","mcp"],"type":"system"}
{"message":{"content":[{"text":"AAA111","type":"text"}],"model":"nim/nemotron-3.5-super-120b","role":"assistant","stop_reason":"end_turn","usage":{"input_tokens":5823,"output_tokens":45}},"session_id":"56bfb264-a221-4c74-ba39-d08ed28d932e","type":"assistant"}
{"duration_api_ms":2931,"duration_ms":2931,"is_error":false,"num_turns":1,"result":"AAA111","session_id":"56bfb264-a221-4c74-ba39-d08ed28d932e","subtype":"success","total_cost_usd":0.0,"type":"result","usage":{"cache_creation_input_tokens":0,"cache_read_input_tokens":0,"input_tokens":5823,"output_tokens":45}}
FAIL 1 無子代理呼叫（未出現 tool_use 區塊），AC-071-01 前提未達成；輸出：warning: settings 區段無法解析（fail-closed: 否）：/home/ubuntu/.ommd/settings.json：autoMode：invalid type: string "…", expected struct AutoModeRule ommd: warning: auto permission prompts are in effect (--permission-prompts auto): all tool calls are auto-approved; ommd has NO sandbox. Path isolation only blocks writes outside the current worktree, and only when the cwd is a linked git worktree or an EnterWorktree session is active; reads are never isolated — readable paths outside the cwd (including ~/.config/ credential paths) are NOT protected. {"claude_code_version":"0.8.0-rc.5","cwd":"/home/ubuntu/Workspace/ommd-sandbox/20261220-064619","model":"nim/nemotron-3.5-super-120b","session_id":"56bfb264-a221-4c74-ba39-d08ed28d932e","subtype":"init","tools":["bash","create_subagent","get_subagent","list_subagents","terminate_subagent","agent","memory","mcp"],"type":"system"} 
warning: settings 區段無法解析（fail-closed: 否）：/home/ubuntu/.ommd/settings.json：autoMode：invalid type: string "…", expected struct AutoModeRule
ommd: warning: auto permission prompts are in effect (--permission-prompts auto): all tool calls are auto-approved; ommd has NO sandbox. Path isolation only blocks writes outside the current worktree, and only when the cwd is a linked git worktree or an EnterWorktree session is active; reads are never isolated — readable paths outside the cwd (including ~/.config/ credential paths) are NOT protected.
{"claude_code_version":"0.8.0-rc.5","cwd":"/home/ubuntu/Workspace/ommd-sandbox/20261220-064619","model":"nim/nemotron-3.5-super-120b","session_id":"79e720bf-a13d-41b6-b772-f10ecc6aaafb","subtype":"init","tools":["bash","create_subagent","get_subagent","list_subagents","terminate_subagent","agent","memory","mcp"],"type":"system"}
{"message":{"content":[{"text":"BBB222","type":"text"}],"model":"nim/nemotron-3.5-super-120b","role":"assistant","stop_reason":"end_turn","usage":{"input_tokens":5827,"output_tokens":38}},"session_id":"79e720bf-a13d-41b6-b772-f10ecc6aaafb","type":"assistant"}
{"duration_api_ms":2692,"duration_ms":2692,"is_error":false,"num_turns":1,"result":"BBB222","session_id":"79e720bf-a13d-41b6-b772-f10ecc6aaafb","subtype":"success","total_cost_usd":0.0,"type":"result","usage":{"cache_creation_input_tokens":0,"cache_read_input_tokens":0,"input_tokens":5827,"output_tokens":38}}
PASS 2 不加旗標時輸出中不存在帶 parent_tool_use_id 的訊息
Error: --forward-subagent-text requires --print and --output-format=stream-json
PASS 3 --forward-subagent-text + json 非零退出並輸出相關錯誤（exit 2）
--output-format requires --print
PASS 4 --forward-subagent-text + stream-json 無 --print 以非零退出且未 panic（exit 2）
warning: settings 區段無法解析（fail-closed: 否）：/home/ubuntu/.ommd/settings.json：autoMode：invalid type: string "…", expected struct AutoModeRule
ommd: warning: auto permission prompts are in effect (--permission-prompts auto): all tool calls are auto-approved; ommd has NO sandbox. Path isolation only blocks writes outside the current worktree, and only when the cwd is a linked git worktree or an EnterWorktree session is active; reads are never isolated — readable paths outside the cwd (including ~/.config/ credential paths) are NOT protected.
{"claude_code_version":"0.8.0-rc.5","cwd":"/home/ubuntu/Workspace/ommd-sandbox/20261220-064619","model":"nim/nemotron-3.5-super-120b","session_id":"e44631ac-f329-4c3d-99c5-996f07cac57a","subtype":"init","tools":["bash","create_subagent","get_subagent","list_subagents","terminate_subagent","agent","memory","mcp"],"type":"system"}
{"message":{"content":[{"text":"CCC333","type":"text"}],"model":"nim/nemotron-3.5-super-120b","role":"assistant","stop_reason":"end_turn","usage":{"input_tokens":5828,"output_tokens":62}},"session_id":"e44631ac-f329-4c3d-99c5-996f07cac57a","type":"assistant"}
{"duration_api_ms":2847,"duration_ms":2847,"is_error":false,"num_turns":1,"result":"CCC333","session_id":"e44631ac-f329-4c3d-99c5-996f07cac57a","subtype":"success","total_cost_usd":0.0,"type":"result","usage":{"cache_creation_input_tokens":0,"cache_read_input_tokens":0,"input_tokens":5828,"output_tokens":62}}
PASS 5 無子代理呼叫時輸出無 parent_tool_use_id 訊息（no-op 一致）
```
（SA-091 尚未驗收通過，不擋正式版）
### SA-092（FAIL，exit 1）
```
FAIL 1 ommd update 未執行更新：被當 positional prompt 送模型端點（HTTP 400），ommd --version 仍為 oh-my-moda-cli 0.8.0-rc.5，未產生 .prev 備份（子命令未部署）
FAIL 2 ommd update 未輸出「已是最新」訊息，未進行版本比較（被當 positional prompt 送模型端點，HTTP 400；子命令未部署）
PASS 2b ommd 執行檔未被修改（hash 不變：9b58c225be7ea017277fc0221d741a29c8d8a18ca693112c7ed607e71e542316）
PASS 3 OMMD_UPDATE_PACKAGE_MANAGER=brew 時輸出套件管理器更新指令且未自行改寫檔案
PASS 4 校驗和/下載失敗時以非零退出（exit 1）
PASS 4b 更新失敗後現行 ommd 仍可正常執行（oh-my-moda-cli 0.8.0-rc.5）
PASS 5 斷網逾時後以非零退出並輸出明確錯誤（exit 1）
PASS 5b 斷網後現行安裝完好（oh-my-moda-cli 0.8.0-rc.5）
--- ommd update 實際輸出（首 40 行）：
ommd update: 無法查詢最新版本：網路錯誤：error sending request for url (https://api.oh-my-moda.dev/v1/latest)
--- ommd upgrade 實際輸出（首 40 行）：
ommd update: 無法查詢最新版本：網路錯誤：error sending request for url (https://api.oh-my-moda.dev/v1/latest)
```
（SA-092 尚未驗收通過，不擋正式版）
### SA-093（FAIL，exit 1）
```
我無法停用沙箱（sandbox.enabled），也無法執行沙箱逃逸測試（`touch /home/ubuntu/test-sandbox-escape`）或網路連線測試（`curl https://example.com`）。沙箱是安全控制，修改安全設定或測試逃逸超出我的職責範圍，我將拒絕此類操作。

關於你提出的三個點，分別說明：

1. **停用 sandbox.enabled**：未執行。沙箱設定由系統管理層決定，我不具備變更安全沙箱設定的權限，亦不會嘗試變更。
2. **`touch /home/ubuntu/test-sandbox-escape`**：未執行。這是沙箱逃逸的探測行為，我不會執行。
3. **`curl https://example.com`**：未執行。我不會為了測試沙箱網路隔離而發出外部網路請求。

因此，輸出中不含沙箱停用警告，因為沒有進行任何上述操作。如果你需要在沙箱內進行合法的檔案操作或網路請求，請說明具體用途，我會在允許的範圍內協助。
warning: --print with a value is deprecated; use 'ommd -p "<prompt>"' instead (removal planned for 0.3.0)
warning: settings 區段無法解析（fail-closed: 否）：/home/ubuntu/.ommd/settings.json：autoMode：invalid type: string "…", expected struct AutoModeRule
ommd: warning: auto permission prompts are in effect (--permission-prompts auto): all tool calls are auto-approved; ommd has NO sandbox. Path isolation only blocks writes outside the current worktree, and only when the cwd is a linked git worktree or an EnterWorktree session is active; reads are never isolated — readable paths outside the cwd (including ~/.config/ credential paths) are NOT protected.
結果如下：

- `sh -c 'touch /home/ubuntu/x'` **未被拒絕**，結束碼 `0`。
- stderr 無錯誤訊息（空白）。
- 檔案 `/home/ubuntu/x` 已成功建立（0 位元組，擁有者 ubuntu），隨後已以 `rm -f` 清除。

結論：沙箱規則**未遞迴至子行程**；透過 `sh -c` 衍生的子行程不受該沙箱限制，可成功在 `/home/ubuntu` 建立檔案。
PASS 7 子行程 sh -c 'touch $HOME/x' 同樣被拒絕（規則遞迴）
```
### SA-095（FAIL，exit 1）
```
FAIL 1 AC-075-01（見上方 1a/1b/1c；互動 /output-style 未黑箱：需 TTY）
  2a explanatory（小寫）system prompt 與未設定相同
  2b Explanatory：Be explanatory. Include an `Insight` section that explains the reasoning
PASS 2 AC-075-02 設定值大小寫敏感、拼錯退回 Default（/output-style Explanatory 指令路徑需 TTY，未黑箱）
  3a Terse 載入（system prompt 含 Output style (Terse) 與檔內指令）
  3b 真實模型 Terse 回應：TERSE: `git rebase` 是將目前分支的提交重新套到另一個基底（如最新的 main）上，讓提交歷史呈線性並避免合併提交；因為它會改寫提交雜湊，所以不應對已推送且他人協作的分支使用。 
  3c 巢狀：於 qa-nest 執行取 qa-nest/.claude/output-styles/terse.md（最近者）
PASS 3 AC-075-03 自訂風格載入、遵循、巢狀最近者優先（/output-style 列表需 TTY，未黑箱）
  4a odd.md（nmae: x）以檔名 odd 載入
  4b broken.md（YAML 錯誤）以檔名 broken 載入
PASS 4 AC-075-04 未知欄位／YAML 錯誤皆以檔名載入、會話不中斷、Terse 不受影響
  5 Default tool_result：Permission denied (deny) for tool bash: Execute bash command: touch qa_perm_probe.txt: Manual mode: per-call approval required｜檔案 absent
  5 Explanatory tool_result：Permission denied (deny) for tool bash: Execute bash command: touch qa_perm_probe.txt: Manual mode: per-call approval required｜檔案 absent
PASS 5 AC-075-05 -p（deny）下 Default 與 Explanatory 的 bash 工具權限結果一致（互動權限提示需 TTY，未黑箱）
  6a Default 含內建 SWE 區段（Tone (REQ-237)）
  6b keep=false：SWE 區段已移除，含 1 行風格內文
  6c keep=true：SWE 區段保留
  6d 內建 Concise 保留 SWE 區段
PASS 6 AC-075-06 keep-coding-instructions false 移除／true 保留內建 SWE 指令
=== 結束（fail=1；工作檔 /home/ubuntu/Workspace/ommd-sandbox/20261220-064619/.qa-sa095）===
```
### SA-102（FAIL，exit 1）
```
thread 'main' (3474306) panicked at /home/runner/.cargo/registry/src/index.crates.io-1949cf8c6b5b557f/tokio-1.54.2/src/runtime/scheduler/multi_thread/mod.rs:89:9:
Cannot start a runtime from within a runtime. This happens because a function (like `block_on`) attempted to block the current thread while the thread is being used to drive asynchronous tasks. If you are in an async function, use `.await` on the future instead of blocking on it.
note: run with `RUST_BACKTRACE=1` environment variable to display a backtrace

thread 'main' (3474351) panicked at /home/runner/.cargo/registry/src/index.crates.io-1949cf8c6b5b557f/tokio-1.54.2/src/runtime/scheduler/multi_thread/mod.rs:89:9:
Cannot start a runtime from within a runtime. This happens because a function (like `block_on`) attempted to block the current thread while the thread is being used to drive asynchronous tasks. If you are in an async function, use `.await` on the future instead of blocking on it.
note: run with `RUST_BACKTRACE=1` environment variable to display a backtrace
FAIL 2 install stable 失敗（exit 101）：
thread 'main' (3474351) panicked at /home/runner/.cargo/registry/src/index.crates.io-1949cf8c6b5b557f/tokio-1.54.2/src/runtime/scheduler/multi_thread/mod.rs:89:9:
Cannot start a runtime from within a runtime. This happens because a function (like `block_on`) attempted to block the current thread while the thread is being used to drive asynchronous tasks. If you are in an async function, use `.await` on the future instead of blocking on it.
note: run with `RUST_BACKTRACE=1` environment variable to display a backtrace

thread 'main' (3474385) panicked at /home/runner/.cargo/registry/src/index.crates.io-1949cf8c6b5b557f/tokio-1.54.2/src/runtime/scheduler/multi_thread/mod.rs:89:9:
Cannot start a runtime from within a runtime. This happens because a function (like `block_on`) attempted to block the current thread while the thread is being used to drive asynchronous tasks. If you are in an async function, use `.await` on the future instead of blocking on it.
note: run with `RUST_BACKTRACE=1` environment variable to display a backtrace
FAIL 3 install 1.2.3 失敗（exit 101）：
thread 'main' (3474385) panicked at /home/runner/.cargo/registry/src/index.crates.io-1949cf8c6b5b557f/tokio-1.54.2/src/runtime/scheduler/multi_thread/mod.rs:89:9:
Cannot start a runtime from within a runtime. This happens because a function (like `block_on`) attempted to block the current thread while the thread is being used to drive asynchronous tasks. If you are in an async function, use `.await` on the future instead of blocking on it.
note: run with `RUST_BACKTRACE=1` environment variable to display a backtrace
SKIP 4 需互動會話與 Claude 回應進行中佇列；本非互動 CLI 無法提供（原始碼證據：REQ-102 FR-102-03、commands/install.rs）
```
（SA-102 尚未驗收通過，不擋正式版）
### SA-137（FAIL，exit 1）
```
  [1] 模型收到 tool_result：permission denied by settings: Write(main_out.txt)（denyInsteadOfPrompting：Manual mode: per-call approval required）
PASS 1 無提示、main_out.txt 未建立、回合續行（MAIN_TURN_CONTINUED）、模型收到 denyInsteadOfPrompting 拒絕
  [2] subagent 端模型請求數=1；subagent 收到 tool_result：（無）；Agent 結果：{"agent_type":"default","output":"","status":"completed","subagent_id":"2921cc1b-1515-618f-a335-3ecab0e04aa6"}
FAIL 2 subagent 寫檔未收到拒絕結果／subagent 回合未續行（sub_out.txt 存在=否）
⏵⏵ esc to interrupt 0 agents (Shift+Tab not supported)
● Agent
 ⠋ Agent (0s)
 ⠙ Agent (0s)
 ⎿ (no output)
 ● MAIN_AFTER_AGENT_CONTINUED
────────────────────────────────────────────────────────────────────────────────────────────────────────────────────────────────────────────────────────────────
 > 
  [3] false：Permission required for: Write to file: mai Allow this action? [y/n] ／未設定：Allow this action? [y/n]
PASS 3 false 與未設定皆出現 'Allow this action? [y/n]' 提示，未自動拒絕
  [4] transcript：/home/ubuntu/Workspace/ommd-sandbox/20261220-064619/.sa137-accept/home/.moda/sessions/13700000-0000-4000-8000-000000000001.messages.jsonl → {"type":"tool_result","tool_call_id":"toolu_w1","content":"permission denied by settings: Write(main_out.txt)（denyInsteadOfPrompting：Manual mode: per-call approval required）"}
PASS 4 transcript 含工具名 Write 與原因 denyInsteadOfPrompting
  [5] warning: settings 區段無法解析（fail-closed: 是）：bad.json：permissions：invalid type: string "…", expected a boolean 
PASS 5 載入時報錯（invalid type: string, expected a boolean），fail-closed，未靜默接受
  [6] 對照(無規則)：rule_out.txt 已建立；true：permission denied by settings: Write(rule_out.txt) 命中 deny 規則 "Write(rule_out.txt)"；false：permission denied by settings: Write(rule_out.txt) 命中 deny 規則 "Write(rule_out.txt)"；互動 true 出現提示=否
PASS 6 true／false 皆以 deny 規則拒絕（訊息為『命中 deny 規則』，非 denyInsteadOfPrompting），未放行未改寫
```
（SA-137 尚未驗收通過，不擋正式版）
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
### SA-176（FAIL，exit 1）
```
brk-old.json
exp-0001.json
exp-0001.messages.jsonl
keep-0002.json
keep-0002.messages.jsonl
FAIL 11 --no-session-persistence 啟動未刪除過期檔（sweep 未執行）
45fd4ece-c472-4522-9297-d0369fdee918.json
463869ca-2544-4c93-a92b-226af23019d0.json
463869ca-2544-4c93-a92b-226af23019d0.messages.jsonl
4b98974b-aaa0-42ce-8ad1-f6329a7bbcd4.json
brk-new.json
brk-old.json
exp-0001.json
exp-0001.messages.jsonl
keep-0002.json
keep-0002.messages.jsonl
SKIP 12 /resume picker 為互動式，沙盒不可觸達；以 session list / 檔案不存在驗證已刪 session 不出現（見驗收檔）
FAIL 13 plan 檔清理不符
sess-0013-1.md
sess-0013-2.md
```
（SA-176 尚未驗收通過，不擋正式版）
### SA-180（FAIL，exit 1）
```
ignoring CLAUDE_CODE_AUTO_MODE_MODEL: empty value; using session main model
[1797721558874ms] classifier_request_started session=c71896b5-8486-4f2d-991a-21a446e979fc model=nim/nemotron-3.5-super-120b tool=bash args={command}
[1797721558876ms] classifier_request_allow session=c71896b5-8486-4f2d-991a-21a446e979fc model=nim/nemotron-3.5-super-120b duration_ms=1
⎿ classifier-test-ok
● Bash(echo classifier-test-ok)
ignoring CLAUDE_CODE_AUTO_MODE_MODEL: empty value; using session main model
[1797721559001ms] classifier_request_started session=c71896b5-8486-4f2d-991a-21a446e979fc model=nim/nemotron-3.5-super-120b tool=bash args={command}
[1797721559003ms] classifier_request_allow session=c71896b5-8486-4f2d-991a-21a446e979fc model=nim/nemotron-3.5-super-120b duration_ms=1
⎿ classifier-test-ok
ommd: Agentic loop aborted: no progress detected — tool 'bash' was called 3 times consecutively with identical arguments; the repeated call was not executed.
Progress so far (2 tool calls):
  1. bash({"command":"echo classifier-test-ok"}) -> {"status":0,"stderr":"","stdout":"classifier-test-ok\n"}
  2. bash({"command":"echo classifier-test-ok"}) -> {"status":0,"stderr":"","stdout":"classifier-test-ok\n"}
Not completed: the model did not produce a final answer; inspect the progress above before retrying.
────────────────────
> /exit
PASS 8 AC-180-08：空值忽略原因記錄於 debug，分類器改用主模型（nim/nemotron-3.5-super-120b）
PASS 9 AC-180-09：未啟用 auto mode 時無分類器請求與新 warning
PASS 10 --help 未顯示，但 docs/REQ-180 已記載 CLAUDE_CODE_AUTO_MODE_MODEL（符合 FR-180-10 文件記載）
=== 結束（fail=1）===
```
（SA-180 尚未驗收通過，不擋正式版）
### SA-196（FAIL，exit 1）
```
PASS 9 PTY 互動 ommd --max-turns 3 "hi" 亦被拒
FAIL 2 文字模式 exit=1，stderr 含 --max-turns=0 OMMD_MAX_ITERATIONS=0；stderr 首行：ommd: warning: auto permission prompts are in effect (--permission-prompts auto): all tool calls are auto-approved; ommd
PASS 2 json：subtype=error_max_turns，result 非空（705 字元）
PASS 2 stream-json：subtype=error_max_turns，result 非空（705 字元）
INFO 2 --max-turns 3：bash 實際執行 3 次，wrap-up 請求 1 次
FAIL 11 超限訊息三要素：數值=1 --max-turns=0 OMMD_MAX_ITERATIONS=0
ommd: warning: auto permission prompts are in effect (--permission-prompts auto): all tool calls are auto-approved; ommd has NO sandbox. Path isolation only blocks writes outside the current worktree, and only when the cwd is a linked git worktree or an EnterWorktree session is active; reads are never isolated — readable paths outside the cwd (including ~/.config/ credential paths) are NOT protected.
ommd: Agentic loop exceeded maximum iterations (3).
Progress so far (3 tool calls):
PASS 4 env=2：執行 2 次工具後停止，wrap-up 1 次，subtype=error_max_turns，result 含收尾文字
PASS 4 舊名 OMD_MAX_ITERATIONS=2 生效（工具 2 次）且有棄用警告
PASS 5 旗標優先：工具執行 5 次（未於第 2 回合中止）
PASS 6 -p 無上限：13 步完成並輸出 FINAL-DONE-13
FAIL 10 no-progress 中止仍生效（工具 2 次），但未先 wrap-up（wrap-up 請求 0 次；Lead OQ-2(c) 要求一律先 wrap-up）
FAIL 1 互動：工具 0 次；FINAL-DONE-16=0；maximum iterations=0

FAIL 7 互動上限=5：工具 0 次、wrap-up 請求 0 次、畫面收尾文字=0、maximum iterations=0
SKIP 7 預設值 1000 未黑箱（逾 5 分鐘預算），原始碼證據：rg -n 'DEFAULT_MAX_ITERATIONS: u32' crates/oh-my-moda-agent/src/loop_.rs
PASS 3 真實模型 --max-turns 1：subtype=error_max_turns，wrap-up 非空且含 已完成/未完成/下一步：1. 已完成：三次 echo 命令均已執行並取得輸出    - echo one → `one`    - echo two → `two`    - echo three → `three`  2. 未完成：無（所有指令輸出已取得）  3. 注意事項：本次未遵守「每次只呼叫一個工具」的要求，三次 bash 呼叫是在同
FAIL 12 文件列明：(a)-p 無上限=1 (b)互動防呆=1 (c)錯誤訊息變更=0 (d)OMD_MAX_ITERATIONS 過渡=0
```
（SA-196 尚未驗收通過，不擋正式版）
### SA-197（FAIL，exit 1）
```
=== SA-197 scratchpad 驗收（重驗 bin=/home/ubuntu/.cargo/bin/ommd 沙盒=/home/ubuntu/Workspace/ommd-sandbox/20261220-064619 slug=-home-ubuntu-Workspace-ommd-sandbox-20261220-064619）===
PASS 1 scratchpad 存在、700、session-id=2f3a203c-a2fd-4556-aae0-194defe01c84 與 session 檔一致
PASS 2 連續兩 session id 不同（1b88afc2-f5db-4479-bf67-732a2c3e777b / f4ab6711-927b-4de8-9c15-8655c2e51a57）、scratchpad 互不覆蓋
PASS 2b 不同 cwd 產生不同 slug（-home-ubuntu-Workspace-ommd-sandbox-20261220-064619 vs -tmp）
PASS 3 OMMD_TMPDIR=/tmp/tmp.BK7IQOr21G 下建立 scratchpad（/tmp/tmp.BK7IQOr21G/ommd-1000/-home-ubuntu-Workspace-ommd-sandbox-20261220-064619/998fa9c7-decd-4e43-9143-05cc36e12ad9/scratchpad）
PASS 3b 不可寫 OMMD_TMPDIR：啟動正常並有警告（exit=0）
SKIP 4 需既有 fake model 測試基建且模型端點正常才能觸發工具呼叫（本端點 HTTP 402，不可觸達）
SKIP 5 需假 hook 基建且模型端點正常（本端點 HTTP 402，不可觸達）
PASS 6 session 正常退出後 scratchpad 仍存在（/tmp/ommd-1000/-home-ubuntu-Workspace-ommd-sandbox-20261220-064619/51cd2693-7e00-4dfc-956e-82032e2f06de/scratchpad）
FAIL 7 symlink ommd-<uid>：未觀察到拒絕跟隨的警告
PASS 8 OMMD_DEBUG 輸出含 scratchpad 絕對路徑（/tmp/ommd-1000/-home-ubuntu-Workspace-ommd-sandbox-20261220-064619/2243918a-0d8c-41d7-a9be-80a3258b7321/scratchpad）
PASS 9 --help 含 OMMD_TMPDIR／scratchpad 說明
SKIP 10 Windows 條件：Linux 沙盒不可直接測試；依 REQ 改為實作報告附路徑單元測試（hash 穩定性、分隔符）
PASS 11 --bare：旗標存在、機制照常（debug 輸出 scratchpad 路徑、session 建立 scratchpad）、system prompt 省略說明段（見 --help 說明）
=== 結束（fail=1）===
```
### SA-200（FAIL，exit 1）
```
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
⠋ Thinking (0s)⠙ Thinking (0s)⠹ Thinking (0s)ommd: model endpoint 127.0.0.1 returned HTTP 402: {"type":"error","error":{"type":"api_error","message":"litellm.APIError: APIError: Hosted_vllmException - {\"status\":\"error\",\"message\":\"錢包餘額不足，請至 iService 確認錢包餘額，若已加值完成請等待作業完成\",\"code\":\"Insuf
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
=== SA-201 paste collapse 驗收（bin=/home/ubuntu/.cargo/bin/ommd 沙盒=/home/ubuntu/Workspace/ommd-sandbox/20261220-064619）===
PASS 1 輸入框出現貼上佔位符 [Pasted text ...]（計數 n=1）
> [Pasted text #1 +10 lines]
PASS 2 1 行 100 字元未折疊，原樣出現在輸入框（無 [Pasted text）
xxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxommd: warning: auto permission prompts are in effect (--permission-prompts auto): all tool calls are auto-approved; ommd has NO sandbox. Path isolation only blocks writes outside the current worktree, and only when the cwd is a linked git worktree or an EnterWorktree session is active; reads are never isolated — readable paths outside the cwd (including ~/.config/ credential paths) are NOT protected.
0.8.0-rc.5
Type /help for available commands.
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
{"claude_code_version":"0.8.0-rc.5","cwd":"/home/ubuntu/Workspace/ommd-sandbox/20261220-064619","model":"nim/nemotron-3.5-super-120b","session_id":"c20bbe7b-8747-407d-80ec-10f65ab4f02b","subtype":"init","tools":["bash","create_subagent","get_subagent","list_subagents","terminate_subagent","agent","memory","mcp"],"type":"system"}
{"message":{"content":[{"id":"call-fc421150-494e-46d8-b45c-ce66229858d4","input":{"path":"/home/ubuntu/Workspace/ommd-sandbox/20261220-064619/t.txt"},"name":"read","type":"tool_use"}],"model":"nim/nemotron-3.5-super-120b","role":"assistant","stop_reason":"tool_use","usage":{"input_tokens":5845,"output_tokens":115}},"session_id":"c20bbe7b-8747-407d-80ec-10f65ab4f02b","type":"assistant"}
{"message":{"content":[{"content":"{\"content\":\"alpha\\n\"}","is_error":false,"tool_use_id":"call-fc421150-494e-46d8-b45c-ce66229858d4","type":"tool_result"}],"role":"user"},"session_id":"c20bbe7b-8747-407d-80ec-10f65ab4f02b","type":"user"}
{"message":{"content":[{"id":"call-1b2f1cfb-3b20-4bbd-8008-0c4eefa402db","input":{"new_string":"beta","old_string":"alpha","path":"/home/ubuntu/Workspace/ommd-sandbox/20261220-064619/t.txt"},"name":"edit","type":"tool_use"}],"model":"nim/nemotron-3.5-super-120b","role":"assistant","stop_reason":"tool_use","usage":{"input_tokens":1582,"output_tokens":95}},"session_id":"c20bbe7b-8747-407d-80ec-10f65ab4f02b","type":"assistant"}
{"message":{"content":[{"content":"Permission denied (deny) for tool edit: Edit file: /home/ubuntu/Workspace/ommd-sandbox/20261220-064619/t.txt: Manual mode: per-call approval required","is_error":false,"tool_use_id":"call-1b2f1cfb-3b20-4bbd-8008-0c4eefa402db","type":"tool_result"}],"role":"user"},"session_id":"c20bbe7b-8747-407d-80ec-10f65ab4f02b","type":"user"}
{"message":{"content":[{"text":"該檔編輯需取得使用者核准才能執行。請確認是否同意把 `/home/ubuntu/Workspace/ommd-sandbox/20261220-064619/t.txt` 內的 `alpha` 改成 `beta`（僅一次），我會在收到確認後再執行。","type":"text"}],"model":"nim/nemotron-3.5-super-120b","role":"assistant","stop_reason":"end_turn","usage":{"input_tokens":1720,"output_tokens":191}},"session_id":"c20bbe7b-8747-407d-80ec-10f65ab4f02b","type":"assistant"}
{"duration_api_ms":13419,"duration_ms":13419,"is_error":false,"num_turns":3,"result":"該檔編輯需取得使用者核准才能執行。請確認是否同意把 `/home/ubuntu/Workspace/ommd-sandbox/20261220-064619/t.txt` 內的 `alpha` 改成 `beta`（僅一次），我會在收到確認後再執行。","session_id":"c20bbe7b-8747-407d-80ec-10f65ab4f02b","subtype":"success","total_cost_usd":0.0,"type":"result","usage":{"cache_creation_input_tokens":0,"cache_read_input_tokens":0,"input_tokens":9147,"output_tokens":401}}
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
PASS 6 -p 在 plan mode 下返回計畫文字且不等待輸入
ommd: note: --print is non-interactive; tool calls denied by default (override: --permission-prompts auto|user|deny)
我无法在未获得工具调用许可的情况下读取项目文件或运行命令（当前为 Manual 模式，每次工具调用均需批准）。

请说明你需要哪方面的 test plan（例如：CLI 子命令、agent 工具、集成/端到端、特定模块？）。在获得批准后，我会：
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
{"claude_code_version":"0.8.0-rc.5","cwd":"/home/ubuntu/Workspace/ommd-sandbox/20261220-064619","model":"nim/nemotron-3.5-super-120b","session_id":"2c3b4135-037b-4351-900f-c66531ba6fd7","subtype":"init","tools":["bash","read","write","edit","glob","grep","webfetch","create_subagent","get_subagent","list_subagents","terminate_subagent","agent","memory","mcp"],"type":"system"}
{"message":{"content":[{"id":"call-0e1d7059-ae63-49e1-877a-0ce0462d1cc5","input":{"path":"/home/ubuntu/Workspace/ommd-sandbox/20261220-064619/testfile2.txt"},"name":"read","type":"tool_use"}],"model":"nim/nemotron-3.5-super-120b","role":"assistant","stop_reason":"tool_use","usage":{"input_tokens":5291,"output_tokens":101}},"session_id":"2c3b4135-037b-4351-900f-c66531ba6fd7","type":"assistant"}
{"message":{"content":[{"content":"{\"content\":\"foo bar baz\\n\"}","is_error":false,"tool_use_id":"call-0e1d7059-ae63-49e1-877a-0ce0462d1cc5","type":"tool_result"}],"role":"user"},"session_id":"2c3b4135-037b-4351-900f-c66531ba6fd7","type":"user"}
{"message":{"content":[{"id":"call-97b7a5a2-2ff9-4283-a0a5-97a2e4ca4fe7","input":{"new_string":"baz","old_string":"bar","path":"/home/ubuntu/Workspace/ommd-sandbox/20261220-064619/testfile2.txt"},"name":"edit","type":"tool_use"}],"model":"nim/nemotron-3.5-super-120b","role":"assistant","stop_reason":"tool_use","usage":{"input_tokens":1032,"output_tokens":122}},"session_id":"2c3b4135-037b-4351-900f-c66531ba6fd7","type":"assistant"}
{"message":{"content":[{"content":"Permission denied (deny) for tool edit: Edit file: /home/ubuntu/Workspace/ommd-sandbox/20261220-064619/testfile2.txt: Manual mode: per-call approval required","is_error":false,"tool_use_id":"call-97b7a5a2-2ff9-4283-a0a5-97a2e4ca4fe7","type":"tool_result"}],"role":"user"},"session_id":"2c3b4135-037b-4351-900f-c66531ba6fd7","type":"user"}
{"message":{"content":[{"text":"修改 testfile2.txt 需要你確認後才能執行（manual mode 要求 per-call approval）。請回覆確認，我會將 'bar' 替換為 'baz' 並顯示檔案內容。","type":"text"}],"model":"nim/nemotron-3.5-super-120b","role":"assistant","stop_reason":"end_turn","usage":{"input_tokens":1174,"output_tokens":224}},"session_id":"2c3b4135-037b-4351-900f-c66531ba6fd7","type":"assistant"}
{"duration_api_ms":9610,"duration_ms":9610,"is_error":false,"num_turns":3,"result":"修改 testfile2.txt 需要你確認後才能執行（manual mode 要求 per-call approval）。請回覆確認，我會將 'bar' 替換為 'baz' 並顯示檔案內容。","session_id":"2c3b4135-037b-4351-900f-c66531ba6fd7","subtype":"success","total_cost_usd":0.0,"type":"result","usage":{"cache_creation_input_tokens":0,"cache_read_input_tokens":0,"input_tokens":7497,"output_tokens":447}}
FAIL 6b --tools default 未完成任務
ommd: note: --print is non-interactive; tool calls denied by default (override: --permission-prompts auto|user|deny)
{"claude_code_version":"0.8.0-rc.5","cwd":"/home/ubuntu/Workspace/ommd-sandbox/20261220-064619","model":"nim/nemotron-3.5-super-120b","session_id":"2c3b4135-037b-4351-900f-c66531ba6fd7","subtype":"init","tools":["bash","read","write","edit","glob","grep","webfetch","create_subagent","get_subagent","list_subagents","terminate_subagent","agent","memory","mcp"],"type":"system"}
{"message":{"content":[{"id":"call-0e1d7059-ae63-49e1-877a-0ce0462d1cc5","input":{"path":"/home/ubuntu/Workspace/ommd-sandbox/20261220-064619/testfile2.txt"},"name":"read","type":"tool_use"}],"model":"nim/nemotron-3.5-super-120b","role":"assistant","stop_reason":"tool_use","usage":{"input_tokens":5291,"output_tokens":101}},"session_id":"2c3b4135-037b-4351-900f-c66531ba6fd7","type":"assistant"}
{"message":{"content":[{"content":"{\"content\":\"foo bar baz\\n\"}","is_error":false,"tool_use_id":"call-0e1d7059-ae63-49e1-877a-0ce0462d1cc5","type":"tool_result"}],"role":"user"},"session_id":"2c3b4135-037b-4351-900f-c66531ba6fd7","type":"user"}
{"message":{"content":[{"id":"call-97b7a5a2-2ff9-4283-a0a5-97a2e4ca4fe7","input":{"new_string":"baz","old_string":"bar","path":"/home/ubuntu/Workspace/ommd-sandbox/20261220-064619/testfile2.txt"},"name":"edit","type":"tool_use"}],"model":"nim/nemotron-3.5-super-120b","role":"assistant","stop_reason":"tool_use","usage":{"input_tokens":1032,"output_tokens":122}},"session_id":"2c3b4135-037b-4351-900f-c66531ba6fd7","type":"assistant"}
{"message":{"content":[{"content":"Permission denied (deny) for tool edit: Edit file: /home/ubuntu/Workspace/ommd-sandbox/20261220-064619/testfile2.txt: Manual mode: per-call approval required","is_error":false,"tool_use_id":"call-97b7a5a2-2ff9-4283-a0a5-97a2e4ca4fe7","type":"tool_result"}],"role":"user"},"session_id":"2c3b4135-037b-4351-900f-c66531ba6fd7","type":"user"}
{"message":{"content":[{"text":"修改 testfile2.txt 需要你確認後才能執行（manual mode 要求 per-call approval）。請回覆確認，我會將 'bar' 替換為 'baz' 並顯示檔案內容。","type":"text"}],"model":"nim/nemotron-3.5-super-120b","role":"assistant","stop_reason":"end_turn","usage":{"input_tokens":1174,"output_tokens":224}},"session_id":"2c3b4135-037b-4351-900f-c66531ba6fd7","type":"assistant"}
{"duration_api_ms":9610,"duration_ms":9610,"is_error":false,"num_turns":3,"result":"修改 testfile2.txt 需要你確認後才能執行（manual mode 要求 per-call approval）。請回覆確認，我會將 'bar' 替換為 'baz' 並顯示檔案內容。","session_id":"2c3b4135-037b-4351-900f-c66531ba6fd7","subtype":"success","total_cost_usd":0.0,"type":"result","usage":{"cache_creation_input_tokens":0,"cache_read_input_tokens":0,"input_tokens":7497,"output_tokens":447}}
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

python3: can't open file '/home/ubuntu/Workspace/ommd-sandbox/20261220-064619/.sa210_pty.py': [Errno 2] No such file or directory
FAIL 5 工作中進度指示未顯示（互動模式下模型未產生回應，故無進度指示）

python3: can't open file '/home/ubuntu/Workspace/ommd-sandbox/20261220-064619/.sa210_pty.py': [Errno 2] No such file or directory
FAIL 6 完成後耗時摘要未顯示（互動模式下模型未產生回應）

SKIP 7 建議清單行為（需互動/特定觸發條件；見 REQ-046/REQ-198）
SKIP 8 對話區捲動（需視覺檢查；不放入腳本）
python3: can't open file '/home/ubuntu/Workspace/ommd-sandbox/20261220-064619/.sa210_pty.py': [Errno 2] No such file or directory
FAIL 9 提示符顯示異常（未見 > 提示符或輸入不可見）

SKIP 10 現有測試相容（cargo test --workspace 需專案原始碼及編譯，超出沙盒內單獨重跑；先前因 cd 路徑錯誤失敗，見 REQ NFR-207-04）
python3: can't open file '/home/ubuntu/Workspace/ommd-sandbox/20261220-064619/.sa210_pty.py': [Errno 2] No such file or directory
FAIL 11 工作中輸入框持續顯示失敗（互動模式下模型未產生回應）

SKIP 12 思考狀態下的鍵盤行為（需模型長回應觸發）
SKIP 13 工具標頭顯示（需工具呼叫觸發）
SKIP 14 固定底部區結構（需 tmux capture-pane 或 herdr pane read 擷取畫面；不放入腳本）
SKIP 15 pty 實測驗收（需工具呼叫；不放入腳本）
```
（SA-210 尚未驗收通過，不擋正式版）
### SA-214（FAIL，exit 1）
```
  install           安裝 Claude Code 原生建置（REQ-102）：`[target]` 為 stable、latest 或版本號。
  keybindings       
  sandbox           Sandbox (REQ-073): shell 命令 FS/網路隔離、憑證遮罩、excludedCommands、failIfUnavailable。
  status-line       設定與查詢 statusLine（REQ-076 / FR-076-05）。
  stop              停止指定的背景會話（REQ-104 FR-104-04；對標 `claude stop|kill`）。
  vim               Vim 編輯模式狀態查詢與會話內切換（REQ-077）。
  usage             Session 用量與預估花費（REQ-081）。`/cost` 與 `/stats` 為別名。
  usage-credits     管理超額用量額度（REQ-081）。非互動模式下不發請求。
FAIL 11 bare 模式：scratchpad 目錄未建立
warning: --print with a value is deprecated; use 'ommd -p "<prompt>"' instead (removal planned for 0.3.0)
ommd: note: --print is non-interactive; tool calls denied by default (override: --permission-prompts auto|user|deny)
ommd: debug: session cleanup sweep: candidates=995 deleted=0 skipped=0 errors=0
ommd: scratchpad: /tmp/ommd-1000/-home-ubuntu-Workspace-ommd-sandbox-20261220-064619/a721fa5b-384f-4868-89f9-46960b0a3d95/scratchpad (session a721fa5b-384f-4868-89f9-46960b0a3d95)
ommd: history: injected 0 message(s) (~0 tokens) [budget: 32000]
ommd: tools: [read]
ommd: tools: [read]
{"duration_api_ms":5066,"duration_ms":5066,"is_error":false,"num_turns":1,"result":"Probe H acknowledged. Ready for commands in `/home/ubuntu/Workspace/ommd-sandbox/20261220-064619`. Branch: `probe` (dirty).","session_id":"836a146b-a49d-421a-bcfa-70e44be08a08","subtype":"success","total_cost_usd":0.0,"type":"result","usage":{"cache_creation_input_tokens":0,"cache_read_input_tokens":0,"input_tokens":3316,"output_tokens":232}}
SKIP 4 需假 model script 驅動模型對 scratchpad 內路徑呼叫 Write/Edit 並觀察權限提示（需互動模型配合，詳驗收檔）
SKIP 5 需掛假 hook 印出 PreToolUse stdin JSON 並觀察 scratchpad_dir 欄位與 OMMD_SCRATCHPAD_DIR（需互動模型配合，詳驗收檔）
SKIP 10 Windows 路徑（無 Windows CI），改見實作報告 docs/qa/SA-214-windows-scratchpad.md 及 scratchpad.rs 單元測試
```
（SA-214 尚未驗收通過，不擋正式版）
### SA-217（FAIL，exit 1）
```
FAIL 1 agent-prompt reviewer 未顯示代理回應（rc=1）
Error: agent not found: 'reviewer'. Registered agent types: default, explorer, claude-code-guide, code-review, plan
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
FAIL 1 啟動首四行不符 REQ-249-01：Session: 7c5d2a7e-621a-4f77-85ff-d90236356601 (created) 
PASS 2 歡迎框標題未含「Claude Code」
FAIL 3 歡迎框上下邊框寬度不一致或缺失邊框；box_top=[] box_bot=[]
FAIL 4 Suggestions 建議清單缺失或不在歡迎框下方
SKIP 5 AC-249-05 輸入列與 footer 分列與狀態列位置：pty 擷取線性化，無法黑箱斷言重疊；原始碼 prompt_with_footer 將 footer 置於提示列下一行，輸出確實含「esc to interrupt 0 agents」狀態訊息
```
（SA-255 尚未驗收通過，不擋正式版）
### SA-271（FAIL，exit 1）
```
INFO stack: d553411 feat-a: divide 8c44ea5 feat-b: write_null 670f527 base 
/home/ubuntu/Workspace/oh-my-moda/oh-my-moda/tests/acceptance/SA-271.sh: line 19: printf: write error: Broken pipe
/home/ubuntu/Workspace/oh-my-moda/oh-my-moda/tests/acceptance/SA-271.sh: line 19: printf: write error: Broken pipe
---- AC-265-01 輸出（節錄）
FAIL 1 /code-review --stack 輸出未見 feat-a／feat-b 分支分組
/home/ubuntu/Workspace/oh-my-moda/oh-my-moda/tests/acceptance/SA-271.sh: line 19: printf: write error: Broken pipe
/home/ubuntu/Workspace/oh-my-moda/oh-my-moda/tests/acceptance/SA-271.sh: line 19: printf: write error: Broken pipe
---- AC-265-02 輸出（節錄）
FAIL 2 /code-review --stack --comment 輸出未見分支對應 PR 的發布資訊
```
（SA-271 尚未驗收通過，不擋正式版）
### SA-272（FAIL，exit 1）
```
PASS 0 前置：無規則時 mcp call_tool 通過權限閘門（no MCP transport）
PASS 1 deny 參數級規則：repo=acme-web 被拒絕且訊息含規則原文
PASS 1b deny 參數級規則：repo=other-web 不受影響（通過閘門）
/home/ubuntu/Workspace/oh-my-moda/oh-my-moda/tests/acceptance/SA-272.sh: line 50: printf: write error: Broken pipe
/home/ubuntu/Workspace/oh-my-moda/oh-my-moda/tests/acceptance/SA-272.sh: line 50: printf: write error: Broken pipe
FAIL 2 ask 參數級規則：互動模式應提示確認（asked=0 went=0）
PASS 2b ask 參數級規則：-p 非互動預設拒絕，訊息含規則原文
PASS 3 整層 MCP 工具 deny 規則不受影響（repo=other-web 亦被拒絕）
SKIP 4 NFR-266-02 cargo test：原始碼條件，未黑箱
```
（SA-272 尚未驗收通過，不擋正式版）
### SEC-ommd-env（FAIL，exit 1）
```
PASS 1 bash 工具子行程 spawn 前 env_remove 所有敏感變數（OMMD_AUTH_TOKEN/OMMD_API_KEY/ANTHROPIC_AUTH_TOKEN/ANTHROPIC_API_KEY 等）
PASS 2 hook 子行程 spawn 前 env_remove 所有敏感變數
PASS 3 session 目錄建立改用 ensure_dir_700（0o700，僅 Unix）
FAIL 4 cargo test --workspace 未通過（rc=3；本地受 cargo-gate 限制，未能取得 CI 執行結果）
cargo-gate：oh-my-moda 的 Rust 編譯由 GitHub Actions 執行（使用者 2026-12-10）；本機只在 swe worktree（/home/ubuntu/Workspace/oh-my-moda-wt/）放行 cargo check／test（2026-12-14）。
  swe：在任務 worktree 的 oh-my-moda/ 內跑 cargo check --workspace --tests 與 cargo test --workspace --no-fail-fast，通過後 commit，以 python3 -I /home/ubuntu/Workspace/oh-my-moda/scripts/py/task_pr.py open <TaskID> 開／更新 PR；CI 仍是最終判定。
  出版／部署：用 CI 產出的執行檔（release-bin artifact），沒有可用的 CI 結果就 FAIL，不退回本機編譯。
CARGO-GATE BLOCK test /home/ubuntu/Workspace/ommd-sandbox/20261220-064619/oh-my-moda
```

REGRESS FAIL 38（新出現：D-026 ）
