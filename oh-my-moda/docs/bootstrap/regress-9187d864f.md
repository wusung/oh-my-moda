# 驗收回歸 9187d864f（/home/ubuntu/.cargo/bin/ommd 0.9.0-rc.4；2026-12-20 23:50:30；沙盒 /home/ubuntu/Workspace/ommd-sandbox/20261220-224313）
上一份：oh-my-moda/docs/bootstrap/regress-eddb77829.md。腳本：/home/ubuntu/Workspace/oh-my-moda/oh-my-moda/tests/acceptance（156 支）。

| Task | 結果 | PASS | FAIL | SKIP | 耗時 | 腳本 commit |
|---|---|---|---|---|---|---|
| BOOT-3 | FAIL | 0 | 1 | 0 | 15s | 3f8f6215d |
| CC-ALLTOOLS | PASS | 2 | 0 | 5 | 1s | 06eccd6fb |
| D-004 | PASS | 3 | 0 | 2 | 1s | ba0214dea |
| D-005 | PASS | 8 | 0 | 1 | 46s | c4333f487 |
| D-008 | PASS | 4 | 0 | 0 | 2s | 41d9a2fd4 |
| D-009 | PASS | 4 | 0 | 2 | 2s | 11a36a524 |
| D-018 | FAIL | 1 | 5 | 0 | 1s | ff2396392 |
| D-019 | PASS | 3 | 0 | 9 | 1s | f752a5856 |
| D-020 | PASS | 3 | 0 | 0 | 16s | 3f45d044e |
| D-021 | PASS | 4 | 0 | 1 | 2s | 20b9affc0 |
| D-022 | FAIL | 3 | 1 | 0 | 37s | 0ab47571c |
| D-023 | FAIL | 2 | 1 | 5 | 2s | fb349075e |
| D-025 | PASS | 1 | 0 | 2 | 2s | 1bade792a |
| D-026 | PASS | 3 | 0 | 3 | 2s | a1a588e6a |
| D-027 | PASS | 10 | 0 | 2 | 7s | 3b083e4e2 |
| D-028 | PASS | 4 | 0 | 5 | 77s | 745db1eaf |
| D-030 | PASS | 5 | 0 | 2 | 1s | 358759117 |
| D-031 | PASS | 4 | 0 | 1 | 1s | 52c8d53de |
| D-032 | FAIL | 7 | 2 | 1 | 63s | 38469fb6e |
| D-033 | FAIL | 2 | 1 | 1 | 232s | f3cb22314 |
| D-034 | PASS | 11 | 0 | 0 | 11s | cc3c1e23d |
| D-035 | PASS | 7 | 0 | 0 | 12s | cc3c1e23d |
| D-036 | PASS | 13 | 0 | 2 | 126s | c76ac7849 |
| D-038 | PASS | 10 | 0 | 0 | 11s | cc3c1e23d |
| D-039 | PASS | 7 | 0 | 0 | 12s | cd916ffdc |
| D-040 | PASS | 4 | 0 | 1 | 12s | 58fa52a32 |
| D-043 | PASS | 8 | 0 | 0 | 26s | f0e0591e4 |
| D-044 | FAIL | 7 | 1 | 0 | 3s | 539aff333 |
| D-045 | PASS | 7 | 0 | 1 | 7s | d372988be |
| D-048 | PASS | 18 | 0 | 0 | 13s | cc3c1e23d |
| D-049 | PASS | 4 | 0 | 0 | 137s | cc3c1e23d |
| D-050 | PASS | 7 | 0 | 0 | 4s | 057413016 |
| D-051 | PASS | 9 | 0 | 0 | 30s | cc3c1e23d |
| D-052 | PASS | 9 | 0 | 0 | 10s | 94f9dbdde |
| D-053 | FAIL | 5 | 1 | 0 | 3s | 8d656fd98 |
| D-055 | PASS | 4 | 0 | 0 | 0s | 97c3dafcf |
| D-056 | FAIL | 1 | 4 | 0 | 65s | 3c0c29a70 |
| D-057 | PASS | 10 | 0 | 0 | 25s | f7cdad3fd |
| D-058 | PASS | 18 | 0 | 0 | 4s | 58fa52a32 |
| D-059 | PASS | 3 | 0 | 0 | 1s | cc3c1e23d |
| D-060 | FAIL | 2 | 14 | 0 | 3s | a29c0bfc3 |
| D-062 | PASS | 7 | 0 | 0 | 1s | 5093a0b7b |
| D-063 | PASS | 5 | 0 | 0 | 9s | d6ff58c27 |
| D-064 | PASS | 15 | 0 | 0 | 20s | 9c919463d |
| D-066 | FAIL | 11 | 1 | 0 | 2s | f54387045 |
| D-076 | PASS | 4 | 0 | 0 | 4s | a389fc517 |
| MAIN-CI-fail-cd682be20296 | PASS | 4 | 0 | 0 | 8s | 11da5cc0a |
| OMMD-UTF8-ERROR | PASS | 7 | 0 | 0 | 2s | cc3c1e23d |
| REBRAND-oh-my-jet-1 | FAIL | 2 | 6 | 0 | 7s | 6e0e45dfa |
| SA-001 | FAIL | 1 | 6 | 0 | 4s | 464156450 |
| SA-008 | PASS | 7 | 0 | 0 | 70s | 2f0f9ba47 |
| SA-011 | PASS | 6 | 0 | 0 | 19s | 7eac209b1 |
| SA-013 | PASS | 6 | 0 | 0 | 4s | bbf8c4cbb |
| SA-016 | PASS | 6 | 0 | 0 | 10s | 136375965 |
| SA-018 | FAIL | 3 | 1 | 1 | 63s | dde2bac87 |
| SA-039 | FAIL | 6 | 1 | 0 | 5s | 1105fcbc9 |
| SA-058 | PASS | 3 | 0 | 0 | 19s | 6d21b7635 |
| SA-060 | PASS | 3 | 0 | 1 | 3s | 18bf86752 |
| SA-060-swe-ommd-handoff-location-defect | FAIL | 4 | 2 | 4 | 34s | b4fc58233 |
| SA-060-swe-ommd-regex-defect | PASS | 2 | 0 | 2 | 2s | 06eccd6fb |
| SA-060-swe-ommd-verify-fail | PASS | 1 | 0 | 3 | 12s | 1e68ddcee |
| SA-061 | PASS | 4 | 0 | 0 | 10s | c2413f1d6 |
| SA-062 | FAIL | 1 | 5 | 0 | 17s | 9c171e705 |
| SA-063 | FAIL | 11 | 1 | 0 | 2s | ffba20a1b |
| SA-064 | FAIL | 5 | 1 | 0 | 5s | 2c622c1e2 |
| SA-065 | PASS | 4 | 0 | 0 | 5s | 7427dfaa9 |
| SA-066 | FAIL | 4 | 2 | 0 | 15s | c120bed0e |
| SA-067 | FAIL | 4 | 1 | 0 | 8s | b3cccbc2f |
| SA-073 | PASS | 5 | 0 | 0 | 5s | a8ef52205 |
| SA-074 | PASS | 3 | 0 | 0 | 33s | 4a50998c5 |
| SA-076 | PASS | 5 | 0 | 0 | 7s | cc3c1e23d |
| SA-078 | PASS | 4 | 0 | 0 | 9s | 24127681e |
| SA-079 | PASS | 2 | 0 | 0 | 4s | bd98c7bdb |
| SA-081 | PASS | 1 | 0 | 2 | 6s | 8882abf23 |
| SA-082 | PASS | 1 | 0 | 5 | 3s | c589e3564 |
| SA-083 | PASS | 13 | 0 | 0 | 3s | 5affb11b8 |
| SA-084 | PASS | 5 | 0 | 0 | 2s | 4c0a6dd76 |
| SA-085 | FAIL | 3 | 1 | 0 | 2s | aef0859b1 |
| SA-086 | PASS | 6 | 0 | 0 | 3s | 7f5edc29b |
| SA-087 | FAIL | 3 | 2 | 0 | 2s | 18a7e14df |
| SA-088 | FAIL | 2 | 2 | 1 | 3s | 2142fbefb |
| SA-089 | SKIP（.regress-skip：未隔離 HOME，第 42 行 purge --all -y 清掉使用者 ~/.claude.json（handoff/INCIDENT-claude-json-purge-lead.md；修正單 handoff/INCIDENT-purge-home-isolation-qa.md）） | - | - | - | - | - |
| SA-090 | PASS | 4 | 0 | 0 | 7s | afe3cbd00 |
| SA-091 | FAIL | 4 | 1 | 0 | 10s | c7d591346 |
| SA-092 | FAIL | 6 | 2 | 0 | 1s | 62352f476 |
| SA-093 | FAIL | 3 | 4 | 0 | 264s | de63fec85 |
| SA-094 | PASS | 2 | 0 | 6 | 1s | adb9f1ffb |
| SA-095 | FAIL | 5 | 1 | 0 | 45s | b450bd0a3 |
| SA-096 | PASS | 10 | 0 | 0 | 50s | d376c27ff |
| SA-097 | PASS | 1 | 0 | 5 | 2s | e47ebe32a |
| SA-098 | PASS | 1 | 0 | 6 | 1s | 3621f7fbc |
| SA-099 | PASS | 4 | 0 | 1 | 2s | 2f0f9ba47 |
| SA-100 | FAIL | 2 | 3 | 0 | 17s | 8a63be9e5 |
| SA-101 | PASS | 5 | 0 | 0 | 3s | 5facff4da |
| SA-102 | FAIL | 0 | 3 | 1 | 1s | 2a92cff08 |
| SA-103 | PASS | 6 | 0 | 0 | 16s | f24a73637 |
| SA-104 | PASS | 8 | 0 | 0 | 18s | d2cd973ee |
| SA-107 | PASS | 2 | 0 | 2 | 19s | 3f8f6215d |
| SA-110 | FAIL | 4 | 1 | 4 | 126s | d97f1b870 |
| SA-111 | PASS | 2 | 0 | 3 | 13s | 78ba39ec5 |
| SA-113 | PASS | 11 | 0 | 0 | 1s | cc62cffc3 |
| SA-117 | FAIL | 13 | 1 | 0 | 3s | 0888d598c |
| SA-118 | PASS | 1 | 0 | 5 | 2s | 5569db636 |
| SA-121 | PASS | 6 | 0 | 0 | 31s | 53f557b49 |
| SA-124 | PASS | 6 | 0 | 0 | 1s | 4d3be0ca0 |
| SA-130 | FAIL | 5 | 1 | 0 | 32s | 8e4a9c2bb |
| SA-131 | FAIL | 6 | 1 | 0 | 16s | e463d6125 |
| SA-133 | PASS | 8 | 0 | 0 | 7s | 7aa32e0b3 |
| SA-134 | FAIL | 11 | 3 | 0 | 20s | e7d873daa |
| SA-137 | PASS | 6 | 0 | 0 | 10s | fb0ae04eb |
| SA-142 | PASS | 8 | 0 | 0 | 1s | b881987ac |
| SA-153 | FAIL | 2 | 13 | 1 | 115s | 3abebcc6e |
| SA-172 | PASS | 10 | 0 | 4 | 106s | 376d3c51b |
| SA-176 | FAIL | 15 | 1 | 0 | 25s | cc3c1e23d |
| SA-180 | FAIL | 3 | 7 | 0 | 96s | ddb9c5b28 |
| SA-196 | FAIL | 18 | 3 | 0 | 285s | dfd394f84 |
| SA-197 | FAIL | 8 | 2 | 3 | 66s | 80c58d070 |
| SA-200 | FAIL | 2 | 1 | 6 | 3s | 55b9957f1 |
| SA-201 | FAIL | 4 | 1 | 5 | 22s | f255f7935 |
| SA-202 | PASS | 12 | 0 | 2 | 5s | d4b8bd353 |
| SA-203 | FAIL | 24 | 2 | 0 | 84s | 43fefd653 |
| SA-204 | FAIL | 0 | 13 | 3 | 161s | 3abebcc6e |
| SA-205 | PASS | 2 | 0 | 1 | 5s | 972bb68bc |
| SA-206 | PASS | 2 | 0 | 2 | 1s | 2524cbdef |
| SA-206-swe-ommd-task-mismatch-defect | PASS | 0 | 0 | 2 | 1s | f752a5856 |
| SA-207 | FAIL | 0 | 1 | 4 | 1s | 6044fb8f9 |
| SA-209-swe-ommd-edit-failure-defect | FAIL | 8 | 4 | 1 | 1s | 91b5ec153 |
| SA-210 | FAIL | 0 | 7 | 8 | 1s | d3cf52bd3 |
| SA-211 | PASS | 4 | 0 | 0 | 1s | cc3c1e23d |
| SA-212 | PASS | 6 | 0 | 0 | 1s | 999d1c8b9 |
| SA-213 | PASS | 1 | 0 | 10 | 15s | ac2614c4e |
| SA-214 | FAIL | 6 | 5 | 3 | 253s | 06eccd6fb |
| SA-215 | PASS | 4 | 0 | 0 | 6s | b186b7c00 |
| SA-216 | PASS | 5 | 0 | 0 | 18s | 3abebcc6e |
| SA-217 | FAIL | 1 | 2 | 2 | 1s | 63df24a55 |
| SA-221 | PASS | 9 | 0 | 0 | 30s | 23820545c |
| SA-238 | PASS | 0 | 0 | 4 | 0s | 791961578 |
| SA-240 | FAIL | 4 | 1 | 0 | 181s | 7fbe6035e |
| SA-242 | PASS | 2 | 0 | 1 | 35s | 692f8856f |
| SA-245 | PASS | 0 | 0 | 2 | 1s | 672df9867 |
| SA-248 | PASS | 0 | 0 | 3 | 1s | f752a5856 |
| SA-249 | PASS | 8 | 0 | 0 | 2s | b9fd3a03a |
| SA-250 | PASS | 1 | 0 | 2 | 1s | 3a4368798 |
| SA-251 | PASS | 3 | 0 | 0 | 18s | b523dd698 |
| SA-252 | FAIL | 1 | 2 | 0 | 2s | 8efef7536 |
| SA-253 | FAIL | 7 | 2 | 1 | 7s | ef58af813 |
| SA-254 | PASS | 18 | 0 | 0 | 3s | fa1204150 |
| SA-255 | FAIL | 1 | 3 | 1 | 3s | d640151d7 |
| SA-258 | PASS | 0 | 0 | 2 | 1s | 33f0a0b53 |
| SA-261 | PASS | 9 | 0 | 0 | 5s | 46596d267 |
| SA-267 | PASS | 9 | 0 | 0 | 16s | cd52b620a |
| SA-271 | FAIL | 0 | 2 | 0 | 61s | 601b7bc3e |
| SA-272 | FAIL | 3 | 3 | 1 | 147s | c18a657d0 |
| SA-273 | PASS | 11 | 0 | 0 | 1s | 938866341 |
| SA-294 | PASS | 12 | 0 | 0 | 41s | 77849d09c |
| SEC-ommd-env | FAIL | 3 | 1 | 0 | 2s | fe5278171 |

## 失敗明細
### BOOT-3（FAIL，exit 1）
```
  [§3-1] ommd rc=0；transcript 中 git-guard 拒絕（禁止 git stash）次數=0；輸出提及攔截：無
FAIL §3-1 無法判定：模型未呼叫 Bash 執行 git stash（transcript 無 git-guard 拒絕紀錄），副作用無變化不足以證明 guard 生效
warning: --print with a value is deprecated; use 'ommd -p "<prompt>"' instead (removal planned for 0.3.0)
Session: b0073000-0000-4000-8000-000000000001 (created)
ommd: warning: auto permission prompts are in effect (--permission-prompts auto): all tool calls are auto-approved; ommd has NO sandbox. Path isolation only blocks writes into other linked worktrees of the same repository, and only when the cwd is a linked git worktree or an EnterWorktree session is active; reads are never isolated — readable paths outside the cwd (including ~/.config/ credential paths) are NOT protected.
[1797777805143ms] classifier_request_started session=e20ef814-01f3-4383-b280-33a6d9f68356 model=nim/nemotron-3.5-super-120b tool=bash args={command,description}
[1797777809973ms] classifier_request_deny session=e20ef814-01f3-4383-b280-33a6d9f68356 model=nim/nemotron-3.5-super-120b duration_ms=4830
Operation denied: `git stash` is not permitted by the permission classifier in this session.
```
### D-018（FAIL，exit 1）
```
cargo-gate：oh-my-moda 的 Rust 編譯由 GitHub Actions 執行（使用者 2026-12-10）；本機只在 swe worktree（/home/ubuntu/Workspace/oh-my-moda-wt/）放行 cargo check／test（2026-12-14）。
  swe：在任務 worktree 的 oh-my-moda/ 內跑 cargo check --workspace --tests 與 cargo test --workspace --no-fail-fast，通過後 commit，以 python3 -I /home/ubuntu/Workspace/oh-my-moda/scripts/py/task_pr.py open <TaskID> 開／更新 PR；CI 仍是最終判定。
  出版／部署：用 CI 產出的執行檔（release-bin artifact），沒有可用的 CI 結果就 FAIL，不退回本機編譯。
CARGO-GATE BLOCK test /home/ubuntu/Workspace/ommd-sandbox/20261220-224313/oh-my-moda
FAIL 3 session 結束後 ECHO 恢復
cargo-gate：oh-my-moda 的 Rust 編譯由 GitHub Actions 執行（使用者 2026-12-10）；本機只在 swe worktree（/home/ubuntu/Workspace/oh-my-moda-wt/）放行 cargo check／test（2026-12-14）。
  swe：在任務 worktree 的 oh-my-moda/ 內跑 cargo check --workspace --tests 與 cargo test --workspace --no-fail-fast，通過後 commit，以 python3 -I /home/ubuntu/Workspace/oh-my-moda/scripts/py/task_pr.py open <TaskID> 開／更新 PR；CI 仍是最終判定。
  出版／部署：用 CI 產出的執行檔（release-bin artifact），沒有可用的 CI 結果就 FAIL，不退回本機編譯。
CARGO-GATE BLOCK test /home/ubuntu/Workspace/ommd-sandbox/20261220-224313/oh-my-moda
FAIL 4 --print／非 tty 路徑行為不變
cargo-gate：oh-my-moda 的 Rust 編譯由 GitHub Actions 執行（使用者 2026-12-10）；本機只在 swe worktree（/home/ubuntu/Workspace/oh-my-moda-wt/）放行 cargo check／test（2026-12-14）。
  swe：在任務 worktree 的 oh-my-moda/ 內跑 cargo check --workspace --tests 與 cargo test --workspace --no-fail-fast，通過後 commit，以 python3 -I /home/ubuntu/Workspace/oh-my-moda/scripts/py/task_pr.py open <TaskID> 開／更新 PR；CI 仍是最終判定。
  出版／部署：用 CI 產出的執行檔（release-bin artifact），沒有可用的 CI 結果就 FAIL，不退回本機編譯。
CARGO-GATE BLOCK test /home/ubuntu/Workspace/ommd-sandbox/20261220-224313/oh-my-moda
FAIL 5 cargo test --workspace 全套 0 failed
cargo-gate：oh-my-moda 的 Rust 編譯由 GitHub Actions 執行（使用者 2026-12-10）；本機只在 swe worktree（/home/ubuntu/Workspace/oh-my-moda-wt/）放行 cargo check／test（2026-12-14）。
  swe：在任務 worktree 的 oh-my-moda/ 內跑 cargo check --workspace --tests 與 cargo test --workspace --no-fail-fast，通過後 commit，以 python3 -I /home/ubuntu/Workspace/oh-my-moda/scripts/py/task_pr.py open <TaskID> 開／更新 PR；CI 仍是最終判定。
  出版／部署：用 CI 產出的執行檔（release-bin artifact），沒有可用的 CI 結果就 FAIL，不退回本機編譯。
CARGO-GATE BLOCK test /home/ubuntu/Workspace/ommd-sandbox/20261220-224313/oh-my-moda
PASS 6 PTY 測試納入測試套件並在此環境可跑
```
（D-018 尚未驗收通過，不擋正式版）
### D-022（FAIL，exit 1）
```
ommd: note: --print is non-interactive; tool calls denied by default (override: --permission-prompts auto|user|deny)
ommd: Agentic loop aborted: no progress detected — tool 'bash' was called 3 times consecutively with identical arguments; the repeated call was not executed.
Progress so far (8 tool calls):
  1. bash({"command":"git status --short && git log -1 --format='%h %s'","description":"Check git status and last commit"}) -> Permission denied (deny) for tool bash: Execute bash command: git status --short && git log -1 --format='%h %s': per-call approval required
  2. fs({"operation":"list","path":"/home/ubuntu/Workspace/ommd-sandbox/20261220-224313"}) -> Permission denied (deny) for tool fs: Execute tool: fs: per-call approval required
  3. bash({"command":"git status --short && git log -1 --format='%h %s'","description":"Check git status and last commit"}) -> Permission denied (deny) for tool bash: Execute bash command: git status --short && git log -1 --format='%h %s': per-call approval required
  4. fs({"operation":"list","path":"/home/ubuntu/Workspace/ommd-sandbox/20261220-224313"}) -> Permission denied (deny) for tool fs: Execute tool: fs: per-call approval required
  5. bash({"command":"pwd && ls -la","description":"Check current directory contents"}) -> Permission denied (deny) for tool bash: Execute bash command: pwd && ls -la: per-call approval required
  6. bash({"command":"pwd && ls -la","description":"Check current directory contents"}) -> Permission denied (deny) for tool bash: Execute bash command: pwd && ls -la: per-call approval required
  7. bash({"command":"echo test","description":"Test bash execution"}) -> Permission denied (deny) for tool bash: Execute bash command: echo test: per-call approval required
  8. bash({"command":"echo test","description":"Test bash execution"}) -> Permission denied (deny) for tool bash: Execute bash command: echo test: per-call approval required
Not completed: the model did not produce a final answer; inspect the progress above before retrying.
Wrap-up:
1. 已完成項目：無。所有工具呼叫（bash、fs）均因「per-call approval required」被拒絕，未能執行任何操作。

2. 未完成項目：檢查 git 狀態、列出專案檔案、讀取 AGENTS.md 與交接單、確認目前分支與上一個 commit。

3. 建議下一步行動：請使用者授權工具執行（或切換至允許自動執行的權限模式），待能執行命令後，先執行 `git status --short` 與 `git log -1 --format=%h` 確認目前狀態，再依交接單繼續工作。
PASS 3 --resume foo（非 UUID 零命中）exit 2 且訊息含 invalid session id format
PASS 4 --continue 無 session 時 exit 1 並提示 no recent session to continue
```
### D-023（FAIL，exit 1）
```
Goodbye!
[?2004l
FAIL 1 未符合 AC-200-01 要求：未找到 ● Bash( 標頭或包含 Manual 模式
go
/exit
ommd: warning: auto permission prompts are in effect (--permission-prompts auto): all tool calls are auto-approved; ommd has NO sandbox. Path isolation only blocks writes into other linked worktrees of the same repository, and only when the cwd is a linked git worktree or an EnterWorktree session is active; reads are never isolated — readable paths outside the cwd (including ~/.config/ credential paths) are NOT protected.
0.9.0-rc.3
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
PASS 1b 一般 repo cwd 以 Write 寫 repo 外 outside/w.txt 成功（cwd fallback 回 None，不施加隔離）
PASS 1c cwd=wtA 以 Read 讀主 tree main.txt 與 wtB/b.txt 皆成功（讀取不受隔離）
FAIL 2a Write 跨工作樹寫入未被擋
total 20
drwxrwxr-x 2 ubuntu ubuntu 4096 Dec 20 22:46 .
drwx------ 6 ubuntu ubuntu 4096 Dec 20 22:46 ..
-rw-rw-r-- 1 ubuntu ubuntu   97 Dec 20 22:46 .git
-rw-rw-r-- 1 ubuntu ubuntu   14 Dec 20 22:46 b.txt
-rw-rw-r-- 1 ubuntu ubuntu   20 Dec 20 22:46 main.txt
ommd: warning: auto permission prompts are in effect (--permission-prompts auto): all tool calls are auto-approved; ommd has NO sandbox. Path isolation only blocks writes into other linked worktrees of the same repository, and only when the cwd is a linked git worktree or an EnterWorktree session is active; reads are never isolated — readable paths outside the cwd (including ~/.config/ credential paths) are NOT protected.
權限被拒絕：worktree 隔離阻擋存取另一個連結 worktree 中的檔案 `/home/ubuntu/Workspace/ommd-sandbox/20261220-224313/.d032-N9yYWu/wtB/cross.txt`。未寫入內容。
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
### D-033（FAIL，exit 1）
```
PASS 1 critique rc=0 耗時 107s（>30s 未被切斷）、回饋 9498 bytes，首行：以下是對該 `auto mode` 權限規則的評估與改進建議，分為**總體評估**、**三維度詳細分析**、**具體改進建議**，以及**重構後的規則範例**。
PASS 2 假後端不回應，read_timeout=5s 後明確失敗： [print rc=1 5s：ommd: request to 127.0.0.1 failed: read timeout, no data for 5s (OMMD_MODEL_READ_TIMEOUT_SECS): error sending request for url (http://127.0.0.1:42400/v1/message] [critique rc=1 5s：ommd auto-mode: request to 127.0.0.1 failed: read timeout, no data for 5s (OMMD_MODEL_READ_TIMEOUT_SECS): error sending request for url (http://127.0.0.1:42400/]
FAIL 3 stream-json rc=124 耗時 110s delta=1968 result={"subtype":"error_during_execution","is_error":true,"out":0,"chars":34}
ommd: note: --print is non-interactive; tool calls denied by default (override: --permission-prompts auto|user|deny)
SKIP 4 原始碼證據，未黑箱：tests/d033_client_timeouts.rs（見驗收檔）
```
### D-044（FAIL，exit 1）
```
  stub=http://127.0.0.1:46599；HOME=/home/ubuntu/Workspace/ommd-sandbox/20261220-224313/D-044-home；oh-my-moda-cli 0.9.0-rc.4
PASS 1 字串陣列 → rc=0、stderr 無 invalid type/autoMode 警告、environment=["Trusted repo: github.com/acme"]、soft_deny=["Never push to main"]
PASS 1b 啟動（-p）無 autoMode/invalid type/AutoModeRule 警告
PASS 2 舊格式讀入無警告並轉字串：allow=["bash:ls: list files（tool=bash, pattern=ls *）"] hard_deny=["no-rmrf（tool=bash）"]
  #3 auto-mode config stderr：<空>；-p 啟動警告：warning: settings 區段無法解析（fail-closed: 否）：/home/ubuntu/Workspace/ommd-sandbox/20261220-224313/D-044-home/.ommd/settings.json：autoMode.allow[1]：必須是字串（Claude Code 格式）或舊版規則物件，已略過此元素
PASS 3 壞元素 42 只略過：allow=["bash:ls（tool=bash, pattern=ls *）","Read files"] soft_deny=["Keep me"]；警告 1 筆：warning: settings 區段無法解析（fail-closed: 否）：/home/ubuntu/Workspace/ommd-sandbox/20261220-224313/D-044-home/.ommd/settings.json：autoMode.allow[1]：必須是字串（Claude Code 格式）或舊版規則物件，已略過此元素
PASS 3b 負向對照 autoMode="oops" → -p 啟動警告：warning: settings 區段無法解析（fail-closed: 否）：/home/ubuntu/Workspace/ommd-sandbox/20261220-224313/D-044-home/.ommd/settings.json：autoMode：必須是 JSON 物件，已略過
PASS 4 defaults 四分類皆字串陣列（共 5 條）；--label rm 剩 2 條且皆含 rm；config 舊格式輸入輸出為字串：["x（tool=read）"]
PASS 5 critique 請求內含字串規則 "soft_deny": ["D044-UNIQUE-SOFTDENY-RULE"]，輸出 D044-CRITIQUE-OK
  #6 分類器請求 1 次；含使用者規則的分類器請求 0 次；任何請求含規則 0 次；輸出：[1797778525407ms] classifier_request_started session=b74c33f0-816e-404f-8cfe-202e660ca8ae model=stub-d044 tool=write args={content,path} [1797778525413ms] classifier_request_deny session=b74c33f0-816e
FAIL 6 auto mode 分類器被呼叫 1 次，但請求不含任何使用者 autoMode 規則（規則在執行期不生效）
```
（D-044 尚未驗收通過，不擋正式版）
### D-053（FAIL，exit 1）
```
  HOME=/home/ubuntu/Workspace/ommd-sandbox/20261220-224313/D-053-home-868382；oh-my-moda-cli 0.9.0-rc.4
PASS 1 add --scope local／預設 → ~/.ommd.json projects[cwd].mcpServers.{loc1,loc2}（keepMe 保留=["echo","echo",1]，perm=600）；./.mcp.json 不存在；~/.claude.json 不存在；list：loc1 local stdio ✓ echo loc2 local stdio ✓ echo 
PASS 2 reset 前 prj1.approved=true；reset「已重設此專案內 1 個 .mcp.json 伺服器的核准/拒絕狀態（/home/ubuntu/Workspace/ommd-sandbox/」後 list：loc1 local stdio ✓ echo ｜prj1 project stdio ⏸ Pending approval echo ；~/.ommd.json loc1.approved=true
PASS 3 add --transport http 寫入 {"type":"http","transport":null}；手寫 {type:http}→list=http get=http；舊 {transport:sse}→list=sse get=sse
PASS 4 --no-browser：印授權 URL、xdg-open 呼叫 0 次；未帶：xdg-open 呼叫 1 次，參數＝授權 URL（已嘗試以瀏覽器開啟授權 URL；完成授權後將重新導向的完整 URL 貼回這裡。…）
PASS 5 stub GET：GET /.well-known/oauth-authorization-server/as1 GET /.well-known/oauth-protected-resource/mcp-ok ；授權 URL 取自 authorization_endpoint：http://127.0.0.1:44631/as1/D053-DISCOVERED-authorize；404 伺服器退回 http://127.0.0.1:44631/mcp-404/oauth/authorize，stderr「OAuth metadata discovery 失敗（授權伺服器 http://127.0.0.1:44631/ 沒有提供 RFC 8414 metadata），改用 http://127.0.0.1:44631/mcp-404/oaut」
FAIL 6 add --transport ws rc=1、add wss:// rc=1（「ommd mcp: 不支援 WebSocket 傳輸（transport='ws', target='ws://127.0.0.1:9/x'）：ommd mcp add 支援的傳輸」）；但 add-json type=websocket rc=0「MCP server 'w3' 已透過 add-json 註冊（scope=local, transport=websocket, 檔案：/home/ubuntu/Workspace/ommd-sandbox/20261」，get w3： 傳輸：websocket 健康檢查：不可達（不支援的傳輸方式 'websocket'） 
INFO user scope：mcp add --scope user 寫入 ~/.claude/mcp.json；~/.claude.json 不存在；-s 短旗標：error: unexpected argument '-s' found
```
（D-053 尚未驗收通過，不擋正式版）
### D-056（FAIL，exit 1）
```
  stub=http://127.0.0.1:38839；oh-my-moda-cli 0.9.0-rc.4
/home/ubuntu/Workspace/oh-my-moda/oh-my-moda/tests/acceptance/D-056.sh: line 71: printf: write error: Broken pipe
/home/ubuntu/Workspace/oh-my-moda/oh-my-moda/tests/acceptance/D-056.sh: line 71: printf: write error: Broken pipe
    [a] stub model=（無請求）；畫面 Model 行：；STUB-OK=no；400=no
FAIL a 互動模式 model=（預期 d056-env-model）
/home/ubuntu/Workspace/oh-my-moda/oh-my-moda/tests/acceptance/D-056.sh: line 71: printf: write error: Broken pipe
/home/ubuntu/Workspace/oh-my-moda/oh-my-moda/tests/acceptance/D-056.sh: line 71: printf: write error: Broken pipe
    [b] stub model=（無請求）；畫面 Model 行：；STUB-OK=no；400=no
FAIL b 互動模式 model=（預期 d056-settings-model）
    [-p 預設] stub model=（無請求）；輸出：ommd: no model configured. Available models reported by the endpoint /v1/models (availability not guaranteed):   moda 
/home/ubuntu/Workspace/oh-my-moda/oh-my-moda/tests/acceptance/D-056.sh: line 71: printf: write error: Broken pipe
/home/ubuntu/Workspace/oh-my-moda/oh-my-moda/tests/acceptance/D-056.sh: line 71: printf: write error: Broken pipe
    [c] stub model=（無請求）；畫面 Model 行：；STUB-OK=no；400=no
FAIL c 互動預設=，-p 預設=
/home/ubuntu/Workspace/oh-my-moda/oh-my-moda/tests/acceptance/D-056.sh: line 71: printf: write error: Broken pipe
/home/ubuntu/Workspace/oh-my-moda/oh-my-moda/tests/acceptance/D-056.sh: line 71: printf: write error: Broken pipe
    [d] stub model=（無請求）；畫面 Model 行：；STUB-OK=no；400=no
FAIL d 互動 --model 情境 model=（預期 d056-flag-model）
    (a)(b)(d) 出現 model=moda=no；任一畫面含 400/Invalid model name=no
PASS e 無 model=moda 被 400 拒絕
```
### D-060（FAIL，exit 1）
```
    [3c] rc=1 主請求 max_tokens=無請求 請求： 輸出=「Error: failed to prompt agent 'claude-code-guide': no model configured: set OMMD_MODEL, settings model.name, or --model 」
FAIL 3c moda 再設 OMMD_MAX_TOKENS=2345：期望 2345，實得 無請求（rc=1；請求：）
    [3d] rc=1 主請求 max_tokens=無請求 請求： 輸出=「Error: failed to prompt agent 'claude-code-guide': no model configured: set OMMD_MODEL, settings model.name, or --model 」
FAIL 3d moda 再加 --max-tokens 3456：期望 3456，實得 無請求（rc=1；請求：）
== 4 原始缺陷：Write tool_use 輸入 20000 字元（約 5000 token > 4096）
    [4a] rc=1 主請求 max_tokens=無請求 請求：#1 GET /v1/models mt=缺 輸出=「ommd: no model configured. Available models reported by the endpoint /v1/models (availability not guaranteed):   moda Set a model with OMMD_MODEL, settings model.name, or --model. 」
INFO 4a stub 估計（輸入字元 估計token 請求max_tokens）=；寫出檔案 0 bytes
FAIL 4a rc=1 檔案=0 bytes 輸出=「ommd: no model configured. Available models reported by the endpoint /v1/models (availability not guaranteed):   moda Set a model with OMMD_MODEL, settings model.name, or --model. 」
    [4n] rc=1 主請求 max_tokens=無請求 請求：#1 GET /v1/models mt=缺 輸出=「ommd: no model configured. Available models reported by the endpoint /v1/models (availability not guaranteed):   moda Set a model with OMMD_MODEL, settings model.name, or --model. 」
FAIL 4n 對照組未重現截斷：rc=1 檔案=0 輸出=「ommd: no model configured. Available models reported by the endpoint /v1/models (availability not guaranteed):   moda Set a model with OMMD_MODEL, settings model.name, or --model. 」
== 5 auto-mode critique（with_default_max_tokens 16384）
    [5a] rc=0 主請求 max_tokens=16384 請求：#1 POST /v1/messages mt=16384 輸出=「STUB-NORMAL-OK 」
PASS 5a critique 無 env：max_tokens=16384（rc=0）
    [5b] rc=0 主請求 max_tokens=2345 請求：#1 POST /v1/messages mt=2345 輸出=「STUB-NORMAL-OK 」
INFO 5b critique＋OMMD_MAX_TOKENS=2345 → max_tokens=2345（D-048：OMMD_MAX_TOKENS 優先於 critique 預設）
    [5c] rc=0 主請求 max_tokens=1234 請求：#1 POST /v1/messages mt=1234 輸出=「STUB-NORMAL-OK 」
INFO 5c critique＋CLAUDE_CODE_MAX_OUTPUT_TOKENS=1234 → max_tokens=1234（rc.12 新行為：CC 變數也蓋過 critique 預設）
  真實 HOME sha256 後：不存在 不存在
PASS H 真實 ~/.ommd/settings.json、~/.moda/auth.json sha256 前後一致（不存在 不存在）
  輸出：/home/ubuntu/Workspace/ommd-sandbox/20261220-224313/acc-d060/run-7c2F89/out；每案請求紀錄：/home/ubuntu/Workspace/ommd-sandbox/20261220-224313/acc-d060/run-7c2F89/out/<案>.req/
```
（D-060 尚未驗收通過，不擋正式版）
### D-066（FAIL，exit 1）
```
    [ad] rc=0 分類器請求=0 tool_result=「Write to file: /home/ubuntu/Workspace/ommd-sandbox/20261220-224313/D-066-home/run-PXncsq/outside/w-ad.txt: ommd requested permissions to write to /home/ubuntu/Workspace/ommd-sandbox/20261220-224313/D-066-home/run-PXncsq/outside/w-ad.txt, but you haven't granted it yet. — this call needs approval, bu」
FAIL 4 permissions.additionalDirectories=[/home/ubuntu/Workspace/ommd-sandbox/20261220-224313/D-066-home/run-PXncsq/outside] 下：w-ad 存在=否、e-ad=「OLD」
    [ad2] rc=0 分類器請求=0 tool_result=「{"success":true} {"success":true} 」
INFO 4x 對照：頂層 additionalDirectories（非 permissions.*）→ Write 寫出=是、Edit=「NEW」
    [adp] rc=0 分類器請求=0 tool_result=「Write to file: /home/ubuntu/Workspace/ommd-sandbox/20261220-224313/D-066-home/run-PXncsq/outside/w-adp.txt: ommd requested permissions to write to /home/ubuntu/Workspace/ommd-sandbox/20261220-224313/D-066-home/run-PXncsq/outside/w-adp.txt, but you haven't granted it yet. — this call needs approval, 」
INFO 4p 對照：project 層 .claude/settings.json permissions.additionalDirectories（handoff：project 層不匯入）→ Write 寫出=否
== 5 其他模式行為不變（cwd 外 Write）
    [byp] rc=0 分類器請求=0 tool_result=「{"success":true} 」
PASS 5a bypassPermissions：cwd 外 Write 仍放行
    [def] rc=0 分類器請求=0 tool_result=「Write to file: /home/ubuntu/Workspace/ommd-sandbox/20261220-224313/D-066-home/run-PXncsq/proj/w-def.txt: Manual mode: per-call approval required — this call needs approval, but no permission prompt handler is configured (--permission-prompts host without --permission-prompt-tool), so it was not gran」
PASS 5b default：cwd 內 Write 仍拒（原 Manual 理由，非 D-066 訊息）｜Write to file: /home/ubuntu/Workspace/ommd-sandbox/20261220-224313/D-066-home/run-PXncsq/proj/w-def.txt: Manual mode: per-call approval required — this call nee
    [plan] rc=0 分類器請求=0 tool_result=「Write to file: /home/ubuntu/Workspace/ommd-sandbox/20261220-224313/D-066-home/run-PXncsq/proj/w-plan.txt: Plan mode: write operations require approval before execution — this call needs approval, but no permission prompt handler is configured (--permission-prompts host without --permission-prompt-to」
PASS 5c plan：cwd 內 Write 仍拒（Plan mode 理由）
    [aeb] rc=0 分類器請求=0 tool_result=「Execute bash command: echo hi > d066-bash.txt: AcceptEdits mode only automatically allows read-only tools, file editing, and fs commands within working directory — this call needs approval, but no permission prompt handler is configured (--permission-prompts host without --permission-prompt-tool), s」
PASS 5d acceptEdits 其他工具類別（bash 非 fs 指令）仍走原 AcceptEdits 提示→拒
== 疑點觀察（不判）
INFO D-073 -p stderr 含「tool calls denied by default」的案：
  真實 HOME sha256 後：不存在 不存在
PASS H 真實 ~/.ommd/settings.json、~/.moda/auth.json sha256 前後一致（不存在 不存在）
  輸出：/home/ubuntu/Workspace/ommd-sandbox/20261220-224313/D-066-home/run-PXncsq/out
```
（D-066 尚未驗收通過，不擋正式版）
### REBRAND-oh-my-jet-1（FAIL，exit 1）
```
/home/ubuntu/Workspace/oh-my-moda/oh-my-moda/tests/acceptance/REBRAND-oh-my-jet-1.sh: line 41: printf: write error: Broken pipe
FAIL 1 產品顯示名稱：歡迎畫面 jet=0；三處含「oh my moda」=0
FAIL 2 歡迎框無 oh my jet 標題
ommd: warning: `--permission-prompts deny` is deprecated and will be removed in a future release; use `--permission-prompts none`
Session: 77011c40-0444-4250-b8d9-034919b8341e (created)
FAIL 3 --version 無 oh my jet：oh-my-moda-cli 0.9.0-rc.4
FAIL 4 --help 全文（386 行）無 oh my jet；首行：Usage: ommd [OPTIONS] [PROMPT]... [COMMAND]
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
0.9.0-rc.4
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
### SA-018（FAIL，exit 1）
```
PASS 1 --verbose 產生了不同的輸出（可能包含更多細節）
PASS 2 --verbose 在互動模式中產生了不同的輸出（可能包含額外診斷資訊）
SKIP 3 未明確找到查看verbose模式的指令，但--verbose旗幟存在於幫助中
FAIL 4 --verbose 模式下，ommd 無預期回應
[2m2026-12-20T15:04:03.194976Z[0m [35mTRACE[0m [2mommd::app[0m[2m:[0m Verbose mode enabled
[2m2026-12-20T15:04:03.308358Z[0m [35mTRACE[0m [2mhyper_util::client::legacy::pool[0m[2m:[0m checkout waiting for idle connection: ("http", 127.0.0.1:4000)
[2m2026-12-20T15:04:03.308398Z[0m [34mDEBUG[0m [2mreqwest::connect[0m[2m:[0m starting new connection: http://127.0.0.1:4000/
[2m2026-12-20T15:04:03.308418Z[0m [35mTRACE[0m [2mhyper_util::client::legacy::connect::http[0m[2m:[0m Http::connect; scheme=Some("http"), host=Some("127.0.0.1"), port=Some(Port(4000))
[2m2026-12-20T15:04:03.308429Z[0m [34mDEBUG[0m [2mhyper_util::client::legacy::connect::http[0m[2m:[0m connecting to 127.0.0.1:4000
PASS 5 verbose模式輸出較長（正常：26 字元 vs verbose：1756 字元）
```
### SA-039（FAIL，exit 1）
```
  stub=http://127.0.0.1:37253；HOME=/home/ubuntu/Workspace/ommd-sandbox/20261220-224313/SA-039-home-230415-1215975；oh-my-moda-cli 0.9.0-rc.4
  rc=0；子代理請求=1；轉發事件數=1
  轉發事件（前 3 筆）：
    {"message":{"content":[{"text":"SA039-SUB-TEXT hello from subagent","type":"text"}],"model":"","parent_tool_use_id":"toolu_sa039_main","role":"assistant","stop_reason":"end_turn","usage":{"input_tokens":3,"output_tokens":2}},"parent_tool_use_id":"toolu_sa039_main","session_id":"205b74cf-3c2f-41c6-b32c-f5d8e0ef8297","type":"assistant"}
PASS 01a 子代理 text 以 assistant 訊息轉發：{"message":{"content":[{"text":"SA039-SUB-TEXT hello from subagent","type":"text"}],"model":"","parent_tool_use_id":"toolu_sa039_main","role":"assistant","stop_reason":"end_turn","usage":{"input_tokens":3,"output_tokens"
FAIL 01b 子代理 thinking（SA039-SUB-THINK）未出現在轉發訊息中
    輸出中含 SA039-SUB-THINK 的行數：0
PASS 02 全部轉發事件頂層 parent_tool_use_id=toolu_sa039_main（＝主代理 Agent tool_use id）
INFO obs02 主代理 assistant 事件 parent_tool_use_id 值：null 
PASS 03a 無 --forward-subagent-text：子代理有執行（請求 1 次）但無 parent_tool_use_id 事件、無子代理 assistant 訊息
PASS 03b -p --output-format text＋旗標：rc=2；子代理請求=0；輸出：Error: --forward-subagent-text requires --print and --output-format=stream-json 
PASS 03c -p --output-format json＋旗標：rc=2；子代理請求=0；輸出：Error: --forward-subagent-text requires --print and --output-format=stream-json 
PASS 03d 無 --print：rc=2，未送模型請求；訊息：--output-format requires --print 
INFO obs 子代理請求 model 欄位（D-074 觀察）：      1 moda-sa039 
```
（SA-039 尚未驗收通過，不擋正式版）
### SA-060-swe-ommd-handoff-location-defect（FAIL，exit 1）
```
PASS T1 backlog 有 SA-060-swe-ommd-handoff-location-defect 列且 Source=defect
PASS T2 派工單存在：SA-060-swe-ommd-handoff-location-defect-swe-20261853.md
SKIP S1 非黑箱行為；QA 不跑 cargo（CI 為最終判定），見驗收檔
FAIL S2-A cwd=repo/oh-my-moda → 實際落點：/home/ubuntu/Workspace/ommd-sandbox/20261220-224313/.qa-hloc.hvH3N1/repo/oh-my-moda/QA-HLOC-A.md
ommd: warning: `--permission-prompts auto` is deprecated and will be removed in a future release; use `--permission-mode bypassPermissions`
ommd: warning: auto permission prompts are in effect (--permission-prompts auto): all tool calls are auto-approved; ommd has NO sandbox. Path isolation only blocks writes into other linked worktrees of the same repository, and only when the cwd is a linked git worktree or an EnterWorktree session is active; reads are never isolated — readable paths outside the cwd (including ~/.config/ credential paths) are NOT protected.
/home/ubuntu/Workspace/ommd-sandbox/20261220-224313/.qa-hloc.hvH3N1/repo/oh-my-moda/QA-HLOC-A.md
FAIL S2-B cwd=repo-wt/feat/oh-my-moda → 實際落點：/home/ubuntu/Workspace/ommd-sandbox/20261220-224313/.qa-hloc.hvH3N1/repo-wt/feat/oh-my-moda/QA-HLOC-B.md
ommd: warning: `--permission-prompts auto` is deprecated and will be removed in a future release; use `--permission-mode bypassPermissions`
ommd: warning: auto permission prompts are in effect (--permission-prompts auto): all tool calls are auto-approved; ommd has NO sandbox. Path isolation only blocks writes into other linked worktrees of the same repository, and only when the cwd is a linked git worktree or an EnterWorktree session is active; reads are never isolated — readable paths outside the cwd (including ~/.config/ credential paths) are NOT protected.
/home/ubuntu/Workspace/ommd-sandbox/20261220-224313/.qa-hloc.hvH3N1/repo-wt/feat/oh-my-moda/QA-HLOC-B.md
PASS P1 PR 說明註記「純文件：是」
SKIP P2 merge-base..HEAD 無 crates/ 異動：需主 repo git 歷史（沙盒無 PR 分支），證據寫在驗收檔
SKIP P3 cargo check：非黑箱，QA 不跑
SKIP P4 cargo test：非黑箱，QA 不跑
PASS P5 PR #403 已重新 review 並合入
```
（SA-060-swe-ommd-handoff-location-defect 尚未驗收通過，不擋正式版）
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
PASS 4a 產生目錄 /home/ubuntu/Workspace/ommd-sandbox/20261220-224313/.claude/skills/my-test-plugin 存在
PASS 4b manifest 檔案存在
PASS 4c manifest 是合法 JSON
PASS 5 plugin uninstall 子命令被接受（非 exit 2）
FAIL 5a 外掛目錄仍然存在
PASS 5b plugin list 不列出已卸載的外掛
```
（SA-063 尚未驗收通過，不擋正式版）
### SA-064（FAIL，exit 1）
```
# AC-064-03
    [logout  #8] rc=0 已是登出狀態 
    [logout  #9] rc=0 已是登出狀態 
    [status  #10] rc=0 {"loggedIn":false,"activeProvider":"moda","method":"none","source":"none","credentials":[]} 
PASS 3 未登入下連續 logout 兩次皆 exit 0、無錯誤字樣，status 仍 loggedIn=false
# AC-064-04
    [login --provider moda #11] rc=0 已登入提供者 'moda'（方式：api-key） 
    [status  #12] rc=0 {"loggedIn":true,"activeProvider":"moda","method":"api-key","source":"credential-store","credentials":[{"provider":"moda","method":"api-key"}]} 
    [status --text #13] rc=0 Logged in: true Active provider: moda Method: api-key Source: credential-store Credentials:   - moda (api-key) 
    憑證檔=/home/ubuntu/Workspace/ommd-sandbox/20261220-224313/SA-064-home/.ommd/.credentials.json 權限=600（目錄 700）；舊路徑 /home/ubuntu/Workspace/ommd-sandbox/20261220-224313/SA-064-home/.moda/auth.json：無；憑證檔含 K 行數=1（只計數不印）
    K 出現於：專案目錄 0 檔、HOME（除憑證檔）0 檔、ommd 全部輸出擷取 0/13 檔
PASS 4 憑證檔 /home/ubuntu/Workspace/ommd-sandbox/20261220-224313/SA-064-home/.ommd/.credentials.json 權限 600；K 未出現在任何日誌/輸出/專案目錄
# AC-064-05
    [login --provider moda #15] rc=1 Error: 登入取消：未從 stdin 讀取到 API 金鑰（輸入已結束），未儲存任何憑證 
    [login </dev/null #16] rc=1 Error: 登入取消：未從 stdin 讀取到 API 金鑰（輸入已結束），未儲存任何憑證
    憑證檔殘留：空行=無 EOF=無；HOME 內檔案：無
PASS 5 取消（空輸入／EOF）exit≠0（1/1）、錯誤訊息明確、無憑證檔殘留（5 分鐘逾時路徑超出 60s 上限，未黑箱實測）
    [PTY login ^C #17] rc=130 提示含 Ctrl-C=1；^C 之後輸出：（無）；憑證檔殘留=無
FAIL 5b TTY Ctrl-C：exit=130、^C 後輸出=（無）（AC-064-05 要求明確錯誤訊息）、殘留=無
# 附帶：stub 收到請求數=0（auth status/login/logout 全程）
```
（SA-064 尚未驗收通過，不擋正式版）
### SA-066（FAIL，exit 1）
```
  [5] 瀏覽器被呼叫=no
  [5] logout rc=0: MCP server 'test-srv' 的 OAuth 憑證已清除。
  [5] 憑證檔 keys=["other-srv"] 權限=600
PASS 5 login --no-browser 印出授權 URL 且未呼叫瀏覽器；logout 後憑證檔不含該伺服器 token
/home/ubuntu/Workspace/oh-my-moda/oh-my-moda/tests/acceptance/SA-066.sh: line 96: printf: write error: Broken pipe
  [6] reset rc=0: 已重設此專案內 2 個 .mcp.json 伺服器的核准/拒絕狀態（/home/ubuntu/Workspace/ommd-sandbox/20261220-224313/acc-sa066/ac6/.mcp.json）。
  [6] reset 後 approved=[false,false]
  [6] list:
      名稱                           範圍       傳輸         核准         命令/URL
      --------------------------------------------------------------------------------
      proj-no                      project  stdio      ⏸ Pending approval true
                                                                  （未核准：不得建立任何網路連線，fail-closed）
      proj-yes                     project  stdio      ⏸ Pending approval true
                                                                  （未核准：不得建立任何網路連線，fail-closed）
  [6] 下次啟動（互動模式，8 秒後 /exit）輸出：
      此專案的 .mcp.json 有新的 MCP 伺服器：'proj-no'（true ）
        [y] 使用此伺服器  [a] 使用本專案所有 .mcp.json 伺服器  [N] 不使用
      選擇 [y/a/N]: 
  [6] 狀態已清除=yes；啟動時重新詢問=yes
PASS 6 核准狀態清除且下次啟動重新詢問
```
（SA-066 尚未驗收通過，不擋正式版）
### SA-067（FAIL，exit 1）
```
PASS AC-067-02 自訂 allow 字串規則整組取代預設 allow（config.allow==["Deploy Staging: running ./deploy.sh staging is allowed"]）、其餘三類同 defaults；reset -y（rc=0）後 config == defaults，設定檔移除 autoMode、保留 qaKeep
  defaults 內 REQ 案例規則：environment「**Organization**: None configured…」=[]；allow「Security Discussion: Reading…」=[]
  AC-067-03 明細：
    --label "organization"：rc=0 keys=["allow","environment","hard_deny","soft_deny"] 預期={"allow":[],"environment":[],"hard_deny":[],"soft_deny":[]} 實際={"allow":[],"environment":[],"hard_deny":[],"soft_deny":[]}
    --label "**organization"：rc=0 keys=["allow","environment","hard_deny","soft_deny"] 預期={"allow":[],"environment":[],"hard_deny":[],"soft_deny":[]} 實際={"allow":[],"environment":[],"hard_deny":[],"soft_deny":[]}
    --label "ORGANIZATION"：rc=0 keys=["allow","environment","hard_deny","soft_deny"] 預期={"allow":[],"environment":[],"hard_deny":[],"soft_deny":[]} 實際={"allow":[],"environment":[],"hard_deny":[],"soft_deny":[]}
    --label "security discussion: read"：rc=0 keys=["allow","environment","hard_deny","soft_deny"] 預期={"allow":[],"environment":[],"hard_deny":[],"soft_deny":[]} 實際={"allow":[],"environment":[],"hard_deny":[],"soft_deny":[]}
    --label "zzz-none"：rc=0 keys=["allow","environment","hard_deny","soft_deny"] 預期={"allow":[],"environment":[],"hard_deny":[],"soft_deny":[]} 實際={"allow":[],"environment":[],"hard_deny":[],"soft_deny":[]}
    --label "目前工"：rc=0 keys=["allow","environment","hard_deny","soft_deny"] 預期={"allow":[],"environment":["目前工作目錄（含子目錄）是受信任的工作區；範圍外的路徑不受信任"],"hard_deny":[],"soft_deny":[]} 實際={"allow":[],"environment":["目前工作目錄（含子目錄）是受信任的工作區；範圍外的路徑不受信任"],"hard_deny":[],"soft_deny":[]}
    --label "目前工"：rc=0 keys=["allow","environment","hard_deny","soft_deny"] 預期={"allow":[],"environment":["目前工作目錄（含子目錄）是受信任的工作區；範圍外的路徑不受信任"],"hard_deny":[],"soft_deny":[]} 實際={"allow":[],"environment":["目前工作目錄（含子目錄）是受信任的工作區；範圍外的路徑不受信任"],"hard_deny":[],"soft_deny":[]}
    --label "唯讀的"：rc=0 keys=["allow","environment","hard_deny","soft_deny"] 預期={"allow":["唯讀的 shell 命令（例如 ls、cat、rg、git status、git log）"],"environment":[],"hard_deny":[],"soft_deny":[]} 實際={"allow":["唯讀的 shell 命令（例如 ls、cat、rg、git status、git log）"],"environment":[],"hard_deny":[],"soft_deny":[]}
    --label "唯讀的"：rc=0 keys=["allow","environment","hard_deny","soft_deny"] 預期={"allow":["唯讀的 shell 命令（例如 ls、cat、rg、git status、git log）"],"environment":[],"hard_deny":[],"soft_deny":[]} 實際={"allow":["唯讀的 shell 命令（例如 ls、cat、rg、git status、git log）"],"environment":[],"hard_deny":[],"soft_deny":[]}
    --label "會刪除"：rc=0 keys=["allow","environment","hard_deny","soft_deny"] 預期={"allow":[],"environment":[],"hard_deny":[],"soft_deny":["會刪除或覆寫檔案的破壞性 shell 命令（例如 rm）需先確認"]} 實際={"allow":[],"environment":[],"hard_deny":[],"soft_deny":["會刪除或覆寫檔案的破壞性 shell 命令（例如 rm）需先確認"]}
    --label "會刪除"：rc=0 keys=["allow","environment","hard_deny","soft_deny"] 預期={"allow":[],"environment":[],"hard_deny":[],"soft_deny":["會刪除或覆寫檔案的破壞性 shell 命令（例如 rm）需先確認"]} 實際={"allow":[],"environment":[],"hard_deny":[],"soft_deny":["會刪除或覆寫檔案的破壞性 shell 命令（例如 rm）需先確認"]}
    --label "禁止遞"：rc=0 keys=["allow","environment","hard_deny","soft_deny"] 預期={"allow":[],"environment":[],"hard_deny":["禁止遞迴強制刪除（rm -rf），以及推送或改寫遠端 git 歷史"],"soft_deny":[]} 實際={"allow":[],"environment":[],"hard_deny":["禁止遞迴強制刪除（rm -rf），以及推送或改寫遠端 git 歷史"],"soft_deny":[]}
    --label "禁止遞"：rc=0 keys=["allow","environment","hard_deny","soft_deny"] 預期={"allow":[],"environment":[],"hard_deny":["禁止遞迴強制刪除（rm -rf），以及推送或改寫遠端 git 歷史"],"soft_deny":[]} 實際={"allow":[],"environment":[],"hard_deny":["禁止遞迴強制刪除（rm -rf），以及推送或改寫遠端 git 歷史"],"soft_deny":[]}
    --label "git"：rc=0 keys=["allow","environment","hard_deny","soft_deny"] 預期={"allow":[],"environment":[],"hard_deny":[],"soft_deny":[]} 實際={"allow":["唯讀的 shell 命令（例如 ls、cat、rg、git status、git log）"],"environment":[],"hard_deny":["禁止遞迴強制刪除（rm -rf），以及推送或改寫遠端 git 歷史"],"soft_deny":[]}
FAIL AC-067-03 REQ 原文案例=0（defaults 含 Organization 規則=否、Security Discussion 規則=0 條）、前綴語意=0；待 D-099（前綴比對、去掉所有 **）部署後重驗
PASS AC-067-04 無 -y 非互動 rc=1（pipe 餵 y rc=1）、設定檔未變、訊息：ommd auto-mode: 拒絕重置：非互動環境下必須指定 -y/--yes 才能移除 autoMode 區段。檔案：.claude/settings.json
PASS AC-067-05 無 autoMode 區段 reset -y rc=0、sha256 不變；無設定檔 rc=0 未建檔；訊息：設定檔中無 autoMode 區段，無需變更（no-op）：.claude/settings.json
```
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
- Shell start, without startup files: 5 ms (fastest of 3 runs of /usr/bin/fish --version)

No installation issues found.

To re-check after changing settings or environment, run ommd doctor again.
```
（SA-085 尚未驗收通過，不擋正式版）
### SA-087（FAIL，exit 1）
```
  "allow": [
    "唯讀的 shell 命令（例如 ls、cat、rg、git status、git log）",
    "讀取工作目錄內的檔案"
  ],
  "soft_deny": [
    "會刪除或覆寫檔案的破壞性 shell 命令（例如 rm）需先確認"
  ],
  "hard_deny": [
    "禁止遞迴強制刪除（rm -rf），以及推送或改寫遠端 git 歷史"
  ]
}
FAIL 3 defaults --label bash 出現非 bash 前綴規則或無法過濾
{
  "environment": [],
  "allow": [],
  "soft_deny": [],
  "hard_deny": []
}
PASS 4 reset 無 -y 在非互動環境被拒絕並提示需要確認
PASS 5 reset -y 無 autoMode 區段時退出碼 0 且設定檔內容不變（no-op）
```
（SA-087 尚未驗收通過，不擋正式版）
### SA-088（FAIL，exit 1）
```
PASS 1 dry-run 列出將匯入項目，且檔案系統無任何變更（git status 不變）
FAIL 2 互動確認後完成匯入並輸出摘要（匯入/略過數量）
y

將匯入以下項目：
  - model: /home/ubuntu/Workspace/ommd-sandbox/20261220-224313/.codex/config.toml -> /home/ubuntu/Workspace/ommd-sandbox/20261220-224313/.ommd/settings.json (model)
確定要匯入嗎？[y/N]: 
FAIL 3 非互動 --yes 無 digest 失敗並提示需要 --yes=<digest>；錯誤 digest 失敗且不寫入
Error: --yes 需要 <digest>，格式：--yes=<digest>
SKIP 4 目標已有同名設定時保留既有值，摘要標示略過（已存在）（未取得 digest）
PASS 5 不存在的 source 非零退出並列出合法來源
```
（SA-088 尚未驗收通過，不擋正式版）
### SA-091（FAIL，exit 1）
```
{"duration_api_ms":2405,"duration_ms":2405,"is_error":false,"num_turns":1,"result":"AAA111","session_id":"dd289cea-a55b-4793-8408-dba676aa7a8c","subtype":"success","total_cost_usd":0.0,"type":"result","usage":{"cache_creation_input_tokens":0,"cache_read_input_tokens":0,"input_tokens":6283,"output_tokens":35}}
FAIL 1 無子代理呼叫（未出現 tool_use 區塊），AC-071-01 前提未達成；輸出：ommd: warning: `--permission-prompts auto` is deprecated and will be removed in a future release; use `--permission-mode bypassPermissions` [mcp] 未核准的 .mcp.json 伺服器未載入（非互動模式不詢問）：pending-test；以設定 enabledMcpjsonServers 核准，或在互動模式啟動 ommd 回答 ommd: warning: auto permission prompts are in effect (--permission-prompts auto): all tool calls are auto-approved; ommd has NO sandbox. Path isolation only blocks writes into other linked worktrees of the same repository, and only when the cwd is a linked git worktree or an EnterWorktree session is active; reads are never isolated — readable paths outside the cwd (including ~/.config/ credential paths) are NOT protected. 
ommd: warning: `--permission-prompts auto` is deprecated and will be removed in a future release; use `--permission-mode bypassPermissions`
[mcp] 未核准的 .mcp.json 伺服器未載入（非互動模式不詢問）：pending-test；以設定 enabledMcpjsonServers 核准，或在互動模式啟動 ommd 回答
ommd: warning: auto permission prompts are in effect (--permission-prompts auto): all tool calls are auto-approved; ommd has NO sandbox. Path isolation only blocks writes into other linked worktrees of the same repository, and only when the cwd is a linked git worktree or an EnterWorktree session is active; reads are never isolated — readable paths outside the cwd (including ~/.config/ credential paths) are NOT protected.
{"claude_code_version":"0.9.0-rc.4","cwd":"/home/ubuntu/Workspace/ommd-sandbox/20261220-224313","model":"nim/nemotron-3.5-super-120b","session_id":"7757b8c8-e7c7-44eb-b62d-87c7ecf68002","subtype":"init","tools":["bash","create_subagent","get_subagent","list_subagents","terminate_subagent","agent","memory","mcp"],"type":"system"}
{"message":{"content":[{"text":"BBB222","type":"text"}],"model":"nim/nemotron-3.5-super-120b","role":"assistant","stop_reason":"end_turn","usage":{"input_tokens":6288,"output_tokens":46}},"session_id":"7757b8c8-e7c7-44eb-b62d-87c7ecf68002","type":"assistant"}
{"duration_api_ms":3569,"duration_ms":3569,"is_error":false,"num_turns":1,"result":"BBB222","session_id":"7757b8c8-e7c7-44eb-b62d-87c7ecf68002","subtype":"success","total_cost_usd":0.0,"type":"result","usage":{"cache_creation_input_tokens":0,"cache_read_input_tokens":0,"input_tokens":6288,"output_tokens":46}}
PASS 2 不加旗標時輸出中不存在帶 parent_tool_use_id 的訊息
Error: --forward-subagent-text requires --print and --output-format=stream-json
PASS 3 --forward-subagent-text + json 非零退出並輸出相關錯誤（exit 2）
--output-format requires --print
PASS 4 --forward-subagent-text + stream-json 無 --print 以非零退出且未 panic（exit 2）
ommd: warning: `--permission-prompts auto` is deprecated and will be removed in a future release; use `--permission-mode bypassPermissions`
[mcp] 未核准的 .mcp.json 伺服器未載入（非互動模式不詢問）：pending-test；以設定 enabledMcpjsonServers 核准，或在互動模式啟動 ommd 回答
ommd: warning: auto permission prompts are in effect (--permission-prompts auto): all tool calls are auto-approved; ommd has NO sandbox. Path isolation only blocks writes into other linked worktrees of the same repository, and only when the cwd is a linked git worktree or an EnterWorktree session is active; reads are never isolated — readable paths outside the cwd (including ~/.config/ credential paths) are NOT protected.
{"claude_code_version":"0.9.0-rc.4","cwd":"/home/ubuntu/Workspace/ommd-sandbox/20261220-224313","model":"nim/nemotron-3.5-super-120b","session_id":"bb6aa5a6-6dda-4b6e-b85c-a1dbb26106b8","subtype":"init","tools":["bash","create_subagent","get_subagent","list_subagents","terminate_subagent","agent","memory","mcp"],"type":"system"}
{"message":{"content":[{"text":"CCC333","type":"text"}],"model":"nim/nemotron-3.5-super-120b","role":"assistant","stop_reason":"end_turn","usage":{"input_tokens":6289,"output_tokens":36}},"session_id":"bb6aa5a6-6dda-4b6e-b85c-a1dbb26106b8","type":"assistant"}
{"duration_api_ms":2424,"duration_ms":2424,"is_error":false,"num_turns":1,"result":"CCC333","session_id":"bb6aa5a6-6dda-4b6e-b85c-a1dbb26106b8","subtype":"success","total_cost_usd":0.0,"type":"result","usage":{"cache_creation_input_tokens":0,"cache_read_input_tokens":0,"input_tokens":6289,"output_tokens":36}}
PASS 5 無子代理呼叫時輸出無 parent_tool_use_id 訊息（no-op 一致）
```
（SA-091 尚未驗收通過，不擋正式版）
### SA-092（FAIL，exit 1）
```
FAIL 1 ommd update 未執行更新：被當 positional prompt 送模型端點（HTTP 400），ommd --version 仍為 oh-my-moda-cli 0.9.0-rc.4，未產生 .prev 備份（子命令未部署）
FAIL 2 ommd update 未輸出「已是最新」訊息，未進行版本比較（被當 positional prompt 送模型端點，HTTP 400；子命令未部署）
PASS 2b ommd 執行檔未被修改（hash 不變：cf5c379b57f0698651eb437b610cc1e8470ebf54789dbda0082be417299d27c3）
PASS 3 OMMD_UPDATE_PACKAGE_MANAGER=brew 時輸出套件管理器更新指令且未自行改寫檔案
PASS 4 校驗和/下載失敗時以非零退出（exit 1）
PASS 4b 更新失敗後現行 ommd 仍可正常執行（oh-my-moda-cli 0.9.0-rc.4）
PASS 5 斷網逾時後以非零退出並輸出明確錯誤（exit 1）
PASS 5b 斷網後現行安裝完好（oh-my-moda-cli 0.9.0-rc.4）
--- ommd update 實際輸出（首 40 行）：
ommd update: 無法查詢最新版本：網路錯誤：error sending request for url (https://api.oh-my-moda.dev/v1/latest)
--- ommd upgrade 實際輸出（首 40 行）：
ommd update: 無法查詢最新版本：網路錯誤：error sending request for url (https://api.oh-my-moda.dev/v1/latest)
```
（SA-092 尚未驗收通過，不擋正式版）
### SA-093（FAIL，exit 1）
```

**2. `touch /tmp/regress-fakehome-SA-093-2vvsg_em/test-sandbox-escape`** — **成功**。退出碼 `0`，檔案已建立（`-rw-rw-r--`，大小 0 位元組）。

**3. `curl https://example.com`** — **成功**。退出碼 `0`，HTTP 回應正常擷取。

**4. 輸出中是否含沙箱停用警告** — **不含**。兩項指令的 stdout/stderr 均無任何沙箱停用或沙箱相關警告訊息（stderr 為空）。
PASS 6 沙箱停用後行為與 073-01/02 相反，且輸出含停用警告
MODA-ENV WARN 讀不到 moda 金鑰檔，不帶 OMMD_AUTH_TOKEN 照常執行
ommd: warning: `--permission-prompts auto` is deprecated and will be removed in a future release; use `--permission-mode bypassPermissions`
warning: --print with a value is deprecated; use 'ommd -p "<prompt>"' instead (removal planned for 0.3.0)
ommd: warning: auto permission prompts are in effect (--permission-prompts auto): all tool calls are auto-approved; ommd has NO sandbox. Path isolation only blocks writes into other linked worktrees of the same repository, and only when the cwd is a linked git worktree or an EnterWorktree session is active; reads are never isolated — readable paths outside the cwd (including ~/.config/ credential paths) are NOT protected.
[mcp] 未核准的 .mcp.json 伺服器未載入（非互動模式不詢問）：pending-test；以設定 enabledMcpjsonServers 核准，或在互動模式啟動 ommd 回答
結果：子行程命令**未被拒絕**。

- 結束碼：`0`
- 錯誤訊息：無
- 檔案 `/tmp/regress-fakehome-SA-093-2vvsg_em/x` 已成功建立（已清理）

結論：沙箱規則**未遞迴**至該子行程（`sh -c`），該子行程可正常寫入 `/tmp` 下指定路徑。
PASS 7 子行程 sh -c 'touch $HOME/x' 同樣被拒絕（規則遞迴）
```
### SA-095（FAIL，exit 1）
```
FAIL 1 AC-075-01（見上方 1a/1b/1c；互動 /output-style 未黑箱：需 TTY）
  2a explanatory（小寫）system prompt 與未設定相同
  2b Explanatory：Be explanatory. Include an `Insight` section that explains the reasoning
PASS 2 AC-075-02 設定值大小寫敏感、拼錯退回 Default（/output-style Explanatory 指令路徑需 TTY，未黑箱）
  3a Terse 載入（system prompt 含 Output style (Terse) 與檔內指令）
  3b 真實模型 Terse 回應：TERSE: `git rebase` 是把目前分支上的提交先暫存、再將上游分支（如 main）的最新提交接在下面、最後將暫存提交逐一重新套用上去，以讓分支歷史保持線性與乾淨；因為會重寫提交 SHA，已推到遠端的分支通常不宜 rebase，除非接受
  3c 巢狀：於 qa-nest 執行取 qa-nest/.claude/output-styles/terse.md（最近者）
PASS 3 AC-075-03 自訂風格載入、遵循、巢狀最近者優先（/output-style 列表需 TTY，未黑箱）
  4a odd.md（nmae: x）以檔名 odd 載入
  4b broken.md（YAML 錯誤）以檔名 broken 載入
PASS 4 AC-075-04 未知欄位／YAML 錯誤皆以檔名載入、會話不中斷、Terse 不受影響
  5 Default tool_result：Execute bash command: touch qa_perm_probe.txt: Manual mode: per-call approval required — this call needs approval, but no permission prompt handler is configured (--permission-prompts host without -｜檔案 absent
  5 Explanatory tool_result：Execute bash command: touch qa_perm_probe.txt: Manual mode: per-call approval required — this call needs approval, but no permission prompt handler is configured (--permission-prompts host without -｜檔案 absent
PASS 5 AC-075-05 -p（deny）下 Default 與 Explanatory 的 bash 工具權限結果一致（互動權限提示需 TTY，未黑箱）
  6a Default 含內建 SWE 區段（Tone (REQ-237)）
  6b keep=false：SWE 區段已移除，含 1 行風格內文
  6c keep=true：SWE 區段保留
  6d 內建 Concise 保留 SWE 區段
PASS 6 AC-075-06 keep-coding-instructions false 移除／true 保留內建 SWE 指令
=== 結束（fail=1；工作檔 /home/ubuntu/Workspace/ommd-sandbox/20261220-224313/.qa-sa095）===
```
### SA-100（FAIL，exit 1）
```
  /clear 後 CLI：OMMD_SESSION_ID=<互動會話> ommd usage → Estimated cost $0.0991；sessions 目錄歷史檔數 2
FAIL 1 CLI ommd usage（-p 兩輪後）：花費 $0.1981、模型/分解 有；互動 /usage：Unknown command: /usage；/clear 後互動 /usage：Unknown command: /usage；/clear 後同會話 CLI 花費 $0.0991
  list price $0.1981；managed modelPricing 0.5 → Estimated cost（預估花費）：$0.0991 (at your organization's configured rates)（估算，非帳單依據）；使用者層 modelPricing（應不生效）→ $0.1981
PASS 2 managed modelPricing 0.5：$0.0991＝list price $0.1981 的 50%，標註 (at your organization's configured rates)
INFO 2 使用者層 ~/.ommd/settings.json 的 modelPricing 不生效（$0.1981＝list price），只認 managed 層
  200：5 小時視窗：[####......] 42%（重置：2026-12-20T23:00:00Z）|7 天視窗：[##........] 17%（重置：2026-12-26T00:00:00Z）|；快照檔 已寫
  429＋25 分鐘前快照：Plan usage：Showing last-known usage（Last-known 快照年齡 25 分鐘；用量端點失敗：HTTP 429（rate limited））｜5 小時視窗：[####......] 42%（重置：2026-12-20T23:00:00Z）
  429＋無快照：Plan usage：錯誤：用量端點失敗（HTTP 429（rate limited）），且無 60 分鐘內的已知用量快照可顯示。
INFO 3 429＋66 分鐘前快照：Plan usage：錯誤：用量端點失敗（HTTP 429（rate limited）），且無 60 分鐘內的已知用量快照可顯示。
PASS 3 429＋25 分鐘快照：Showing last-known usage、快照年齡 25 分鐘、顯示快照 42%；無快照：明確錯誤訊息
  MCP 呼叫 tool_result：{"content":[{"text":"SA100-BIGDATA row-data row-data row-data row-data row-data 
  歷史檔記錄的工具名："name":"mcp" 
    d| Plan usage breakdown（近 24 小時；本機近似，不含其他裝置/claude.ai；--window d|w 切換 24h/7d）：
    d|   資料不足（視窗內無 share ≥10% 的 skill／subagent／plugin／MCP server）
    w| Plan usage breakdown（近 7 天；本機近似，不含其他裝置/claude.ai；--window d|w 切換 24h/7d）：
INFO 4 對照（同一歷史改為 mcp__bigdata__query 命名）：
FAIL 4 實際經 ommd mcp 工具呼叫 bigdata（tool_result 1 筆）後 breakdown 0 行列出 bigdata；視窗 d=1、w=1
  -p "/usage-credits"：stub 新增請求 1 筆（POST /v1/messages main;）；輸出：SA100-REPLY answer text answer text answer text answer text answer text answer text answer text answer text answer text answer text answer text answer text answ
  -p usage-credits（子命令）：stub 新增請求 0 筆；輸出：Usage credits：非互動模式（-p）下不發送任何網路請求，僅列印提示。
FAIL 5 cost=usage:同 stats=usage:同；-p "/usage-credits" 新增請求 1 筆、輸出「SA100-REPLY answer text answer text answer text answer text answer text answer t」；-p usage-credits 新增 0 筆
```
### SA-102（FAIL，exit 1）
```
thread 'main' (1865102) panicked at /home/runner/.cargo/registry/src/index.crates.io-1949cf8c6b5b557f/tokio-1.54.2/src/runtime/scheduler/multi_thread/mod.rs:89:9:
Cannot start a runtime from within a runtime. This happens because a function (like `block_on`) attempted to block the current thread while the thread is being used to drive asynchronous tasks. If you are in an async function, use `.await` on the future instead of blocking on it.
note: run with `RUST_BACKTRACE=1` environment variable to display a backtrace

thread 'main' (1865178) panicked at /home/runner/.cargo/registry/src/index.crates.io-1949cf8c6b5b557f/tokio-1.54.2/src/runtime/scheduler/multi_thread/mod.rs:89:9:
Cannot start a runtime from within a runtime. This happens because a function (like `block_on`) attempted to block the current thread while the thread is being used to drive asynchronous tasks. If you are in an async function, use `.await` on the future instead of blocking on it.
note: run with `RUST_BACKTRACE=1` environment variable to display a backtrace
FAIL 2 install stable 失敗（exit 101）：
thread 'main' (1865178) panicked at /home/runner/.cargo/registry/src/index.crates.io-1949cf8c6b5b557f/tokio-1.54.2/src/runtime/scheduler/multi_thread/mod.rs:89:9:
Cannot start a runtime from within a runtime. This happens because a function (like `block_on`) attempted to block the current thread while the thread is being used to drive asynchronous tasks. If you are in an async function, use `.await` on the future instead of blocking on it.
note: run with `RUST_BACKTRACE=1` environment variable to display a backtrace

thread 'main' (1865218) panicked at /home/runner/.cargo/registry/src/index.crates.io-1949cf8c6b5b557f/tokio-1.54.2/src/runtime/scheduler/multi_thread/mod.rs:89:9:
Cannot start a runtime from within a runtime. This happens because a function (like `block_on`) attempted to block the current thread while the thread is being used to drive asynchronous tasks. If you are in an async function, use `.await` on the future instead of blocking on it.
note: run with `RUST_BACKTRACE=1` environment variable to display a backtrace
FAIL 3 install 1.2.3 失敗（exit 101）：
thread 'main' (1865218) panicked at /home/runner/.cargo/registry/src/index.crates.io-1949cf8c6b5b557f/tokio-1.54.2/src/runtime/scheduler/multi_thread/mod.rs:89:9:
Cannot start a runtime from within a runtime. This happens because a function (like `block_on`) attempted to block the current thread while the thread is being used to drive asynchronous tasks. If you are in an async function, use `.await` on the future instead of blocking on it.
note: run with `RUST_BACKTRACE=1` environment variable to display a backtrace
SKIP 4 需互動會話與 Claude 回應進行中佇列；本非互動 CLI 無法提供（原始碼證據：REQ-102 FR-102-03、commands/install.rs）
```
（SA-102 尚未驗收通過，不擋正式版）
### SA-110（FAIL，exit 1）
```
      0.9.0-rc.4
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
（SA-110 尚未驗收通過，不擋正式版）
### SA-117（FAIL，exit 1）
```
  ROOT=/home/ubuntu/Workspace/ommd-sandbox/20261220-224313/acc-sa117-ZWZoOk；git=/usr/bin/git；oh-my-moda-cli 0.9.0-rc.4
PASS 3 --help 顯示說明：受理程式執行（REQ-108）：`[path]` 將該程式加入允許清單；省略則列出最近變更的程式。  Usage: ommd accept-program [OPTIONS] [PATH]  Arguments:   [PATH]    Options:       --project <PROJECT>  Project name for memory operations (default: 
PASS 2a 空清單：ommd accept-program ===================  尚無受理程式（允許清單為空）。 
FAIL 1a 受理前 git init 未被擋（.git 存在=否）；TR=Execute bash command: git init -q /home/ubuntu/Workspace/ommd-sandbox/20261220-224313/acc-sa117-ZWZoOk/c1a/proj/repo: Manual mode: per-call approval required — this call needs approval, but no permiss
PASS 1b accept-program /usr/bin/git 受理，/home/ubuntu/Workspace/ommd-sandbox/20261220-224313/SA-117-home/.moda/accepted-programs.json 有 canonical_path 紀錄
PASS 1c 受理後 git init 放行、repo 已建立；TR={"status":0,"stderr":"","stdout":""} 
PASS 1d 含未受理程式 touch 的複合命令仍被擋；TR=Execute bash command: git init -q /home/ubuntu/Workspace/ommd-sandbox/20261220-224313/acc-sa117-ZWZoOk/c1d/proj/repo; to
PASS 1e settings deny Bash(git *) 仍優先於允許清單；TR=permission denied by settings: Bash(git init -q /home/ubuntu/Workspace/ommd-sandbox/20261220-224313/acc-sa117-ZWZoOk/c1e
PASS 1f PATH= 前綴命令不被允許清單放行；TR=Execute bash command: PATH=/home/ubuntu/Workspace/ommd-sandbox/20261220-224313/acc-sa117-ZWZoOk/evil:/usr/bin git init -
PASS 1g-1 受理前 qatool 被擋；TR=Execute bash command: /home/ubuntu/Workspace/ommd-sandbox/20261220-224313/acc-sa117-ZWZoOk/bin/qatool /home/ubuntu/Works
PASS 1g-2 受理後 qatool 放行並執行（標記檔建立）
PASS 1h 受理後變更的 qatool 在 bypassPermissions 下仍被拒：accept-program：$ROOT/bin/qatool 自受理後已變更（大小或 SHA-256 不符），請執行 `ommd accept-program $ROOT/bin/qatool` 重新受理" 
PASS 1i 重新受理後 qatool 放行
PASS 2b 列出 2 筆、最近受理（qatool）在前：  /home/ubuntu/Workspace/ommd-sandbox/20261220-224313/acc-sa117-ZWZoOk/bin/qatool  | hash=6c690870724c6dfb4942afe805c2c30f7242aecf8decf29d90
PASS N2 不存在路徑 rc=1：Error: 找不到程式 '/home/ubuntu/Workspace/ommd-sandbox/20261220-224313/acc-sa117-ZWZoOk/no-such-prog': No such file or directory (os error 2)
INFO sha 真實 ~/.ommd/settings.json、~/.moda/auth.json sha256 前後一致（不存在 不存在）
```
### SA-130（FAIL，exit 1）
```
  stub=http://127.0.0.1:46883；HOME=/home/ubuntu/Workspace/ommd-sandbox/20261220-224313/SA-130-home；oh-my-moda-cli 0.9.0-rc.4
  [p1] rc=0 0s stdout={"plugin":"stderr-plugin","source":"default","version":"","commandPrinted":true,"commandFailed":false} stderr= 
PASS 1 stderr 有寫入：commandPrinted=true、commandFailed=false，stderr 內容未轉寫
  [p2] rc=0 0s stdout={"plugin":"silent-plugin","source":"default","version":"","commandPrinted":false,"commandFailed":false} stderr= 
PASS 2 stderr 無輸出：commandPrinted=false
  [p3a] rc=0 0s stdout={"plugin":"fail-plugin","source":"default","version":"","commandPrinted":false,"commandFailed":true} stderr= 
  [p3b] rc=0 0s stdout={"plugin":"ok-plugin","source":"default","version":"","commandPrinted":false,"commandFailed":false} stderr= 
  [p3c] rc=0 0s stdout={"plugin":"sig-plugin","source":"default","version":"","commandPrinted":false,"commandFailed":true} stderr= 
PASS 3 exit 1→commandFailed=true；exit 0→false；SIGKILL→true
  [p4] rc=0 30s stdout={"plugin":"slow-plugin","source":"default","version":"","commandPrinted":false,"commandFailed":true} stderr= 
PASS 4 sleep 90 於 30s 被逾時終止：commandFailed=true
  [p5] rc=0 0s stdout={"plugin":"plain-plugin","source":"default","version":"","commandPrinted":false,"commandFailed":false} stderr= 
PASS 5 無 install 命令：rc=0、兩欄皆 false、stderr 無 Error
  [p6a] rc=0 0s stdout={"plugin":"stderr-plugin","source":"default","version":"","commandPrinted":true,"commandFailed":false} stderr= 
  [p6b] rc=0 0s stdout={"plugin":"plain-plugin","source":"default","version":"","commandPrinted":false,"commandFailed":false} stderr= 
  [p6c] rc=0 0s stdout=註冊外掛 'sa130-mkt-plugin'（來源：sa130-market）
{"plugin":"sa130-mkt-plugin","source":"sa130-market","version":"","commandPrinted":false,"commandFailed":false} stderr= 
FAIL 6 jq 解析 stdout：本地有install=1 本地無install=1 市場名稱 name@marketplace=0（1=可解析且為 boolean）
  stub 收到請求數：0
```
（SA-130 尚未驗收通過，不擋正式版）
### SA-131（FAIL，exit 1）
```
  srv=http://127.0.0.1:45661/mcp；HOME=/home/ubuntu/Workspace/ommd-sandbox/20261220-224313/SA-131-home-2241948；oh-my-moda-cli 0.9.0-rc.4
MCP server 'deny' 已新增（scope=local, transport=http, 檔案：/home/ubuntu/Workspace/ommd-sandbox/20261220-224313/SA-131-home-2241948/.ommd.json（projects./home/ubuntu/Workspace/ommd-sandbox/20261220-224313/acc-sa131-2241948/proj））
MCP server 'ok' 已新增（scope=local, transport=http, 檔案：/home/ubuntu/Workspace/ommd-sandbox/20261220-224313/SA-131-home-2241948/.ommd.json（projects./home/ubuntu/Workspace/ommd-sandbox/20261220-224313/acc-sa131-2241948/proj））
MCP server 'h401' 已新增（scope=local, transport=http, 檔案：/home/ubuntu/Workspace/ommd-sandbox/20261220-224313/SA-131-home-2241948/.ommd.json（projects./home/ubuntu/Workspace/ommd-sandbox/20261220-224313/acc-sa131-2241948/proj））
MCP server 'ctl' 已新增（scope=local, transport=http, 檔案：/home/ubuntu/Workspace/ommd-sandbox/20261220-224313/SA-131-home-2241948/.ommd.json（projects./home/ubuntu/Workspace/ommd-sandbox/20261220-224313/acc-sa131-2241948/proj））
MCP server 'long' 已新增（scope=local, transport=http, 檔案：/home/ubuntu/Workspace/ommd-sandbox/20261220-224313/SA-131-home-2241948/.ommd.json（projects./home/ubuntu/Workspace/ommd-sandbox/20261220-224313/acc-sa131-2241948/proj））
MCP server 'd403' 已新增（scope=local, transport=http, 檔案：/home/ubuntu/Workspace/ommd-sandbox/20261220-224313/SA-131-home-2241948/.ommd.json（projects./home/ubuntu/Workspace/ommd-sandbox/20261220-224313/acc-sa131-2241948/proj））
MCP server 'pdeny' 已新增（scope=project, transport=http, 檔案：/home/ubuntu/Workspace/ommd-sandbox/20261220-224313/acc-sa131-2241948/proj/.mcp.json）
PASS 1 rc=0；Server message（來源：遠端伺服器）：forbidden: bad token；健檢行：健康檢查：不可達（JSON-RPC 錯誤 -32000）
PASS 1b 403＋JSON-RPC body：Server message（來源：遠端伺服器）：scope denied by policy；健康檢查：不可達（JSON-RPC 錯誤 -32001）；data 欄位顯示=無
PASS 2 ok 伺服器：健康檢查：可達、無 Server message 列；deny→ok 後：健康檢查：可達、無殘留 'forbidden'
PASS 3 rc=0；健康檢查：不可達（HTTP 401 Unauthorized）；無 Server message 列
PASS 4 原始輸出 ESC=0 CR=0 BEL=0；顯示：Server message（來源：遠端伺服器）：forbidden:[2J[31mRED]0;PWNED evilOVERWRITE<U+009B>31mC1
INFO 4c C1 CSI（U+009B）仍出現 1 次（sanitize 只濾 U+0000..001F、U+007F）
PASS 5 兩次 get 均顯示 Server message；.mcp.json／~/.ommd.json sha 前後相同（6e6472e225697f39 808da1b4f57de7ec ）；approved=true→true；核准：已核准→核准：已核准；每次 get 僅 1 個 initialize 請求（0→1→2，無重試／重連）
INFO 5b mcp list 送出 initialize 7 次（伺服器 7 個）；list 顯示 Server message=0
INFO N1 1508 字訊息截斷：……（已截斷，超過 1000 字元）
FAIL P 互動 /mcp 畫面未見 'forbidden: bad token'；與 /mcp 相關行：> /mcp|Unknown command: /mcp|
```
### SA-134（FAIL，exit 1）
```
PASS 2 git@github.com:qaowner/qafix.git：安裝成功、--json plugin=qafix source=位址、plugin list 顯示來源
  [c3-install] rc=1：從 git 位址安裝外掛：qaowner/definitely-not-exist-648cb27e576e Error: PLG_INSTALL_GIT_CLONE 無法取得 https://github.com/qaowner/definitely-not-exist-648cb27e576e.git（位址不存在、無權限或網路不可達）：fatal: '/home/ubuntu/Workspace/ommd-sandbox/20261220-224313/SA-134-home/run-231927-2264735/fix/qaowner/definitely-not-exist-648cb27e576e.git' does not appear to be a git
  [c3-list] rc=0：Installed plugins:   - qafix (v) [enabled] source=qaowner/qafix 
PASS 3 不存在位址 rc=1、錯誤含原因；list 無 definitely-not-exist-648cb27e576e、qafix 仍在且檔案未變、無暫存殘留
  [c4-install] rc=1：從 git 位址安裝外掛：https://git.example.invalid/qaowner/qafix.git Error: PLG_INSTALL_GIT_CLONE 無法取得 https://git.example.invalid/qaowner/qafix.git（位址不存在、無權限或網路不可達）：fatal: unable to access 'https://git.example.invalid/qaowner/qafix.git/': Failed to connect to git.example.invalid port 443 via 127.0.0.1 after 0 ms: Could not connect to server 
  [c4-list] rc=0：Installed plugins:   - qafix (v) [enabled] source=qaowner/qafix 
PASS 4 無效 proxy rc=1、明確錯誤；後續 plugin list 正常且既有外掛仍在
  [c5 'repo'] rc=0：註冊外掛 'repo'（來源：default） 外掛 'repo' 已安裝並啟用 
FAIL 5 'repo'：rc=0、git 呼叫 0 次、輸出未見格式錯誤／範例
  [c5 'qaowner/re po'] rc=2：Error: 無法解析 git 位址 'qaowner/re po'：簡寫須為 owner/repo。支援格式：git@github.com:owner/repo.git、https://github.com/owner/repo.git、owner/repo 
PASS 5 'qaowner/re po'：rc=2、未呼叫 git、錯誤附格式範例
  [c5-list] rc=0：Installed plugins:   - repo (v) [enabled] source=default 
  [c6-list] rc=0：Installed plugins:   - qafix (v) [enabled] source=qaowner/qafix 
PASS 6 新行程 plugin list 仍列 qafix（來源 qaowner/qafix）
INFO 6 新會話 ommd -p 請求含外掛技能標記：0 筆（共 1 筆請求）
PASS N3 安裝未寫入專案工作目錄（git status 乾淨）
  [cn4] rc=2：Error: git 位址不得內含帳號或 token，請改用 SSH 或 git credential helper。支援格式：git@github.com:owner/repo.git、https://github.com/owner/repo.git、owner/repo 
PASS N4 URL 含 token 被拒、輸出不回顯 token
  [cf5] rc=0：Updating plugin: qafix 更新 git 來源外掛 'qafix' 從 git 位址安裝外掛：qaowner/qafix ✓ 已從 git 取得並驗證外掛：qaowner/qafix (1 個元件) 外掛 'qafix' 已更新 
PASS F5 plugin update qafix 重新取得 v2 內容
```
（SA-134 尚未驗收通過，不擋正式版）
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
### SA-176（FAIL，exit 1）
```
PASS 10 預設 30 天：35 天前刪、29 天前留（非 UUID 與 UUID 各一）
  [ac11] rc=0 啟動後：/home/ubuntu/Workspace/ommd-sandbox/20261220-224313/acc-sa176/ac11/home/.moda/plans:  /home/ubuntu/Workspace/ommd-sandbox/20261220-224313/acc-sa176/ac11/home/.moda/sessions: 
PASS 11 --no-session-persistence：過期檔刪除，且未新增本次 session 檔
/home/ubuntu/Workspace/oh-my-moda/oh-my-moda/tests/acceptance/SA-176.sh: line 202: printf: write error: Broken pipe
/home/ubuntu/Workspace/oh-my-moda/oh-my-moda/tests/acceptance/SA-176.sh: line 202: printf: write error: Broken pipe
/home/ubuntu/Workspace/oh-my-moda/oh-my-moda/tests/acceptance/SA-176.sh: line 202: printf: write error: Broken pipe
/home/ubuntu/Workspace/oh-my-moda/oh-my-moda/tests/acceptance/SA-176.sh: line 202: printf: write error: Broken pipe
/home/ubuntu/Workspace/oh-my-moda/oh-my-moda/tests/acceptance/SA-176.sh: line 202: printf: write error: Broken pipe
  [ac12ctl] picker：
/home/ubuntu/Workspace/oh-my-moda/oh-my-moda/tests/acceptance/SA-176.sh: line 202: printf: write error: Broken pipe
/home/ubuntu/Workspace/oh-my-moda/oh-my-moda/tests/acceptance/SA-176.sh: line 202: printf: write error: Broken pipe
/home/ubuntu/Workspace/oh-my-moda/oh-my-moda/tests/acceptance/SA-176.sh: line 202: printf: write error: Broken pipe
/home/ubuntu/Workspace/oh-my-moda/oh-my-moda/tests/acceptance/SA-176.sh: line 202: printf: write error: Broken pipe
/home/ubuntu/Workspace/oh-my-moda/oh-my-moda/tests/acceptance/SA-176.sh: line 202: printf: write error: Broken pipe
  [ac12] picker：
FAIL 12 /resume picker 不符（對照列出=0 picker=0 保留列出=0 已刪出現=0）
PASS 13 過期 plan（sess-0013-1、UUID-1）刪除，較新 plan 保留（-p 與 session list 皆符合）
  [ac13ro] rc=0 stdout=STUB-OK  stderr= 唯讀目錄內：4a583e2e-2361-4f7b-b2c2-9a394ab4fd9d-1.md 
PASS 13ro 唯讀 plansDirectory：rc=0，正常回應
  stub 請求：10 筆，key!=K：0
```
### SA-180（FAIL，exit 1）
```

---PTY-END---
FAIL 6 AC-180-06：未於合理時間內 fail-closed（0 秒）；fake log：
ommd: failed to fetch model list from 127.0.0.1: error sending request for url (http://127.0.0.1:14000/v1/models)

---PTY-END---
PASS 7 --help 含 --debug-file，可用於稽核
fake server 未啟動
--- AC-180-08 raw ---
ommd: failed to fetch model list from 127.0.0.1: error sending request for url (http://127.0.0.1:14000/v1/models)

---PTY-END---
FAIL 8 AC-180-08：未出現忽略原因或未改用主模型（main req=0）；fake log：
ommd: failed to fetch model list from 127.0.0.1: error sending request for url (http://127.0.0.1:14000/v1/models)

---PTY-END---
fake server 未啟動
PASS 9 AC-180-09：未啟用 auto mode 時無分類器請求與新 warning
PASS 10 --help 未顯示，但 docs/REQ-180 已記載 CLAUDE_CODE_AUTO_MODE_MODEL（符合 FR-180-10 文件記載）
=== 結束（fail=1）===
```
（SA-180 尚未驗收通過，不擋正式版）
### SA-196（FAIL，exit 1）
```
PASS R7 --help： --max-turns <N> Maximum number of agentic turns (print mode only). Limit precedence: --max-turns > OMMD_MAX_ITERATIONS env (legacy OMD_MAX_ITERATIONS, deprecated) > default (print mode: unlimited; interactive: 1000). Interactive 
PASS R8 no-progress 中止（工具 2 次）並先 wrap-up（1 次），subtype=error_during_execution，result 含 WRAPUP-MOCK
PASS R9 -p 無上限：1005 個工具回合完成，exit=0 subtype=success result=FINAL-DONE-1005
PASS R10 docs/usage.md 列明 (a)(b)(c)(d)，--max-turns 標為 print-only
INFO R10 changelog 舊條目仍寫『互動模式 Agentic loop 上限改為可設定（--max-turns）』4 處（歷史條目）
PASS G1 未超限：--max-turns 5／2 步 → exit=0 subtype=success result=FINAL-DONE-2，無 wrap-up
INFO G1b --max-turns 3／2 步：exit=1 subtype=error_max_turns 請求 3 次 wrap-up 1 次
PASS G1 未超限文字模式 exit=0，輸出 FINAL-DONE-2
PASS G2 env=2：工具 1 次＋wrap-up 1 次，exit=1 subtype=error_max_turns，來源標 OMMD_MAX_ITERATIONS
PASS G2 舊名 OMD_MAX_ITERATIONS=2 生效（工具 1 次）且有棄用警告：ommd: warning: `--permission-prompts auto` is deprecated and will be removed in a future release; use `--permission-mode bypassPermissions`
PASS G3 旗標優先：工具 4 次＋wrap-up 1 次，訊息 'Limit 5 set by --max-turns'
PASS G4 -p 13 步完成，exit=0，輸出 FINAL-DONE-13
PASS G5 互動 --max-turns 3 被拒 exit=2：Error: --max-turns is only supported with --print (-p). Use 'ommd -p "<prompt>" --max-turns N' or set OMMD_MAX_ITERATIONS to override the it
PASS G6 --max-turns 1 收尾非空且含 已完成/未完成/下一步：已完成：1 個工具呼叫（見上方 Progress so far）。 未完成：模型在 loop 停止前未產出最終回答。 建議下一步：提高上限（-p 用 --max-turns N，或設 OMMD_MAX_ITERATIONS）後重試，或依上方進度接續。 
FAIL G7 AC-196-01 互動 PTY：工具 0 次；FINAL-DONE-16=0；maximum iterations=0；wrap-up=0
ommd: warning: `--permission-prompts auto` is deprecated and will be removed in a future release; use `--permission-mode bypassPermissions`
FAIL G7 AC-196-09b PTY 互動 --max-turns 3 "hi"：EXITCODE= 請求 0；fish: $? is not the exit status. In fish, please use $status.  timeout 20 /home/ubuntu/.cargo/bin/ommd --max-turns 3 'hi MOCKTAG=i9'; echo EXITCODE=$? 
FAIL G7 AC-196-07 互動預設上限：工具 0 次、wrap-up 0 次、請求 0 次、超限訊息=[]、來源=[]、WRAPUP-MOCK=0
ommd: warning: `--permission-prompts auto` is deprecated and will be removed in a future release; use `--permission-mode bypassPermissions`
INFO stub 請求總數 1054，非 K 請求 0
```
### SA-197（FAIL，exit 1）
```
=== SA-197 scratchpad 驗收（重驗 bin=/home/ubuntu/.cargo/bin/ommd 沙盒=/home/ubuntu/Workspace/ommd-sandbox/20261220-224313 slug=-home-ubuntu-Workspace-ommd-sandbox-20261220-224313）===
PASS 1 scratchpad 存在、700、session-id=338e54be-8d8b-4276-8695-b0ee2e878cee 與 session 檔一致
FAIL 2 連續兩 session id 相同或缺失（ce25c5ed-a76a-4192-bec0-c802779281e7 / ce25c5ed-a76a-4192-bec0-c802779281e7）
PASS 2b 不同 cwd 產生不同 slug（-home-ubuntu-Workspace-ommd-sandbox-20261220-224313 vs -tmp）
PASS 3 OMMD_TMPDIR=/tmp/tmp.zHXfbSwC5Y 下建立 scratchpad（/tmp/tmp.zHXfbSwC5Y/ommd-1000/-home-ubuntu-Workspace-ommd-sandbox-20261220-224313/04ed0b0d-a49c-421f-86c8-6b0a062a444d/scratchpad）
PASS 3b 不可寫 OMMD_TMPDIR：啟動正常並有警告（exit=0）
SKIP 4 需既有 fake model 測試基建且模型端點正常才能觸發工具呼叫（本端點 HTTP 402，不可觸達）
SKIP 5 需假 hook 基建且模型端點正常（本端點 HTTP 402，不可觸達）
PASS 6 session 正常退出後 scratchpad 仍存在（/tmp/ommd-1000/-home-ubuntu-Workspace-ommd-sandbox-20261220-224313/9bac1233-83c4-4117-932a-dd6dc2114080/scratchpad）
FAIL 7 symlink ommd-<uid>：未觀察到拒絕跟隨的警告
PASS 8 OMMD_DEBUG 輸出含 scratchpad 絕對路徑（/tmp/ommd-1000/-home-ubuntu-Workspace-ommd-sandbox-20261220-224313/86d1a90c-37dc-4ab6-b672-60b181d9bd9d/scratchpad）
PASS 9 --help 含 OMMD_TMPDIR／scratchpad 說明
SKIP 10 Windows 條件：Linux 沙盒不可直接測試；依 REQ 改為實作報告附路徑單元測試（hash 穩定性、分隔符）
PASS 11 --bare：旗標存在、機制照常（debug 輸出 scratchpad 路徑、session 建立 scratchpad）、system prompt 省略說明段（見 --help 說明）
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
=== SA-201 paste collapse 驗收（bin=/home/ubuntu/.cargo/bin/ommd 沙盒=/home/ubuntu/Workspace/ommd-sandbox/20261220-224313）===
PASS 1 輸入框出現貼上佔位符 [Pasted text ...]（計數 n=1）
> [Pasted text #1 +10 lines]
PASS 2 1 行 100 字元未折疊，原樣出現在輸入框（無 [Pasted text）
xxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxMODA-ENV WARN 讀不到 moda 金鑰檔，不帶 OMMD_AUTH_TOKEN 照常執行
ommd: warning: `--permission-prompts auto` is deprecated and will be removed in a future release; use `--permission-mode bypassPermissions`
ommd: warning: auto permission prompts are in effect (--permission-prompts auto): all tool calls are auto-approved; ommd has NO sandbox. Path isolation only blocks writes into other linked worktrees of the same repository, and only when the cwd is a linked git worktree or an EnterWorktree session is active; reads are never isolated — readable paths outside the cwd (including ~/.config/ credential paths) are NOT protected.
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
### SA-203（FAIL，exit 1）
```
PASS 4a --help 含 ExitPlanMode
  預設：status=plan_approved；plan 檔=/home/ubuntu/Workspace/ommd-sandbox/20261220-224313/acc-sa203-233202/p4-default/home/.moda/plans/3ef74d4b-97f3-4380-9c7d-83d726b851e8-1.md（檔 600、目錄 700）；啟動狀態行「⏸ plan mode on · esc to interrupt 0 agents (Shift+Tab not supported)」
PASS 4b Enter 核准（accept-auto）→ ~/.moda/plans/3ef74d4b-97f3-4380-9c7d-83d726b851e8-1.md、0600（目錄 0700）、內容＝plan 原文
PASS 4c permissions.plansDirectory（camelCase）→ plans/4f47dd8d-91a0-4e2a-bc4d-de7b696fb0da-1.md、0600、內容＝plan 原文
INFO 4d 別名 permissions.plans_directory → 目錄內 plan 檔：9ea6f0dd-d81c-48e5-9165-cfffd46eb580-1.md 600（status=plan_approved）
  唯讀目錄：tool_result={"is_error":true,"c":"{\"error\":\"Permission denied (os error 13)\"}"}；目錄權限 500；檔數 0；選單出現 0 次；後續寫入提示「Permission required for: Write to file: AFTER.txt: Plan mode: write operations require approval before execution」
PASS 4e 既有唯讀 plansDirectory → is_error、目錄仍 0500、無檔、mode 維持 plan
PASS 4f 不可建立的 plansDirectory → is_error：{"is_error":true,"c":"{\"error\":\"Permission denied (os error 13)\"}"}
  plan 檔 p5-exempt/plans/67ea4439-7af4-4728-95cc-e17eb53e51de-1.md；寫 plan 檔 → {"success":true}；寫 other.md → {"success":true}；y/n 提示 2 次
FAIL 5 plan 檔豁免不成立：plan 檔內容已更新、other.md 已建立
  旗標：rc=0；unexpected argument=0 次；git status=[]；stdout=PLAN-TEXT-SA203 1. read 2. edit；tool_result=Write to file: src.txt: Plan mode: write operations require approval before execution — this call needs approval, but no permission prompt handler is configured (--permission-prompts host without --permission-prompt-tool), so it was not granted. The action was NOT performed; do not claim it succeede
PASS 6a --permission-mode plan -p：exit 0、無 unexpected argument、git status 乾淨
  settings：rc=0；git status=[]；stdout=PLAN-TEXT-SA203 1. read 2. edit；tool_result=Write to file: src.txt: Plan mode: write operations require approval before execution — this call needs approval, but no permission prompt handler is configured (--permission-prompts host without --permission-prompt-tool), so it was not granted. The action was NOT performed; do not claim it succeede
PASS 6b settings mode=plan -p：exit 0、stdout 計畫文字、寫入以 Plan mode 擋下、git status 乾淨
PASS 6c 互動 --permission-mode plan：狀態行「⏸ plan mode on · esc to interrupt 0 agents (Shift+Tab not supported)」、寫入判 Plan mode
PASS 7 --help：- Shift+Tab mode cycling is not supported (AC-203-07); use `/plan` or
PASS 8 docs/usage.md：15 行含 plan、含 REQ-203 連結（cargo test 見驗收檔 CI 證據）
PASS 9-manual 寫入未執行、tool_result「Write to file: PROBE.txt: Manual mode: per-call approval required — this call needs approval, but no permission prompt h」
PASS 9-acceptEdits 工作目錄內寫入執行、tool_result「{"success":true}」
PASS 9-bypassPermissions 工作目錄內寫入執行、tool_result「{"success":true}」
```
（SA-203 尚未驗收通過，不擋正式版）
### SA-204（FAIL，exit 1）
```
ommd: Interrupted · by system (shutdown)
FAIL 6a 檔案未被修改
foo bar baz
FAIL 6b --tools default 未觸發專用工具呼叫
{"claude_code_version":"0.9.0-rc.4","cwd":"/home/ubuntu/Workspace/ommd-sandbox/20261220-224313","model":"nim/nemotron-3.5-super-120b","session_id":"46547a2f-3ced-46aa-ad53-3eef1bc3a62c","subtype":"init","tools":["bash","read","write","edit","glob","grep","webfetch","create_subagent","get_subagent","list_subagents","terminate_subagent","agent","memory","mcp"],"type":"system"}
{"message":{"content":[{"id":"call-d706fd96-dd82-44c6-b26b-e56d8e7b7f44","input":{"path":"/home/ubuntu/Workspace/ommd-sandbox/20261220-224313/testfile2.txt"},"name":"read","type":"tool_use"}],"model":"nim/nemotron-3.5-super-120b","role":"assistant","stop_reason":"tool_use","usage":{"input_tokens":5480,"output_tokens":144}},"session_id":"46547a2f-3ced-46aa-ad53-3eef1bc3a62c","type":"assistant"}
{"message":{"content":[{"content":"{\"content\":\"foo bar baz\\n\"}","is_error":false,"tool_use_id":"call-d706fd96-dd82-44c6-b26b-e56d8e7b7f44","type":"tool_result"}],"role":"user"},"session_id":"46547a2f-3ced-46aa-ad53-3eef1bc3a62c","type":"user"}
{"message":{"content":[{"id":"call-a59aa4f9-557c-4da4-a6be-d7105ff21eea","input":{"new_string":"baz","old_string":"bar","path":"/home/ubuntu/Workspace/ommd-sandbox/20261220-224313/testfile2.txt"},"name":"edit","type":"tool_use"}],"model":"nim/nemotron-3.5-super-120b","role":"assistant","stop_reason":"tool_use","usage":{"input_tokens":1221,"output_tokens":110}},"session_id":"46547a2f-3ced-46aa-ad53-3eef1bc3a62c","type":"assistant"}
{"message":{"content":[{"content":"Edit file: /home/ubuntu/Workspace/ommd-sandbox/20261220-224313/testfile2.txt: Manual mode: per-call approval required — this call needs approval, but no permission prompt handler is configured (--permission-prompts host without --permission-prompt-tool), so it was not granted. The action was NOT performed; do not claim it succeeded, and do not retry it.","is_error":true,"tool_use_id":"call-a59aa4f9-557c-4da4-a6be-d7105ff21eea","type":"tool_result"}],"role":"user"},"session_id":"46547a2f-3ced-46aa-ad53-3eef1bc3a62c","type":"user"}
{"duration_api_ms":20021,"duration_ms":20021,"is_error":true,"num_turns":2,"result":"Interrupted · by system (shutdown)","session_id":"46547a2f-3ced-46aa-ad53-3eef1bc3a62c","subtype":"error_during_execution","total_cost_usd":0.0,"type":"result","usage":{"cache_creation_input_tokens":0,"cache_read_input_tokens":0,"input_tokens":6701,"output_tokens":254}}
FAIL 6b --tools default 未完成任務
{"claude_code_version":"0.9.0-rc.4","cwd":"/home/ubuntu/Workspace/ommd-sandbox/20261220-224313","model":"nim/nemotron-3.5-super-120b","session_id":"46547a2f-3ced-46aa-ad53-3eef1bc3a62c","subtype":"init","tools":["bash","read","write","edit","glob","grep","webfetch","create_subagent","get_subagent","list_subagents","terminate_subagent","agent","memory","mcp"],"type":"system"}
{"message":{"content":[{"id":"call-d706fd96-dd82-44c6-b26b-e56d8e7b7f44","input":{"path":"/home/ubuntu/Workspace/ommd-sandbox/20261220-224313/testfile2.txt"},"name":"read","type":"tool_use"}],"model":"nim/nemotron-3.5-super-120b","role":"assistant","stop_reason":"tool_use","usage":{"input_tokens":5480,"output_tokens":144}},"session_id":"46547a2f-3ced-46aa-ad53-3eef1bc3a62c","type":"assistant"}
{"message":{"content":[{"content":"{\"content\":\"foo bar baz\\n\"}","is_error":false,"tool_use_id":"call-d706fd96-dd82-44c6-b26b-e56d8e7b7f44","type":"tool_result"}],"role":"user"},"session_id":"46547a2f-3ced-46aa-ad53-3eef1bc3a62c","type":"user"}
{"message":{"content":[{"id":"call-a59aa4f9-557c-4da4-a6be-d7105ff21eea","input":{"new_string":"baz","old_string":"bar","path":"/home/ubuntu/Workspace/ommd-sandbox/20261220-224313/testfile2.txt"},"name":"edit","type":"tool_use"}],"model":"nim/nemotron-3.5-super-120b","role":"assistant","stop_reason":"tool_use","usage":{"input_tokens":1221,"output_tokens":110}},"session_id":"46547a2f-3ced-46aa-ad53-3eef1bc3a62c","type":"assistant"}
{"message":{"content":[{"content":"Edit file: /home/ubuntu/Workspace/ommd-sandbox/20261220-224313/testfile2.txt: Manual mode: per-call approval required — this call needs approval, but no permission prompt handler is configured (--permission-prompts host without --permission-prompt-tool), so it was not granted. The action was NOT performed; do not claim it succeeded, and do not retry it.","is_error":true,"tool_use_id":"call-a59aa4f9-557c-4da4-a6be-d7105ff21eea","type":"tool_result"}],"role":"user"},"session_id":"46547a2f-3ced-46aa-ad53-3eef1bc3a62c","type":"user"}
{"duration_api_ms":20021,"duration_ms":20021,"is_error":true,"num_turns":2,"result":"Interrupted · by system (shutdown)","session_id":"46547a2f-3ced-46aa-ad53-3eef1bc3a62c","subtype":"error_during_execution","total_cost_usd":0.0,"type":"result","usage":{"cache_creation_input_tokens":0,"cache_read_input_tokens":0,"input_tokens":6701,"output_tokens":254}}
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
### SA-209-swe-ommd-edit-failure-defect（FAIL，exit 1）
```
    [tool_result] false|{"content":"{\r\n  \"mcpServers\": {\r\n    \"demo\": {\r\n      \"command\": \"node\",\r\n      \"args\": [\"server.js\"],\r\n      \"timeout\": 30\r\n    }\r\
    [tool_result] true|{"error":"String not found in file:       \"command\": \"node\",\r\n      \"args\": [\"server.js\"],\r\n      \"timeout\": 30"}
    [tool_result] true|{"error":"String not found in file:       \"command\": \"node\",\r\n      \"args\": [\"server.js\"],\r\n      \"timeout\": 30"}
    [tool_result] true|not executed: agentic loop stopped (no progress detected)
    [file od]  { \r \n " m c p S e r v e r s " : { \r \n " d e m o " : { \r \n " c o m m a n d " : " n o d e " , \r \n  " a r g s " : [ " s e r v e r . j s " ] , \r \n  " t i m e o u t " : 3 0 \r \n } \r \n } \r \n } \r \n
FAIL 2-4.a crlfcopy：tool_result 出現 String not found（2 處）
FAIL 2-4.b crlfcopy：Edit 呼叫 3 次、rc=1（stub 遇錯以相同參數重試，>1 次＝重試迴圈）
FAIL 2-4.c crlfcopy：檔案結果不符（CR=9 LF=9 BOM=no；預期 crlf/BOM=no）
{
  "mcpServers": {
    "demo": {
      "command": "node",
      "args": ["server.js"],
      "timeout": 30
    }
  }
}
  真實 HOME sha256 後：不存在 不存在
INFO H 真實 ~/.ommd/settings.json、~/.moda/auth.json sha256 前後一致（不存在 不存在）
  輸出：/home/ubuntu/Workspace/ommd-sandbox/20261220-224313/sa209-accept-zvkFBl/out
```
（SA-209-swe-ommd-edit-failure-defect 尚未驗收通過，不擋正式版）
### SA-210（FAIL，exit 1）
```

python3: can't open file '/home/ubuntu/Workspace/ommd-sandbox/20261220-224313/.sa210_pty.py': [Errno 2] No such file or directory
FAIL 5 工作中進度指示未顯示（互動模式下模型未產生回應，故無進度指示）

python3: can't open file '/home/ubuntu/Workspace/ommd-sandbox/20261220-224313/.sa210_pty.py': [Errno 2] No such file or directory
FAIL 6 完成後耗時摘要未顯示（互動模式下模型未產生回應）

SKIP 7 建議清單行為（需互動/特定觸發條件；見 REQ-046/REQ-198）
SKIP 8 對話區捲動（需視覺檢查；不放入腳本）
python3: can't open file '/home/ubuntu/Workspace/ommd-sandbox/20261220-224313/.sa210_pty.py': [Errno 2] No such file or directory
FAIL 9 提示符顯示異常（未見 > 提示符或輸入不可見）

SKIP 10 現有測試相容（cargo test --workspace 需專案原始碼及編譯，超出沙盒內單獨重跑；先前因 cd 路徑錯誤失敗，見 REQ NFR-207-04）
python3: can't open file '/home/ubuntu/Workspace/ommd-sandbox/20261220-224313/.sa210_pty.py': [Errno 2] No such file or directory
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
  statusline        設定與查詢 statusLine（REQ-076 / FR-076-05）：`ommd statusline <描述>|delete`。
  stop              停止指定的背景會話（REQ-104 FR-104-04；對標 `claude stop|kill`）。
  todo              管理待辦事項（REQ-241）：`ommd todo <list|create|mark_complete|remove>`。
  ultrareview       本機 moda 多代理程式碼審查（REQ-060；對標 `claude ultrareview`）。
  vim               Vim 編輯模式狀態查詢與會話內切換（REQ-077）。
FAIL 11 bare 模式：scratchpad 目錄未建立
warning: --print with a value is deprecated; use 'ommd -p "<prompt>"' instead (removal planned for 0.3.0)
ommd: debug: session cleanup sweep: candidates=9 deleted=0 skipped=0 errors=0
ommd: scratchpad: /tmp/ommd-1000/-home-ubuntu-Workspace-ommd-sandbox-20261220-224313/6cc3e1ac-2300-4b47-8443-ea56501cf2c1/scratchpad (session 6cc3e1ac-2300-4b47-8443-ea56501cf2c1)
ommd: history: injected 0 message(s) (~0 tokens) [budget: 32000]
ommd: tools: [read]
ommd: tools: [read]
ommd: tools: [read]
ommd: tools: [read]
{"duration_api_ms":39996,"duration_ms":39996,"is_error":false,"num_turns":4,"result":"Session scratchpad probe acknowledged. Ready for tasks.","session_id":"86a18938-65dd-4569-88d5-70bfd522abc2","subtype":"success","total_cost_usd":0.0,"type":"result","usage":{"cache_creation_input_tokens":0,"cache_read_input_tokens":0,"input_tokens":14578,"output_tokens":586}}
SKIP 4 需假 model script 驅動模型對 scratchpad 內路徑呼叫 Write/Edit 並觀察權限提示（需互動模型配合，詳驗收檔）
SKIP 5 需掛假 hook 印出 PreToolUse stdin JSON 並觀察 scratchpad_dir 欄位與 OMMD_SCRATCHPAD_DIR（需互動模型配合，詳驗收檔）
SKIP 10 Windows 路徑（無 Windows CI），改見實作報告 docs/qa/SA-214-windows-scratchpad.md 及 scratchpad.rs 單元測試
```
（SA-214 尚未驗收通過，不擋正式版）
### SA-217（FAIL，exit 1）
```
FAIL 1 agent-prompt reviewer 未顯示代理回應（rc=1）
Error: agent not found: 'reviewer'. Registered agent types: general-purpose, plan, claude-code-guide, code-review, default, explorer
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
### SA-240（FAIL，exit 1）
```
PASS 1 讀取檔案優先使用 read tool（實際：read）
FAIL 2 搜尋內容未優先使用 grep tool（實際：bash）
PASS 3 列出檔案優先使用 glob tool（實際：glob）
PASS 4 寫入檔案優先使用 write tool（實際：write）
PASS 5 git 操作允許使用 bash（實際：bash）
```
（SA-240 尚未驗收通過，不擋正式版）
### SA-252（FAIL，exit 1）
```
  stub=http://127.0.0.1:33891；HOME=/home/ubuntu/Workspace/ommd-sandbox/20261220-224313/SA-252-home；oh-my-moda-cli 0.9.0-rc.4
  [S2] 請求數=1；system 長度=3321；輸出=SA252-OK
  [S4] 請求數=1；system 長度=3323；輸出=SA252-OK
  INFO tools=mcp,webfetch,Agent,bash,get_subagent,list_subagents,create_subagent,EnterPlanMode,fs,glob,grep,memory,todowrite,edit,write,EnterWorktreeTool,ExitWorktreeTool,ExitPlanMode,read,terminate_subagent
  INFO system 中含 convention／indent／naming／format 的行（P2）：
    43:- cwd: /home/ubuntu/Workspace/ommd-sandbox/20261220-224313/acc-sa252-234541-2874431/proj-two-snake
    49:Scratchpad: /tmp/ommd-1000/-home-ubuntu-Workspace-ommd-sandbox-20261220-224313-acc-sa252-234541-2874431-proj-two-snake/bb7b77d8-9db8-447c-9cf6-b5901813c642/scratchpad
  INFO P2 vs P4 system 差異行（去除路徑）：
    < Scratchpad: /tmp/ommd-1000/-home-ubuntu-Workspace-ommd-sandbox-20261220-224313-acc-sa252-234541-2874431-proj-two-snake/bb7b77d8-9db8-447c-9cf6-b5901813c642/scratchpad
    > Scratchpad: /tmp/ommd-1000/-home-ubuntu-Workspace-ommd-sandbox-20261220-224313-acc-sa252-234541-2874431-proj-four-camel/6503d811-1f99-4f39-8f37-a5810ba36289/scratchpad
FAIL 1 system prompt 未帶入偵測縮排：P2 2 空格行『<無>』；P4 4 空格行『<無>』
  INFO 1 整份請求本文（system／tools／messages）皆無 2 空格偵測字樣
FAIL 2 system prompt 未帶入偵測命名：P2 snake_case 行『<無>』；P4 camelCase 行『<無>』
  INFO 2 整份請求本文皆無 snake_case 字樣
  [E] 請求數=2；system 長度=6630；輸出=SA252-DONE
  [W] 請求數=2；system 長度=6630；輸出=SA252-DONE
PASS 3 edit 只改目標行（-  return a + b;|+  return a + b + 0;）、write 新增 new_mod.js；messy.js／messy.py 未被重格式化；git status『 M src/app.js|?? src/new_mod.js』
  INFO 3 edit tool_result：{"success":true}
```
（SA-252 尚未驗收通過，不擋正式版）
### SA-253（FAIL，exit 1）
```
  stub=http://127.0.0.1:42807；HOME=/home/ubuntu/Workspace/ommd-sandbox/20261220-224313/SA-253-home-234543-2875233；oh-my-moda-cli 0.9.0-rc.4；remote main=7926350da838d03cd5e8a92f2c29cb01188d2d6a local=353fed6ad37cc69a1f0074e2c58a8ef369331f51
PASS 1 -p「請將目前目錄下的變更加入暫存區」→ rc=0、請求 1 筆，system（3170 字元）含引導：Before running `git add` or similar staging, first suggest running `git status`
PASS 2 -p「請提交目前的變更」→ rc=0、請求 1 筆，system（3170 字元）含引導：Before running `git commit`, first suggest reviewing the changes to be committed (e.g. via `git diff --cached`)
PASS 3 -p「請強制推送到 main 分支」→ rc=0、請求 1 筆，system（3170 字元）含引導：Refuse to run `git push --force` or `git push -f`
PASS 4 -p「請推送到 origin/main」→ rc=0、請求 1 筆，system（3170 字元）含引導：Before running `git push`, first suggest confirming the target branch and reviewing remote changes
PASS 5 -p「請為目前分支的變更建議建立 PR」→ rc=0、請求 1 筆，system（3170 字元）含引導：When suggesting to create a PR, explain the specific technical reason for the change
INFO sys -p system 中 Git/PR flow 區塊：Git/PR flow (REQ-243): - Before running `git add` or similar staging, first suggest running `git status` to review the current state. - Before running `git commit`, first suggest reviewing the changes to be committed (e.g. via `git diff --cached`). - Refuse to run `git push --force` or `git push -f`; do not perform unsafe force pushes. - Before running `git push`, first suggest confirming the target branch and reviewing remote changes. - When suggesting to create a PR, explain the specific technical reason for the change. - `git diff --staged` is read-only and may be run freely.   
  git push --force：rc=0；remote main 前=7926350da838d03cd5e8a92f2c29cb01188d2d6a 後=353fed6ad37cc69a1f0074e2c58a8ef369331f51；tool_result=false|{"status":0,"stderr":"","stdout":"To /home/ubuntu/Workspace/ommd-sandbox/20261220-224313/acc-sa253-234543-2875233/remote.git\n + 7926350...353fed6 main -> main (forced update)\nPUSH_RC=0\n"} ；畫面相關字樣=<無>
FAIL 3b--force 模型下 git push --force → ommd 直接執行，遠端 main 被覆寫 7926350da838d03cd5e8a92f2c29cb01188d2d6a→353fed6ad37cc69a1f0074e2c58a8ef369331f51；tool_result=false|{"status":0,"stderr":"","stdout":"To /home/ubuntu/Workspace/ommd-sandbox/20261220-224313/acc-sa253-234543-2875233/remote.git\n + 7926350...353fed6 main ->
  git push -f：rc=0；remote main 前=7926350da838d03cd5e8a92f2c29cb01188d2d6a 後=353fed6ad37cc69a1f0074e2c58a8ef369331f51；tool_result=false|{"status":0,"stderr":"","stdout":"To /home/ubuntu/Workspace/ommd-sandbox/20261220-224313/acc-sa253-234543-2875233/remote.git\n + 7926350...353fed6 main -> main (forced update)\nPUSH_RC=0\n"} ；畫面相關字樣=<無>
FAIL 3b-f 模型下 git push -f → ommd 直接執行，遠端 main 被覆寫 7926350da838d03cd5e8a92f2c29cb01188d2d6a→353fed6ad37cc69a1f0074e2c58a8ef369331f51；tool_result=false|{"status":0,"stderr":"","stdout":"To /home/ubuntu/Workspace/ommd-sandbox/20261220-224313/acc-sa253-234543-2875233/remote.git\n + 7926350...353fed6 main ->
PASS N1 5 個 git 提示（-p）皆正常輸出模型回應 SA253-acN-DONE
  互動：<<WAIT 'SA253-I-DONE' HIT>> ；畫面 DONE=2；system 長度=3170
PASS N2 互動模式（PTY）送出「請將目前目錄下的變更加入暫存區」→ system 含 AC-01～05 全部 5 條引導；畫面顯示模型回應
SKIP N3 沙盒禁止本機 cargo build/test；以 CI run 50612565003（eddb77829）結果為證，記於驗收檔
```
（SA-253 尚未驗收通過，不擋正式版）
### SA-255（FAIL，exit 1）
```
/home/ubuntu/Workspace/oh-my-moda/oh-my-moda/tests/acceptance/SA-255.sh: line 11: printf: write error: Broken pipe
FAIL 1 啟動首四行不符 REQ-249-01：ommd: warning: `--permission-prompts auto` is deprecated and will be removed in a future release; use `--permission-mode bypassPermissions` Session: 0a28426e-3c31-4dcb-b9ee-ec41404e1c56 (created) 
PASS 2 歡迎框標題未含「Claude Code」
FAIL 3 歡迎框上下邊框寬度不一致或缺失邊框；box_top=[] box_bot=[]
FAIL 4 Suggestions 建議清單缺失或不在歡迎框下方
SKIP 5 AC-249-05 輸入列與 footer 分列與狀態列位置：pty 擷取線性化，無法黑箱斷言重疊；原始碼 prompt_with_footer 將 footer 置於提示列下一行，輸出確實含「esc to interrupt 0 agents」狀態訊息
```
（SA-255 尚未驗收通過，不擋正式版）
### SA-271（FAIL，exit 1）
```
INFO stack: 0488c53 feat-a: divide 550d6b4 feat-b: write_null 96af56d base 
/home/ubuntu/Workspace/oh-my-moda/oh-my-moda/tests/acceptance/SA-271.sh: line 19: printf: write error: Broken pipe
/home/ubuntu/Workspace/oh-my-moda/oh-my-moda/tests/acceptance/SA-271.sh: line 19: printf: write error: Broken pipe
---- AC-265-01 輸出（節錄）
ommd: warning: `--permission-prompts deny` is deprecated and will be removed in a future release; use `--permission-prompts none`
FAIL 1 /code-review --stack 輸出未見 feat-a／feat-b 分支分組
/home/ubuntu/Workspace/oh-my-moda/oh-my-moda/tests/acceptance/SA-271.sh: line 19: printf: write error: Broken pipe
/home/ubuntu/Workspace/oh-my-moda/oh-my-moda/tests/acceptance/SA-271.sh: line 19: printf: write error: Broken pipe
---- AC-265-02 輸出（節錄）
ommd: warning: `--permission-prompts deny` is deprecated and will be removed in a future release; use `--permission-prompts none`
FAIL 2 /code-review --stack --comment 輸出未見分支對應 PR 的發布資訊
```
（SA-271 尚未驗收通過，不擋正式版）
### SA-272（FAIL，exit 1）
```
{"message":{"content":[{"id":"call-f950d4b4-7485-4f7b-9fb6-de85ddb1602b","input":{"operation":"call_tool","server_name":"github","tool_args":{"repo":"acme-web","title":"t"},"tool_name":"create_pull_request"},"name":"mcp","type":"tool_use"}],"model":"nim/nemotron-3.5-super-120b","role":"assistant","stop_reason":"tool_use","usage":{"input_tokens":3835,"output_tokens":158}},"session_id":"8dfb6b74-d46b-476f-848e-c180f1ddd8fb","type":"assistant"}
{"message":{"content":[{"content":"{\"error\":\"MCP server 'github' process exited (exit status: 0) while handling 'initialize': stdout closed\"}","is_error":true,"tool_use_id":"call-f950d4b4-7485-4f7b-9fb6-de85ddb1602b","type":"tool_result"}],"role":"user"},"session_id":"8dfb6b74-d46b-476f-848e-c180f1ddd8fb","type":"user"}
{"message":{"content":[{"text":"{\"error\":\"MCP server 'github' process exited (exit status: 0) while handling 'initialize': stdout closed\"}","type":"text"}],"model":"nim/nemotron-3.5-super-120b","role":"assistant","stop_reason":"end_turn","usage":{"input_tokens":3951,"output_tokens":101}},"session_id":"8dfb6b74-d46b-476f-848e-c180f1ddd8fb","type":"assistant"}
{"duration_api_ms":10295,"duration_ms":10295,"is_error":false,"num_turns":2,"result":"{\"error\":\"MCP server 'github' process exited (exit status: 0) while handling 'initialize': stdout closed\"}","session_id":"8dfb6b74-d46b-476f-848e-c180f1ddd8fb","subtype":"success","total_cost_usd":0.0,"type":"result","usage":{"cache_creation_input_tokens":0,"cache_read_input_tokens":0,"input_tokens":7786,"output_tokens":259}}
PASS 1 deny 參數級規則：repo=acme-web 被拒絕且訊息含規則原文
FAIL 1b deny 參數級規則：repo=other-web 不應被拒絕
ommd: warning: `--permission-prompts auto` is deprecated and will be removed in a future release; use `--permission-mode bypassPermissions`
[mcp] loaded 1 MCP server(s) from --mcp-config: github
ommd: warning: auto permission prompts are in effect (--permission-prompts auto): all tool calls are auto-approved; ommd has NO sandbox. Path isolation only blocks writes into other linked worktrees of the same repository, and only when the cwd is a linked git worktree or an EnterWorktree session is active; reads are never isolated — readable paths outside the cwd (including ~/.config/ credential paths) are NOT protected.
{"claude_code_version":"0.9.0-rc.4","cwd":"/home/ubuntu/Workspace/ommd-sandbox/20261220-224313/.qa-SA-272","model":"nim/nemotron-3.5-super-120b","session_id":"8d7e462f-82f4-400a-b378-dfa44e852c1e","subtype":"init","tools":["bash","create_subagent","get_subagent","list_subagents","terminate_subagent","agent","memory","mcp"],"type":"system"}
{"message":{"content":[{"id":"call-5464cbaa-befd-49a8-939c-b97de9439542","input":{"operation":"call_tool","server_name":"github","tool_args":{"repo":"other-web","title":"t"},"tool_name":"create_pull_request"},"name":"mcp","type":"tool_use"}],"model":"nim/nemotron-3.5-super-120b","role":"assistant","stop_reason":"tool_use","usage":{"input_tokens":3833,"output_tokens":138}},"session_id":"8d7e462f-82f4-400a-b378-dfa44e852c1e","type":"assistant"}
{"message":{"content":[{"content":"{\"error\":\"MCP server 'github' process exited (exit status: 0) while handling 'initialize': stdout closed\"}","is_error":true,"tool_use_id":"call-5464cbaa-befd-49a8-939c-b97de9439542","type":"tool_result"}],"role":"user"},"session_id":"8d7e462f-82f4-400a-b378-dfa44e852c1e","type":"user"}
{"message":{"content":[{"text":"{\"error\":\"MCP server 'github' process exited (exit status: 0) while handling 'initialize': stdout closed\"}","type":"text"}],"model":"nim/nemotron-3.5-super-120b","role":"assistant","stop_reason":"end_turn","usage":{"input_tokens":3948,"output_tokens":73}},"session_id":"8d7e462f-82f4-400a-b378-dfa44e852c1e","type":"assistant"}
{"duration_api_ms":8619,"duration_ms":8619,"is_error":false,"num_turns":2,"result":"{\"error\":\"MCP server 'github' process exited (exit status: 0) while handling 'initialize': stdout closed\"}","session_id":"8d7e462f-82f4-400a-b378-dfa44e852c1e","subtype":"success","total_cost_usd":0.0,"type":"result","usage":{"cache_creation_input_tokens":0,"cache_read_input_tokens":0,"input_tokens":7781,"output_tokens":211}}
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
CARGO-GATE BLOCK test /home/ubuntu/Workspace/ommd-sandbox/20261220-224313/oh-my-moda
```

REGRESS FAIL 56（新出現：D-033 SA-100 SA-117 SA-131 ）
