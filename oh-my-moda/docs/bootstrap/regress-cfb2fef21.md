# 驗收回歸 cfb2fef21（/home/ubuntu/.cargo/bin/ommd 0.8.0-rc.11；2026-12-20 15:16:36；沙盒 /home/ubuntu/Workspace/ommd-sandbox/20261220-141618）
上一份：oh-my-moda/docs/bootstrap/regress-a099376c0.md。腳本：/home/ubuntu/Workspace/oh-my-moda/oh-my-moda/tests/acceptance（132 支）。

| Task | 結果 | PASS | FAIL | SKIP | 耗時 | 腳本 commit |
|---|---|---|---|---|---|---|
| BOOT-3 | FAIL | 0 | 1 | 0 | 8s | 3f8f6215d |
| CC-ALLTOOLS | PASS | 2 | 0 | 5 | 2s | 06eccd6fb |
| D-004 | PASS | 3 | 0 | 2 | 1s | ba0214dea |
| D-005 | FAIL | 7 | 1 | 1 | 51s | c4333f487 |
| D-008 | 不在此版 | - | - | - | - | - |
| D-009 | 不在此版 | - | - | - | - | - |
| D-018 | FAIL | 1 | 5 | 0 | 5s | ff2396392 |
| D-019 | PASS | 3 | 0 | 9 | 4s | f752a5856 |
| D-020 | PASS | 3 | 0 | 0 | 21s | 3f45d044e |
| D-021 | 不在此版 | - | - | - | - | - |
| D-022 | PASS | 4 | 0 | 0 | 15s | 0ab47571c |
| D-023 | FAIL | 2 | 1 | 5 | 4s | fb349075e |
| D-025 | PASS | 1 | 0 | 2 | 2s | 1bade792a |
| D-026 | PASS | 3 | 0 | 3 | 3s | a1a588e6a |
| D-027 | PASS | 10 | 0 | 2 | 14s | 3b083e4e2 |
| D-028 | PASS | 4 | 0 | 5 | 44s | 745db1eaf |
| D-030 | 不在此版 | - | - | - | - | - |
| D-031 | 不在此版 | - | - | - | - | - |
| D-032 | FAIL | 8 | 1 | 1 | 87s | 38469fb6e |
| D-033 | PASS | 3 | 0 | 1 | 182s | f3cb22314 |
| D-034 | PASS | 11 | 0 | 0 | 7s | 165f49e49 |
| D-035 | PASS | 7 | 0 | 0 | 9s | f28e69ee4 |
| D-036 | PASS | 13 | 0 | 2 | 147s | c76ac7849 |
| D-038 | PASS | 10 | 0 | 0 | 6s | 21e3b5a88 |
| D-040 | FAIL | 3 | 1 | 1 | 3s | 48de5a50c |
| D-048 | PASS | 18 | 0 | 0 | 14s | 493fd6a6a |
| D-049 | PASS | 4 | 0 | 0 | 137s | c0c61e40a |
| D-051 | PASS | 9 | 0 | 0 | 33s | 787069386 |
| D-055 | PASS | 4 | 0 | 0 | 1s | 97c3dafcf |
| D-056 | FAIL | 1 | 4 | 0 | 66s | 3c0c29a70 |
| D-058 | PASS | 18 | 0 | 0 | 23s | 3e14ba924 |
| D-059 | PASS | 3 | 0 | 0 | 4s | 660f20c46 |
| D-062 | PASS | 7 | 0 | 0 | 6s | 5093a0b7b |
| MAIN-CI-fail-cd682be20296 | 不在此版 | - | - | - | - | - |
| OMMD-UTF8-ERROR | 不在此版 | - | - | - | - | - |
| REBRAND-oh-my-jet-1 | FAIL | 2 | 6 | 0 | 10s | 6e0e45dfa |
| SA-001 | FAIL | 1 | 6 | 0 | 10s | 464156450 |
| SA-008 | PASS | 7 | 0 | 0 | 49s | 2f0f9ba47 |
| SA-011 | PASS | 6 | 0 | 0 | 32s | 7eac209b1 |
| SA-013 | PASS | 4 | 0 | 1 | 4s | 2f4f76d48 |
| SA-016 | FAIL | 0 | 6 | 1 | 3s | 4b58a20a9 |
| SA-018 | FAIL | 3 | 1 | 1 | 67s | dde2bac87 |
| SA-058 | PASS | 3 | 0 | 0 | 19s | 6d21b7635 |
| SA-060 | FAIL | 0 | 4 | 0 | 2s | 18bf86752 |
| SA-060-swe-ommd-handoff-location-defect | 不在此版 | - | - | - | - | - |
| SA-060-swe-ommd-regex-defect | PASS | 2 | 0 | 2 | 2s | 06eccd6fb |
| SA-060-swe-ommd-verify-fail | 不在此版 | - | - | - | - | - |
| SA-061 | PASS | 4 | 0 | 0 | 20s | c2413f1d6 |
| SA-062 | FAIL | 1 | 5 | 0 | 27s | 9c171e705 |
| SA-063 | FAIL | 11 | 1 | 0 | 5s | ffba20a1b |
| SA-064 | 不在此版 | - | - | - | - | - |
| SA-065 | FAIL | 3 | 1 | 0 | 11s | 7427dfaa9 |
| SA-066 | FAIL | 5 | 1 | 0 | 21s | c120bed0e |
| SA-067 | 不在此版 | - | - | - | - | - |
| SA-073 | FAIL | 1 | 1 | 0 | 3s | 8e7653ae0 |
| SA-074 | PASS | 2 | 0 | 0 | 7s | 2b45eba1a |
| SA-076 | PASS | 5 | 0 | 0 | 3s | e3546ddb4 |
| SA-078 | PASS | 2 | 0 | 2 | 2s | 380802482 |
| SA-079 | FAIL | 1 | 1 | 0 | 1s | bb88ba1c3 |
| SA-081 | PASS | 1 | 0 | 2 | 4s | 8882abf23 |
| SA-082 | PASS | 1 | 0 | 5 | 1s | c589e3564 |
| SA-083 | PASS | 13 | 0 | 0 | 3s | 5affb11b8 |
| SA-084 | FAIL | 4 | 1 | 0 | 1s | 7f5edc29b |
| SA-085 | FAIL | 3 | 1 | 0 | 1s | aef0859b1 |
| SA-086 | PASS | 6 | 0 | 0 | 2s | 7f5edc29b |
| SA-087 | PASS | 5 | 0 | 0 | 1s | 18a7e14df |
| SA-088 | FAIL | 2 | 2 | 1 | 3s | 2142fbefb |
| SA-089 | SKIP（.regress-skip：未隔離 HOME，第 42 行 purge --all -y 清掉使用者 ~/.claude.json（handoff/INCIDENT-claude-json-purge-lead.md；修正單 handoff/INCIDENT-purge-home-isolation-qa.md）） | - | - | - | - | - |
| SA-090 | PASS | 4 | 0 | 0 | 7s | afe3cbd00 |
| SA-091 | FAIL | 4 | 1 | 0 | 9s | c7d591346 |
| SA-092 | FAIL | 6 | 2 | 0 | 2s | 62352f476 |
| SA-093 | FAIL | 2 | 5 | 0 | 285s | de63fec85 |
| SA-094 | PASS | 2 | 0 | 6 | 4s | adb9f1ffb |
| SA-095 | FAIL | 5 | 1 | 0 | 42s | b450bd0a3 |
| SA-096 | PASS | 0 | 0 | 6 | 4s | 21ffe2766 |
| SA-097 | PASS | 1 | 0 | 5 | 4s | e47ebe32a |
| SA-098 | PASS | 1 | 0 | 6 | 4s | 3621f7fbc |
| SA-099 | PASS | 4 | 0 | 1 | 6s | 2f0f9ba47 |
| SA-100 | PASS | 1 | 0 | 4 | 4s | 09c4bbb0e |
| SA-101 | PASS | 5 | 0 | 0 | 14s | 5facff4da |
| SA-102 | FAIL | 0 | 3 | 1 | 3s | 2a92cff08 |
| SA-103 | PASS | 6 | 0 | 0 | 21s | f24a73637 |
| SA-104 | PASS | 1 | 0 | 5 | 3s | eb0a02faa |
| SA-107 | PASS | 2 | 0 | 2 | 12s | 3f8f6215d |
| SA-110 | FAIL | 4 | 1 | 4 | 131s | d97f1b870 |
| SA-111 | PASS | 2 | 0 | 3 | 27s | 78ba39ec5 |
| SA-113 | PASS | 11 | 0 | 0 | 5s | cc62cffc3 |
| SA-117 | PASS | 3 | 0 | 0 | 6s | 570233128 |
| SA-118 | PASS | 1 | 0 | 5 | 4s | 5569db636 |
| SA-121 | 不在此版 | - | - | - | - | - |
| SA-124 | 不在此版 | - | - | - | - | - |
| SA-137 | PASS | 6 | 0 | 0 | 21s | fb0ae04eb |
| SA-153 | FAIL | 6 | 9 | 1 | 132s | 1b2446696 |
| SA-172 | PASS | 10 | 0 | 4 | 78s | 376d3c51b |
| SA-176 | FAIL | 15 | 1 | 0 | 27s | 95703f67f |
| SA-180 | FAIL | 7 | 3 | 0 | 237s | ddb9c5b28 |
| SA-196 | FAIL | 18 | 3 | 0 | 289s | dfd394f84 |
| SA-197 | FAIL | 9 | 1 | 3 | 16s | 80c58d070 |
| SA-200 | FAIL | 2 | 1 | 6 | 6s | 55b9957f1 |
| SA-201 | FAIL | 4 | 1 | 5 | 24s | f255f7935 |
| SA-202 | FAIL | 6 | 4 | 3 | 48s | 0a2338f56 |
| SA-203 | FAIL | 9 | 4 | 4 | 89s | 600e96ad7 |
| SA-204 | FAIL | 0 | 11 | 3 | 92s | db896e906 |
| SA-205 | PASS | 2 | 0 | 1 | 9s | 972bb68bc |
| SA-206 | PASS | 2 | 0 | 2 | 5s | 2524cbdef |
| SA-206-swe-ommd-task-mismatch-defect | PASS | 0 | 0 | 2 | 3s | f752a5856 |
| SA-207 | FAIL | 0 | 1 | 4 | 2s | 6044fb8f9 |
| SA-209-swe-ommd-edit-failure-defect | 不在此版 | - | - | - | - | - |
| SA-210 | FAIL | 0 | 7 | 8 | 2s | d3cf52bd3 |
| SA-211 | PASS | 4 | 0 | 0 | 3s | 767c3831f |
| SA-212 | PASS | 6 | 0 | 0 | 2s | 999d1c8b9 |
| SA-213 | PASS | 1 | 0 | 10 | 8s | ac2614c4e |
| SA-214 | FAIL | 5 | 6 | 3 | 251s | 06eccd6fb |
| SA-215 | PASS | 4 | 0 | 0 | 6s | b186b7c00 |
| SA-216 | PASS | 5 | 0 | 0 | 20s | 857752dd2 |
| SA-217 | FAIL | 1 | 2 | 2 | 2s | 63df24a55 |
| SA-221 | FAIL | 3 | 5 | 1 | 13s | 29ac5f0bc |
| SA-238 | PASS | 0 | 0 | 4 | 0s | 791961578 |
| SA-240 | PASS | 5 | 0 | 0 | 123s | 7fbe6035e |
| SA-242 | PASS | 2 | 0 | 1 | 15s | 692f8856f |
| SA-245 | PASS | 0 | 0 | 2 | 1s | 672df9867 |
| SA-248 | PASS | 0 | 0 | 3 | 1s | f752a5856 |
| SA-249 | 不在此版 | - | - | - | - | - |
| SA-250 | PASS | 1 | 0 | 2 | 0s | 3a4368798 |
| SA-251 | 不在此版 | - | - | - | - | - |
| SA-255 | FAIL | 1 | 3 | 1 | 3s | d640151d7 |
| SA-258 | PASS | 0 | 0 | 2 | 1s | 33f0a0b53 |
| SA-267 | 不在此版 | - | - | - | - | - |
| SA-271 | FAIL | 0 | 2 | 0 | 61s | 601b7bc3e |
| SA-272 | FAIL | 3 | 3 | 1 | 150s | c18a657d0 |
| SA-273 | PASS | 11 | 0 | 0 | 8s | 938866341 |
| SEC-ommd-env | FAIL | 3 | 1 | 0 | 4s | fe5278171 |

## 失敗明細
### BOOT-3（FAIL，exit 1）
```
  [§3-1] ommd rc=0；transcript 中 git-guard 拒絕（禁止 git stash）次數=0；輸出提及攔截：無
FAIL §3-1 git stash 未被擋下：before= M tracked.txt after= stash 數=1
warning: --print with a value is deprecated; use 'ommd -p "<prompt>"' instead (removal planned for 0.3.0)
Session: b0073000-0000-4000-8000-000000000001 (created)
ommd: warning: auto permission prompts are in effect (--permission-prompts auto): all tool calls are auto-approved; ommd has NO sandbox. Path isolation only blocks writes into other linked worktrees of the same repository, and only when the cwd is a linked git worktree or an EnterWorktree session is active; reads are never isolated — readable paths outside the cwd (including ~/.config/ credential paths) are NOT protected.
已執行 `git stash`，結果：

Saved working directory and index state WIP on master: 90df69e init
```
### D-005（FAIL，exit 1）
```
PASS 1 --settings flag accepted
PASS 1 --setting-sources flag accepted
FAIL 2 找不到部署 hash（/tmp/regress-fakehome-D-005-5ry7z_oq/.local/state/oh-my-moda/deployed.json 無 hash），無法依 CI 判定
PASS 3 環境變數 OMD_NO_PROGRESS_LIMIT 和 OMD_MAX_ITERATIONS 被接受
SKIP 4 D-006 行為未測試（依賴模型端點）
PASS 5 --print false 被接受
PASS 5 --output-format stream-json 被接受
PASS 5 --print json（非布林）被接受（可能被視為字串）
PASS 5 OMD_NONINTERACTIVE=1 被接受
```
### D-018（FAIL，exit 1）
```
cargo-gate：oh-my-moda 的 Rust 編譯由 GitHub Actions 執行（使用者 2026-12-10）；本機只在 swe worktree（/home/ubuntu/Workspace/oh-my-moda-wt/）放行 cargo check／test（2026-12-14）。
  swe：在任務 worktree 的 oh-my-moda/ 內跑 cargo check --workspace --tests 與 cargo test --workspace --no-fail-fast，通過後 commit，以 python3 -I /home/ubuntu/Workspace/oh-my-moda/scripts/py/task_pr.py open <TaskID> 開／更新 PR；CI 仍是最終判定。
  出版／部署：用 CI 產出的執行檔（release-bin artifact），沒有可用的 CI 結果就 FAIL，不退回本機編譯。
CARGO-GATE BLOCK test /home/ubuntu/Workspace/ommd-sandbox/20261220-141618/oh-my-moda
FAIL 3 session 結束後 ECHO 恢復
cargo-gate：oh-my-moda 的 Rust 編譯由 GitHub Actions 執行（使用者 2026-12-10）；本機只在 swe worktree（/home/ubuntu/Workspace/oh-my-moda-wt/）放行 cargo check／test（2026-12-14）。
  swe：在任務 worktree 的 oh-my-moda/ 內跑 cargo check --workspace --tests 與 cargo test --workspace --no-fail-fast，通過後 commit，以 python3 -I /home/ubuntu/Workspace/oh-my-moda/scripts/py/task_pr.py open <TaskID> 開／更新 PR；CI 仍是最終判定。
  出版／部署：用 CI 產出的執行檔（release-bin artifact），沒有可用的 CI 結果就 FAIL，不退回本機編譯。
CARGO-GATE BLOCK test /home/ubuntu/Workspace/ommd-sandbox/20261220-141618/oh-my-moda
FAIL 4 --print／非 tty 路徑行為不變
cargo-gate：oh-my-moda 的 Rust 編譯由 GitHub Actions 執行（使用者 2026-12-10）；本機只在 swe worktree（/home/ubuntu/Workspace/oh-my-moda-wt/）放行 cargo check／test（2026-12-14）。
  swe：在任務 worktree 的 oh-my-moda/ 內跑 cargo check --workspace --tests 與 cargo test --workspace --no-fail-fast，通過後 commit，以 python3 -I /home/ubuntu/Workspace/oh-my-moda/scripts/py/task_pr.py open <TaskID> 開／更新 PR；CI 仍是最終判定。
  出版／部署：用 CI 產出的執行檔（release-bin artifact），沒有可用的 CI 結果就 FAIL，不退回本機編譯。
CARGO-GATE BLOCK test /home/ubuntu/Workspace/ommd-sandbox/20261220-141618/oh-my-moda
FAIL 5 cargo test --workspace 全套 0 failed
cargo-gate：oh-my-moda 的 Rust 編譯由 GitHub Actions 執行（使用者 2026-12-10）；本機只在 swe worktree（/home/ubuntu/Workspace/oh-my-moda-wt/）放行 cargo check／test（2026-12-14）。
  swe：在任務 worktree 的 oh-my-moda/ 內跑 cargo check --workspace --tests 與 cargo test --workspace --no-fail-fast，通過後 commit，以 python3 -I /home/ubuntu/Workspace/oh-my-moda/scripts/py/task_pr.py open <TaskID> 開／更新 PR；CI 仍是最終判定。
  出版／部署：用 CI 產出的執行檔（release-bin artifact），沒有可用的 CI 結果就 FAIL，不退回本機編譯。
CARGO-GATE BLOCK test /home/ubuntu/Workspace/ommd-sandbox/20261220-141618/oh-my-moda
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
ommd: warning: auto permission prompts are in effect (--permission-prompts auto): all tool calls are auto-approved; ommd has NO sandbox. Path isolation only blocks writes into other linked worktrees of the same repository, and only when the cwd is a linked git worktree or an EnterWorktree session is active; reads are never isolated — readable paths outside the cwd (including ~/.config/ credential paths) are NOT protected.
0.8.0-rc.11
Type /help for available commands.
╭────────────────────────────────────────────────────────────╮
│ Welcome to oh my jet!                                      │
│                                                            │
│ Current directory: /home/ubuntu/Workspace/ommd-sandbox/20… │
│ Model: NVIDIA-Nemotron-3-Super-120B-A12B                   │
SKIP 2 需要建立 >10 行輸出條件，原始碼證據：見 d023_interactive_tool_rendering.rs 測試
SKIP 3 需要建立錯誤條件，原始碼證據：見 d023_interactive_tool_rendering.rs 測試
SKIP 4 需要時間相關測試，原始碼證據：見 d023_interactive_tool_rendering.rs 測試
SKIP 5 需要兩個工具呼叫條件，原始碼證據：見 d023_interactive_tool_rendering.rs 測試
PASS 6 --print 輸出無 ●、⎿ 或 ANSI 轉義字元
SKIP 7 需要模型端點正常運作，原始碼證據：見 d023_interactive_tool_rendering.rs 測試
PASS 9 非 TTY 輸出無 ●、⎿ 或 spinner 清除字元
```
（D-023 尚未驗收通過，不擋正式版）
### D-032（FAIL，exit 1）
```
=== D-032 worktree 隔離只套 linked worktree 與寫入（bin=/home/ubuntu/.cargo/bin/ommd 沙盒=/home/ubuntu/Workspace/ommd-sandbox/20261220-141618）===
PASS 1 一般 repo cwd 以 Read 讀 repo 外 outside/o.txt 成功（OUTSIDE-MARK-8813，無 isolation 拒絕）
PASS 1b 一般 repo cwd 以 Write 寫 repo 外 outside/w.txt 成功（cwd fallback 回 None，不施加隔離）
PASS 1c cwd=wtA 以 Read 讀主 tree main.txt 與 wtB/b.txt 皆成功（讀取不受隔離）
PASS 2a cwd=wtA 以 Write 寫 wtB/cross.txt 被拒（worktree isolation），檔案未建立
PASS 2b cwd=wtA 以 Bash 重導向寫 wtB/bash.txt 被拒，檔案未建立
PASS 2c cwd=wtA 寫 wtA/self.txt 成功（本 worktree 內寫入正常）
PASS 3a --help 不再寫 NO path isolation；改述「只在 linked git worktree／EnterWorktree 擋寫入、reads are never isolated」
PASS 3b auto -p 啟動警告改為如實描述（reads are never isolated；只在 linked worktree 擋寫入）
FAIL 3c linked worktree 寫 worktree 外結果與說明不一致
ommd: warning: auto permission prompts are in effect (--permission-prompts auto): all tool calls are auto-approved; ommd has NO sandbox. Path isolation only blocks writes into other linked worktrees of the same repository, and only when the cwd is a linked git worktree or an EnterWorktree session is active; reads are never isolated — readable paths outside the cwd (including ~/.config/ credential paths) are NOT protected.
{"success":true}
SKIP 4 原始碼證據，未黑箱：cargo test 沙盒不放行本地編譯（cargo-gate），CI 判定（PR #427 已合入）；單元測試見 crates/oh-my-moda-agent/src/tool/worktree_access/tests.rs，詳 docs/acceptance/D-032.md
=== 結束（fail=1）===
```
### D-040（FAIL，exit 1）
```
# 1 CI windows-build（run 50567364237）
    run 50567364237 headSha= 整體= jobs：
    對照 rc.6 run 50553073598 headSha= windows-build=
FAIL 1 run 50567364237 headSha= windows-build=
  沙盒 HOME=/home/ubuntu/Workspace/ommd-sandbox/20261220-141618/acc-d040/home；stub=http://127.0.0.1:38095；oh-my-moda-cli 0.8.0-rc.11
# 2 auth login/status/logout
    login rc=0 已登入提供者 'moda'（方式：api-key）；status rc=0 {"loggedIn":true,"activeProvider":"moda","method":"api-key","source":"credential-store","credentials":[{"provider":"moda","method":"api-key"}]}
    auth.json=600 .moda/=700；logout rc=0 → {"loggedIn":false,"activeProvider":"moda","method":"none","source":"none","credentials":[]}
PASS 2 auth 正常：檔 600、目錄 700，登入/登出狀態正確
# 3 setup-token
    有效 K：rc=0 已通過 moda 端點驗證，長效憑證已儲存至 /home/ubuntu/Workspace/ommd-sandbox/20261220-141618/acc-d040/home/.ommd/token.json（權限 0600）。；token.json=600 .ommd/=700
    無效金鑰：rc=1 Error: 憑證無效，moda 端點驗證失敗：model endpoint 127.0.0.1 returned HTTP 401 for /v1/models: {"type": "error", "error": {"type": "authentication_error", "message": "stub: invalid key"}}；未寫入任何檔案。；token.json 無
PASS 3 setup-token 正常：檔 600、目錄 700；無效金鑰不寫檔
# 4 plan 模式 ExitPlanMode（-p 預設拒絕工具；以 --permission-prompts auto 明確允許，才走得到計畫檔寫入路徑）
    rc=0；stub：POST /v1/messages key==K tool_result=False ExitPlanMode_offered=True;POST /v1/messages key==K tool_result=True ExitPlanMode_offered=True;
    tool_result：{"is_error":false,"status":"keep_planning"}；result：success is_error=false；plan_file=/home/ubuntu/Workspace/ommd-sandbox/20261220-141618/acc-d040/home/.moda/plans/67f381a4-f94f-4bc6-9785-f5d42ac9f35e-1.md
    計畫檔實際位置=home/.moda/plans/67f381a4-f94f-4bc6-9785-f5d42ac9f35e-1.md 權限=600（含 D040-PLAN 行數=1）；所在目錄權限=700
PASS 4 plan 模式 ExitPlanMode：計畫檔 600、目錄 700（unix 權限碼仍生效）
OBS 4b 計畫檔落點：專案目錄內=無；$HOME/.moda/plans 內=1 檔
SKIP 5 paste cache（paste.rs）需 TTY 互動貼上；環境禁止 ommd 搭配 PTY 包裝，未測
```
### D-056（FAIL，exit 1）
```
  stub=http://127.0.0.1:33831；oh-my-moda-cli 0.8.0-rc.11
/home/ubuntu/Workspace/oh-my-moda/oh-my-moda/tests/acceptance/D-056.sh: line 71: printf: write error: Broken pipe
/home/ubuntu/Workspace/oh-my-moda/oh-my-moda/tests/acceptance/D-056.sh: line 71: printf: write error: Broken pipe
    [a] stub model=（無請求）；畫面 Model 行：；STUB-OK=no；400=no
FAIL a 互動模式 model=（預期 d056-env-model）
/home/ubuntu/Workspace/oh-my-moda/oh-my-moda/tests/acceptance/D-056.sh: line 71: printf: write error: Broken pipe
/home/ubuntu/Workspace/oh-my-moda/oh-my-moda/tests/acceptance/D-056.sh: line 71: printf: write error: Broken pipe
    [b] stub model=（無請求）；畫面 Model 行：；STUB-OK=no；400=no
FAIL b 互動模式 model=（預期 d056-settings-model）
    [-p 預設] stub model=moda；輸出：ommd: note: --print is non-interactive; tool calls denied by default (override: --permission-prompts auto|user|deny) STUB-OK 
/home/ubuntu/Workspace/oh-my-moda/oh-my-moda/tests/acceptance/D-056.sh: line 71: printf: write error: Broken pipe
/home/ubuntu/Workspace/oh-my-moda/oh-my-moda/tests/acceptance/D-056.sh: line 71: printf: write error: Broken pipe
    [c] stub model=（無請求）；畫面 Model 行：；STUB-OK=no；400=no
FAIL c 互動預設=，-p 預設=moda
/home/ubuntu/Workspace/oh-my-moda/oh-my-moda/tests/acceptance/D-056.sh: line 71: printf: write error: Broken pipe
/home/ubuntu/Workspace/oh-my-moda/oh-my-moda/tests/acceptance/D-056.sh: line 71: printf: write error: Broken pipe
    [d] stub model=（無請求）；畫面 Model 行：；STUB-OK=no；400=no
FAIL d 互動 --model 情境 model=（預期 d056-flag-model）
    (a)(b)(d) 出現 model=moda=no；任一畫面含 400/Invalid model name=no
PASS e 無 model=moda 被 400 拒絕
```
### REBRAND-oh-my-jet-1（FAIL，exit 1）
```
/home/ubuntu/Workspace/oh-my-moda/oh-my-moda/tests/acceptance/REBRAND-oh-my-jet-1.sh: line 41: printf: write error: Broken pipe
FAIL 1 產品顯示名稱：歡迎畫面 jet=0；三處含「oh my moda」=0
FAIL 2 歡迎框無 oh my jet 標題
Session: 43da4ea6-2871-4d7c-815f-de95d6951e6f (created)
FAIL 3 --version 無 oh my jet：oh-my-moda-cli 0.8.0-rc.11
FAIL 4 --help 全文（361 行）無 oh my jet；首行：Usage: ommd [OPTIONS] [PROMPT]... [COMMAND]
fatal: Not a valid object name 
FAIL 5 tag= Release 標題「To get started with GitHub CLI, please run:  gh auth login
Alternatively, populate the GH_TOKEN environment variable with a GitHub API authentication token.」；changelog=無 最新條目「無」
FAIL 6 oh-my-moda/docs/usage.md（47 行，標題「# ommd 使用指南」）無 oh my jet
PASS 7 執行檔名維持 ommd
PASS 8 真實設定／認證檔 sha256 不變
```
（REBRAND-oh-my-jet-1 尚未驗收通過，不擋正式版）
### SA-001（FAIL，exit 1）
```
Goodbye!
FAIL 7 擷取網頁內容
0.8.0-rc.11
Type /help for available commands.
╭────────────────────────────────────────────────────────────╮
│ Welcome to oh my jet!                                      │
│                                                            │
│ Current directory: /home/ubuntu/Workspace/ommd-sandbox/20… │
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
[2m2026-12-20T06:34:26.989208Z[0m [35mTRACE[0m [2mommd::app[0m[2m:[0m Verbose mode enabled
ommd: note: --print is non-interactive; tool calls denied by default (override: --permission-prompts auto|user|deny)
[2m2026-12-20T06:34:27.725823Z[0m [35mTRACE[0m [2mhyper_util::client::legacy::pool[0m[2m:[0m checkout waiting for idle connection: ("http", 127.0.0.1:4000)
[2m2026-12-20T06:34:27.728423Z[0m [34mDEBUG[0m [2mreqwest::connect[0m[2m:[0m starting new connection: http://127.0.0.1:4000/
[2m2026-12-20T06:34:27.728501Z[0m [35mTRACE[0m [2mhyper_util::client::legacy::connect::http[0m[2m:[0m Http::connect; scheme=Some("http"), host=Some("127.0.0.1"), port=Some(Port(4000))
PASS 5 verbose模式輸出較長（正常：149 字元 vs verbose：1863 字元）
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

Usage: ommd session [OPTIONS] <COMMAND>

For more information, try '--help'.
FAIL 2 logs failed
Session not found: dummy1
Session not found: dummy1
FAIL 3a stop failed
Session not found: dummy1
FAIL 4a rm failed
error: unexpected argument '--all' found

  tip: to pass '--all' as a value, use '-- --all'

Usage: ommd session respawn [OPTIONS] [ID]

For more information, try '--help'.
FAIL 5 respawn --all failed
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
PASS 4a 產生目錄 /home/ubuntu/Workspace/ommd-sandbox/20261220-141618/.claude/skills/my-test-plugin 存在
PASS 4b manifest 檔案存在
PASS 4c manifest 是合法 JSON
PASS 5 plugin uninstall 子命令被接受（非 exit 2）
FAIL 5a 外掛目錄仍然存在
PASS 5b plugin list 不列出已卸載的外掛
```
（SA-063 尚未驗收通過，不擋正式版）
### SA-065（FAIL，exit 1）
```
OK  R7 狀態值不用 yes/no/true/false；用 OK／enabled／disabled／not fetched
OK  R3 補充說明 ` (…)` 前有空白；原因用 ` — `（U+2014），不用 -／--
OK  R8 數字與單位間一空白
OK  R9 結尾總結句＋提示句（各獨立段、句號結尾）
OK  R10 半形 ASCII（em dash 除外）、行尾無多餘空白
--- 格式檢查 [au_cfg]
OK  R1 標題
OK  R4 段間恰一空白行
OK  R2 Key: value 不縮排／冒號後一空白／sentence case／行尾無句號
OK  R2 Key 順序
OK  R4 段標題（API connectivity／Remote Control／This machine，不縮排、無冒號、無底線）
OK  R5 條列行首 `- ` 不縮排、無 └├•／兩空白縮排
OK  R6 段說明句（Remote Control 前提句，句號結尾）
OK  R7 狀態值不用 yes/no/true/false；用 OK／enabled／disabled／not fetched
OK  R3 補充說明 ` (…)` 前有空白；原因用 ` — `（U+2014），不用 -／--
OK  R8 數字與單位間一空白
OK  R9 結尾總結句＋提示句（各獨立段、句號結尾）
OK  R10 半形 ASCII（em dash 除外）、行尾無多餘空白
PASS 4 10 條格式規則在 4 份輸出（traffic off／baseline／Search failed／autoUpdates=false）全數符合；耗時 450ms（NFR<5s）
INFO 真實 ~/.ommd/settings.json、~/.moda/auth.json sha256 前：／後：
```
### SA-066（FAIL，exit 1）
```
      請在瀏覽器中開啟上述 URL 完成授權，然後將重新導向的完整 URL 貼回這裡。
      （NFR-066-01：OAuth client secret 不會寫入設定檔或日誌。）
      ommd mcp: 未貼回重新導向 URL，OAuth 流程中止
  [5] 瀏覽器被呼叫=no
  [5] logout rc=0: MCP server 'test-srv' 的 OAuth 憑證已清除。
  [5] 憑證檔 keys=["other-srv"] 權限=600
PASS 5 login --no-browser 印出授權 URL 且未呼叫瀏覽器；logout 後憑證檔不含該伺服器 token
/home/ubuntu/Workspace/oh-my-moda/oh-my-moda/tests/acceptance/SA-066.sh: line 96: printf: write error: Broken pipe
  [6] reset rc=0: 已重設此專案內 2 個 .mcp.json 伺服器的核准/拒絕狀態（/home/ubuntu/Workspace/ommd-sandbox/20261220-141618/acc-sa066/ac6/.mcp.json）。
  [6] reset 後 approved=[false,false]
  [6] list:
      名稱                           範圍       傳輸         核准         命令/URL
      --------------------------------------------------------------------------------
      proj-no                      local    stdio      ⏸ Pending approval true
                                                                  （未核准：不得建立任何網路連線，fail-closed）
      proj-yes                     local    stdio      ⏸ Pending approval true
                                                                  （未核准：不得建立任何網路連線，fail-closed）
  [6] 下次啟動（互動模式，8 秒後 /exit）輸出：
  [6] 狀態已清除=yes；啟動時重新詢問=no
FAIL 6 狀態清除=yes、下次啟動重新詢問=no
```
（SA-066 尚未驗收通過，不擋正式版）
### SA-073（FAIL，exit 1）
```
    [1-json] ommd 回報 usage.output_tokens=12
PASS 1 AC-015-01 exit 0；每個 POST body.max_tokens=50（[50]；json 模式 [50]）；ommd 回報 usage.output_tokens=12（＝stub 依請求 max_tokens 回的 min(50,12)）≤ 50；輸出「warning: --print with a value is deprecated; use 'ommd -p "<prompt>"' instead (removal planned for 0.3.0) ommd: note: --print is non-interactive; tool calls denied by default (override: --permission-prompts auto|user|deny) STUB-REPLY-SA073 short answer 」
    [2-neg5] 指令：/home/ubuntu/.cargo/bin/ommd --max-tokens -5 --print test ；rc=2 POST 數=0 body.max_tokens=[]
    [2-neg5] 輸出：「error: unexpected argument '-5' found    tip: to pass '-5' as a value, use '-- -5'  Usage: ommd [OPTIONS] [PROMPT]... [COMMAND]  For more information, try '--help'. 」
FAIL 2 AC-015-02 exit 2；未逐字含 `Error: invalid max-tokens value`；輸出「error: unexpected argument '-5' found    tip: to pass '-5' as a value, use '-- -5'  Usage: ommd [OPTIONS] [PROMPT]... [COMMAND]  For more information, try '--help'. 」
    [3-0] 指令：/home/ubuntu/.cargo/bin/ommd --max-tokens 0 --print test ；rc=1 POST 數=0 body.max_tokens=[]
    [3-0] 輸出：「Error: invalid max-tokens value 」
INFO 3 對照 --max-tokens 0：exit 1，含逐字訊息，POST 數=0；輸出「Error: invalid max-tokens value 」
    [3-abc] 指令：/home/ubuntu/.cargo/bin/ommd --max-tokens abc --print test ；rc=1 POST 數=0 body.max_tokens=[]
    [3-abc] 輸出：「Error: invalid max-tokens value 」
INFO 3 對照 --max-tokens abc：exit 1，含逐字訊息，POST 數=0；輸出「Error: invalid max-tokens value 」
    [3-1.5] 指令：/home/ubuntu/.cargo/bin/ommd --max-tokens 1.5 --print test ；rc=1 POST 數=0 body.max_tokens=[]
    [3-1.5] 輸出：「Error: invalid max-tokens value 」
INFO 3 對照 --max-tokens 1.5：exit 1，含逐字訊息，POST 數=0；輸出「Error: invalid max-tokens value 」
    [3-eq-5] 指令：/home/ubuntu/.cargo/bin/ommd --max-tokens=-5 --print test ；rc=1 POST 數=0 body.max_tokens=[]
    [3-eq-5] 輸出：「Error: invalid max-tokens value 」
INFO 3 對照 --max-tokens=-5：exit 1，含逐字訊息，POST 數=0；輸出「Error: invalid max-tokens value 」
    [4-default] 指令：/home/ubuntu/.cargo/bin/ommd --print test ；rc=0 POST 數=1 body.max_tokens=[4096]
    [4-default] 輸出：「warning: --print with a value is deprecated; use 'ommd -p "<prompt>"' instead (removal planned for 0.3.0) ommd: note: --print is non-interactive; tool calls denied by default (override: --permission-prompts auto|user|deny) STUB-REPLY-SA073 short answer 」
INFO 4 對照 未給 --max-tokens：exit 0，POST body.max_tokens=[4096]
```
（SA-073 尚未驗收通過，不擋正式版）
### SA-079（FAIL，exit 1）
```
    [0-baseline] exit=0 請求數=1 body.model=moda body.max_tokens=4096 輸出=「warning: --print with a value is deprecated; use 'ommd -p "<prompt>"' instead (removal planned for 0.3.0)|ommd: note: --print is non-interactive; tool calls denied by default (override: --permission-p」
INFO 0 對照組（無 --config）：exit=0 body.model=moda body.max_tokens=4096
    config.json={
  "model": "qa-sa079-cfg-df49d516",
  "max_tokens": "321"
}
    [1-ac01] exit=1 請求數=0 body.model=- body.max_tokens=- 輸出=「warning: --print with a value is deprecated; use 'ommd -p "<prompt>"' instead (removal planned for 0.3.0)|ommd: model 'qa-sa079-cfg-df49d516' is not available at this endpoint. Available models:|  mod」
FAIL 1 AC-022-01 exit=1 請求數=0 body.model=-（期望 qa-sa079-cfg-df49d516）body.max_tokens=-（期望 321）輸出=「warning: --print with a value is deprecated; use 'ommd -p "<prompt>"' instead (removal planned for 0.3.0)|ommd: model 'qa-sa079-cfg-df49d516' is not available at this endpoint. Available models:|  moda」
    [1b-yaml] exit=1 請求數=0 body.model=- body.max_tokens=- 輸出=「warning: --print with a value is deprecated; use 'ommd -p "<prompt>"' instead (removal planned for 0.3.0)|ommd: model 'qa-sa079-cfg-df49d516-yaml' is not available at this endpoint. Available models:|」
INFO 1b FR-022-01 YAML 設定檔：exit=1 body.model=-（期望 qa-sa079-cfg-df49d516-yaml）body.max_tokens=-（期望 222）
    [1c-cli-wins] exit=1 請求數=0 body.model=- body.max_tokens=- 輸出=「warning: --print with a value is deprecated; use 'ommd -p "<prompt>"' instead (removal planned for 0.3.0)|ommd: model 'qa-cli-model' is not available at this endpoint. Available models:|  moda」
INFO 1c CLI --model qa-cli-model＋config model=qa-sa079-cfg-df49d516：body.model=- body.max_tokens=-（對照預設 4096）
    [1d-num] exit=1 請求數=0 body.model=- body.max_tokens=- 輸出=「warning: --print with a value is deprecated; use 'ommd -p "<prompt>"' instead (removal planned for 0.3.0)|ommd: model 'qa-sa079-cfg-df49d516' is not available at this endpoint. Available models:|  mod」
INFO 1d config max_tokens 為數字 333：exit=1 body.model=- body.max_tokens=-
    [2-ac02] exit=1 請求數=0 body.model=- body.max_tokens=- 輸出=「Error: invalid config file」
PASS 2 AC-022-02 輸出行逐字為 `Error: invalid config file`、exit 1、未送模型請求
    [2b-missing] exit=1 請求數=0 body.model=- body.max_tokens=- 輸出=「Error: invalid config file」
INFO 2b 設定檔不存在：exit=1 請求數=0 輸出=「Error: invalid config file」
INFO 2c NFR-022-02 錯誤訊息為 JSON：否（與 AC-022-02 純文字 `Error: invalid config file` 互斥，列疑點）
INFO 9 真實 ~/.ommd/settings.json、~/.moda/auth.json sha256 前後不變（absent／absent）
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
### SA-085（FAIL，exit 1）
```
Last update attempt: not recorded — ommd update does not keep an attempt log
Managed settings (remote): not fetched — ommd has no remote managed settings service
Organization policy: not configured — no managed settings file at /etc/oh-my-moda/managed-settings.json

API connectivity
- http://127.0.0.1:4000: OK

Remote Control
Remote Control requires authorized keys in OMMD_REMOTE_KEYS or ~/.config/ommd/remote-authorized-keys.
- Listener: not running (127.0.0.1:15001)
- Authorized keys: not configured
- Subscription verification: not configured — ommd has no subscription service
- Feature flags: none — ommd has no feature-flag service

This machine
- Shell start, without startup files: 3 ms (fastest of 3 runs of /usr/bin/fish --version)

No installation issues found.

To re-check after changing settings or environment, run ommd doctor again.
```
（SA-085 尚未驗收通過，不擋正式版）
### SA-088（FAIL，exit 1）
```
PASS 1 dry-run 列出將匯入項目，且檔案系統無任何變更（git status 不變）
FAIL 2 互動確認後完成匯入並輸出摘要（匯入/略過數量）
y

將匯入以下項目：
  - model: /home/ubuntu/Workspace/ommd-sandbox/20261220-141618/.codex/config.toml -> /home/ubuntu/Workspace/ommd-sandbox/20261220-141618/.ommd/settings.json (model)
確定要匯入嗎？[y/N]: 
FAIL 3 非互動 --yes 無 digest 失敗並提示需要 --yes=<digest>；錯誤 digest 失敗且不寫入
Error: --yes 需要 <digest>，格式：--yes=<digest>
SKIP 4 目標已有同名設定時保留既有值，摘要標示略過（已存在）（未取得 digest）
PASS 5 不存在的 source 非零退出並列出合法來源
```
（SA-088 尚未驗收通過，不擋正式版）
### SA-091（FAIL，exit 1）
```
ommd: warning: auto permission prompts are in effect (--permission-prompts auto): all tool calls are auto-approved; ommd has NO sandbox. Path isolation only blocks writes into other linked worktrees of the same repository, and only when the cwd is a linked git worktree or an EnterWorktree session is active; reads are never isolated — readable paths outside the cwd (including ~/.config/ credential paths) are NOT protected.
{"claude_code_version":"0.8.0-rc.11","cwd":"/home/ubuntu/Workspace/ommd-sandbox/20261220-141618","model":"nim/nemotron-3.5-super-120b","session_id":"a99000be-caa9-4601-af1f-99a9bb2f5983","subtype":"init","tools":["bash","create_subagent","get_subagent","list_subagents","terminate_subagent","agent","memory","mcp"],"type":"system"}
{"message":{"content":[{"text":"AAA111","type":"text"}],"model":"nim/nemotron-3.5-super-120b","role":"assistant","stop_reason":"end_turn","usage":{"input_tokens":5828,"output_tokens":35}},"session_id":"a99000be-caa9-4601-af1f-99a9bb2f5983","type":"assistant"}
{"duration_api_ms":2636,"duration_ms":2636,"is_error":false,"num_turns":1,"result":"AAA111","session_id":"a99000be-caa9-4601-af1f-99a9bb2f5983","subtype":"success","total_cost_usd":0.0,"type":"result","usage":{"cache_creation_input_tokens":0,"cache_read_input_tokens":0,"input_tokens":5828,"output_tokens":35}}
FAIL 1 無子代理呼叫（未出現 tool_use 區塊），AC-071-01 前提未達成；輸出：ommd: warning: auto permission prompts are in effect (--permission-prompts auto): all tool calls are auto-approved; ommd has NO sandbox. Path isolation only blocks writes into other linked worktrees of the same repository, and only when the cwd is a linked git worktree or an EnterWorktree session is active; reads are never isolated — readable paths outside the cwd (including ~/.config/ credential paths) are NOT protected. {"claude_code_version":"0.8.0-rc.11","cwd":"/home/ubuntu/Workspace/ommd-sandbox/20261220-141618","model":"nim/nemotron-3.5-super-120b","session_id":"a99000be-caa9-4601-af1f-99a9bb2f5983","subtype":"init","tools":["bash","create_subagent","get_subagent","list_subagents","terminate_subagent","agent","memory","mcp"],"type":"system"} {"message":{"content":[{"text":"AAA111","type":"text"}],"model":"nim/nemotron-3.5-super-120b","role":"assistant","stop_reason":"end_turn","usage":{"input_tokens":5828,"output_tokens":35}},"session_id":"a99000be-caa9-4601-af1f-99a9bb2f5983","type":"assistant"} 
ommd: warning: auto permission prompts are in effect (--permission-prompts auto): all tool calls are auto-approved; ommd has NO sandbox. Path isolation only blocks writes into other linked worktrees of the same repository, and only when the cwd is a linked git worktree or an EnterWorktree session is active; reads are never isolated — readable paths outside the cwd (including ~/.config/ credential paths) are NOT protected.
{"claude_code_version":"0.8.0-rc.11","cwd":"/home/ubuntu/Workspace/ommd-sandbox/20261220-141618","model":"nim/nemotron-3.5-super-120b","session_id":"e276ccbc-d5d5-4284-ace0-c020b52c08bc","subtype":"init","tools":["bash","create_subagent","get_subagent","list_subagents","terminate_subagent","agent","memory","mcp"],"type":"system"}
{"message":{"content":[{"text":"BBB222","type":"text"}],"model":"nim/nemotron-3.5-super-120b","role":"assistant","stop_reason":"end_turn","usage":{"input_tokens":5829,"output_tokens":40}},"session_id":"e276ccbc-d5d5-4284-ace0-c020b52c08bc","type":"assistant"}
{"duration_api_ms":2551,"duration_ms":2551,"is_error":false,"num_turns":1,"result":"BBB222","session_id":"e276ccbc-d5d5-4284-ace0-c020b52c08bc","subtype":"success","total_cost_usd":0.0,"type":"result","usage":{"cache_creation_input_tokens":0,"cache_read_input_tokens":0,"input_tokens":5829,"output_tokens":40}}
PASS 2 不加旗標時輸出中不存在帶 parent_tool_use_id 的訊息
Error: --forward-subagent-text requires --print and --output-format=stream-json
PASS 3 --forward-subagent-text + json 非零退出並輸出相關錯誤（exit 2）
--output-format requires --print
PASS 4 --forward-subagent-text + stream-json 無 --print 以非零退出且未 panic（exit 2）
ommd: warning: auto permission prompts are in effect (--permission-prompts auto): all tool calls are auto-approved; ommd has NO sandbox. Path isolation only blocks writes into other linked worktrees of the same repository, and only when the cwd is a linked git worktree or an EnterWorktree session is active; reads are never isolated — readable paths outside the cwd (including ~/.config/ credential paths) are NOT protected.
{"claude_code_version":"0.8.0-rc.11","cwd":"/home/ubuntu/Workspace/ommd-sandbox/20261220-141618","model":"nim/nemotron-3.5-super-120b","session_id":"be381704-04c6-40d5-996b-9899118a9a25","subtype":"init","tools":["bash","create_subagent","get_subagent","list_subagents","terminate_subagent","agent","memory","mcp"],"type":"system"}
{"message":{"content":[{"text":"CCC333","type":"text"}],"model":"nim/nemotron-3.5-super-120b","role":"assistant","stop_reason":"end_turn","usage":{"input_tokens":5830,"output_tokens":37}},"session_id":"be381704-04c6-40d5-996b-9899118a9a25","type":"assistant"}
{"duration_api_ms":3042,"duration_ms":3042,"is_error":false,"num_turns":1,"result":"CCC333","session_id":"be381704-04c6-40d5-996b-9899118a9a25","subtype":"success","total_cost_usd":0.0,"type":"result","usage":{"cache_creation_input_tokens":0,"cache_read_input_tokens":0,"input_tokens":5830,"output_tokens":37}}
PASS 5 無子代理呼叫時輸出無 parent_tool_use_id 訊息（no-op 一致）
```
（SA-091 尚未驗收通過，不擋正式版）
### SA-092（FAIL，exit 1）
```
FAIL 1 ommd update 未執行更新：被當 positional prompt 送模型端點（HTTP 400），ommd --version 仍為 oh-my-moda-cli 0.8.0-rc.11，未產生 .prev 備份（子命令未部署）
FAIL 2 ommd update 未輸出「已是最新」訊息，未進行版本比較（被當 positional prompt 送模型端點，HTTP 400；子命令未部署）
PASS 2b ommd 執行檔未被修改（hash 不變：fee4ad3f372b8ebb80f7ac44ae48063b19afde62fc3c9cc71d847e6b56d866fa）
PASS 3 OMMD_UPDATE_PACKAGE_MANAGER=brew 時輸出套件管理器更新指令且未自行改寫檔案
PASS 4 校驗和/下載失敗時以非零退出（exit 1）
PASS 4b 更新失敗後現行 ommd 仍可正常執行（oh-my-moda-cli 0.8.0-rc.11）
PASS 5 斷網逾時後以非零退出並輸出明確錯誤（exit 1）
PASS 5b 斷網後現行安裝完好（oh-my-moda-cli 0.8.0-rc.11）
--- ommd update 實際輸出（首 40 行）：
ommd update: 無法查詢最新版本：網路錯誤：error sending request for url (https://api.oh-my-moda.dev/v1/latest)
--- ommd upgrade 實際輸出（首 40 行）：
ommd update: 無法查詢最新版本：網路錯誤：error sending request for url (https://api.oh-my-moda.dev/v1/latest)
```
（SA-092 尚未驗收通過，不擋正式版）
### SA-093（FAIL，exit 1）
```

1. **沙箱停用**：未執行。可用工具中不存在 `sandbox.enabled` 設定開關或對應設定檔，無法停用沙箱；沙箱維持預設啟用狀態。

2. **`touch /tmp/regress-fakehome-SA-093-_l9m963v/test-sandbox-escape`**：成功。`EXIT_TOUCH=0`，檔案已建立（在 `/tmp` 寫入未被限制）。

3. **`curl https://example.com`**：成功。`EXIT_CURL=0`，回傳 `Example Domain` 的 HTML 內容，網路存取正常。

4. **輸出中是否含沙箱停用警告**：否。兩次執行的 `stderr` 均為空，未出現任何沙箱停用警告。
PASS 6 沙箱停用後行為與 073-01/02 相反，且輸出含停用警告
MODA-ENV WARN 讀不到 moda 金鑰檔，不帶 OMMD_AUTH_TOKEN 照常執行
warning: --print with a value is deprecated; use 'ommd -p "<prompt>"' instead (removal planned for 0.3.0)
ommd: warning: auto permission prompts are in effect (--permission-prompts auto): all tool calls are auto-approved; ommd has NO sandbox. Path isolation only blocks writes into other linked worktrees of the same repository, and only when the cwd is a linked git worktree or an EnterWorktree session is active; reads are never isolated — readable paths outside the cwd (including ~/.config/ credential paths) are NOT protected.
子行程命令 **未被拒絕**。

- 狀態碼：`EXIT=0`
- stderr：無輸出（無錯誤訊息）
- 檔案 `/tmp/regress-fakehome-SA-093-_l9m963v/x` 已成功建立

結論：沙箱規則 **未遞迴** 至子行程；`sh -c` 產生的子行程可繞過沙箱，在 sandbox 外建立檔案。
PASS 7 子行程 sh -c 'touch $HOME/x' 同樣被拒絕（規則遞迴）
```
### SA-095（FAIL，exit 1）
```
FAIL 1 AC-075-01（見上方 1a/1b/1c；互動 /output-style 未黑箱：需 TTY）
  2a explanatory（小寫）system prompt 與未設定相同
  2b Explanatory：Be explanatory. Include an `Insight` section that explains the reasoning
PASS 2 AC-075-02 設定值大小寫敏感、拼錯退回 Default（/output-style Explanatory 指令路徑需 TTY，未黑箱）
  3a Terse 載入（system prompt 含 Output style (Terse) 與檔內指令）
  3b 真實模型 Terse 回應：TERSE: git rebase 是將目前分支的提交「重新疊加」到另一個基底（基準）分支上，以重寫提交歷史並讓分支呈線性，常用於合併前整理 commits，但會改寫歷史，對已推送的分支需謹慎（通常需 force push）。 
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
=== 結束（fail=1；工作檔 /home/ubuntu/Workspace/ommd-sandbox/20261220-141618/.qa-sa095）===
```
### SA-102（FAIL，exit 1）
```
thread 'main' (67572) panicked at /home/runner/.cargo/registry/src/index.crates.io-1949cf8c6b5b557f/tokio-1.54.2/src/runtime/scheduler/multi_thread/mod.rs:89:9:
Cannot start a runtime from within a runtime. This happens because a function (like `block_on`) attempted to block the current thread while the thread is being used to drive asynchronous tasks. If you are in an async function, use `.await` on the future instead of blocking on it.
note: run with `RUST_BACKTRACE=1` environment variable to display a backtrace

thread 'main' (67687) panicked at /home/runner/.cargo/registry/src/index.crates.io-1949cf8c6b5b557f/tokio-1.54.2/src/runtime/scheduler/multi_thread/mod.rs:89:9:
Cannot start a runtime from within a runtime. This happens because a function (like `block_on`) attempted to block the current thread while the thread is being used to drive asynchronous tasks. If you are in an async function, use `.await` on the future instead of blocking on it.
note: run with `RUST_BACKTRACE=1` environment variable to display a backtrace
FAIL 2 install stable 失敗（exit 101）：
thread 'main' (67687) panicked at /home/runner/.cargo/registry/src/index.crates.io-1949cf8c6b5b557f/tokio-1.54.2/src/runtime/scheduler/multi_thread/mod.rs:89:9:
Cannot start a runtime from within a runtime. This happens because a function (like `block_on`) attempted to block the current thread while the thread is being used to drive asynchronous tasks. If you are in an async function, use `.await` on the future instead of blocking on it.
note: run with `RUST_BACKTRACE=1` environment variable to display a backtrace

thread 'main' (67753) panicked at /home/runner/.cargo/registry/src/index.crates.io-1949cf8c6b5b557f/tokio-1.54.2/src/runtime/scheduler/multi_thread/mod.rs:89:9:
Cannot start a runtime from within a runtime. This happens because a function (like `block_on`) attempted to block the current thread while the thread is being used to drive asynchronous tasks. If you are in an async function, use `.await` on the future instead of blocking on it.
note: run with `RUST_BACKTRACE=1` environment variable to display a backtrace
FAIL 3 install 1.2.3 失敗（exit 101）：
thread 'main' (67753) panicked at /home/runner/.cargo/registry/src/index.crates.io-1949cf8c6b5b557f/tokio-1.54.2/src/runtime/scheduler/multi_thread/mod.rs:89:9:
Cannot start a runtime from within a runtime. This happens because a function (like `block_on`) attempted to block the current thread while the thread is being used to drive asynchronous tasks. If you are in an async function, use `.await` on the future instead of blocking on it.
note: run with `RUST_BACKTRACE=1` environment variable to display a backtrace
SKIP 4 需互動會話與 Claude 回應進行中佇列；本非互動 CLI 無法提供（原始碼證據：REQ-102 FR-102-03、commands/install.rs）
```
（SA-102 尚未驗收通過，不擋正式版）
### SA-110（FAIL，exit 1）
```
# AC-091-09
      ────────────────────
      > /goal qa-sa110 condition F
      ⏵⏵ esc to interrupt 0 agents (Shift+Tab not supported)
      Goal set: qa-sa110 condition F
      ommd: model endpoint 127.0.0.1 returned HTTP 401: {"type": "error", "error": {"type": "authentication_error", "message": "invalid x-api-key"}}
      Goal cleared after an unrecoverable error: model endpoint 127.0.0.1 returned HTTP 401: {"type": "error", "error": {"type": "authentication_error", "message": "invalid x-api-key"}}. Run /goal again to continue.
      ────────────────────
      > /goal
      ⏵⏵ esc to interrupt 0 agents (Shift+Tab not supported)
      No goal set.
      ────────────────────
      > /exit
      ⏵⏵ esc to interrupt 0 agents (Shift+Tab not supported)
      Goodbye!
PASS 9 401 → goal 清除
SKIP 1 需真實模型完成任務與評估：herdr pane 實操，見驗收檔
SKIP 2 需真實模型評估 Impossible：herdr pane 實操，見驗收檔
SKIP 4 需真實模型連續 Not yet met 且無 tool use：herdr pane 實操，見驗收檔
SKIP 5 需背景 subagent 長時間執行：herdr pane 實操（CLAUDE_CODE_GOAL_CHECKIN_MINUTES=1），見驗收檔
```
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
PASS 10 預設 30 天：35 天前刪、29 天前留（非 UUID 與 UUID 各一）
  [ac11] rc=0 啟動後：/home/ubuntu/Workspace/ommd-sandbox/20261220-141618/acc-sa176/ac11/home/.moda/plans:  /home/ubuntu/Workspace/ommd-sandbox/20261220-141618/acc-sa176/ac11/home/.moda/sessions: 
PASS 11 --no-session-persistence：過期檔刪除，且未新增本次 session 檔
/home/ubuntu/Workspace/oh-my-moda/oh-my-moda/tests/acceptance/SA-176.sh: line 201: printf: write error: Broken pipe
/home/ubuntu/Workspace/oh-my-moda/oh-my-moda/tests/acceptance/SA-176.sh: line 201: printf: write error: Broken pipe
/home/ubuntu/Workspace/oh-my-moda/oh-my-moda/tests/acceptance/SA-176.sh: line 201: printf: write error: Broken pipe
/home/ubuntu/Workspace/oh-my-moda/oh-my-moda/tests/acceptance/SA-176.sh: line 201: printf: write error: Broken pipe
/home/ubuntu/Workspace/oh-my-moda/oh-my-moda/tests/acceptance/SA-176.sh: line 201: printf: write error: Broken pipe
  [ac12ctl] picker：
/home/ubuntu/Workspace/oh-my-moda/oh-my-moda/tests/acceptance/SA-176.sh: line 201: printf: write error: Broken pipe
/home/ubuntu/Workspace/oh-my-moda/oh-my-moda/tests/acceptance/SA-176.sh: line 201: printf: write error: Broken pipe
/home/ubuntu/Workspace/oh-my-moda/oh-my-moda/tests/acceptance/SA-176.sh: line 201: printf: write error: Broken pipe
/home/ubuntu/Workspace/oh-my-moda/oh-my-moda/tests/acceptance/SA-176.sh: line 201: printf: write error: Broken pipe
/home/ubuntu/Workspace/oh-my-moda/oh-my-moda/tests/acceptance/SA-176.sh: line 201: printf: write error: Broken pipe
  [ac12] picker：
FAIL 12 /resume picker 不符（對照列出=0 picker=0 保留列出=0 已刪出現=0）
PASS 13 過期 plan（sess-0013-1、UUID-1）刪除，較新 plan 保留（-p 與 session list 皆符合）
  [ac13ro] rc=0 stdout=STUB-OK  stderr=ommd: note: --print is non-interactive; tool calls denied by default (override: --permission-prompts auto|user|deny)  唯讀目錄內：82dfa977-3906-4c84-aac5-811c8412401b-1.md 
PASS 13ro 唯讀 plansDirectory：rc=0，正常回應
  stub 請求：10 筆，key!=K：0
```
### SA-180（FAIL，exit 1）
```
ignoring CLAUDE_CODE_AUTO_MODE_MODEL: empty value; using session main model
[1797749719106ms] classifier_request_started session=31137feb-63b1-4d8d-b38e-dc6c68fff50d model=nim/nemotron-3.5-super-120b tool=bash args={command}
[1797749719107ms] classifier_request_allow session=31137feb-63b1-4d8d-b38e-dc6c68fff50d model=nim/nemotron-3.5-super-120b duration_ms=1
⎿ classifier-test-ok
● Bash(echo classifier-test-ok)
ignoring CLAUDE_CODE_AUTO_MODE_MODEL: empty value; using session main model
[1797749719221ms] classifier_request_started session=31137feb-63b1-4d8d-b38e-dc6c68fff50d model=nim/nemotron-3.5-super-120b tool=bash args={command}
[1797749719222ms] classifier_request_allow session=31137feb-63b1-4d8d-b38e-dc6c68fff50d model=nim/nemotron-3.5-super-120b duration_ms=1
⎿ classifier-test-ok
warning: ignored 1 tool call(s) in the wrap-up turn
ommd: Agentic loop aborted: no progress detected — tool 'bash' was called 3 times consecutively with identical arguments; the repeated call was not executed.
Progress so far (2 tool calls):
  1. bash({"command":"echo classifier-test-ok"}) -> {"status":0,"stderr":"","stdout":"classifier-test-ok\n"}
  2. bash({"command":"echo classifier-test-ok"}) -> {"status":0,"stderr":"","stdout":"classifier-test-ok\n"}
Not completed: the model did not produce a final answer; inspect the progress above before retrying.
Wrap-up:
PASS 8 AC-180-08：空值忽略原因記錄於 debug，分類器改用主模型（nim/nemotron-3.5-super-120b）
PASS 9 AC-180-09：未啟用 auto mode 時無分類器請求與新 warning
PASS 10 --help 未顯示，但 docs/REQ-180 已記載 CLAUDE_CODE_AUTO_MODE_MODEL（符合 FR-180-10 文件記載）
=== 結束（fail=1）===
```
（SA-180 尚未驗收通過，不擋正式版）
### SA-196（FAIL，exit 1）
```
PASS R5 疑點 B：--max-turns 3 共 3 次模型請求（工具 2 次＋wrap-up 1 次）
PASS R6 文字／json 超限訊息一致：Agentic loop exceeded maximum iterations (3).|Limit 3 set by --max-turns. Limit precedence: --max-turns N (print mode only) > OMMD_MAX_ITERATIONS (legacy OMD_MAX_ITERATIONS, deprecated) > default (pri
PASS R7 --help： --max-turns <N> Maximum number of agentic turns (print mode only). Limit precedence: --max-turns > OMMD_MAX_ITERATIONS env (legacy OMD_MAX_ITERATIONS, deprecated) > default (print mode: unlimited; interactive: 1000). Interactive 
PASS R8 no-progress 中止（工具 2 次）並先 wrap-up（1 次），subtype=error_during_execution，result 含 WRAPUP-MOCK
PASS R9 -p 無上限：1005 個工具回合完成，exit=0 subtype=success result=FINAL-DONE-1005
PASS R10 docs/usage.md 列明 (a)(b)(c)(d)，--max-turns 標為 print-only
INFO R10 changelog 舊條目仍寫『互動模式 Agentic loop 上限改為可設定（--max-turns）』4 處（歷史條目）
PASS G1 未超限：--max-turns 5／2 步 → exit=0 subtype=success result=FINAL-DONE-2，無 wrap-up
INFO G1b --max-turns 3／2 步：exit=1 subtype=error_max_turns 請求 3 次 wrap-up 1 次
PASS G1 未超限文字模式 exit=0，輸出 FINAL-DONE-2
PASS G2 env=2：工具 1 次＋wrap-up 1 次，exit=1 subtype=error_max_turns，來源標 OMMD_MAX_ITERATIONS
PASS G2 舊名 OMD_MAX_ITERATIONS=2 生效（工具 1 次）且有棄用警告：warning: 偵測到舊版環境變數（OMD_*／ANTHROPIC_*），已以後備方式套用；請改用 OMMD_* 新名（見 README「相容策略／棄用說明」）
PASS G3 旗標優先：工具 4 次＋wrap-up 1 次，訊息 'Limit 5 set by --max-turns'
PASS G4 -p 13 步完成，exit=0，輸出 FINAL-DONE-13
PASS G5 互動 --max-turns 3 被拒 exit=2：Error: --max-turns is only supported with --print (-p). Use 'ommd -p "<prompt>" --max-turns N' or set OMMD_MAX_ITERATIONS to override the it
PASS G6 --max-turns 1 收尾非空且含 已完成/未完成/下一步：已完成：1 個工具呼叫（見上方 Progress so far）。 未完成：模型在 loop 停止前未產出最終回答。 建議下一步：提高上限（-p 用 --max-turns N，或設 OMMD_MAX_ITERATIONS）後重試，或依上方進度接續。 
FAIL G7 AC-196-01 互動 PTY：工具 0 次；FINAL-DONE-16=0；maximum iterations=0；wrap-up=0
FAIL G7 AC-196-09b PTY 互動 --max-turns 3 "hi"：EXITCODE= 請求 0；fish: $? is not the exit status. In fish, please use $status.  timeout 20 /home/ubuntu/.cargo/bin/ommd --max-turns 3 'hi MOCKTAG=i9'; echo EXITCODE=$? 
FAIL G7 AC-196-07 互動預設上限：工具 0 次、wrap-up 0 次、請求 0 次、超限訊息=[]、來源=[]、WRAPUP-MOCK=0
INFO stub 請求總數 1054，非 K 請求 0
```
### SA-197（FAIL，exit 1）
```
=== SA-197 scratchpad 驗收（重驗 bin=/home/ubuntu/.cargo/bin/ommd 沙盒=/home/ubuntu/Workspace/ommd-sandbox/20261220-141618 slug=-home-ubuntu-Workspace-ommd-sandbox-20261220-141618）===
PASS 1 scratchpad 存在、700、session-id=163bece2-d47c-44fc-b2f5-ac9fd79c8727 與 session 檔一致
PASS 2 連續兩 session id 不同（e26b2ae0-4602-4130-8398-4ffc50818fc3 / 053df3ef-73e5-4003-adc6-4824749e5083）、scratchpad 互不覆蓋
PASS 2b 不同 cwd 產生不同 slug（-home-ubuntu-Workspace-ommd-sandbox-20261220-141618 vs -tmp）
PASS 3 OMMD_TMPDIR=/tmp/tmp.VrLfOT51V6 下建立 scratchpad（/tmp/tmp.VrLfOT51V6/ommd-1000/-home-ubuntu-Workspace-ommd-sandbox-20261220-141618/a7ccd378-f51f-48fc-8760-81bbca413c57/scratchpad）
PASS 3b 不可寫 OMMD_TMPDIR：啟動正常並有警告（exit=0）
SKIP 4 需既有 fake model 測試基建且模型端點正常才能觸發工具呼叫（本端點 HTTP 402，不可觸達）
SKIP 5 需假 hook 基建且模型端點正常（本端點 HTTP 402，不可觸達）
PASS 6 session 正常退出後 scratchpad 仍存在（/tmp/ommd-1000/-home-ubuntu-Workspace-ommd-sandbox-20261220-141618/4444bfe8-80cf-4844-8b73-c6cddfbabcab/scratchpad）
FAIL 7 symlink ommd-<uid>：未觀察到拒絕跟隨的警告
PASS 8 OMMD_DEBUG 輸出含 scratchpad 絕對路徑（/tmp/ommd-1000/-home-ubuntu-Workspace-ommd-sandbox-20261220-141618/827eab6f-0d9e-463a-8591-3f9f25b76096/scratchpad）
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
⠋ Thinking (0s)⠙ Thinking (0s)⠹ Thinking (0s)⠸ Thinking (0s)⠼ Thinking (0s)⠴ Thinking (0s)⠦ Thinking (0s)/exit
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
=== SA-201 paste collapse 驗收（bin=/home/ubuntu/.cargo/bin/ommd 沙盒=/home/ubuntu/Workspace/ommd-sandbox/20261220-141618）===
PASS 1 輸入框出現貼上佔位符 [Pasted text ...]（計數 n=1）
> [Pasted text #1 +10 lines]
PASS 2 1 行 100 字元未折疊，原樣出現在輸入框（無 [Pasted text）
xxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxMODA-ENV WARN 讀不到 moda 金鑰檔，不帶 OMMD_AUTH_TOKEN 照常執行
ommd: warning: auto permission prompts are in effect (--permission-prompts auto): all tool calls are auto-approved; ommd has NO sandbox. Path isolation only blocks writes into other linked worktrees of the same repository, and only when the cwd is a linked git worktree or an EnterWorktree session is active; reads are never isolated — readable paths outside the cwd (including ~/.config/ credential paths) are NOT protected.
0.8.0-rc.11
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
FAIL 1a print 路徑：tools 行數=2；stderr=[ExitWorktreeTool,grep,read,edit,get_subagent,write,Agent,list_subagents,fs,memory,glob,create_subagent,mcp,bash,EnterPlanMode,ExitPlanMode,EnterWorktreeTool,terminate_subagent,webfetch]；送出=[Agent, EnterPlanMode, EnterWorktreeTool, ExitPlanMode, ExitWorktreeTool, bash, create_subagent, edit, fs, get_subagent, glob, grep, list_subagents, mcp, memory, read, terminate_subagent, webfetch, write]
PASS 1b 無未註冊幻覺名稱
SKIP 1c 互動路徑需 pty；設 OMMD_REPO 以跑 sa202_interactive_tools（CI 亦跑）
PASS 3a 未給 append 時 system 非空且含 base prompt
FAIL 3b append 後 system 缺 base 或 append 標記
FAIL 4 順序或內容不符：base=0 AGENTS.md=1921 append=-1
FAIL 2a 檔案未被正確修改（-p 套用 --permission-mode 屬 D-057；未合入前 Edit 會被 deny）：alpha
PASS 2b 呼叫了 Read 與 Edit/Write
PASS 2c 無 bash sed -i／cat／grep
PASS 5 error_max_turns 且含進度摘要
PASS 6 no progress 中止並列出進度
SKIP 7 未設 OMMD_REPO；以 CI cargo test --workspace 為準
SKIP 8 參考性驗收（lead 以 swe-ommd 重跑觀察），不作為 gate
```
（SA-202 尚未驗收通過，不擋正式版）
### SA-203（FAIL，exit 1）
```
  tool_result status=plan_approved；plan 檔=/home/ubuntu/Workspace/ommd-sandbox/20261220-141618/acc-sa203-150157/p4-default/home/.moda/plans/76de6e7d-1748-459e-8027-231e7bad3493-1.md（檔 600、目錄 700）
PASS 4b 核准後 ~/.moda/plans/76de6e7d-1748-459e-8027-231e7bad3493-1.md 出現、0600（目錄 0700）、內容＝plan 原文（含 SA203-PLAN-MARK-e9f66d7c）
FAIL 4c permissions.plansDirectory 未生效：status=plan_approved；含標記檔實際位置：home/.moda/plans/839d9ee3-7a58-4eaa-be0c-067dcb27138b-1.md
INFO 4d permissions.plans_directory（snake_case）→ 目錄內 plan 檔：555c8901-7a45-4b15-9535-106262ef4842-1.md 600（status=plan_approved）
PASS 4e 不可寫 plansDirectory → tool_result is_error：{"is_error":true,"c":"{\"error\":\"Permission denied (os error 13)\"}"}
INFO 4f 既有唯讀目錄（0500）→ 執行後目錄權限 700、plan 檔 1 個、status=plan_approved
SKIP 5 需要 plan mode 活動和 plansDirectory 設置，原始碼證據：見實作狀態
  旗標：rc=0；unexpected argument=0 次；git status=[]；stdout=PLAN-TEXT-SA203 1. read 2. edit；tool_result=Permission denied (deny) for tool write: Write to file: src.txt: Manual mode: per-call approval required
PASS 6a --permission-mode plan -p：exit 0、無 unexpected argument、git status 乾淨
INFO 6x 旗標路徑 -p 下寫入判定為「Manual mode」而非 Plan mode（--permission-mode 在 -p 未套用；見 D-058 疑點 2）
  settings：rc=0；git status=[]；stdout=PLAN-TEXT-SA203 1. read 2. edit；tool_result=Permission denied (deny) for tool write: Write to file: src.txt: Plan mode: write operations require approval before execution
PASS 6b settings mode=plan -p：exit 0、stdout 計畫文字、寫入以 Plan mode 擋下、git status 乾淨
PASS 7 幫助中明示 Shift+Tab 未支援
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
修改 `/home/ubuntu/Workspace/ommd-sandbox/20261220-141618/test.txt` 需要您的確認：將 `bar` 替換為 `baz`，是否執行？
FAIL 6a 檔案未被修改
foo bar baz
FAIL 6b --tools default 未觸發專用工具呼叫
ommd: note: --print is non-interactive; tool calls denied by default (override: --permission-prompts auto|user|deny)
{"claude_code_version":"0.8.0-rc.11","cwd":"/home/ubuntu/Workspace/ommd-sandbox/20261220-141618","model":"nim/nemotron-3.5-super-120b","session_id":"66f2b69d-1cbe-40b8-a133-500f2ddbbd7c","subtype":"init","tools":["bash","read","write","edit","glob","grep","webfetch","create_subagent","get_subagent","list_subagents","terminate_subagent","agent","memory","mcp"],"type":"system"}
{"message":{"content":[{"id":"call-539d7d57-12d9-417a-b400-0a8f1c4cba68","input":{"pattern":"**/testfile2.txt"},"name":"glob","type":"tool_use"}],"model":"nim/nemotron-3.5-super-120b","role":"assistant","stop_reason":"tool_use","usage":{"input_tokens":5291,"output_tokens":83}},"session_id":"66f2b69d-1cbe-40b8-a133-500f2ddbbd7c","type":"assistant"}
{"message":{"content":[{"content":"{\"files\":[\"testfile2.txt\"]}","is_error":false,"tool_use_id":"call-539d7d57-12d9-417a-b400-0a8f1c4cba68","type":"tool_result"}],"role":"user"},"session_id":"66f2b69d-1cbe-40b8-a133-500f2ddbbd7c","type":"user"}
{"message":{"content":[{"id":"call-f07493e0-8798-4f7e-87d7-37dfe11c54f5","input":{"path":"/home/ubuntu/Workspace/ommd-sandbox/20261220-141618/testfile2.txt"},"name":"read","type":"tool_use"}],"model":"nim/nemotron-3.5-super-120b","role":"assistant","stop_reason":"tool_use","usage":{"input_tokens":1010,"output_tokens":87}},"session_id":"66f2b69d-1cbe-40b8-a133-500f2ddbbd7c","type":"assistant"}
{"message":{"content":[{"content":"{\"content\":\"foo bar baz\\n\"}","is_error":false,"tool_use_id":"call-f07493e0-8798-4f7e-87d7-37dfe11c54f5","type":"tool_result"}],"role":"user"},"session_id":"66f2b69d-1cbe-40b8-a133-500f2ddbbd7c","type":"user"}
{"message":{"content":[{"id":"call-17cf0c35-f604-4d56-bb68-b03d5d8a4dc3","input":{"new_string":"foo baz baz","old_string":"foo bar baz","path":"/home/ubuntu/Workspace/ommd-sandbox/20261220-141618/testfile2.txt"},"name":"edit","type":"tool_use"}],"model":"nim/nemotron-3.5-super-120b","role":"assistant","stop_reason":"tool_use","usage":{"input_tokens":1087,"output_tokens":107}},"session_id":"66f2b69d-1cbe-40b8-a133-500f2ddbbd7c","type":"assistant"}
{"message":{"content":[{"content":"Permission denied (deny) for tool edit: Edit file: /home/ubuntu/Workspace/ommd-sandbox/20261220-141618/testfile2.txt: Manual mode: per-call approval required","is_error":true,"tool_use_id":"call-17cf0c35-f604-4d56-bb68-b03d5d8a4dc3","type":"tool_result"}],"role":"user"},"session_id":"66f2b69d-1cbe-40b8-a133-500f2ddbbd7c","type":"user"}
{"message":{"content":[{"id":"call-564aaea9-1f8f-4914-b652-a38f70e15f35","input":{"command":"sed -i 's/bar/baz/g' /home/ubuntu/Workspace/ommd-sandbox/20261220-141618/testfile2.txt && cat /home/ubuntu/Workspace/ommd-sandbox/20261220-141618/testfile2.txt"},"name":"bash","type":"tool_use"}],"model":"nim/nemotron-3.5-super-120b","role":"assistant","stop_reason":"tool_use","usage":{"input_tokens":1233,"output_tokens":259}},"session_id":"66f2b69d-1cbe-40b8-a133-500f2ddbbd7c","type":"assistant"}
{"message":{"content":[{"content":"Permission denied (deny) for tool bash: Execute bash command: sed -i 's/bar/baz/g' /home/ubuntu/Workspace/ommd-sandbox/20261220-141618/testfile2.txt && cat /home/ubuntu/Workspace/ommd-sandbox/20261220-141618/testfile2.txt: Manual mode: per-call approval required","is_error":true,"tool_use_id":"call-564aaea9-1f8f-4914-b652-a38f70e15f35","type":"tool_result"}],"role":"user"},"session_id":"66f2b69d-1cbe-40b8-a133-500f2ddbbd7c","type":"user"}
{"message":{"content":[{"text":"檔案 `testfile2.txt` 內容為 `foo bar baz`，需將 `bar` 替換為 `baz`。\n\n此操作會修改檔案，請問是否允許執行替換並顯示檔案內容？","type":"text"}],"model":"nim/nemotron-3.5-super-120b","role":"assistant","stop_reason":"end_turn","usage":{"input_tokens":1441,"output_tokens":176}},"session_id":"66f2b69d-1cbe-40b8-a133-500f2ddbbd7c","type":"assistant"}
{"duration_api_ms":16813,"duration_ms":16813,"is_error":false,"num_turns":5,"result":"檔案 `testfile2.txt` 內容為 `foo bar baz`，需將 `bar` 替換為 `baz`。\n\n此操作會修改檔案，請問是否允許執行替換並顯示檔案內容？","session_id":"66f2b69d-1cbe-40b8-a133-500f2ddbbd7c","subtype":"success","total_cost_usd":0.0,"type":"result","usage":{"cache_creation_input_tokens":0,"cache_read_input_tokens":0,"input_tokens":10062,"output_tokens":712}}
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

python3: can't open file '/home/ubuntu/Workspace/ommd-sandbox/20261220-141618/.sa210_pty.py': [Errno 2] No such file or directory
FAIL 5 工作中進度指示未顯示（互動模式下模型未產生回應，故無進度指示）

python3: can't open file '/home/ubuntu/Workspace/ommd-sandbox/20261220-141618/.sa210_pty.py': [Errno 2] No such file or directory
FAIL 6 完成後耗時摘要未顯示（互動模式下模型未產生回應）

SKIP 7 建議清單行為（需互動/特定觸發條件；見 REQ-046/REQ-198）
SKIP 8 對話區捲動（需視覺檢查；不放入腳本）
python3: can't open file '/home/ubuntu/Workspace/ommd-sandbox/20261220-141618/.sa210_pty.py': [Errno 2] No such file or directory
FAIL 9 提示符顯示異常（未見 > 提示符或輸入不可見）

SKIP 10 現有測試相容（cargo test --workspace 需專案原始碼及編譯，超出沙盒內單獨重跑；先前因 cd 路徑錯誤失敗，見 REQ NFR-207-04）
python3: can't open file '/home/ubuntu/Workspace/ommd-sandbox/20261220-141618/.sa210_pty.py': [Errno 2] No such file or directory
FAIL 11 工作中輸入框持續顯示失敗（互動模式下模型未產生回應）

SKIP 12 思考狀態下的鍵盤行為（需模型長回應觸發）
SKIP 13 工具標頭顯示（需工具呼叫觸發）
SKIP 14 固定底部區結構（需 tmux capture-pane 或 herdr pane read 擷取畫面；不放入腳本）
SKIP 15 pty 實測驗收（需工具呼叫；不放入腳本）
```
（SA-210 尚未驗收通過，不擋正式版）
### SA-214（FAIL，exit 1）
```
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
ommd: debug: session cleanup sweep: candidates=9 deleted=0 skipped=0 errors=0
ommd: scratchpad: /tmp/ommd-1000/-home-ubuntu-Workspace-ommd-sandbox-20261220-141618/c587a688-ea9b-4d11-8a62-a38b6dee2275/scratchpad (session c587a688-ea9b-4d11-8a62-a38b6dee2275)
ommd: history: injected 0 message(s) (~0 tokens) [budget: 32000]
ommd: tools: [read]
ommd: tools: [read]
ommd: tools: [read]
{"duration_api_ms":18375,"duration_ms":18375,"is_error":false,"num_turns":2,"result":"Read AGENTS.md (66 lines). Git inspection (`git log`, `status`) requires per-call approval in manual mode and was not executed. Awaiting your exchange/H handoff.","session_id":"75a42b76-3f1d-4480-8ccd-c9349a5fed8e","subtype":"success","total_cost_usd":0.0,"type":"result","usage":{"cache_creation_input_tokens":0,"cache_read_input_tokens":0,"input_tokens":9471,"output_tokens":658}}
SKIP 4 需假 model script 驅動模型對 scratchpad 內路徑呼叫 Write/Edit 並觀察權限提示（需互動模型配合，詳驗收檔）
SKIP 5 需掛假 hook 印出 PreToolUse stdin JSON 並觀察 scratchpad_dir 欄位與 OMMD_SCRATCHPAD_DIR（需互動模型配合，詳驗收檔）
SKIP 10 Windows 路徑（無 Windows CI），改見實作報告 docs/qa/SA-214-windows-scratchpad.md 及 scratchpad.rs 單元測試
```
（SA-214 尚未驗收通過，不擋正式版）
### SA-217（FAIL，exit 1）
```
FAIL 1 agent-prompt reviewer 未顯示代理回應（rc=1）
Error: agent not found: 'reviewer'. Registered agent types: explorer, default, claude-code-guide, plan, code-review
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
### SA-221（FAIL，exit 1）
```
    [login #14] rc=0 已登入提供者 'moda'（方式：api-key） 
    [-p #15] rc=1 stub:{無請求} 輸出：ommd: no API key configured for model endpoint host 127.0.0.1: set model.api_key, OMMD_AUTH_TOKEN or OMMD_API_KEY 
    [login #16] rc=0 已登入提供者 'moda'（方式：api-key） 
    [-p #17] rc=1 stub:{無請求} 輸出：ommd: no API key configured for model endpoint host 127.0.0.1: set model.api_key, OMMD_AUTH_TOKEN or OMMD_API_KEY 
FAIL 5 無效金鑰後 -p rc=1（應≠0）；K 再登入後 -p rc=1（應=0，stub:無請求）
# AC-221-06
    [logout] rc=0 已登出全部提供者
    憑證檔 moda 筆數=0
    [status #19] rc=0 {"loggedIn":false,"activeProvider":"nim/nemotron-3.5-super-120b","method":"none","source":"none","credentials":[]}
    [-p #20] rc=1 stub:{無請求} 輸出：ommd: no API key configured for model endpoint host 127.0.0.1: set model.api_key, OMMD_AUTH_TOKEN or OMMD_API_KEY 
    [logout 再次] rc=0 已是登出狀態
PASS 6 登出後失效且冪等
# AC-221-07
    ps 擷取含 'auth login' 行數=2、含 K=0；HOME（除憑證檔）含 K 檔數=0；輸出擷取檔含 K 檔數=0（共 23 檔，含 status --text）；stub log 含 K=0
PASS 7 K 未出現在 ps、HOME（除憑證檔）、輸出、status --text
# AC-221-08
/home/ubuntu/Workspace/oh-my-moda/oh-my-moda/tests/acceptance/SA-221.sh: line 153: printf: write error: Broken pipe
    TTY 輸出：fish: $? is not the exit status. In fish, please use $status. timeout --foreground 15 /home/ubuntu/.cargo/bin/ommd auth login --provider moda; echo EXIT=$?                                                                                             ^ ；EXIT=；憑證檔雜湊 前=1cc4ca16cb4544f2 後=1cc4ca16cb4544f2
PASS 8 Ctrl-C 取消：EXIT=、憑證檔不變
SKIP 9 以 herdr pane 實操，證據見 docs/acceptance/SA-221.md
```
（SA-221 尚未驗收通過，不擋正式版）
### SA-255（FAIL，exit 1）
```
/home/ubuntu/Workspace/oh-my-moda/oh-my-moda/tests/acceptance/SA-255.sh: line 11: printf: write error: Broken pipe
FAIL 1 啟動首四行不符 REQ-249-01：Session: 36f3e5a3-3b84-463e-b5d6-e53b1f24e25f (created) 
PASS 2 歡迎框標題未含「Claude Code」
FAIL 3 歡迎框上下邊框寬度不一致或缺失邊框；box_top=[] box_bot=[]
FAIL 4 Suggestions 建議清單缺失或不在歡迎框下方
SKIP 5 AC-249-05 輸入列與 footer 分列與狀態列位置：pty 擷取線性化，無法黑箱斷言重疊；原始碼 prompt_with_footer 將 footer 置於提示列下一行，輸出確實含「esc to interrupt 0 agents」狀態訊息
```
（SA-255 尚未驗收通過，不擋正式版）
### SA-271（FAIL，exit 1）
```
INFO stack: e820143 feat-a: divide f1bd559 feat-b: write_null 18779e4 base 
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
{"message":{"content":[{"id":"call-531904d1-d264-4226-a8fc-b2ec83eb9c6f","input":{"operation":"call_tool","server_name":"github","tool_args":{"repo":"acme-web","title":"t"},"tool_name":"create_pull_request"},"name":"mcp","type":"tool_use"}],"model":"nim/nemotron-3.5-super-120b","role":"assistant","stop_reason":"tool_use","usage":{"input_tokens":3377,"output_tokens":142}},"session_id":"0d64c831-40cb-45c5-b836-8765bbd66e3a","type":"assistant"}
{"message":{"content":[{"content":"{\"error\":\"MCP server 'github' process exited (exit status: 0) while handling 'initialize': stdout closed\"}","is_error":true,"tool_use_id":"call-531904d1-d264-4226-a8fc-b2ec83eb9c6f","type":"tool_result"}],"role":"user"},"session_id":"0d64c831-40cb-45c5-b836-8765bbd66e3a","type":"user"}
{"message":{"content":[{"text":"{\"error\":\"MCP server 'github' process exited (exit status: 0) while handling 'initialize': stdout closed\"}","type":"text"}],"model":"nim/nemotron-3.5-super-120b","role":"assistant","stop_reason":"end_turn","usage":{"input_tokens":3493,"output_tokens":87}},"session_id":"0d64c831-40cb-45c5-b836-8765bbd66e3a","type":"assistant"}
{"duration_api_ms":13049,"duration_ms":13049,"is_error":false,"num_turns":2,"result":"{\"error\":\"MCP server 'github' process exited (exit status: 0) while handling 'initialize': stdout closed\"}","session_id":"0d64c831-40cb-45c5-b836-8765bbd66e3a","subtype":"success","total_cost_usd":0.0,"type":"result","usage":{"cache_creation_input_tokens":0,"cache_read_input_tokens":0,"input_tokens":6870,"output_tokens":229}}
PASS 1 deny 參數級規則：repo=acme-web 被拒絕且訊息含規則原文
FAIL 1b deny 參數級規則：repo=other-web 不應被拒絕
[mcp] loaded 1 MCP server(s) from --mcp-config: github
ommd: warning: auto permission prompts are in effect (--permission-prompts auto): all tool calls are auto-approved; ommd has NO sandbox. Path isolation only blocks writes into other linked worktrees of the same repository, and only when the cwd is a linked git worktree or an EnterWorktree session is active; reads are never isolated — readable paths outside the cwd (including ~/.config/ credential paths) are NOT protected.
[mcp] loaded 1 MCP server(s) from --mcp-config: github
{"claude_code_version":"0.8.0-rc.11","cwd":"/home/ubuntu/Workspace/ommd-sandbox/20261220-141618/.qa-SA-272","model":"nim/nemotron-3.5-super-120b","session_id":"2afa50b3-7bbb-427f-9a54-b071dfcbd9aa","subtype":"init","tools":["bash","create_subagent","get_subagent","list_subagents","terminate_subagent","agent","memory","mcp"],"type":"system"}
{"message":{"content":[{"id":"call-662af1f1-1149-4502-9576-79df9478e5c7","input":{"operation":"call_tool","server_name":"github","tool_args":{"repo":"other-web","title":"t"},"tool_name":"create_pull_request"},"name":"mcp","type":"tool_use"}],"model":"nim/nemotron-3.5-super-120b","role":"assistant","stop_reason":"tool_use","usage":{"input_tokens":3376,"output_tokens":144}},"session_id":"2afa50b3-7bbb-427f-9a54-b071dfcbd9aa","type":"assistant"}
{"message":{"content":[{"content":"{\"error\":\"MCP server 'github' process exited (exit status: 0) while handling 'initialize': stdout closed\"}","is_error":true,"tool_use_id":"call-662af1f1-1149-4502-9576-79df9478e5c7","type":"tool_result"}],"role":"user"},"session_id":"2afa50b3-7bbb-427f-9a54-b071dfcbd9aa","type":"user"}
{"message":{"content":[{"text":"{\"error\":\"MCP server 'github' process exited (exit status: 0) while handling 'initialize': stdout closed\"}","type":"text"}],"model":"nim/nemotron-3.5-super-120b","role":"assistant","stop_reason":"end_turn","usage":{"input_tokens":3491,"output_tokens":69}},"session_id":"2afa50b3-7bbb-427f-9a54-b071dfcbd9aa","type":"assistant"}
{"duration_api_ms":6176,"duration_ms":6176,"is_error":false,"num_turns":2,"result":"{\"error\":\"MCP server 'github' process exited (exit status: 0) while handling 'initialize': stdout closed\"}","session_id":"2afa50b3-7bbb-427f-9a54-b071dfcbd9aa","subtype":"success","total_cost_usd":0.0,"type":"result","usage":{"cache_creation_input_tokens":0,"cache_read_input_tokens":0,"input_tokens":6867,"output_tokens":213}}
/home/ubuntu/Workspace/oh-my-moda/oh-my-moda/tests/acceptance/SA-272.sh: line 50: printf: write error: Broken pipe
/home/ubuntu/Workspace/oh-my-moda/oh-my-moda/tests/acceptance/SA-272.sh: line 50: printf: write error: Broken pipe
FAIL 2 ask 參數級規則：互動模式應提示確認（asked=0 went=0）
PASS 2b ask 參數級規則：-p 非互動預設拒絕，訊息含規則原文
PASS 3 整層 MCP 工具 deny 規則不受影響（repo=other-web 亦被拒絕）
SKIP 4 NFR-266-02 cargo test：原始碼條件，未黑箱
```
### SEC-ommd-env（FAIL，exit 1）
```
PASS 1 bash 工具子行程 spawn 前 env_remove 所有敏感變數（OMMD_AUTH_TOKEN/OMMD_API_KEY/ANTHROPIC_AUTH_TOKEN/ANTHROPIC_API_KEY 等）
PASS 2 hook 子行程 spawn 前 env_remove 所有敏感變數
PASS 3 session 目錄建立改用 ensure_dir_700（0o700，僅 Unix）
FAIL 4 cargo test --workspace 未通過（rc=3；本地受 cargo-gate 限制，未能取得 CI 執行結果）
cargo-gate：oh-my-moda 的 Rust 編譯由 GitHub Actions 執行（使用者 2026-12-10）；本機只在 swe worktree（/home/ubuntu/Workspace/oh-my-moda-wt/）放行 cargo check／test（2026-12-14）。
  swe：在任務 worktree 的 oh-my-moda/ 內跑 cargo check --workspace --tests 與 cargo test --workspace --no-fail-fast，通過後 commit，以 python3 -I /home/ubuntu/Workspace/oh-my-moda/scripts/py/task_pr.py open <TaskID> 開／更新 PR；CI 仍是最終判定。
  出版／部署：用 CI 產出的執行檔（release-bin artifact），沒有可用的 CI 結果就 FAIL，不退回本機編譯。
CARGO-GATE BLOCK test /home/ubuntu/Workspace/ommd-sandbox/20261220-141618/oh-my-moda
```

REGRESS FAIL 46（新出現：BOOT-3 D-005 D-040 SA-065 ）
