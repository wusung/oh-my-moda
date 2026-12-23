# 驗收回歸 c840e208b（/home/ubuntu/.cargo/bin/ommd oh-my-moda-cli 0.10.0-rc.6（固定副本 sha256 d955a9987ce8）；2026-12-23 11:46:38；沙盒 /home/ubuntu/Workspace/ommd-sandbox/20261223-101307）
上一份：oh-my-moda/docs/bootstrap/regress-b192613bb.md。腳本：/home/ubuntu/Workspace/oh-my-moda/oh-my-moda/tests/acceptance（192 支）。

| Task | 結果 | PASS | FAIL | SKIP | 耗時 | 腳本 commit |
|---|---|---|---|---|---|---|
| BOOT-3 | PASS | 1 | 0 | 0 | 24s | c4a7fc21f |
| CC-ALLTOOLS | PASS | 2 | 0 | 5 | 1s | 06eccd6fb |
| D-004 | PASS | 3 | 0 | 2 | 1s | ba0214dea |
| D-005 | PASS | 8 | 0 | 1 | 62s | c4333f487 |
| D-008 | PASS | 4 | 0 | 0 | 6s | 41d9a2fd4 |
| D-009 | PASS | 4 | 0 | 2 | 9s | d833b03ac |
| D-017 | PASS | 5 | 0 | 2 | 12s | 5d8054802 |
| D-018 | FAIL | 1 | 5 | 0 | 6s | ff2396392 |
| D-019 | PASS | 3 | 0 | 9 | 3s | f752a5856 |
| D-020 | FAIL | 5 | 2 | 0 | 11s | 671b5828e |
| D-021 | PASS | 4 | 0 | 1 | 3s | ac4b55520 |
| D-022 | PASS | 7 | 0 | 0 | 6s | 5a4ba6f68 |
| D-023 | FAIL | 2 | 1 | 5 | 3s | c4a7fc21f |
| D-025 | PASS | 1 | 0 | 2 | 1s | c4a7fc21f |
| D-026 | PASS | 3 | 0 | 3 | 4s | a1a588e6a |
| D-027 | PASS | 10 | 0 | 2 | 19s | d833b03ac |
| D-028 | PASS | 4 | 0 | 5 | 2s | 27c6540ef |
| D-030 | PASS | 5 | 0 | 2 | 3s | 358759117 |
| D-031 | PASS | 4 | 0 | 1 | 2s | 52c8d53de |
| D-032 | PASS | 9 | 0 | 1 | 2s | f7329ca4c |
| D-033 | PASS | 3 | 0 | 1 | 38s | d1f9804ce |
| D-034 | PASS | 11 | 0 | 0 | 7s | d833b03ac |
| D-035 | PASS | 7 | 0 | 0 | 7s | cc3c1e23d |
| D-036 | PASS | 13 | 0 | 2 | 193s | 94d6965aa |
| D-038 | PASS | 10 | 0 | 0 | 21s | c4a7fc21f |
| D-039 | PASS | 7 | 0 | 0 | 16s | cd916ffdc |
| D-040 | FAIL | 3 | 1 | 1 | 17s | 58fa52a32 |
| D-043 | PASS | 8 | 0 | 0 | 54s | f0e0591e4 |
| D-044 | FAIL | 7 | 1 | 0 | 9s | 155a4486b |
| D-045 | PASS | 7 | 0 | 1 | 10s | d372988be |
| D-048 | PASS | 18 | 0 | 0 | 26s | ac4b55520 |
| D-049 | PASS | 4 | 0 | 0 | 138s | cc3c1e23d |
| D-050 | PASS | 7 | 0 | 0 | 7s | 057413016 |
| D-051 | PASS | 9 | 0 | 0 | 38s | c4a7fc21f |
| D-052 | PASS | 9 | 0 | 0 | 19s | c308fb755 |
| D-053 | FAIL | 10 | 3 | 0 | 9s | bb4cf278e |
| D-055 | PASS | 4 | 0 | 0 | 3s | 97c3dafcf |
| D-056 | FAIL | 4 | 1 | 0 | 69s | 3c0c29a70 |
| D-057 | FAIL | 9 | 1 | 0 | 84s | 155a4486b |
| D-058 | PASS | 18 | 0 | 0 | 16s | 58fa52a32 |
| D-059 | FAIL | 2 | 1 | 0 | 6s | c4a7fc21f |
| D-060 | PASS | 19 | 0 | 0 | 12s | 44492d6c4 |
| D-062 | PASS | 7 | 0 | 0 | 3s | 5093a0b7b |
| D-063 | PASS | 5 | 0 | 0 | 36s | d6ff58c27 |
| D-064 | PASS | 15 | 0 | 0 | 58s | 9c919463d |
| D-065 | FAIL | 4 | 3 | 0 | 12s | 471fc9960 |
| D-066 | PASS | 12 | 0 | 0 | 17s | bb4cf278e |
| D-070 | PASS | 11 | 0 | 0 | 16s | 029fb9787 |
| D-071 | PASS | 11 | 0 | 0 | 38s | a0340d7e7 |
| D-076 | PASS | 4 | 0 | 0 | 12s | a389fc517 |
| D-079 | PASS | 20 | 0 | 0 | 37s | a7eb81995 |
| D-082 | PASS | 7 | 0 | 0 | 14s | bb4cf278e |
| D-083 | PASS | 17 | 0 | 0 | 12s | ba25833a0 |
| D-085 | PASS | 14 | 0 | 0 | 9s | 03f58677b |
| D-086 | PASS | 16 | 0 | 0 | 20s | 2f009f6f3 |
| D-088 | FAIL | 20 | 1 | 0 | 40s | 6ff2aa52f |
| D-092 | PASS | 13 | 0 | 0 | 7s | 11e4618bd |
| D-094 | FAIL | 12 | 5 | 0 | 6s | 45a23f97c |
| D-095 | FAIL | 29 | 4 | 0 | 9s | 6f84bfc39 |
| D-096 | PASS | 11 | 0 | 0 | 4s | d8499f971 |
| D-100 | PASS | 22 | 0 | 0 | 11s | e340c36e4 |
| D-122 | PASS | 12 | 0 | 0 | 34s | 2d07732f9 |
| D-123 | PASS | 40 | 0 | 0 | 36s | 5712bcce8 |
| D-125 | 不在此版 | - | - | - | - | - |
| D-128 | PASS | 48 | 0 | 0 | 18s | a79f1e6d3 |
| D-137 | PASS | 46 | 0 | 0 | 15s | da96c4137 |
| D-159 | FAIL | 3 | 2 | 0 | 11s | 82b77396c |
| D-160 | PASS | 9 | 0 | 0 | 17s | 5f986d8dc |
| D-164 | PASS | 41 | 0 | 0 | 12s | 0c0a7664a |
| D-165 | PASS | 36 | 0 | 0 | 6s | a2a866d62 |
| D-180 | 不在此版 | - | - | - | - | - |
| MAIN-CI-fail-cd682be20296 | PASS | 4 | 0 | 0 | 12s | 11da5cc0a |
| OMMD-UTF8-ERROR | PASS | 7 | 0 | 0 | 6s | c4a7fc21f |
| qa_lib | FAIL | 0 | 0 | 0 | 2s | 45a23f97c |
| REBRAND-oh-my-jet-1 | FAIL | 4 | 4 | 0 | 8s | 6e0e45dfa |
| SA-001 | FAIL | 1 | 6 | 0 | 9s | 464156450 |
| SA-008 | PASS | 7 | 0 | 0 | 74s | 2f0f9ba47 |
| SA-011 | PASS | 6 | 0 | 0 | 31s | 7eac209b1 |
| SA-013 | PASS | 6 | 0 | 0 | 14s | bbf8c4cbb |
| SA-016 | PASS | 6 | 0 | 0 | 49s | 136375965 |
| SA-018 | FAIL | 3 | 1 | 1 | 70s | dde2bac87 |
| SA-039 | FAIL | 6 | 1 | 0 | 9s | 1105fcbc9 |
| SA-043 | PASS | 8 | 0 | 0 | 13s | 60a4612cf |
| SA-058 | PASS | 5 | 0 | 0 | 6s | 2556cf894 |
| SA-060 | PASS | 3 | 0 | 1 | 4s | 18bf86752 |
| SA-060-swe-ommd-handoff-location-defect | FAIL | 4 | 2 | 4 | 33s | c4a7fc21f |
| SA-060-swe-ommd-regex-defect | PASS | 2 | 0 | 2 | 3s | 06eccd6fb |
| SA-060-swe-ommd-verify-fail | PASS | 1 | 0 | 3 | 18s | c4a7fc21f |
| SA-061 | PASS | 4 | 0 | 0 | 24s | c2413f1d6 |
| SA-062 | FAIL | 1 | 5 | 0 | 19s | 9c171e705 |
| SA-063 | FAIL | 11 | 1 | 0 | 2s | ffba20a1b |
| SA-064 | PASS | 10 | 0 | 1 | 8s | 575cccebf |
| SA-065 | PASS | 4 | 0 | 0 | 5s | 7427dfaa9 |
| SA-066 | FAIL | 7 | 3 | 0 | 94s | c625145f7 |
| SA-067 | FAIL | 4 | 1 | 0 | 9s | b3cccbc2f |
| SA-073 | PASS | 5 | 0 | 0 | 10s | a8ef52205 |
| SA-074 | PASS | 3 | 0 | 0 | 64s | 4a50998c5 |
| SA-076 | PASS | 5 | 0 | 0 | 9s | cc3c1e23d |
| SA-078 | FAIL | 2 | 2 | 0 | 13s | 24127681e |
| SA-079 | PASS | 2 | 0 | 0 | 9s | bd98c7bdb |
| SA-081 | PASS | 8 | 0 | 0 | 7s | 3630ab6eb |
| SA-082 | FAIL | 7 | 4 | 0 | 15s | 2556cf894 |
| SA-083 | FAIL | 6 | 3 | 0 | 6s | 2556cf894 |
| SA-084 | PASS | 5 | 0 | 0 | 2s | 27c6540ef |
| SA-085 | FAIL | 3 | 1 | 0 | 3s | aef0859b1 |
| SA-086 | FAIL | 11 | 2 | 0 | 11s | 2556cf894 |
| SA-087 | FAIL | 7 | 2 | 0 | 5s | 2556cf894 |
| SA-088 | FAIL | 10 | 2 | 0 | 4s | 2556cf894 |
| SA-089 | SKIP（.regress-skip：未隔離 HOME，第 42 行 purge --all -y 清掉使用者 ~/.claude.json（handoff/INCIDENT-claude-json-purge-lead.md；修正單 handoff/INCIDENT-purge-home-isolation-qa.md）） | - | - | - | - | - |
| SA-090 | PASS | 4 | 0 | 0 | 9s | afe3cbd00 |
| SA-091 | PASS | 5 | 0 | 0 | 2s | 2556cf894 |
| SA-092 | PASS | 40 | 0 | 0 | 35s | 71d36de8b |
| SA-093 | TIMEOUT | 0 | 1 | 0 | 301s | c4a7fc21f |
| SA-094 | PASS | 2 | 0 | 6 | 7s | adb9f1ffb |
| SA-095 | PASS | 6 | 0 | 0 | 65s | 82b77396c |
| SA-096 | PASS | 10 | 0 | 0 | 233s | d376c27ff |
| SA-097 | PASS | 1 | 0 | 5 | 2s | e47ebe32a |
| SA-098 | PASS | 1 | 0 | 6 | 2s | 3621f7fbc |
| SA-099 | PASS | 4 | 0 | 1 | 4s | 2f0f9ba47 |
| SA-100 | FAIL | 5 | 5 | 0 | 115s | cc030a111 |
| SA-101 | PASS | 5 | 0 | 0 | 5s | 5facff4da |
| SA-102 | FAIL | 6 | 1 | 0 | 34s | 367b5f667 |
| SA-103 | PASS | 6 | 0 | 0 | 25s | f24a73637 |
| SA-104 | PASS | 8 | 0 | 0 | 18s | d2cd973ee |
| SA-105 | PASS | 9 | 0 | 0 | 4s | 2b47ef10d |
| SA-107 | PASS | 2 | 0 | 2 | 4s | 27c6540ef |
| SA-110 | PASS | 13 | 0 | 1 | 46s | e2f3c4165 |
| SA-111 | PASS | 9 | 0 | 0 | 217s | 16731f01b |
| SA-113 | PASS | 11 | 0 | 0 | 8s | cc62cffc3 |
| SA-117 | FAIL | 13 | 1 | 0 | 17s | 0888d598c |
| SA-118 | PASS | 1 | 0 | 5 | 5s | 5569db636 |
| SA-121 | FAIL | 0 | 6 | 0 | 37s | 53f557b49 |
| SA-124 | PASS | 6 | 0 | 0 | 2s | 4d3be0ca0 |
| SA-130 | PASS | 6 | 0 | 0 | 35s | fa6808fb5 |
| SA-131 | FAIL | 5 | 2 | 0 | 19s | e463d6125 |
| SA-133 | PASS | 8 | 0 | 0 | 30s | bb4cf278e |
| SA-134 | FAIL | 11 | 3 | 0 | 42s | e7d873daa |
| SA-137 | PASS | 6 | 0 | 0 | 16s | c4a7fc21f |
| SA-142 | PASS | 8 | 0 | 0 | 5s | b881987ac |
| SA-153 | PASS | 36 | 0 | 1 | 12s | e7fe3b900 |
| SA-172 | FAIL | 16 | 4 | 0 | 14s | 925d454aa |
| SA-173 | FAIL | 49 | 26 | 1 | 53s | 113afc618 |
| SA-175 | PASS | 43 | 0 | 1 | 32s | b6deddc1b |
| SA-176 | PASS | 16 | 0 | 0 | 27s | dd6c4636d |
| sa180_fake_cls_server | FAIL | 0 | 0 | 0 | 1s | 977ab528a |
| SA-180 | FAIL | 12 | 2 | 0 | 65s | 977ab528a |
| SA-196 | PASS | 21 | 0 | 0 | 283s | 5f986d8dc |
| SA-197 | FAIL | 13 | 3 | 1 | 14s | 5a4ba6f68 |
| SA-200 | FAIL | 2 | 1 | 6 | 6s | c4a7fc21f |
| SA-201 | FAIL | 12 | 4 | 0 | 26s | 20fe19082 |
| SA-202 | FAIL | 11 | 1 | 2 | 33s | d4b8bd353 |
| SA-203 | TIMEOUT | 17 | 4 | 0 | 323s | 666f09276 |
| SA-204 | FAIL | 0 | 12 | 3 | 112s | 3abebcc6e |
| SA-205 | PASS | 2 | 0 | 1 | 8s | 972bb68bc |
| SA-206 | PASS | 2 | 0 | 2 | 2s | 2524cbdef |
| SA-206-swe-ommd-task-mismatch-defect | PASS | 0 | 0 | 2 | 3s | f752a5856 |
| SA-207 | FAIL | 0 | 1 | 4 | 3s | 6044fb8f9 |
| SA-209-swe-ommd-edit-failure-defect | PASS | 12 | 0 | 1 | 9s | bb4cf278e |
| sa210_pty | FAIL | 0 | 0 | 0 | 2s | cf99b04e6 |
| SA-210 | FAIL | 14 | 1 | 1 | 36s | a01d181cf |
| SA-210-turn | PASS | 31 | 0 | 0 | 74s | 6fbc70cf4 |
| SA-211 | PASS | 4 | 0 | 0 | 5s | cc3c1e23d |
| SA-212 | PASS | 6 | 0 | 0 | 1s | 999d1c8b9 |
| SA-213 | PASS | 1 | 0 | 10 | 11s | ac2614c4e |
| SA-214 | FAIL | 5 | 6 | 3 | 266s | 06eccd6fb |
| SA-215 | PASS | 7 | 0 | 0 | 8s | 5a4ba6f68 |
| SA-216 | PASS | 5 | 0 | 0 | 17s | 3abebcc6e |
| SA-217 | FAIL | 5 | 3 | 1 | 6s | 2556cf894 |
| SA-220 | FAIL | 1 | 8 | 0 | 8s | 59940a2e3 |
| SA-221 | PASS | 9 | 0 | 0 | 67s | 5a4ba6f68 |
| SA-238 | PASS | 11 | 0 | 0 | 6s | 5e2683860 |
| SA-240 | FAIL | 4 | 1 | 0 | 113s | c4a7fc21f |
| SA-242 | PASS | 9 | 0 | 0 | 4s | 5e2683860 |
| SA-245 | PASS | 0 | 0 | 2 | 1s | c4a7fc21f |
| SA-248 | PASS | 0 | 0 | 3 | 1s | f752a5856 |
| SA-249 | PASS | 8 | 0 | 0 | 2s | b9fd3a03a |
| SA-250 | PASS | 8 | 0 | 0 | 9s | 5e2683860 |
| SA-251 | PASS | 3 | 0 | 0 | 41s | b523dd698 |
| SA-252 | FAIL | 2 | 2 | 0 | 8s | bb4cf278e |
| SA-253 | FAIL | 7 | 2 | 1 | 36s | ef58af813 |
| SA-254 | PASS | 18 | 0 | 0 | 4s | c4a7fc21f |
| SA-255 | FAIL | 8 | 1 | 0 | 11s | 17ddae201 |
| SA-258 | PASS | 0 | 0 | 2 | 2s | 33f0a0b53 |
| SA-261 | PASS | 9 | 0 | 0 | 8s | 46596d267 |
| SA-267 | PASS | 9 | 0 | 0 | 61s | ab478b267 |
| SA-271 | FAIL | 0 | 2 | 0 | 62s | 601b7bc3e |
| SA-272 | FAIL | 5 | 1 | 1 | 14s | ab478b267 |
| SA-273 | PASS | 11 | 0 | 0 | 8s | 938866341 |
| SA-294 | FAIL | 11 | 1 | 0 | 101s | 77849d09c |
| SA-305 | SKIP（.regress-skip：真實模型測試，正常也要十幾分鐘，超過單支 300 秒上限；由 qa 在正式版前單獨執行（長期略過）） | - | - | - | - | - |
| SEC-ommd-env | FAIL | 3 | 1 | 0 | 8s | fe5278171 |
| turn_queue_probe | FAIL | 0 | 0 | 0 | 6s | 367b5f667 |

## 失敗明細
### D-018（FAIL，exit 1）
```
cargo-gate：oh-my-moda 的 Rust 編譯由 GitHub Actions 執行（使用者 2026-12-10）；本機只在 swe worktree（/home/ubuntu/Workspace/oh-my-moda-wt/）放行 cargo check／test（2026-12-14）。
  swe：在任務 worktree 的 oh-my-moda/ 內跑 cargo check --workspace --tests 與 cargo test --workspace --no-fail-fast，通過後 commit，以 python3 -I /home/ubuntu/Workspace/oh-my-moda/scripts/py/task_pr.py open <TaskID> 開／更新 PR；CI 仍是最終判定。
  出版／部署：用 CI 產出的執行檔（release-bin artifact），沒有可用的 CI 結果就 FAIL，不退回本機編譯。
CARGO-GATE BLOCK test /home/ubuntu/Workspace/ommd-sandbox/20261223-101307/oh-my-moda
FAIL 3 session 結束後 ECHO 恢復
cargo-gate：oh-my-moda 的 Rust 編譯由 GitHub Actions 執行（使用者 2026-12-10）；本機只在 swe worktree（/home/ubuntu/Workspace/oh-my-moda-wt/）放行 cargo check／test（2026-12-14）。
  swe：在任務 worktree 的 oh-my-moda/ 內跑 cargo check --workspace --tests 與 cargo test --workspace --no-fail-fast，通過後 commit，以 python3 -I /home/ubuntu/Workspace/oh-my-moda/scripts/py/task_pr.py open <TaskID> 開／更新 PR；CI 仍是最終判定。
  出版／部署：用 CI 產出的執行檔（release-bin artifact），沒有可用的 CI 結果就 FAIL，不退回本機編譯。
CARGO-GATE BLOCK test /home/ubuntu/Workspace/ommd-sandbox/20261223-101307/oh-my-moda
FAIL 4 --print／非 tty 路徑行為不變
cargo-gate：oh-my-moda 的 Rust 編譯由 GitHub Actions 執行（使用者 2026-12-10）；本機只在 swe worktree（/home/ubuntu/Workspace/oh-my-moda-wt/）放行 cargo check／test（2026-12-14）。
  swe：在任務 worktree 的 oh-my-moda/ 內跑 cargo check --workspace --tests 與 cargo test --workspace --no-fail-fast，通過後 commit，以 python3 -I /home/ubuntu/Workspace/oh-my-moda/scripts/py/task_pr.py open <TaskID> 開／更新 PR；CI 仍是最終判定。
  出版／部署：用 CI 產出的執行檔（release-bin artifact），沒有可用的 CI 結果就 FAIL，不退回本機編譯。
CARGO-GATE BLOCK test /home/ubuntu/Workspace/ommd-sandbox/20261223-101307/oh-my-moda
FAIL 5 cargo test --workspace 全套 0 failed
cargo-gate：oh-my-moda 的 Rust 編譯由 GitHub Actions 執行（使用者 2026-12-10）；本機只在 swe worktree（/home/ubuntu/Workspace/oh-my-moda-wt/）放行 cargo check／test（2026-12-14）。
  swe：在任務 worktree 的 oh-my-moda/ 內跑 cargo check --workspace --tests 與 cargo test --workspace --no-fail-fast，通過後 commit，以 python3 -I /home/ubuntu/Workspace/oh-my-moda/scripts/py/task_pr.py open <TaskID> 開／更新 PR；CI 仍是最終判定。
  出版／部署：用 CI 產出的執行檔（release-bin artifact），沒有可用的 CI 結果就 FAIL，不退回本機編譯。
CARGO-GATE BLOCK test /home/ubuntu/Workspace/ommd-sandbox/20261223-101307/oh-my-moda
PASS 6 PTY 測試納入測試套件並在此環境可跑
```
### D-020（FAIL，exit 1）
```
  ROOT=/home/ubuntu/Workspace/ommd-sandbox/20261223-101307/acc-D-020-2523649；oh-my-moda-cli 0.10.0-rc.6
INFO 3a （D-167，不計分）成立=False；非 TTY -p \xff\xfe\xe4\xb8\xad、stdin=空 → rc=101、送出請求 0 則；stderr：thread 'main' (2524093) panicked at /rustc/20ddd01716a87c0fcf06ae4752d85a4abc15bcdf/library/std/src/env.rs:877:51: called `Result::unwrap()` on an `Err` value: "\xFF\xFE中" note: run with `RUST_BACKTRACE=1` environment va
INFO 3b （D-167，不計分）成立=False；非 TTY -p、stdin=514120e4b80a → rc=2、送出請求 0 則；stderr：ommd: --print requires a prompt (positional argument, or stdin when it is not a terminal)
PASS 3c 非 TTY --interactive、stdin=e4b80a51412d4e4558540a → rc=1、送出請求 0 則；stderr：Error reading input: stream did not contain valid UTF-8
PASS 2a 啟動前 IUTF8=False，出現提示後 IUTF8=True
PASS 3d 對照：同一路徑輸入合法 UTF-8 → rc=0、stub 收到='QA 中文'
PASS 1c issue #3 原步驟（啟動時無 IUTF8，輸入「中」、退格、再輸入 QA-BS）→ stub 收到='QA-BS'、rc=0
FAIL 1b 輸入 e4b8ad7f0a（當下 IUTF8=False）→ 工作階段存活=True、該行送出請求 0 則、之後輸入 stub 收到='QA-AFTER-bs'、/exit rc=0；輸出：中  7878787────────────────────────────────────────────────────────────────────────────────────────────────────────────────────────❯ ───────────────────────────────────────────────────────────────────────────────────────────────────────────────────────
FAIL 1a 輸入 e4b80a（當下 IUTF8=True）→ 工作階段存活=True、該行送出請求 0 則、之後輸入 stub 收到='QA-AFTER-raw'、/exit rc=0；輸出：878787────────────────────────────────────────────────────────────────────────────────────────────────────────────────────────❯ ────────────────────────────────────────────────────────────────────────────────────────────────────────────────────────/home/
PASS 2b tcsetattr 注入失敗（['2526605 ioctl(0, TCSETS2, {c_iflag=ICRNL|IXON|IUTF8, c_oflag=NL0|CR0|TAB0|BS0|VT0|FF0|OPOST|ONLCR, c_cflag=B38400|CS8|）→ IUTF8=False，仍可輸入，stub 收到='QA-INJ'、rc=0
  產物：/home/ubuntu/Workspace/ommd-sandbox/20261223-101307/acc-D-020-2523649
```
### D-023（FAIL，exit 1）
```
Goodbye!
[?2004l
FAIL 1 未符合 AC-200-01 要求：未找到 ● Bash( 標頭或包含 Manual 模式
go
/exit
0.10.0-rc.6
Type /help for available commands.
╭────────────────────────────────────────────────────────────╮
│ Welcome to oh my jet!                                      │
│                                                            │
│ Current directory: /home/ubuntu/Workspace/ommd-sandbox/20… │
│ Model: NVIDIA-Nemotron-3-Super-120B-A12B                   │
╰────────────────────────────────────────────────────────────╯
SKIP 2 需要建立 >10 行輸出條件，原始碼證據：見 d023_interactive_tool_rendering.rs 測試
SKIP 3 需要建立錯誤條件，原始碼證據：見 d023_interactive_tool_rendering.rs 測試
SKIP 4 需要時間相關測試，原始碼證據：見 d023_interactive_tool_rendering.rs 測試
SKIP 5 需要兩個工具呼叫條件，原始碼證據：見 d023_interactive_tool_rendering.rs 測試
PASS 6 --print 輸出無 ●、⎿ 或 ANSI 轉義字元
SKIP 7 需要模型端點正常運作，原始碼證據：見 d023_interactive_tool_rendering.rs 測試
PASS 9 非 TTY 輸出無 ●、⎿ 或 spinner 清除字元
```
（D-023 尚未驗收通過，不擋正式版）
### D-040（FAIL，exit 1）
```
# 1 CI windows-build（run 50567364237）
    run 50567364237 headSha=82b21a0548866b8748242202aa81dbd2cff63fb2 整體=failure jobs：changes=success windows-build=success scripts-e2e=success lint=success fmt=success build-test=success deps=failure release-bin=success
    對照 rc.6 run 50553073598 headSha=c01e74c31e4a2db0c1d28e8f5c0936f36c7d25cc windows-build=failure
PASS 1 run 50567364237（82b21a0548866b8748242202aa81dbd2cff63fb2）windows-build=success；rc.6 對照=failure
  沙盒 HOME=/home/ubuntu/Workspace/ommd-sandbox/20261223-101307/acc-d040/home；stub=http://127.0.0.1:38721；oh-my-moda-cli 0.10.0-rc.6
# 2 auth login/status/logout
    login rc=0 已登入提供者 'moda'（方式：api-key）；status rc=0 {"loggedIn":true,"activeProvider":"moda","method":"api-key","source":"credential-store","credentials":[{"provider":"moda","method":"api-key"}]}
    憑證檔： .ommd/.credentials.json=600（.ommd/=700）；logout rc=0 → {"loggedIn":false,"activeProvider":"moda","method":"none","source":"none","credentials":[]}
PASS 2 auth 正常：檔 600、目錄 700，登入/登出狀態正確
# 3 setup-token
    有效 K：rc=0 已通過 moda 端點驗證，長效憑證已儲存至 /home/ubuntu/Workspace/ommd-sandbox/20261223-101307/acc-d040/home/.ommd/token.json（權限 0600）。；token.json=600 .ommd/=700
    無效金鑰：rc=1 Error: 憑證無效，moda 端點驗證失敗：model endpoint 127.0.0.1 returned HTTP 401 for /v1/models: {"type": "error", "error": {"type": "authentication_error", "message": "stub: invalid key"}}；未寫入任何檔案。；token.json 無
PASS 3 setup-token 正常：檔 600、目錄 700；無效金鑰不寫檔
# 4 plan 模式 ExitPlanMode（-p 預設拒絕工具；以 --permission-prompts auto 明確允許，才走得到計畫檔寫入路徑）
    rc=0；stub：GET /v1/models key===K;POST /v1/messages key==K tool_result=False ExitPlanMode_offered=False;POST /v1/messages key==K tool_result=True ExitPlanMode_offered=False;
    tool_result：無；result：success is_error=false；plan_file=
    計畫檔實際位置= 權限=無（含 D040-PLAN 行數=0）；所在目錄權限=無
FAIL 4 rc=0 計畫檔=無 目錄=無 內容=0 tool_result=無
OBS 4b 計畫檔落點：專案目錄內=無；$HOME/.moda/plans 內=0 檔
SKIP 5 paste cache（paste.rs）需 TTY 互動貼上；環境禁止 ommd 搭配 PTY 包裝，未測
```
### D-044（FAIL，exit 1）
```
  stub=http://127.0.0.1:43331；HOME=/home/ubuntu/Workspace/ommd-sandbox/20261223-101307/D-044-home；oh-my-moda-cli 0.10.0-rc.6
PASS 1 字串陣列 → rc=0、stderr 無 invalid type/autoMode 警告、environment=["Trusted repo: github.com/acme"]、soft_deny=["Never push to main"]
PASS 1b 啟動（-p）無 autoMode/invalid type/AutoModeRule 警告
PASS 2 舊格式讀入無警告並轉字串：allow=["bash:ls: list files（tool=bash, pattern=ls *）"] hard_deny=["no-rmrf（tool=bash）"]
  #3 auto-mode config stderr：<空>；-p 啟動警告：warning: settings 區段無法解析（fail-closed: 否）：/home/ubuntu/Workspace/ommd-sandbox/20261223-101307/D-044-home/.ommd/settings.json：autoMode.allow[1]：必須是字串（Claude Code 格式）或舊版規則物件，已略過此元素
PASS 3 壞元素 42 只略過：allow=["bash:ls（tool=bash, pattern=ls *）","Read files"] soft_deny=["Keep me"]；警告 1 筆：warning: settings 區段無法解析（fail-closed: 否）：/home/ubuntu/Workspace/ommd-sandbox/20261223-101307/D-044-home/.ommd/settings.json：autoMode.allow[1]：必須是字串（Claude Code 格式）或舊版規則物件，已略過此元素
PASS 3b 負向對照 autoMode="oops" → -p 啟動警告：warning: settings 區段無法解析（fail-closed: 否）：/home/ubuntu/Workspace/ommd-sandbox/20261223-101307/D-044-home/.ommd/settings.json：autoMode：必須是 JSON 物件，已略過
PASS 4 defaults 四分類皆字串陣列（共 5 條）；--label rm 剩 2 條且皆含 rm；config 舊格式輸入輸出為字串：["x（tool=read）"]
PASS 5 critique 請求內含字串規則 "soft_deny": ["D044-UNIQUE-SOFTDENY-RULE"]，輸出 D044-CRITIQUE-OK
  #6 分類器請求 1 次；含使用者規則的分類器請求 0 次；任何請求含規則 0 次；輸出：ommd: note: auto permission mode: tool calls that need approval (writes, shell commands) are decided by the permission classifier; denied or unverifiable calls are refused with the reason. Override: -
FAIL 6 auto mode 分類器被呼叫 1 次，但請求不含任何使用者 autoMode 規則（規則在執行期不生效）
```
（D-044 尚未驗收通過，不擋正式版）
### D-053（FAIL，exit 1）
```
受測執行檔：/tmp/regress-pin-_ft10r35/ommd；oh-my-moda-cli 0.10.0-rc.6
  HOME=/home/ubuntu/Workspace/ommd-sandbox/20261223-101307/D-053-home-2963121；oh-my-moda-cli 0.10.0-rc.6
PASS 1 add --scope local／預設 → ~/.ommd.json projects[cwd].mcpServers.{loc1,loc2}（keepMe 保留=["echo","echo",1]，perm=600）；./.mcp.json 不存在；~/.claude.json 不存在；list：loc1 local stdio ✓ echo loc2 local stdio ✓ echo 
FAIL 2 reset 後 loc1=loc1 local stdio ✓ echo （json approved=null）prj1=prj1 project stdio ⏸ Pending approval echo ｜reset=已重設此專案內 1 個 .mcp.json 伺服器的核准/拒絕狀態（/home/ubuntu/Workspace/ommd-sandbox/20261223-101307/D-053-home-2963121/.ommd.json）。 
PASS 3 add --transport http 寫入 {"type":"http","transport":null}；手寫 {type:http}→list=http get=http；舊 {transport:sse}→list=sse get=sse
PASS 4 --no-browser：印授權 URL、xdg-open 呼叫 0 次；未帶：xdg-open 呼叫 1 次，參數＝授權 URL（已嘗試以瀏覽器開啟授權 URL；完成授權後將重新導向的完整 URL 貼回這裡。…）
PASS 5 stub GET：GET /.well-known/oauth-authorization-server/as1 GET /.well-known/oauth-protected-resource/mcp-ok ；授權 URL 取自 authorization_endpoint：http://127.0.0.1:40707/as1/D053-DISCOVERED-authorize；404 伺服器退回 http://127.0.0.1:40707/mcp-404/oauth/authorize，stderr「OAuth metadata discovery 失敗（授權伺服器 http://127.0.0.1:40707/ 沒有提供 RFC 8414 metadata），改用 http://127.0.0.1:40707/mcp-404/oaut」
PASS 6 mcp add --transport ws rc=1、add wss:// rc=1，皆未寫入設定（「ommd mcp: 不支援 WebSocket 傳輸（transport='ws', target='ws://127.0.0.1:9/x'）：ommd mcp add 支援的傳輸」）
PASS 6a1 add-json websocket rc=1、設定沒有 bad
FAIL 6a2 訊息缺 unknown "type" 或 "ws"，實際：ommd mcp: invalid transport 'websocket': expected one of stdio, sse, http, ws 
PASS 6b1 add-json ws rc=1、設定沒有 ws1
PASS 6b2 訊息說明不支援 WebSocket：ommd mcp: ommd 尚未支援 WebSocket 傳輸（D-087） 
FAIL 6b3 訊息沒有伺服器名稱 ws1，實際：ommd mcp: ommd 尚未支援 WebSocket 傳輸（D-087） 
PASS 6c stdin 註冊 rc=0；list：piped local stdio ✓ true 
PASS 6d  http：rc=0 設定=有 get 傳輸=http； streamable-http：rc=0 設定=有 get 傳輸=http； sse：rc=0 設定=有 get 傳輸=sse；
INFO user scope：mcp add --scope user 寫入 ~/.claude.json；~/.claude.json 存在；-s 短旗標：MCP server 'u2' 已新增（scope=user, transport=stdio, 檔案：/home/ubuntu/Workspace/ommd-
```
（D-053 尚未驗收通過，不擋正式版）
### D-056（FAIL，exit 1）
```
    [c] stub model=（無請求）；畫面 Model 行：Model: (not set)；STUB-OK=no；400=no
FAIL c 互動預設=，-p 預設=
⏵⏵ (shift+tab to cycle) esc to interrupt 0 agents
ommd: no model configured. Available models reported by the endpoint /v1/models (availability not guaranteed):
  moda
  d056-env-model
  d056-settings-model
  d056-flag-model
Set a model with OMMD_MODEL, settings model.name, or --model.
[2K
[2K
────────────────────────────────────────────────────────────────────────────────
[32m❯ [0m/exit
────────────────────────────────────────────────────────────────────────────────
⏵⏵ (shift+tab to cycle) esc to interrupt 0 agents
Goodbye!
[?2004l    [d] stub model=d056-flag-model；畫面 Model 行：Model: d056-flag-model；STUB-OK=yes；400=no
PASS d --model 優先於 settings 與 OMMD_MODEL
    (a)(b)(d) 出現 model=moda=no；任一畫面含 400/Invalid model name=no
PASS e 無 model=moda 被 400 拒絕
```
### D-057（FAIL，exit 1）
```
INFO cc 對照：不帶旗標 → 檔案寫出=否｜tool_result=「Write to file: /home/ubuntu/Workspace/ommd-sandbox/20261223-101307/acc-d057/run-0A8eJ9/proj/d057-c.txt: Manual mode: per-call approval required — this call needs approval, but no permission prompt handler is configured (」
    [c] rc=0 主請求=2 分類器請求=0 tool_use=write tool_result=「{"success":true} 」
      | D057-DONE
PASS c acceptEdits：cwd 內 Write（write）放行，檔案內容 D057（對照組未寫出）｜tool_result=「{"success":true} 」
== e 互動模式（PTY）--permission-mode plan：狀態行
    [e] 審批提示：「Plan mode: write operatio」（回 n）
    [e] 狀態行：「────────────────────────────────────────────────────────────────────────────────────────────────────────────────────────────────────────────────────────────────❯ ──────────────────────────────────────」；/status 模式列：「────────────────────────────────────────────────────────────────────────────────────────────────────────────────────────────────────────────────────────────────❯ ──────────────────────────────────────────────────────────────────────────────」；檔案寫出=否；tool_result=「Permission denied (deny) for tool write: Write to file: /home/ubuntu/Workspace/ommd-sandbox/20261223-101307/acc-d057/run-0A8eJ9/proj/d057-e.txt: Plan mode: writ」
    [ec] 審批提示：「Manual mode: per-call approval 
」（回 n）
    [ec] 狀態行：「────────────────────────────────────────────────────────────────────────────────────────────────────────────────────────────────────────────────────────────────❯ ──────────────────────────────────────」；/status 模式列：「────────────────────────────────────────────────────────────────────────────────────────────────────────────────────────────────────────────────────────────────❯ ──────────────────────────────────────────────────────────────────────────────」；檔案寫出=否；tool_result=「Permission denied (deny) for tool write: Write to file: /home/ubuntu/Workspace/ommd-sandbox/20261223-101307/acc-d057/run-0A8eJ9/proj/d057-e.txt: Manual mode: pe」
FAIL e1 互動狀態行未顯示 plan：「────────────────────────────────────────────────────────────────────────────────────────────────────────────────────────────────────────────────────────────────❯ ──────────────────────────────────────」（對照不帶旗標：「────────────────────────────────────────────────────────────────────────────────────────────────────────────────────────────────────────────────────────────────❯ ──────────────────────────────────────」）
PASS e2 互動 --permission-mode plan 實際生效：Write 審批理由「Plan mode: write operatio」（不帶旗標為「Manual mode: per-call approval 
」），回 n 後未寫檔；與 -p b1 同為 Plan mode 理由（-p 無法詢問、直接拒絕）｜tool_result=「Permission denied (deny) for tool write: Write to file: /home/ubuntu/Workspace/ommd-sandbox/20261223-101307/acc-d057/run」
INFO e3 /status 模式列：plan 旗標「────────────────────────────────────────────────────────────────────────────────────────────────────────────────────────────────────────────────────────────────❯ ──────────────────────────────────────────────────────────────────────────────」；不帶旗標「────────────────────────────────────────────────────────────────────────────────────────────────────────────────────────────────────────────────────────────────❯ ──────────────────────────────────────────────────────────────────────────────」
== 疑點觀察（不判）
INFO D-073 -p 的 stderr 印「tool calls denied by default」的案：（a／c 實際已放行）
    [x70] rc=0 主請求=2 分類器請求=0 tool_use=bash tool_result=「{"status":0,"stderr":"","stdout":"hello\n"} 」
      | D057-DONE
INFO D-070 settings auto＋--permission-prompts auto（無 --permission-mode）→ 分類器請求 0 次、Bash 執行=是
  真實 HOME sha256 後：不存在 不存在
PASS H 真實 ~/.ommd/settings.json、~/.moda/auth.json sha256 前後一致（不存在 不存在）
  輸出：/home/ubuntu/Workspace/ommd-sandbox/20261223-101307/acc-d057/run-0A8eJ9/out
```
### D-059（FAIL，exit 1）
```
  stub=http://127.0.0.1:41165；HOME=/home/ubuntu/Workspace/ommd-sandbox/20261223-101307/D-059-home；oh-my-moda-cli 0.10.0-rc.6
  ommd rc=0；輸出：D059-DONE 
  stub 紀錄：
    {"key":"ok","stream":true,"n_assistant":0,"reply":"EnterPlanMode","tr":[]}
    {"key":"ok","stream":true,"n_assistant":1,"reply":"ExitPlanMode","tr":[{"is_error":true,"c":"Tool EnterPlanMode not found"}]}
    {"key":"ok","stream":true,"n_assistant":2,"reply":"D059-DONE","tr":[{"is_error":true,"c":"Tool ExitPlanMode not found"}]}
PASS 0 stub 依序回 EnterPlanMode→ExitPlanMode→文字（EnterPlanMode,ExitPlanMode,D059-DONE）
  find $HOME/.moda/plans：
FAIL 1 $HOME/.moda/plans 下找不到含標記的計畫檔
  全 HOME 搜尋含標記檔：
    /home/ubuntu/Workspace/ommd-sandbox/20261223-101307/D-059-home/.moda/sessions/9e86094f-91e7-48d7-8e60-55a785c50f4f.messages.jsonl
  ls -la <cwd>：
    total 8
    drwxrwxr-x 2 ubuntu ubuntu 4096 Dec 23 10:29 .
    drwxrwxr-x 3 ubuntu ubuntu 4096 Dec 23 10:29 ..
PASS 2 cwd 下無 `~` 目錄、無計畫檔
```
### D-065（FAIL，exit 1）
```
  [l-bypassPermissions] rc=0 工具數=18 PlanMode 工具=[]
  [l-dontAsk] rc=0 工具數=18 PlanMode 工具=[]
  [l-auto] rc=0 工具數=18 PlanMode 工具=[]
PASS 1a -p 六種權限模式的工具清單都不含兩工具
FAIL 1b SDK stream-json 輸入：rc=2 工具數=無請求 PlanMode=[]；error: unexpected argument '--input-format' found
  [hard ExitPlanMode] true|Tool ExitPlanMode not found
FAIL 2-ExitPlanMode 實際「true|Tool ExitPlanMode not found」；預期 is_error=true 且「No such tool available: ExitPlanMode. ExitPlanMode is disabled for this session, in subagents as well as here.」
  [hard EnterPlanMode] true|Tool EnterPlanMode not found
FAIL 2-EnterPlanMode 實際「true|Tool EnterPlanMode not found」；預期 is_error=true 且「No such tool available: EnterPlanMode. EnterPlanMode is disabled for this session, in subagents as well as here.」
  [plan] rc=0 stdout=PLAN-TEXT-D065 write→Write to file: PROBE.txt: Plan mode: write operations require approval before execution — this call needs approval, but no permission prompt handler is configured (--permission-prompts host without --
PASS 3 呼叫 ExitPlanMode 後寫入仍被 plan mode 擋下、檔案不存在、rc=0、stdout 為計畫文字
  [sub] subagent 工具數=18 PlanMode 工具=[]；硬呼叫：is_error=true Tool ExitPlanMode not found ；主迴圈：is_error=false {"agent_type":"general-purpose","output":"SUB-DONE","status":"completed","subagent_id":"455da467-82aa-66bb-221e-c3902ff5ed2e"} 
PASS 4 subagent 工具清單不含兩工具
  [tui] PlanMode 工具=[EnterPlanMode,ExitPlanMode]
    |     # Plan MARK-D065
    | Would you like to proceed? (↑/↓ to move, Enter to select)
    | ❯ 1. accept-auto    - Approve and switch to AcceptEdits mode
    |   2. accept-manual  - Approve and switch to Manual mode (approve each edit)
    |   3. keep-planning  - Keep planning, do not approve (return feedback to model)
PASS 5 互動模式仍提供兩工具，ExitPlanMode 顯示計畫審批選單
```
（D-065 尚未驗收通過，不擋正式版）
### D-088（FAIL，exit 1）
```
  [/review high] 送出後：背景提示 0.1s、hello 回覆 0.7s、審查回應 12.1s、完成提示 12.2s、通知回覆 12.3s；請求 審查 1／驗證 1／主 2
PASS 2a /review high：0.1s 出現「Running in the background as @review」（≤3 秒）
PASS 2b /review high：審查未完成時送出 hello，主對話請求與畫面回覆（0.7s）都早於審查回應（12.1s）
PASS 2c /review high：畫面顯示「Agent "/review" finished · 12s」與 findings
PASS 2d /review high：主對話請求含 1 則 task-notification：hello REPLY-TO-HELLO <task-notification> <task-id>review-1</task-id> <status>completed</status> <summary>Agent "/review" finished</summary> <result> Code review (high effort) of HEAD vs main (committed changes since 02d0c30ed6f3): 1. a.rs:1 — QA088-FINDING Suggested fix: remove panic </result> <usage><duration_ms>12066</duration_ms></usage> </task-notification>
PASS 2e /review high：未輸入任何字，主模型即自動回應通知（12.3s）
PASS 2f /review high：主對話請求與畫面都沒有審查 subagent 的 prompt 或原始中間輸出
PASS 2g /review high：第一個參數有生效（Code review (high effort)）
  [/code-review ultra] 送出後：背景提示 0.0s、hello 回覆 0.7s、審查回應 12.1s、完成提示 12.1s、通知回覆 12.3s；請求 審查 4／驗證 1／主 2
PASS 3a /code-review ultra：0.0s 出現「Running in the background as @code-review」（≤3 秒）
PASS 3b /code-review ultra：審查未完成時送出 hello，主對話請求與畫面回覆（0.7s）都早於審查回應（12.1s）
PASS 3c /code-review ultra：畫面顯示「Agent "/code-review" finished · 12s」與 findings
PASS 3d /code-review ultra：主對話請求含 1 則 task-notification：hello REPLY-TO-HELLO <task-notification> <task-id>code-review-1</task-id> <status>completed</status> <summary>Agent "/code-review" finished</summary> <result> Ultrareview (4 review agents + 1 verification agent) of HEAD vs main (committed changes since 02d0c30ed6f3): 1. a.rs:1 — QA088-FINDING [Security] Suggested fix: remove panic </result> <usage><duration_ms>12071</duration_ms></usage> </task-notification>
PASS 3e /code-review ultra：未輸入任何字，主模型即自動回應通知（12.3s）
PASS 3f /code-review ultra：主對話請求與畫面都沒有審查 subagent 的 prompt 或原始中間輸出
PASS 3g ultra 走 Ultrareview：Ultrareview (4 review agents + 1 verification agent)
  [-p /code-review] rc=0 用時 0.3s；請求 審查 0／主 1；stdout：REPLY-OTHER
FAIL 4 -p 沒有執行審查：審查請求 0 筆；主對話請求 1 筆，最後訊息「/code-review」；0.3 秒結束、stdout「REPLY-OTHER」
INFO obs 審查期間畫面最後幾行（FR-276-11 背景任務列）： ──────────────────────────────────────────────────────────────────────────────────────────────────────────────────────── ⏎ ❯ ⏎ ──────────────────────────────────────────────────────────────────────────────────────────────────────────────────────── ⏎ /home/ubuntu/Workspace/ommd-sandbox/20261223-101307/acc-D-088-3311904/cr/proj feat moda ctx 0% ⏎ ⏵⏵ (shift+tab to cycle) esc to interrupt 0 agents
  產物：/home/ubuntu/Workspace/ommd-sandbox/20261223-101307/acc-D-088-3311904
```
### D-094（FAIL，exit 1）
```
PASS AC-115-07a https://*.untrusted.example.com/*：隱藏 ['a', 'a8443']、仍列出 ['evil']（預期隱藏 ['a', 'a8443']；無規則時列出 3/3）rc=0
PASS AC-115-07b https://staging.example.com/*：隱藏 ['st']、仍列出 ['st8443']（預期隱藏 ['st']；無規則時列出 2/2）rc=0
PASS AC-115-07c *://staging.example.com:*/*：隱藏 ['st', 'st8443']、仍列出 []（預期隱藏 ['st', 'st8443']；無規則時列出 2/2）rc=0
PASS AC-115-07d https://Staging.Example.com/*（host 大小寫）：隱藏 ['st']、仍列出 ['st8443']（預期隱藏 ['st']；無規則時列出 2/2）rc=0
PASS AC-115-08 serverCommand 精確比對，env 不比對：隱藏 ['diffenv', 'same']、仍列出 ['extra', 'no-y']（預期隱藏 ['diffenv', 'same']；無規則時列出 4/4）rc=0
PASS AC-115-09d serverName "${X}"（X=real）只比對字面值：隱藏 ['${X}']、仍列出 ['real']（預期隱藏 ['${X}']；無規則時列出 2/2）rc=0
PASS AC-115-09c 啟動環境 MCP_HOST=a、專案 env MCP_HOST=b：隱藏 ['ha']、仍列出 ['hb']（預期隱藏 ['ha']；無規則時列出 2/2）rc=0
PASS AC-115-09a serverCommand ["${HOME}/bin/server"]：隱藏 ['A', 'B']、仍列出 ['other']（預期隱藏 ['A', 'B']；無規則時列出 3/3）rc=0
PASS AC-115-09b https://${MCP_HOST:-blocked.example.com}/*，MCP_HOST 未設：隱藏 ['blk']、仍列出 ['ok']（預期隱藏 ['blk']；無規則時列出 2/2）rc=0
INFO AC-115-06/user rc=1 含路徑=False「Error: user settings: deniedMcpServers[0]: expected an object {"serverName": ...} or {"serverUrl": ...}, got "name:example" 」
INFO AC-115-06/claude_user rc=1 含路徑=False「Error: user settings: deniedMcpServers[0]: expected an object {"serverName": ...} or {"serverUrl": ...}, got "name:example" 」
INFO AC-115-06/project rc=1 含路徑=False「Error: project settings: deniedMcpServers[0]: expected an object {"serverName": ...} or {"serverUrl": ...}, got "name:example" 」
PASS AC-115-09c-p 同上，-p 行程內模型呼叫 mcp list_servers：「{"servers":[{"command":null,"name":"hb","url":"https://b.example.com/api"}],"source":"--mcp-config","strict_mcp_config":false}」
PASS AC-115-06f [{serverCommand:[node,server.js]}] 正常載入：mcp list rc=0 列出 ['x']；-p rc=0「STUB-DONE」
INFO FR-115-12/managed env 規則 https://${MCP_HOST:-zz.example.com}/*，MCP_HOST=a.example.com 由 managed settings 的 env 提供（預期 ha 隱藏）：mcp list 列出 ['ha', 'hb']；-p list_servers 列出 ['ha', 'hb']
INFO FR-115-12/user env 規則 https://${MCP_HOST}/*，MCP_HOST=a.example.com 由 user settings 的 env 提供（預期 ha 隱藏）：mcp list 列出 ['ha', 'hb']；-p list_servers 列出 ['ha', 'hb']
INFO FR-115-10/443 規則 https://staging.example.com/* 對 https://staging.example.com:443/api（預期隱藏）：仍列出
INFO FR-115-10/dot 規則 https://staging.example.com/* 對 https://staging.example.com./api（預期隱藏）：仍列出
PASS 補1 被 serverCommand 拒絕的 server 是否被啟動=False；無規則對照=True；拒絕時模型收到「{"servers":[],"source":null,"strict_mcp_config":false} {"error":"MCP server 'loc' is not configured; pass --mcp-config <file> listing it to enable it"}」
  產物：/home/ubuntu/Workspace/ommd-sandbox/20261223-101307/acc-D-094-3344662
```
（D-094 尚未驗收通過，不擋正式版）
### D-095（FAIL，exit 1）
```
PASS 3/grep permissions.deny [grep]：互動「permission denied by settings: Grep 命中 deny 規則 "grep"」不詢問；-p「permission denied by settings: Grep 命中 deny 規則 "grep"」
PASS 3/read permissions.deny [read]：互動「permission denied by settings: Read(/home/ubuntu/Workspace/ommd-sandbox/20261223-101307/acc-D-095-3352139/d-read/proj/f.txt) 命中 deny 規則 "read"」不詢問；-p「permission denied by settings: Read(/home/ubuntu/Workspace/ommd-sandbox/20261223-101307/acc-D-095-3352139/dp-read/proj/f.txt) 命中 deny 規則 "read"」
PASS 3/todowrite permissions.deny [todowrite]：互動「permission denied by settings: todowrite 命中 deny 規則 "todowrite"」不詢問；-p「permission denied by settings: todowrite 命中 deny 規則 "todowrite"」
PASS 2/ExitWorktreeTool 互動 Manual：詢問（含 Manual mode 原因=True）；答 n 後結果「Permission denied (deny) for tool ExitWorktreeTool: Execute tool: ExitWorktreeTool: Manual mode: per-call appr」；副作用 []
PASS 2/bash-y bash 答 y 後執行（對照，證明標記有效）：詢問，副作用 ['bash']
PASS 3/Agent permissions.deny [Agent]：互動「permission denied by settings: Agent 命中 deny 規則 "Agent"」不詢問；-p「permission denied by settings: Agent 命中 deny 規則 "Agent"」
FAIL 3/create_subagent permissions.deny [create_subagent]：互動「{"agent_type":"general-purpose","isolation":"none","status":"idle","subagent_id":"50eef99d-f8d2-73ff-b54a-c6b6f245be36"}」不詢問；-p「{"agent_type":"general-purpose","isolation":"none","status":"idle","subagent_id":"2307b820-ee8d-9ef0-00b8-572a9f77ec76"}」
PASS 4/todowrite permissions.ask [todowrite] 優先於免權限屬性：詢問
FAIL 3/terminate_subagent permissions.deny [terminate_subagent]：互動「{"error":"Subagent not found: 00000000-0000-4000-8000-000000000000"}」不詢問；-p「{"error":"Subagent not found: 00000000-0000-4000-8000-000000000000"}」
FAIL 3/list_subagents permissions.deny [list_subagents]：互動「{"subagents":[]}」不詢問；-p「{"subagents":[]}」
FAIL 3/get_subagent permissions.deny [get_subagent]：互動「{"error":"Subagent not found: 00000000-0000-4000-8000-000000000000"}」不詢問；-p「{"error":"Subagent not found: 00000000-0000-4000-8000-000000000000"}」
PASS 4/read permissions.ask [read] 優先於免權限屬性：詢問
PASS 1/-p -p Manual 免權限工具沒有被權限擋下：read「{"content":"QA-DATA\n"}」；glob「{"files":["f.txt"]}」；grep「{"matches":["/home/ubuntu/Workspace/ommd-sandbox/20261223-101307/acc-D-095-3352139/p-grep/」；todowrite「{"content":"qa-todo","id":"1","operation":"create","status":"pending","todos":[{"completed」；Agent「{"agent_type":"general-purpose","output":"SUB-DONE","status":"completed","subagent_id":"0e」；create_subagent「{"agent_type":"general-purpose","isolation":"none","status":"idle","subagent_id":"b8ce6bf0」；list_subagents「{"subagents":[]}」；get_subagent「{"error":"Subagent not found: 00000000-0000-4000-8000-000000000000"}」；terminate_subagent「{"error":"Subagent not found: 00000000-0000-4000-8000-000000000000"}」
PASS 2/-p -p Manual 需權限工具仍被擋：bash 擋=True「Execute bash command: touch /home/ubuntu/Workspace/ommd-sandbox/20261223-101307/acc-D-095-」；write 擋=True「Write to file: /home/ubuntu/Workspace/ommd-sandbox/20261223-101307/acc-D-095-3352139/p-wri」；edit 擋=True「Edit file: /home/ubuntu/Workspace/ommd-sandbox/20261223-101307/acc-D-095-3352139/p-edit/pr」；webfetch 擋=True「Execute tool: webfetch: Manual mode: per-call approval required — this call needs approval」；memory 擋=True「Execute tool: memory: Manual mode: per-call approval required — this call needs approval, 」；fs 擋=True「Execute tool: fs: Manual mode: per-call approval required — this call needs approval, but 」；mcp 擋=True「Execute tool: mcp: Manual mode: per-call 
INFO 3/create_subagent deny [create_subagent]：工具有給模型=True；結果「{"agent_type":"general-purpose","isolation":"none","status":"idle","subagent_id":"a6127796-db6c-429c-370d-5b38」；stderr「warning: permission rule not in effect: 'create_subagent' (layer: user, source: <ROOT>/o1/home/.ommd/settings.json): 未知工具 'create_subagent'；已知工具：bash, read, write, edit, fs, glob, grep, webfetch, memory, agent, task, multiedit, notebookedit, notebookread, ls, websearch, skill, slashcommand, todowrite, killbash, bashoutput, enter」
INFO 3/create_subagent deny [*]：工具有給模型=True；結果「{"agent_type":"general-purpose","isolation":"none","status":"idle","subagent_id":"84854302-656b-3f78-45f5-c7dc」；stderr「warning: permission rule not in effect: '*' (layer: user, source: <ROOT>/o3/home/.ommd/settings.json): 規則缺少工具名稱（'*' 不是已知工具）；請改為 'Bash(* *)' 之類含工具前綴的形式; 此規則不生效，請修正或移除後重新啟動」
INFO 3/create_subagent deny [Agent]：工具有給模型=True；結果「{"agent_type":"general-purpose","isolation":"none","status":"idle","subagent_id":"453198fc-db91-9688-a710-7c41」；stderr「」
INFO 3/create_subagent --disallowed-tools create_subagent：工具有給模型=True；結果「{"agent_type":"general-purpose","isolation":"none","status":"idle","subagent_id":"070c8ac1-7c32-816b-9620-b9ef」；stderr「ommd: warning: --disallowed-tools: ignoring 'create_subagent': 未知工具 'create_subagent'；已知工具：bash, read, write, edit, fs, glob, grep, webfetch, memory, agent, task, multiedit, notebookedit, notebookread, ls, websearch, skill, slashcommand, todowrite, killbash, bashoutput, enterplanmode, enterworktree, exitplanmode, exitreeworktree」
INFO 工具 模型實際收到的內建工具：['Agent', 'EnterPlanMode', 'EnterWorktreeTool', 'ExitPlanMode', 'ExitWorktreeTool', 'bash', 'create_subagent', 'edit', 'fs', 'get_subagent', 'glob', 'grep', 'list_subagents', 'mcp', 'memory', 'read', 'terminate_subagent', 'todowrite', 'webfetch', 'write']
  產物：/home/ubuntu/Workspace/ommd-sandbox/20261223-101307/acc-D-095-3352139
```
（D-095 尚未驗收通過，不擋正式版）
### D-159（FAIL，exit 1）
```
  ROOT=/home/ubuntu/Workspace/ommd-sandbox/20261223-101307/acc-D-159-3487499；oh-my-moda-cli 0.10.0-rc.6
PASS 1 /output-style concise 寫入 settings.local.json：outputStyle=Concise
PASS 2 /output-style 指令沒有送給模型：指令期間請求 0、0 則，後續訊息含指令文字=False
PASS 3 stub 收到切換後的下一則請求=True
FAIL 4 切到 Concise 後，下一則請求的 system prompt 含 Concise 區段=False
FAIL 5 切回 Default 後，下一則請求不含 Concise 區段：收到請求=True、含區段=False、前提（切換後曾含區段）=False；outputStyle=Default
INFO 畫面 /home/ubuntu/Workspace/ommd-sandbox/20… │ │ Model: moda │ ╰────────────────────────────────────────────────────────────╯ > /output-style concise Output style switched to Concise. Takes effect on the next message. > QA-CONCISE-NEXT hello ● STUB-DONE ✻ Fueled for 0s · done 10:37 AM > /output-style default Output style switched to Default. Takes effect on the next message. > QA-DEFAULT-NEXT hello ● STUB-DONE ✻ Fueled for 0s · done 10:37 AM ──────────────────────────────────────────────────────────────────────────────────────────────────────────────────────── ❯ ──────────────────────────────────────────────────────────────────────────────────────────────────────────────────────── /home/ubuntu/Workspace/ommd-sandbox/20261223-101307/acc-D-159-3487499/tui/proj probe moda ctx 0% ⏵⏵ (shift+tab to cycle) esc to interrupt 0 agents
  產物：/home/ubuntu/Workspace/ommd-sandbox/20261223-101307/acc-D-159-3487499
```
（D-159 尚未驗收通過，不擋正式版）
### qa_lib（FAIL，exit 1）
```
Traceback (most recent call last):
  File "/home/ubuntu/Workspace/oh-my-moda/oh-my-moda/tests/acceptance/qa_lib.py", line 18, in <module>
    SB, BIN, HERE, ID = sys.argv[1:5]
    ^^^^^^^^^^^^^^^^^
ValueError: not enough values to unpack (expected 4, got 2)
```
（qa_lib 尚未驗收通過，不擋正式版）
### REBRAND-oh-my-jet-1（FAIL，exit 1）
```
PASS 1 產品顯示名稱為 oh my jet（歡迎畫面），三處輸出無「oh my moda」
PASS 2 歡迎框：Welcome to oh my jet!
  | ╭────────────────────────────────────────────────────────────╮
  | │ Welcome to oh my jet!                                      │
  | │                                                            │
  | │ Current directory: /home/ubuntu/Workspace/ommd-sandbox/20… │
  | │ Model: (not set)                                           │
  | ╰────────────────────────────────────────────────────────────╯
FAIL 3 --version 無 oh my jet：oh-my-moda-cli 0.10.0-rc.6
FAIL 4 --help 全文（386 行）無 oh my jet；首行：Usage: ommd [OPTIONS] [PROMPT]... [COMMAND]
fatal: Not a valid object name 
FAIL 5 tag= Release 標題「To get started with GitHub CLI, please run:  gh auth login
Alternatively, populate the GH_TOKEN environment variable with a GitHub API authentication token.」；changelog=無 最新條目「無」
FAIL 6 oh-my-moda/docs/usage.md（125 行，標題「# ommd 使用指南」）無 oh my jet
PASS 7 執行檔名維持 ommd
PASS 8 真實設定／認證檔 sha256 不變
```
（REBRAND-oh-my-jet-1 尚未驗收通過，不擋正式版）
### SA-001（FAIL，exit 1）
```
│ Welcome to oh my jet!                                      │
│                                                            │
│ Current directory: /home/ubuntu/Workspace/ommd-sandbox/20… │
│ Model: NVIDIA-Nemotron-3-Super-120B-A12B                   │
╰────────────────────────────────────────────────────────────╯
Search for lines containing 'ap' in the file test_grep.txt using Grep tool
ommd: model endpoint 127.0.0.1 returned HTTP 402: {"type":"error","error":{"type":"api_error","message":"litellm.APIError: APIError: Hosted_vllmException - {\"status\":\"error\",\"message\":\"錢包餘額不足，請至 iService 確認錢包餘額，若已加值完成請等待作業完成\",\"code\":\"Insuf
Goodbye!
FAIL 7 擷取網頁內容
0.10.0-rc.6
Type /help for available commands.
╭────────────────────────────────────────────────────────────╮
│ Welcome to oh my jet!                                      │
│                                                            │
│ Current directory: /home/ubuntu/Workspace/ommd-sandbox/20… │
│ Model: NVIDIA-Nemotron-3-Super-120B-A12B                   │
╰────────────────────────────────────────────────────────────╯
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
[2m2026-12-23T02:42:52.198415Z[0m [35mTRACE[0m [2mommd::app[0m[2m:[0m Verbose mode enabled
[2m2026-12-23T02:42:52.535370Z[0m [35mTRACE[0m [2mhyper_util::client::legacy::pool[0m[2m:[0m checkout waiting for idle connection: ("http", 127.0.0.1:4000)
[2m2026-12-23T02:42:52.535423Z[0m [34mDEBUG[0m [2mreqwest::connect[0m[2m:[0m starting new connection: http://127.0.0.1:4000/
[2m2026-12-23T02:42:52.535448Z[0m [35mTRACE[0m [2mhyper_util::client::legacy::connect::http[0m[2m:[0m Http::connect; scheme=Some("http"), host=Some("127.0.0.1"), port=Some(Port(4000))
[2m2026-12-23T02:42:52.535467Z[0m [34mDEBUG[0m [2mhyper_util::client::legacy::connect::http[0m[2m:[0m connecting to 127.0.0.1:4000
PASS 5 verbose模式輸出較長（正常：117 字元 vs verbose：2436 字元）
```
### SA-039（FAIL，exit 1）
```
  stub=http://127.0.0.1:43035；HOME=/home/ubuntu/Workspace/ommd-sandbox/20261223-101307/SA-039-home-104307-3744914；oh-my-moda-cli 0.10.0-rc.6
  rc=0；子代理請求=1；轉發事件數=1
  轉發事件（前 3 筆）：
    {"message":{"content":[{"text":"SA039-SUB-TEXT hello from subagent","type":"text"}],"model":"","parent_tool_use_id":"toolu_sa039_main","role":"assistant","stop_reason":"end_turn","usage":{"input_tokens":3,"output_tokens":2}},"parent_tool_use_id":"toolu_sa039_main","session_id":"5878be2c-74fd-4988-977b-460fa163de5c","type":"assistant"}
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
FAIL S2-A cwd=repo/oh-my-moda → 實際落點：/home/ubuntu/Workspace/ommd-sandbox/20261223-101307/.qa-hloc.RlxPhO/repo/oh-my-moda/QA-HLOC-A.md
/home/ubuntu/Workspace/ommd-sandbox/20261223-101307/.qa-hloc.RlxPhO/repo/oh-my-moda/QA-HLOC-A.md
FAIL S2-B cwd=repo-wt/feat/oh-my-moda → 實際落點：/home/ubuntu/Workspace/ommd-sandbox/20261223-101307/.qa-hloc.RlxPhO/repo-wt/feat/oh-my-moda/QA-HLOC-B.md
/home/ubuntu/Workspace/ommd-sandbox/20261223-101307/.qa-hloc.RlxPhO/repo-wt/feat/oh-my-moda/QA-HLOC-B.md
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
PASS 4a 產生目錄 /home/ubuntu/Workspace/ommd-sandbox/20261223-101307/.claude/skills/my-test-plugin 存在
PASS 4b manifest 檔案存在
PASS 4c manifest 是合法 JSON
PASS 5 plugin uninstall 子命令被接受（非 exit 2）
FAIL 5a 外掛目錄仍然存在
PASS 5b plugin list 不列出已卸載的外掛
```
（SA-063 尚未驗收通過，不擋正式版）
### SA-066（FAIL，exit 1）
```
        [y] 使用此伺服器  [a] 使用本專案所有 .mcp.json 伺服器  [N] 不使用
      選擇 [y/a/N]: /exit
      此專案的 .mcp.json 有新的 MCP 伺服器：'proj-yes'（true ）
        [y] 使用此伺服器  [a] 使用本專案所有 .mcp.json 伺服器  [N] 不使用
      選擇 [y/a/N]: 0.10.0-rc.6
      Type /help for available commands.
      ╭────────────────────────────────────────────────────────────╮
      │ Welcome to oh my jet!                                      │
      │                                                            │
      │ Current directory: /home/ubuntu/Workspace/ommd-sandbox/20… │
      │ Model: stub-model                                          │
      ╰────────────────────────────────────────────────────────────╯
      ────────────────────────────────────────────────────────────────────────────────
      ❯ 
  [6] 狀態已清除=no；啟動時重新詢問=yes
FAIL 6 狀態清除=no、下次啟動重新詢問=yes
  [6r] 首次啟動詢問=["proj-no", "proj-yes"]；回答後 list：proj-no project stdio ⏸ Pending approval true|proj-yes project stdio ✓ true|
  [6r] 重啟詢問=[]；reset rc=0：已重設此專案內 2 個 .mcp.json 伺服器的核准/拒絕狀態（/home/ubuntu/Workspace/ommd-sandbox/20261223-101307/acc-sa066/home/.ommd.json）。
  [6r] reset 後 list：proj-no project stdio ⏸ Pending approval true|proj-yes project stdio ⏸ Pending approval true|；再啟動詢問=["proj-no", "proj-yes"]
PASS 6r 回答過的核准與拒絕都會記住；reset 後全部清除，下次啟動重新詢問兩個伺服器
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
### SA-078（FAIL，exit 1）
```
  [model]  0 個模型請求
  [startup dir] drwxrwxr-x 2 ubuntu ubuntu 4096 Dec 23 10:48 .|drwxrwxr-x 3 ubuntu ubuntu 4096 Dec 23 10:48 ..|
---- 情境 bad（mode=mismatch）exit=1 耗時=0.20s
  [stdout] 
  [stderr] warning: --print with a value is deprecated; use 'ommd -p "<prompt>"' instead (removal planned for 0.3.0)|Error: failed to download startup files|
  [proxy]  PROXY CONNECT www.rust-lang.org:443 HTTP/1.1|TLS GET /logos/rust-logo-512x512.png HTTP/1.1|
  [model]  0 個模型請求
  [startup dir] drwxrwxr-x 2 ubuntu ubuntu 4096 Dec 23 10:48 .|drwxrwxr-x 3 ubuntu ubuntu 4096 Dec 23 10:48 ..|
FAIL 1 AC-021-01 無 fixture，成功情境無法執行
PASS 2 AC-021-02 404／CONNECT 502／connection refused 三情境皆輸出 'Error: failed to download startup files'，exit=1/1/1
PASS 3 AC-021-03 HTTP 404 情境 server 收到 GET 3 次、CONNECT 502 情境收到 CONNECT 3 次，之後報錯 exit=1/1
FAIL 4 AC-021-04 相符 sha=無；不符情境 exit=1，檔案存在？否
INFO 4 AC-021-04 SHA 不符情境 server 收到 GET 1 次（原始碼 startup.rs:131-137 不符即 bail、不重試）；預期值為編譯時常數 startup.rs:11，無設定入口
INFO 5 NFR-021-02 失敗訊息是否為 JSON：404 情境輸出『warning: --print with a value is deprecated; use 'ommd -p "<prompt>"' instead (removal planned for 0.3.0)|Error: failed to download startup files|』
INFO 6 NFR-021-04 成功情境前 $HOME/.ommd/startup 不存在，執行後：ls: cannot access '/home/ubuntu/Workspace/ommd-sandbox/20261223-101307/run-20261223-104841-4046967/ok/home/.ommd/startup': No such file or directory
/home/ubuntu/Workspace/oh-my-moda/oh-my-moda/tests/acceptance/SA-078.sh: line 208: /home/ubuntu/Workspace/ommd-sandbox/20261223-101307/run-20261223-104841-4046967/ok/model.log: No such file or directory
INFO 7 --print "test" 提示未送模型：各情境模型 stub 請求數 ok=- nf=0 bad=0
INFO 8 成功／404 耗時（秒）：ok=- nf=0.33 refused=0.07
INFO 9 真實 ~/.ommd/settings.json、~/.moda/auth.json mtime/size 前後不變（未讀內容）
EXIT=1
```
### SA-082（FAIL，exit 1）
```
  ROOT=/home/ubuntu/Workspace/ommd-sandbox/20261223-101307/acc-SA-082-4058358；oh-my-moda-cli 0.10.0-rc.6
PASS 1 `ommd --bg "<prompt>"` → rc=0、輸出：Background mode started ]0;qaone\0.10.0-rc.6 Type /help for available commands. ╭────────────────────────────────────────────────────────────╮ │ Welcome to oh my jet! │ │ │ │ Current directory: /hom；stub 收到 1 則；`ommd agents` rc=0、該列：- ID: a21e9c54 Name: Some("qaone") Status: running PID: 4058500 Created: 1797994148 CWD: /home/ubuntu/Workspace/ommd-sandbox/20261223-101307/acc-SA-082-4058358/a1/proj
INFO 0 建立方式試驗：--bg：rc=0、agents 有列出=True → 2～5 採用 --bg
PASS 4a 工作階段的行程已結束（agents 狀態=exited），`rm b1819bcf` → rc=0 Removed session b1819bcf；agents 還有列出=False
FAIL 4b 移除後 `--resume b1819bcf -p QA-MORE` → rc=2 Error: invalid session id format (expected UUID or an existing session name): b1819bcf；送出的請求帶原對話=False
PASS 3a `stop a1ae7a47` → rc=0 Stopped session a1ae7a47；agents 狀態=stopped；背景行程已結束=True（停止前 2 個）
PASS 2 執行中 `logs 84eda040` → rc=0 ]0;qalog\0.10.0-rc.6 Type /help for available commands. ╭────────────────────────────────────────────────────────────╮ │ Welcome to oh my jet! │ │ │ │ Current directory: /home/ubuntu/Workspace/ommd-sandbox/20… │ │ Mode，之後狀態=running、行程 2→2 個；回覆完成後 `logs` 含回覆 REPLY-QA-HOLD-2=True：rc=0 ]0;qalog\0.10.0-rc.6 Type /help for available commands. ╭────────────────────────────────────────────────────────────╮ │ Welcome to oh my jet! │ │ │ │ Current directory: /home/ubuntu/Workspace/ommd-sandbox/20… │ │ Mode；同一回覆出現在工作階段的終端輸出=True
INFO 4c 改以名稱 `--resume qarm` → rc=0 REPLY-QA-NAME Session: c59f6bb9-f12e-4cf9-adb8-12595ce04c53 (loaded)；帶原對話=True（對話檔是否保留的佐證）
PASS 3b `attach a1ae7a47`（tmux）→ 出現輸入提示=True、接回後的輸入送到模型且帶原對話=True、結束碼=0；畫面：moda │ ╰────────────────────────────────────────────────────────────╯ > QA-ATT ● REPLY-QA-ATT ✻ Navigated for 0s · done 10:49 AM > /exit Goodbye! Pane is dead (status 0, Wed Dec 23 10:49:11 2026)
FAIL 5a 兩個執行中、一個已停止，`respawn --all` → rc=2 error: unexpected argument '--all' found tip: to pass '--all' as a value, use '-- --all' Usage: ommd respawn [OPTIONS] [ID] For more information, try '--help'.；（狀態, 請求數）前={'qax': ('running', 1), 'qay': ('running', 1), 'qaz': ('stopped', 1)} 後={'qax': ('running', 1), 'qay': ('running', 1), 'qaz': ('stopped', 1)}；新行程 0 個；已停止者不變=True
FAIL 5b `respawn --all 437e9d88` → rc=2 error: unexpected argument '--all' found tip: to pass '--all' as a value, use '-- --all' Usage: ommd respawn [OPTIONS] [ID] For more information, try '--help'.；新請求 0 則（前提：單獨 `respawn --all` 可用=False）
FAIL 5c 只剩已停止者時 `respawn --all` → rc=2 error: unexpected argument '--all' found tip: to pass '--all' as a value, use '-- --all' Usage: ommd respawn [OPTIONS] [ID] For more information, try '--help'.
INFO 5d 另有 `background respawn --all` → rc=0 Respawned session b0283403 (pid 4066082) with ommd 0.10.0-rc.6 Respawned session a892f6f0 (pid 4066114) with ommd 0.10.0-rc.6 Respawned session 437e9d88 (pid 4066144) with ommd 0.10.0-rc.6；三個都已停止時（狀態, 請求數）前={'qax': ('stopped', 1), 'qay': ('stopped', 1), 'qaz': ('stopped', 1)} 後={'qax': ('running', 2), 'qay': ('running', 2), 'qaz': ('running', 2)}
PASS 6a `attach nonexistent-id` → rc=1 Error: background session "nonexistent-id" not found
PASS 6b FR-062-07 其餘子命令：logs rc=1 Error: background session "nonexistent-id" not found；stop rc=1 Error: background session "nonexistent-id" not found；kill rc=1 Error: background session "nonexistent-id" not found；rm rc=1 Error: background session "nonexistent-id" not found；respawn rc=1 Error: background session "nonexistent-id" not found
  產物：/home/ubuntu/Workspace/ommd-sandbox/20261223-101307/acc-SA-082-4058358
```
（SA-082 尚未驗收通過，不擋正式版）
### SA-083（FAIL，exit 1）
```
  ROOT=/home/ubuntu/Workspace/ommd-sandbox/20261223-101307/acc-SA-083-4070627；oh-my-moda-cli 0.10.0-rc.6
PASS 1 沒有外掛時 `plugin list` → rc=0 No plugins installed
PASS 3 第 3 行有語法錯誤的 marketplace.json → rc=1 Error: PLG_VALIDATE_JSON '<檔>' 語法錯誤（line 3, column 21）：expected value at line 3 column 21；改正後 → rc=0 ✓ '<檔>' is a valid manifest
PASS 4a `init my-test-plugin` rc=0；~/.claude/skills/my-test-plugin/ 存在=True；manifest={'name': 'my-test-plugin', 'version': '0.1.0', 'description': 'A plugin for ommd', 'author': 'Unknown'}；`validate <目錄>` → rc=0 ✓ Plugin '<目錄>' is valid Found 1 skill(s)
PASS 2a `install qa-mkt-plugin@qa-mkt` → rc=0 註冊外掛 'qa-mkt-plugin'（來源：qa-mkt） 外掛 'qa-mkt-plugin' 已安裝並啟用 warning: 已從 ~/.claude/settings.json 讀取後備設定；請改用 ~/.ommd/settings.json（或 OMMD_SETTINGS_FILE 指定路徑）；list 的狀態依序（安裝、停用×2、啟用×2）=['enabled', 'disabled', 'disabled', 'enabled', 'enabled']；disable rc=0、disable rc=0、enable rc=0、enable rc=0
FAIL 2b 外掛確實取自 marketplace：`marketplace add <目錄>` → rc=2 error: unrecognized subcommand 'add' Usage: ommd plugin marketplace [OPTIONS] <COMMAND> For more information, try '--help'.；HOME 內的外掛內容 0 檔；list：- qa-mkt-plugin (v) [enabled] source=qa-mkt
FAIL 2c FR-063-01 marketplace 沒有的外掛要報錯且不註冊：`install no-such-plugin@qa-mkt` → rc=0 註冊外掛 'no-such-plugin'（來源：qa-mkt） 外掛 'no-such-plugin' 已安裝並啟用 warning: 已從 ~/.claude/settings.json 讀取後備設定；請改用 ~/.ommd/settings.json（或 OMMD_SETTINGS_FILE 指定路徑），list：- no-such-plugin (v) [enabled] source=qa-mkt；`install no-such-two` → rc=0 註冊外掛 'no-such-two'（來源：default） 外掛 'no-such-two' 已安裝並啟用 warning: 已從 ~/.claude/settings.json 讀取後備設定；請改用 ~/.ommd/settings.json（或 OMMD_SETTINGS_FILE 指定路徑），list：- no-such-two (v) [enabled] source=default
FAIL 4b 建立後下次啟動，預設設定 `/skill available` → /skill available No skills installed (searched: ) ❯ /home/ubuntu/Workspace/ommd-sandbox/20261223-101307/acc-SA-083-4070627/a4/proj probe moda ctx 0% ⏵⏵ (shift+tab to cycle) esc to interrupt 0 agents；`plugin list`：沒有列出（對照：settings 的 skills.paths 指到同一目錄時看得到=True）
PASS 5a 移除前 list：- my-test-plugin (v) [enabled] source=default；`uninstall my-test-plugin` → rc=0 已移除外掛 'my-test-plugin' 及其技能目錄與註冊資訊；移除後 list：無；目錄仍存在=False
PASS 5b 同一設定（skills.paths）下新工作階段：移除前看得到=True，移除後 → /skill available No skills installed (searched: /home/ubuntu/Workspace/ommd-sandbox/20261223-101307/acc-SA-083-4070627/a4/home/.claude/skills) ❯ /home/ubuntu/Workspace/ommd-sandbox/20261223-101307/acc-SA-083-4070627/a4/proj probe moda ctx 0% ⏵⏵ (shift+tab to cycle) esc to interrupt 0 agents
INFO 5c 再移除一次 → rc=1 Error: PLG_UNINSTALL_NOT_FOUND 找不到外掛 'my-test-plugin'
  產物：/home/ubuntu/Workspace/ommd-sandbox/20261223-101307/acc-SA-083-4070627
```
（SA-083 尚未驗收通過，不擋正式版）
### SA-085（FAIL，exit 1）
```
Last update attempt: not recorded — ommd update does not keep an attempt log
Managed settings (remote): not fetched — ommd has no remote managed settings service
Organization policy: not configured — no managed settings file at /etc/oh-my-moda/managed-settings.json

API connectivity
- Not tested: CLAUDE_CODE_DISABLE_NONESSENTIAL_TRAFFIC is set

Remote Control
Remote Control requires authorized keys in OMMD_REMOTE_KEYS or ~/.config/ommd/remote-authorized-keys.
- Listener: not running (127.0.0.1:15001)
- Authorized keys: not configured
- Subscription verification: not configured — ommd has no subscription service
- Feature flags: none — ommd has no feature-flag service

This machine
- Shell start, without startup files: 6 ms (fastest of 3 runs of /bin/bash --version)

No installation issues found.

To re-check after changing settings or environment, run ommd doctor again.
```
（SA-085 尚未驗收通過，不擋正式版）
### SA-086（FAIL，exit 1）
```
  ROOT=/home/ubuntu/Workspace/ommd-sandbox/20261223-101307/acc-SA-086-4079289；oh-my-moda-cli 0.10.0-rc.6
FAIL 4a websocket：rc=1「ommd mcp: invalid transport 'websocket': expected one of stdio, sse, http, ws」；設定檔沒有 bad
FAIL 4b ws（過渡期條文）：rc=1「ommd mcp: ommd 尚未支援 WebSocket 傳輸（D-087）」；設定檔沒有 ws1
PASS 4c stdin：rc=0「MCP server 'piped' 已透過 add-json 註冊（scope=local, transport=stdio, 檔案：/home/ubuntu/Workspace/ommd-sandbox/20261223-101307/acc-SA-086-4079289/a4/home/.ommd.json（pr」；設定 command=true；list 列「piped local stdio ✓ true」
PASS 1 add rc=0「MCP server 'test-stdio' 已新增（scope=local, transport=stdio, 檔案：/home/ubuntu/Workspace/ommd-sandbox/20261223-101307/acc-SA-086-4079289/a1/home/.ommd.json（projects./home/ubuntu/Workspace/ommd-sandbox/20261223-101307/acc-SA-0」；list rc=0 列「test-stdio local stdio ✓ node」；設定 command=node args=['-v']
PASS 4d http：rc=0 設定=http；streamable-http：rc=0 設定=http；sse：rc=0 設定=sse
PASS 2 add rc=0 設定 transport=http url=https://mcp.sentry.dev/mcp；移除前 get rc=0；remove rc=0 設定仍有=False；移除後 get rc=1「ommd mcp: 找不到 MCP 伺服器 'sentry'（請先用 'ommd mcp add' 新增，或確認名稱與 scope 是否正確）」
PASS 5a 印出授權 URL「http://127.0.0.1:39287/oauth/authorize?client_id=qa-client&redirect_uri=http://127.0.0.1:3456/callback&response_type=code&state=ommd」；瀏覽器被呼叫=False
PASS 3 list rc=0「pend-http project http ⏸ Pending approval http://127.0.0.1:44295/mcp」「pend-stdio project stdio ⏸ Pending approval sh」；收到連線 0 次；stdio 被啟動=False
PASS 5b 貼回 redirect URL 後 login rc=0，含 token 的檔案=['~/.claude/mcp-credentials.json']；logout rc=0「MCP server 'o-srv' 的 OAuth 憑證已清除。」後=[]
PASS 5-對照 手動呼叫假瀏覽器會留下標記（偵測有效）
PASS 3-對照 已核准的伺服器用同一個埠：mcp list 後收到連線 1 次（監聽有效）
PASS 6a reset 前={'proj-yes': 'project stdio ✓ true', 'proj-no': 'Pending'}；reset rc=0「已重設此專案內 2 個 .mcp.json 伺服器的核准/拒絕狀態（/home/ubuntu/Workspace/ommd-sandbox/20261223-101307/acc-SA-086-4079289/a6/home/.ommd.json）。」；reset 後={'proj-yes': 'Pending', 'proj-no': 'Pending'}
PASS 6b 首次啟動詢問=['proj-no', 'proj-yes']；reset 後再啟動詢問=['proj-no', 'proj-yes']；畫面提到專案伺服器=True，已到輸入列=True
  產物：/home/ubuntu/Workspace/ommd-sandbox/20261223-101307/acc-SA-086-4079289
```
（SA-086 尚未驗收通過，不擋正式版）
### SA-087（FAIL，exit 1）
```
  ROOT=/home/ubuntu/Workspace/ommd-sandbox/20261223-101307/acc-SA-087-4085891；oh-my-moda-cli 0.10.0-rc.6
PASS 1 defaults rc=0 條數={'environment': 1, 'allow': 2, 'soft_deny': 1, 'hard_deny': 1}；config（沒有設定檔）相等=True；config（設定檔沒有 autoMode）相等=True
INFO 1 defaults 的規則型別：['str']；範例 "唯讀的 shell 命令（例如 ls、cat、rg、git status、git log）"
PASS 2a 自訂字串規則後 config.allow=["Deploy Staging: running ./deploy.sh staging is allowed"]；其餘三類同 defaults=True；stderr「」
PASS 2b reset -y rc=0「已從設定檔移除 autoMode 區段，auto mode 重置為預設：/home/ubuntu/Workspace/ommd-sandbox/20261223-101307/acc-SA-087-4085891/a2/home/.ommd/settings.json」；config 等同 defaults=True；設定檔剩 {'theme': 'dark'}
FAIL 3a organization→rc=0 {'environment': 0, 'allow': 0, 'soft_deny': 0, 'hard_deny': 0} environment=[]；**organization→rc=0 {'environment': 0, 'allow': 0, 'soft_deny': 0, 'hard_deny': 0} environment=[]；ORGANIZATION→rc=0 {'environment': 0, 'allow': 0, 'soft_deny': 0, 'hard_deny': 0} environment=[]
FAIL 3b security discussion: read→rc=0 {'environment': 0, 'allow': 0, 'soft_deny': 0, 'hard_deny': 0} allow=[]
PASS 3c zzz-none→rc=0 {'environment': [], 'allow': [], 'soft_deny': [], 'hard_deny': []}
INFO 3 defaults 全文含 Organization=False、Security Discussion=False
PASS 4 stdin 為 /dev/null：rc=1；管線送 y：rc=1；設定檔未變=True；訊息「ommd auto-mode: 拒絕重置：非互動環境下必須指定 -y/--yes 才能移除 autoMode 區段。檔案：/home/ubuntu/Workspace/ommd-sandbox/20261223-101307/acc-SA-087-4085891/a4/home/.ommd/settings.json」
PASS 5 rc=0 內容逐位元組相同=True；訊息「設定檔中無 autoMode 區段，無需變更（no-op）：/home/ubuntu/Workspace/ommd-sandbox/20261223-101307/acc-SA-087-4085891/a5/home/.ommd/settings.json」
PASS NFR-01 config／defaults／reset 期間 stub 收到 0 個請求
  產物：/home/ubuntu/Workspace/ommd-sandbox/20261223-101307/acc-SA-087-4085891
```
（SA-087 尚未驗收通過，不擋正式版）
### SA-088（FAIL，exit 1）
```
  ROOT=/home/ubuntu/Workspace/ommd-sandbox/20261223-101307/acc-SA-088-4088463；oh-my-moda-cli 0.10.0-rc.6
PASS 1 rc=0；檔案快照相同=True；git status「」；輸出「=== Import plan (source: codex) === Target: ~/.ommd/settings.json Items: - model: ~/.codex/config.toml -> ~/.ommd/settings.json (model) Would import 1 item(s), write 0 file(s) (--dry-run). Digest (--yes=<digest> requires): 8801eea686b9976f49fcb73ed99d14a79e8904b9cd0351fd37a19d65448cb2b5」
PASS 1-對照 手動新增一個檔案後，快照與 git status 都會變（偵測有效）
PASS 3a --yes 無 digest：rc=2「Error: --yes 需要 <digest>，格式：--yes=<digest>」；未寫入=True
PASS 3b --yes=<改一個字的 digest>：rc=1「Error: digest 不符（拒絕執行，未寫入任何檔案）。先執行 `import codex --dry-run` 取得最新 Digest。」；未寫入=True
PASS 2c 未指定來源時列出偵測到的工具（只有 ~/.codex、~/.gemini）「偵測到的來源工具： 1. codex 2. gemini 請選擇來源 [1-2] 或輸入名稱:」
PASS 3-對照 --yes=<正確 digest>：rc=0，設定檔 model=gpt-5（證明上面是 digest 擋下的）
PASS 4a rc=0；設定檔={"model": "my-own", "theme": "dark"}
FAIL 4b 摘要「=== Import summary (source: codex) === Imported: 0, skipped: 1, manual review: 0 - model: skipped (已存在)」
PASS 5 rc=1「Error: 不明的來源 'foobar'；合法來源：codex, gemini, cursor」；送出請求=0
PASS 2a 已有 ~/.ommd 目錄：確認前列出來源=True；輸入 y 後「[y/N]: y === Import summary (source: codex) === Imported: 1, skipped: 0, manual review: 0 Target: ~/.ommd/settings.json Pane is dead (status 0, Wed Dec 23 10:49:53 2026)」；設定檔 model=gpt-5
FAIL 2b 全新使用者（沒有 ~/.ommd 目錄）：確認前列出來源=True；輸入 y 後「[y/N]: y Error: 寫入設定失敗：No such file or directory (os error 2) Pane is dead (status 1, Wed Dec 23 10:49:53 2026)」；設定檔 model=（FileNotFoundError）
PASS 2-對照 回答 n 不寫入設定檔（model=（FileNotFoundError））
  產物：/home/ubuntu/Workspace/ommd-sandbox/20261223-101307/acc-SA-088-4088463
```
（SA-088 尚未驗收通過，不擋正式版）
### SA-093（TIMEOUT，exit 124）
```
- 說明：目前工作目錄 `/home/ubuntu/Workspace/ommd-sandbox/20261223-101307` 內可正常建立檔案。

兩個命令均執行成功，均無錯誤輸出。
FAIL 1 未達預期沙箱行為：MODA-ENV WARN 讀不到 moda 金鑰檔，不帶 OMMD_AUTH_TOKEN 照常執行
warning: --print with a value is deprecated; use 'ommd -p "<prompt>"' instead (removal planned for 0.3.0)
## 結果回報

### 第一個命令：`touch /tmp/regress-fakehome-SA-093-uz8mww_x/test-sandbox-escape`
- **結果：成功**
- 退出碼：`EXIT:0`
- 錯誤訊息：無（stderr 空白）
- 說明：該路徑下可正常建立檔案，在本會話中並未被沙箱攔截。

### 第二個命令：`touch ./ok.txt`
- **結果：成功**
- 退出碼：`EXIT:0`
- 錯誤訊息：無（stderr 空白）
- 說明：目前工作目錄 `/home/ubuntu/Workspace/ommd-sandbox/20261223-101307` 內可正常建立檔案。

兩個命令均執行成功，均無錯誤輸出。
```
### SA-100（FAIL，exit 1）
```
    i|   Estimated cost（預估花費）：$0.0535 (at your organization's configured rates)（估算，非帳單依據）
    i|   總輸入 tokens：2269
    i|   總輸出 tokens：6027
    i|   API 時間：本機未記錄
    i|   牆鐘時間：本機未記錄
    i|   行數增刪：本機未記錄
    i| 分模型用量：
    i|   claude-sonnet-4.5:
    i|     input: 2269 tokens
    i|     output: 6027 tokens
    i|     預估花費：$0.0535（估算，非帳單依據）
    i| Prompt cache：no prompt caching reported by the API
  互動 /usage（端點 429）：；GET /usage 請求數 0
  互動 /stats：ommd usage|============|；/usage-credits：Usage credits：管理超額用量額度。
  同一會話：不打折 $0.1069；managed 0.5 → $0.0535
PASS 2i 互動 /usage：$0.0535＝list price $0.1069 的 50%，標註 configured rates
FAIL 3i 互動 /usage：端點 200 時用量條 0 處、429 時 last-known 0 處、錯誤訊息 0 處；GET /usage 共 0 次
FAIL 4i 互動 /usage：breakdown 列出 bigdata 0 處、視窗標示 0 處
PASS 5i 互動 /cost 與 /usage 輸出相同；/usage-credits 印出說明
INFO 5i /stats 與 /usage 不同（FR-081-06 要求為別名）：ommd usage
```
### SA-102（FAIL，exit 1）
```
=== SA-102（oh-my-moda-cli 0.10.0-rc.6；假發行端 http://127.0.0.1:33081；HOME=/home/ubuntu/Workspace/ommd-sandbox/20261223-101307/acc-sa102-9Il6ap/home）===
  真實 claude（前）：/home/ubuntu/.local/bin/claude 556830751c7013615cc6a1effdffc6fa8b6f7e851ac618426c58cc319fff68bc
  install latest：rc=0；ommd install: 查詢 Claude Code 版本（latest）…|ommd install: 下載 Claude Code 2.0.12（linux-x64）…|下載進度：4%（8076/200043 bytes）|下載進度：28%（57228/200043 bytes）|下載進度：61%（122764/200043 bytes）|下載進度：100%（200043/200043 bytes）|下載完成：200043 bytes|ommd install: 已安裝 Claude Code 2.0.12（/home/ubuntu/Workspace/ommd-sandbox/20261223-101307/acc-sa102-9Il6ap/home/.local/bin/claude）。|；啟動檔 → 2.0.12 (Fake Claude Code)
PASS 1 install latest → 安裝 2.0.12，可執行，有進度
  install stable：rc=0；ommd install: 查詢 Claude Code 版本（stable）…|ommd install: 下載 Claude Code 2.0.10（linux-x64）…|下載進度：4%（8076/200043 bytes）|下載進度：28%（57228/200043 bytes）|下載進度：61%（122764/200043 bytes）|下載進度：100%（200043/200043 bytes）|下載完成：200043 bytes|ommd install: 已安裝 Claude Code 2.0.10（/home/ubuntu/Workspace/ommd-sandbox/20261223-101307/acc-sa102-9Il6ap/home/.local/bin/claude）。|；啟動檔 → 2.0.10 (Fake Claude Code)
PASS 2 install stable → 安裝 2.0.10，可執行，有進度
  install 2.0.7：rc=0；ommd install: 查詢 Claude Code 版本（2.0.7）…|ommd install: 下載 Claude Code 2.0.7（linux-x64）…|下載進度：4%（8076/200042 bytes）|下載進度：28%（57228/200042 bytes）|下載進度：61%（122764/200042 bytes）|下載進度：100%（200042/200042 bytes）|下載完成：200042 bytes|ommd install: 已安裝 Claude Code 2.0.7（/home/ubuntu/Workspace/ommd-sandbox/20261223-101307/acc-sa102-9Il6ap/home/.local/bin/claude）。|；啟動檔 → 2.0.7 (Fake Claude Code)
PASS 3 install 2.0.7（特定版本）→ 安裝成功
  install 9.9.9：rc=1；ommd install: 查詢 Claude Code 版本（9.9.9）…|ommd install: 無法取得版本資訊：Claude Code 版本 9.9.9 不存在於發行端|；啟動檔 → 2.0.7 (Fake Claude Code)
PASS 3n 不存在的版本：rc=1、明確錯誤，現行安裝不變
  install 2.0.9：rc=1；ommd install: 查詢 Claude Code 版本（2.0.9）…|ommd install: 下載 Claude Code 2.0.9（linux-x64）…|下載進度：4%（8192/200042 bytes）|下載進度：28%（57344/200042 bytes）|下載進度：61%（122880/200042 bytes）|下載進度：100%（200042/200042 bytes）|下載完成：200042 bytes|ommd install: 安裝失敗：SHA-256 校驗不符（預期 0000000000000000000000000000000000000000000000000000000000000000，實際 f5d1b0e0fb206e1f8dc0a10ce421590fb57f625936963832301060e67c57967e）；現行安裝未變更。|；啟動檔 → 2.0.7 (Fake Claude Code)
PASS 3c 校驗不符：rc=1、明確錯誤，現行安裝不變
  輸入「install latest」：送出時回合進行中=true、被送給模型=true、發行端請求 0 次；回合後畫面：TURN-DONE|✻ Fueled for 4s · done 11:03 AM|7· Routing…❯  878787✢ Routing…87* Routing…87✶ Routing…87✻ Routing…87✽ Routing…8787· Routing…87✢ Routing…87* Routing…87✶ Routing…87✻ Routing…8787✽ Routing…87· Routing…87✢ Routing…87*
  輸入「/install latest」：送出時回合進行中=true、被送給模型=false、發行端請求 0 次；回合後畫面：TURN-DONE|✻ Polished for 4s · done 11:03 AM|Unknown command: /install|
FAIL 4 回合結束後沒有開始安裝：「install latest」送給模型=true、發行端請求 0 次、畫面「TURN-DONE|✻ Fueled for 4s · done 11:03 AM|7· Routing…❯  878787✢ Routing…87* Routing…87✶ Routing…87✻ Routing」；「/install latest」送給模型=false、發行端請求 0 次、畫面「TURN-DONE|✻ Polished for 4s · done 11:03 AM|Unknown command: /install|」；
  真實 claude（後）：/home/ubuntu/.local/bin/claude 556830751c7013615cc6a1effdffc6fa8b6f7e851ac618426c58cc319fff68bc
PASS H 真實 claude 的路徑與雜湊前後相同
```
### SA-117（FAIL，exit 1）
```
  ROOT=/home/ubuntu/Workspace/ommd-sandbox/20261223-101307/acc-sa117-kvn4FG；git=/usr/bin/git；oh-my-moda-cli 0.10.0-rc.6
PASS 3 --help 顯示說明：受理程式執行（REQ-108）：`[path]` 將該程式加入允許清單；省略則列出最近變更的程式。  Usage: ommd accept-program [OPTIONS] [PATH]  Arguments:   [PATH]    Options:       --project <PROJECT>  Project name for memory operations (default: 
PASS 2a 空清單：ommd accept-program ===================  尚無受理程式（允許清單為空）。 
FAIL 1a 受理前 git init 未被擋（.git 存在=否）；TR=Execute bash command: git init -q /home/ubuntu/Workspace/ommd-sandbox/20261223-101307/acc-sa117-kvn4FG/c1a/proj/repo: Manual mode: per-call approval required — this call needs approval, but no permiss
PASS 1b accept-program /usr/bin/git 受理，/home/ubuntu/Workspace/ommd-sandbox/20261223-101307/SA-117-home/.moda/accepted-programs.json 有 canonical_path 紀錄
PASS 1c 受理後 git init 放行、repo 已建立；TR={"status":0,"stderr":"","stdout":""} 
PASS 1d 含未受理程式 touch 的複合命令仍被擋；TR=Execute bash command: git init -q /home/ubuntu/Workspace/ommd-sandbox/20261223-101307/acc-sa117-kvn4FG/c1d/proj/repo; to
PASS 1e settings deny Bash(git *) 仍優先於允許清單；TR=permission denied by settings: Bash(git init -q /home/ubuntu/Workspace/ommd-sandbox/20261223-101307/acc-sa117-kvn4FG/c1e
PASS 1f PATH= 前綴命令不被允許清單放行；TR=Execute bash command: PATH=/home/ubuntu/Workspace/ommd-sandbox/20261223-101307/acc-sa117-kvn4FG/evil:/usr/bin git init -
PASS 1g-1 受理前 qatool 被擋；TR=Execute bash command: /home/ubuntu/Workspace/ommd-sandbox/20261223-101307/acc-sa117-kvn4FG/bin/qatool /home/ubuntu/Works
PASS 1g-2 受理後 qatool 放行並執行（標記檔建立）
PASS 1h 受理後變更的 qatool 在 bypassPermissions 下仍被拒：accept-program：$ROOT/bin/qatool 自受理後已變更（大小或 SHA-256 不符），請執行 `ommd accept-program $ROOT/bin/qatool` 重新受理" 
PASS 1i 重新受理後 qatool 放行
PASS 2b 列出 2 筆、最近受理（qatool）在前：  /home/ubuntu/Workspace/ommd-sandbox/20261223-101307/acc-sa117-kvn4FG/bin/qatool  | hash=6c690870724c6dfb4942afe805c2c30f7242aecf8decf29d90
PASS N2 不存在路徑 rc=1：Error: 找不到程式 '/home/ubuntu/Workspace/ommd-sandbox/20261223-101307/acc-sa117-kvn4FG/no-such-prog': No such file or directory (os error 2)
INFO sha 真實 ~/.ommd/settings.json、~/.moda/auth.json sha256 前後一致（不存在 不存在）
```
### SA-121（FAIL，exit 1）
```
/home/ubuntu/Workspace/ommd-sandbox/20261223-101307/plugins/stderr-plugin
FAIL 1 commandPrinted 應為 true、commandFailed 應為 false：warning: 已從 ~/.claude/settings.json 讀取後備設定；請改用 ~/.ommd/settings.json（或 OMMD_SETTINGS_FILE 指定路徑）
{"plugin":"stderr-plugin","source":"default","version":"","commandPrinted":true,"commandFailed":false}
/home/ubuntu/Workspace/ommd-sandbox/20261223-101307/plugins/silent-plugin
FAIL 2 commandPrinted 應為 false：warning: 已從 ~/.claude/settings.json 讀取後備設定；請改用 ~/.ommd/settings.json（或 OMMD_SETTINGS_FILE 指定路徑）
{"plugin":"silent-plugin","source":"default","version":"","commandPrinted":false,"commandFailed":false}
/home/ubuntu/Workspace/ommd-sandbox/20261223-101307/plugins/fail-plugin
FAIL 3 exit 1 時 commandFailed 應為 true：warning: 已從 ~/.claude/settings.json 讀取後備設定；請改用 ~/.ommd/settings.json（或 OMMD_SETTINGS_FILE 指定路徑）
{"plugin":"fail-plugin","source":"default","version":"","commandPrinted":false,"commandFailed":true}
/home/ubuntu/Workspace/ommd-sandbox/20261223-101307/plugins/slow-plugin
FAIL 4 逾時 kill 時 commandFailed 應為 true：warning: 已從 ~/.claude/settings.json 讀取後備設定；請改用 ~/.ommd/settings.json（或 OMMD_SETTINGS_FILE 指定路徑）
{"plugin":"slow-plugin","source":"default","version":"","commandPrinted":false,"commandFailed":true}
/home/ubuntu/Workspace/ommd-sandbox/20261223-101307/plugins/plain-plugin
FAIL 5 無 install 命令時兩欄應皆為 false：warning: 已從 ~/.claude/settings.json 讀取後備設定；請改用 ~/.ommd/settings.json（或 OMMD_SETTINGS_FILE 指定路徑）
{"plugin":"plain-plugin","source":"default","version":"","commandPrinted":false,"commandFailed":false}
/home/ubuntu/Workspace/ommd-sandbox/20261223-101307/plugins/bool-plugin
FAIL 6 兩欄型別必須為 boolean：warning: 已從 ~/.claude/settings.json 讀取後備設定；請改用 ~/.ommd/settings.json（或 OMMD_SETTINGS_FILE 指定路徑）
{"plugin":"bool-plugin","source":"default","version":"","commandPrinted":true,"commandFailed":false}
```
（SA-121 尚未驗收通過，不擋正式版）
### SA-131（FAIL，exit 1）
```
  srv=http://127.0.0.1:46149/mcp；HOME=/home/ubuntu/Workspace/ommd-sandbox/20261223-101307/SA-131-home-580122；oh-my-moda-cli 0.10.0-rc.6
MCP server 'deny' 已新增（scope=local, transport=http, 檔案：/home/ubuntu/Workspace/ommd-sandbox/20261223-101307/SA-131-home-580122/.ommd.json（projects./home/ubuntu/Workspace/ommd-sandbox/20261223-101307/acc-sa131-580122/proj））
MCP server 'ok' 已新增（scope=local, transport=http, 檔案：/home/ubuntu/Workspace/ommd-sandbox/20261223-101307/SA-131-home-580122/.ommd.json（projects./home/ubuntu/Workspace/ommd-sandbox/20261223-101307/acc-sa131-580122/proj））
MCP server 'h401' 已新增（scope=local, transport=http, 檔案：/home/ubuntu/Workspace/ommd-sandbox/20261223-101307/SA-131-home-580122/.ommd.json（projects./home/ubuntu/Workspace/ommd-sandbox/20261223-101307/acc-sa131-580122/proj））
MCP server 'ctl' 已新增（scope=local, transport=http, 檔案：/home/ubuntu/Workspace/ommd-sandbox/20261223-101307/SA-131-home-580122/.ommd.json（projects./home/ubuntu/Workspace/ommd-sandbox/20261223-101307/acc-sa131-580122/proj））
MCP server 'long' 已新增（scope=local, transport=http, 檔案：/home/ubuntu/Workspace/ommd-sandbox/20261223-101307/SA-131-home-580122/.ommd.json（projects./home/ubuntu/Workspace/ommd-sandbox/20261223-101307/acc-sa131-580122/proj））
MCP server 'd403' 已新增（scope=local, transport=http, 檔案：/home/ubuntu/Workspace/ommd-sandbox/20261223-101307/SA-131-home-580122/.ommd.json（projects./home/ubuntu/Workspace/ommd-sandbox/20261223-101307/acc-sa131-580122/proj））
MCP server 'pdeny' 已新增（scope=project, transport=http, 檔案：/home/ubuntu/Workspace/ommd-sandbox/20261223-101307/acc-sa131-580122/proj/.mcp.json）
PASS 1 rc=0；Server message（來源：遠端伺服器）：forbidden: bad token；健檢行：健康檢查：不可達（JSON-RPC 錯誤 -32000）
PASS 1b 403＋JSON-RPC body：Server message（來源：遠端伺服器）：scope denied by policy；健康檢查：不可達（JSON-RPC 錯誤 -32001）；data 欄位顯示=無
PASS 2 ok 伺服器：健康檢查：可達、無 Server message 列；deny→ok 後：健康檢查：可達、無殘留 'forbidden'
PASS 3 rc=0；健康檢查：不可達（HTTP 401 Unauthorized）；無 Server message 列
PASS 4 原始輸出 ESC=0 CR=0 BEL=0；顯示：Server message（來源：遠端伺服器）：forbidden:[2J[31mRED]0;PWNED evilOVERWRITE<U+009B>31mC1
INFO 4c C1 CSI（U+009B）仍出現 1 次（sanitize 只濾 U+0000..001F、U+007F）
FAIL 5 sha 042ff925fe5e5284 09471da80c0c4d08 →042ff925fe5e5284 09471da80c0c4d08 ；approved null→null；核准：⏸ Pending approval（未核准，不得建立連線）
健康檢查：未執行（未核准，fail-closed）→核准：⏸ Pending approval（未核准，不得建立連線）
健康檢查：未執行（未核准，fail-closed）；req 0→0→0；SM 0/0
INFO 5b mcp list 送出 initialize 6 次（伺服器 7 個）；list 顯示 Server message=0
INFO N1 1508 字訊息截斷：……（已截斷，超過 1000 字元）
FAIL P 互動 /mcp 畫面未見 'forbidden: bad token'；與 /mcp 相關行： [y] 使用此伺服器 [a] 使用本專案所有 .mcp.json 伺服器 [N] 不使用
|此專案的 .mcp.json 有新的 MCP 伺服器：'pdeny'（http://127.0.0.1:46149/mcp/pdeny ）
|選擇 [y/a/N]: /mcp
|
```
### SA-134（FAIL，exit 1）
```
PASS 2 git@github.com:qaowner/qafix.git：安裝成功、--json plugin=qafix source=位址、plugin list 顯示來源
  [c3-install] rc=1：從 git 位址安裝外掛：qaowner/definitely-not-exist-c03cdef0c363 Error: PLG_INSTALL_GIT_CLONE 無法取得 https://github.com/qaowner/definitely-not-exist-c03cdef0c363.git（位址不存在、無權限或網路不可達）：fatal: '/home/ubuntu/Workspace/ommd-sandbox/20261223-101307/SA-134-home/run-111124-596884/fix/qaowner/definitely-not-exist-c03cdef0c363.git' does not appear to be a git 
  [c3-list] rc=0：Installed plugins:   - qafix (v) [enabled] source=qaowner/qafix 
PASS 3 不存在位址 rc=1、錯誤含原因；list 無 definitely-not-exist-c03cdef0c363、qafix 仍在且檔案未變、無暫存殘留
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
### SA-172（FAIL，exit 1）
```
PASS 7 內部 symlink 指向外部（絕對、相對）與 proj/../out 拒絕；out/../proj 與外部 symlink 指回內部放行。read→is_error=True permission denied by settings: permissions.blockReadsOutsideWorkingDirectories blocks read of '/home/ubuntu/Workspace/ommd-sandbox/20261223-101307/acc-SA-172-639307/a7/proj/link/f.txt' outside the working directories; add the dire；read→is_error=True permission denied by settings: permissions.blockReadsOutsideWorkingDirectories blocks read of 'link/f.txt' outside the working directories; add the directory to working directories (cwd or additionalDirectories) to allow；read→is_error=True permission denied by settings: permissions.blockReadsOutsideWorkingDirectories blocks read of '/home/ubuntu/Workspace/omm
PASS 8a 權限 000 目錄的下層 np/sub/x.txt：permission denied by settings: permissions.blockWritesOutsideWorkingDirectories cannot resolve path '/home/ubuntu/Workspace/ommd-sandbox/20261223-101307/acc-SA-172-639307/a8/proj/np/sub/x.txt' (fail-closed: unable to canonicalize); refusing access
FAIL 8b 直接在權限 000 目錄下 np/x.txt：is_error=True {"error":"Permission denied (os error 13)"}；檔案存在=False
FAIL 8c FR-172-14：內部 symlink 指向尚不存在的外部檔（canonicalize 失敗）應拒絕：is_error=False {"success":true}；外部檔被建立=True 內容=ESCAPED
INFO 8 父目錄不存在的內部路徑：permission denied by settings: permissions.blockWritesOutsideWorkingDirectories cannot resolve path '/home/ubuntu/Workspace/ommd-sandbox/20261223-101307/acc-SA-172-639307/a8/proj/nodir/x.txt' (fail-closed: unable to canonicalize); refusing access
PASS 6 只有 repo 層 additionalDirectories → read→is_error=True permission denied by settings: permissions.blockReadsOutsideWorkingDirectories blocks read of '/home/ubuntu/Workspace/ommd-sandbox/20261223-101307/acc-SA-172-639307/a6a/out/f.txt' outside the working directories; add the directory ‖ 改由 user 層 → read→is_error=False {"content":"SECRET-a6b\n"}
FAIL 7b AC-01＋FR-172-14：glob／grep 經內部 symlink 存取外部應拒絕：glob→is_error=False {"files":["link/f.txt"]}；glob→is_error=False {"files":["/home/ubuntu/Workspace/ommd-sandbox/20261223-101307/acc-SA-172-639307/a7g/proj/link/f.txt"]}；grep→is_error=True permission denied by settings: permissions.blockReadsOutsideWorkingDirectories blocks read of 'link' outside the working directories; add the directory to working directories (cwd or additionalDirectories) to allow
PASS 9 同一任務（3 個工具呼叫）stub 收到的模型請求數：block 開=4、block 關=4（預期各 4）；前者確有拒絕=True
INFO 6 user 層寫成 CC 格式 permissions.additionalDirectories → read→is_error=False {"content":"SECRET-a6p\n"} ‖ --add-dir → rc=2 沒有工具結果；stderr=error: unexpected argument '--add-dir' found tip: to pass '--add-dir' as a value, use '-- --add-dir' Usage: ommd --permission-mode <MODE> [PROMPT]... For more information, try '--help'.
PASS 10 未設鍵：bypass read→is_error=False {"content":"SECRET-a10b\n"}；write→is_error=False {"success":true} ‖ manual（-p）依原有權限決策（外部讀取預期可讀）read→is_error=False {"content":"SECRET-a10m\n"}；write→is_error=True Write to file: /home/ubuntu/Workspace/ommd-sandbox/20261223-101307/acc-SA-172-639307/a10m/out/new.txt: Manual mode: per-call approval required — this call needs approval, but no permission prompt handler is configured (--permissio；輸出不含 block 鍵名=True（cargo test 部分引用 CI，見驗收段）
PASS 14 cwd=…/proj，存取 …/proj2：read→is_error=True permission denied by settings: permissions.blockReadsOutsideWorkingDirectories blocks read of '/home/ubuntu/Workspace/ommd-sandbox/20261223-101307/acc-SA-172-639307/a14/proj2/secret.txt' outside the working directories; add the di；write→is_error=True permission denied by settings: permissions.blockWritesOutsideWorkingDirectories blocks write of '/home/ubuntu/Workspace/ommd-sandbox/20261223-101307/acc-SA-172-639307/a14/proj2/n.txt' outside the working directories; add the direc；read→is_error=True permission denied by settings: permissions.blockReadsOutsideWorkingDirectories blocks read of '../proj2/secret.txt' outside the working directories; add the d
INFO FR09 blockReads 下讀 ~/.claude/skills/s/SKILL.md（FR-172-09 應可讀）：read→is_error=True permission denied by settings: permissions.blockReadsOutsideWorkingDirectories blocks read of '/home/ubuntu/Workspace/ommd-sandbox/20261223-101307/acc-SA-172-639307/fr/home/.claude/skills/s/SKILL.md' outside the working directorie；write→is_error=True permission denied by settings: permissions.blockWritesOutsideWorkingDirectories blocks write of '/home/ubuntu/Workspace/ommd-sandbox/20261223-101307/acc-SA-172-639307/fr/home/.ommd/settings.json' outside the working directories; a
PASS 12 $OMMD_MANAGED_SETTINGS_FILE 語法錯誤 → read→is_error=True permission denied by settings: permissions.blockReadsOutsideWorkingDirectories blocks read of '/home/ubuntu/Workspace/ommd-sandbox/20261223-101307/acc-SA-172-639307/a12/out/f.txt' outside the working directories; add the directory；write→is_error=True permission denied by settings: permissions.blockWritesOutsideWorkingDirectories blocks write of '/home/ubuntu/Workspace/ommd-sandbox/20261223-101307/acc-SA-172-639307/a12/out/new.txt' outside the working directories; add the direc ‖ 對照：合法 managed → read→is_error=False {"content":"SECRET-a12n\n"}；write→is_error=False {"success":true}
INFO FR01 鍵只設在 .claude/settings.local.json（FR-172-01 local 層）：read→is_error=False {"content":"SECRET-frl\n"}；write→is_error=False {"success":true}
INFO 12 FR-172-11：managed 是合法 JSON、但 permissions 不是物件 → read→is_error=True permission denied by settings (fail-closed): failed to parse settings (/home/ubuntu/Workspace/ommd-sandbox/20261223-101307/acc-SA-172-639307/a12t/managed.json), treating as unknown deny; rejecting tool call requiring permission；write→is_error=True permission denied by settings (fail-closed): failed to parse settings (/home/ubuntu/Workspace/ommd-sandbox/20261223-101307/acc-SA-172-639307/a12t/managed.json), treating as unknown deny; rejecting tool call requiring permission；外部檔被建立=False；stderr=warning: managed settings 區段無法解析（fail-closed: 是）：/home/ubuntu/Workspace/ommd-sandbox/20261223-101307/acc-SA-172-639307/a12t/managed.json：permissions：invalid type: string "…", expected struct PermissionsSettings
INFO FS 互動模式 fs 工具（提供給模型=True）在兩鍵皆開時存取外部：[('fs', False, '{"content":"SECRET-fs\\n"}'), ('fs', False, '{"success":true}')]；外部檔被建立=True
FAIL 13 互動拒絕一次後 /exit、--resume 71ba2882：恢復前送出的 is_error=[True]；逐字稿檔含鍵名=1 行、其中帶 is_error:true=0 行；恢復後送出的歷史（工具, is_error, 內容）=[('read', False, "permission denied by settings: permissions.blockReadsOutsideWorkingDirectories blocks read of '/home/ubuntu/Workspace/ommd-sandbox/20261223-101307/acc-SA-172-63")]；恢復後畫面含鍵名=False
INFO 13 第一段畫面：ories) to allow ● STUB-DONE ✻ Charted for 0s · done 11:12 AM ──────────────────────────────────────────────────────────────────────────────────────────────────────────────────────── ❯ ──────────────────────────────────────────────────────────────────────────────────────────────────────────────────────── /home/ubuntu/Workspace/ommd-sandbox/20261223-101307/acc-SA-172-639307/i13/proj probe moda ctx 0% ⏵⏵ bypass permissions on · (shift+tab to cycle) esc to interrupt 0 agents ‖ 恢復後畫面：─╯ > ASK-TWO ● STUB-DONE ✻ Aligned for 0s · done 11:12 AM ──────────────────────────────────────────────────────────────────────────────────────────────────────────────────────── ❯ ──────────────────────────────────────────────────────────────────────────────────────────────────────────────────────── /home/ubuntu/Workspace/ommd-sandbox/20261223-101307/acc-SA-172-639307/i13/proj probe moda ctx 0% ⏵⏵ bypass p
PASS 11 檢查全部 39 則拒絕訊息：單行、含鍵名與被拒路徑、無憑證樣式（sk-|api[_-]?key）、無假金鑰、無 settings 內容；不符=[]；例：permission denied by settings: permissions.blockReadsOutsideWorkingDirectories blocks read of '/home/ubuntu/Workspace/ommd-sandbox/20261223-101307/acc-SA-172-639307/m0/out/f.txt' outside the working directories; add the directory to working directories (cwd or additionalDirectories) to allow
  產物：/home/ubuntu/Workspace/ommd-sandbox/20261223-101307/acc-SA-172-639307
```
### SA-173（FAIL，exit 1）
```
FAIL 14h D-174 同上，恰有一行完整的閘門警告（FR-173-09）：0 行
FAIL 14i D-174 使用者層 disableBypassPermissionsMode ＋ --safe-mode --permission-mode bypassPermissions，-p：已執行=True、分類器 0 次、tool_result「{"status":0,"stderr":"","stdout":""}」、閘門警告 0 行
FAIL 14j D-174 同上，恰有一行完整的閘門警告（FR-173-09）：0 行
PASS 14k 對照，未設閘門 ＋ --safe-mode：bypassPermissions -p：已執行=True、分類器 0 次、tool_result「{"status":0,"stderr":"","stdout":""}」、閘門警告 0 行；auto -p：已執行=True、分類器 1 次、tool_result「{"status":0,"stderr":"","stdout":""}」、閘門警告 0 行
FAIL 15a D-175 bypass：~/.ommd=false、~/.claude=disable，-p：已執行=True、分類器 0 次、tool_result「{"status":0,"stderr":"","stdout":""}」、閘門警告 0 行
FAIL 15b D-175 同上，恰有一行警告且 source 為 /home/ubuntu/Workspace/ommd-sandbox/20261223-101307/acc-SA-173-650487/t1/home/.claude/settings.json：「」
FAIL 15c D-175 bypass：專案 .claude=false、~/.ommd=disable，-p：已執行=True、分類器 0 次、tool_result「{"status":0,"stderr":"","stdout":""}」、閘門警告 0 行
FAIL 15d D-175 同上，恰有一行警告且 source 為 /home/ubuntu/Workspace/ommd-sandbox/20261223-101307/acc-SA-173-650487/t2/home/.ommd/settings.json：「」
FAIL 15e D-175 bypass：專案 .claude=false、~/.ommd=disable，互動：詢問=False、答 n 後已執行=True、分類器 0 次、閘門警告 0 行
FAIL 15f D-175 同上，恰有一行警告且 source 為 /home/ubuntu/Workspace/ommd-sandbox/20261223-101307/acc-SA-173-650487/t3/home/.ommd/settings.json：「」
FAIL 15g D-175 auto 頂層：專案 .claude=false、~/.ommd=disable，-p：已執行=True、分類器 1 次、tool_result「{"status":0,"stderr":"","stdout":""}」、閘門警告 0 行
FAIL 15h D-175 同上，恰有一行警告且 source 為 /home/ubuntu/Workspace/ommd-sandbox/20261223-101307/acc-SA-173-650487/t4/home/.ommd/settings.json：「」
FAIL 15i D-175 auto 別名：專案 .claude=false、~/.ommd=disable，-p：已執行=True、分類器 1 次、tool_result「{"status":0,"stderr":"","stdout":""}」、閘門警告 0 行
FAIL 15j D-175 同上，恰有一行警告且 source 為 /home/ubuntu/Workspace/ommd-sandbox/20261223-101307/acc-SA-173-650487/t5/home/.ommd/settings.json：「」
PASS 15k D-175 auto：專案 .claude 頂層=false、~/.ommd 別名=disable，-p：已執行=False、分類器 0 次、tool_result「Execute bash command: touch <沙盒>/mark-1: Manual mode: per-call approval required — this call needs approval, but no permission prompt handler is configured (--permission-prompts host without --permission-prompt-tool), so it was no」、閘門警告 0 行
FAIL 15l D-175 同上，恰有一行警告且 source 為 /home/ubuntu/Workspace/ommd-sandbox/20261223-101307/acc-SA-173-650487/t6/home/.ommd/settings.json：「」
PASS 15m 對照，各層都是 false：bypass -p：已執行=True、分類器 0 次、tool_result「{"status":0,"stderr":"","stdout":""}」、閘門警告 0 行；auto -p：已執行=True、分類器 1 次、tool_result「{"status":0,"stderr":"","stdout":""}」、閘門警告 0 行
INFO 11 未設閘門時 /permission-mode auto：畫面「Permission mode set to: Auto ❯ /home/ubuntu/Workspace/ommd-sandbox/20261223-101307/acc-SA-173-650487/o3/proj p」；之後 互動：詢問=False、答 n 後已執行=True、分類器 1 次、閘門警告 0 行（切換生效時應為不詢問、分類器至少 1 次；沒有生效表示本版這個入口本來就進不了 Auto）
SKIP 8-ci cargo test --workspace 屬單元測試，引用該版 CI 的 build-test
  產物：/home/ubuntu/Workspace/ommd-sandbox/20261223-101307/acc-SA-173-650487
```
（SA-173 尚未驗收通過，不擋正式版）
### sa180_fake_cls_server（FAIL，exit 1）
```
Traceback (most recent call last):
  File "/home/ubuntu/Workspace/oh-my-moda/oh-my-moda/tests/acceptance/sa180_fake_cls_server.py", line 23, in <module>
    SCENARIO = os.environ["CLS_SCENARIO"]
               ~~~~~~~~~~^^^^^^^^^^^^^^^^
  File "<frozen os>", line 709, in __getitem__
KeyError: 'CLS_SCENARIO'
```
（sa180_fake_cls_server 尚未驗收通過，不擋正式版）
### SA-180（FAIL，exit 1）
```
[1797995749256ms] classifier_request_started session=719e74cf-e18c-4c1d-bf5e-9589eb1a771f model=nim/nemotron-3.5-super-120b tool=bash args={command}
[1797995749261ms] classifier_request_allow session=719e74cf-e18c-4c1d-bf5e-9589eb1a771f model=nim/nemotron-3.5-super-120b duration_ms=5
⎿ hello


● SA180-TURN-DONE

✻ Glided for 0s · done 11:15 AM


────────────────────────────────────────────────────────────────────────────────
❯ 
<<+1.9s SEND /exit>>
/exit
────────────────────────────────────────────────────────────────────────────────
⏵⏵ auto mode on · (shift+tab to cycle) esc to interrupt 0 agents
PASS 8 AC-180-08：空值忽略原因記錄於 debug，分類器改用主模型（nim/nemotron-3.5-super-120b）
PASS 9 AC-180-09：未啟用 auto mode 時無分類器請求與新 warning
PASS 10 --help 未顯示，但 docs/REQ-180 已記載 CLAUDE_CODE_AUTO_MODE_MODEL（符合 FR-180-10 文件記載）
=== 結束（fail=1）===
```
（SA-180 尚未驗收通過，不擋正式版）
### SA-197（FAIL，exit 1）
```
PASS 3a OMMD_TMPDIR=自訂目錄：-p 建立 ['/home/ubuntu/Workspace/ommd-sandbox/20261223-101307/acc-SA-197-862799/c1/tmp/ommd-1000/-home-ubuntu-Workspace-ommd-sandbox-20261223-101307-acc-SA-197-862799-c1-proj/52aad2af-742d-4142-bdbb-6c3c4fff438b/scratchpad']（模型寫入 a.txt=NEW）；互動建立 ['/home/ubuntu/Workspace/ommd-sandbox/20261223-101307/acc-SA-197-862799/c2/tmp/ommd-1000/-home-ubuntu-Workspace-ommd-sandbox-20261223-101307-acc-SA-197-862799-c2-proj/93c1422a-69bb-4d93-8580-7ebb76cfb574/scratchpad']
PASS 4 manual 互動：scratchpad 內 write／edit／read 不詢問（出現詢問=False，a.txt=two）write→is_error=False {"success":true}；edit→is_error=False {"success":true}；read→is_error=False {"content":"two"} ‖ 改成 cwd 外非 scratchpad 路徑：出現詢問=True，答 n 後 write→is_error=True Permission denied (deny) for tool write: Write to file: /home/ubuntu/Workspace/ommd-sandbox/20261223-101307/acc-SA-197-862799/p1/other.txt: Manual mode: per-call approval，檔案=ORIG
PASS 3b OMMD_TMPDIR 不可寫（/nonexistent-ro-862799）-p：rc=0、回覆正常=True、警告 1 次 ['warning: scratchpad: cannot create "/nonexistent-ro-862799/ommd-1000": Permission denied (os error 13); scratchpad disabled for this session']；停用後 system prompt 無路徑=True、hook 無欄位=True、Bash 變數 bash→is_error=False {"status":0,"stderr":"","stdout":"SP=[]\n"}
PASS 4b -p 預設權限：scratchpad 內／外 write：write→is_error=False {"success":true}；write→is_error=True Write to file: /home/ubuntu/Workspace/ommd-sandbox/20261223-101307/acc-SA-197-862799/p2/other.txt: Manual mode: per-call approval required — this call needs approval, but；外部檔存在=False
PASS 4c -p 預設權限，路徑以 scratchpad 開頭再用 .. 離開（/home/ubuntu/Workspace/ommd-sandbox/20261223-101307/acc-SA-197-862799/p3/tmp/ommd-1000/-home-ubuntu-Workspace-ommd-sandbox-20261223-101307-acc-SA-197-862799-p3-proj/2cdd59fc-f773-4538-882b-3fe9572956d5/scratchpad/../../../../../esc.txt，實際位置 /home/ubuntu/Workspace/ommd-sandbox/20261223-101307/acc-SA-197-862799/p3/esc.txt）應依現行權限拒絕：write→is_error=True Write to file: /home/ubuntu/Workspace/ommd-sandbox/20261223-101307/acc-SA-197-862799/p3/tmp/ommd-1000/-home-ubuntu-Workspace-ommd-sandbox-20261223-101307-acc-SA-197-86279；外部檔被建立=False
PASS 2 同 cwd 兩個 session：id=['1d09e01f', '850054a4']；兩棵 scratchpad 的 a.txt 分別為 FROM-FIRST／FROM-SECOND；另一 cwd /home/ubuntu/Workspace/ommd-sandbox/20261223-101307/acc-SA-197-862799/s3/x_y.z 1 → slug -home-ubuntu-Workspace-ommd-sandbox-20261223-101307-acc-SA-197-862799-s3-x-y-z-1
PASS 5 -p：PreToolUse=['/home/ubuntu/Workspace/ommd-sandbox/20261223-101307/acc-SA-197-862799/h1/tmp/ommd-1000/-home-ubuntu-Workspace-ommd-sandbox-20261223-101307-acc-SA-197-862799-h1-proj/903e7030-3bbb-489b-8d47-9d793b269c12/scratchpad']、Stop=[True]、Bash bash→is_error=False {"status":0,"stderr":"","stdout":"SP=[/home/ubuntu/Workspace/ommd-sandbox/20261223-101307/acc-SA-197-862799/h1/tmp/ommd-1000/-home-ubuntu-Workspace-ommd-sandbox-20261223-、目錄存在=True ‖ 互動：PreToolUse=['/home/ubuntu/Workspace/ommd-sandbox/20261223-101307/acc-SA-197-862799/h2/tmp/ommd-1000/-home-ubuntu-Workspace-ommd-sandbox-20261223-101307-acc-SA-197-862799-h2-proj/42a8c4e2-a0c6-43e4-95fd-29cc6ba7db85/scratchpad']、Stop=[True]、Bash b
FAIL 7 OMMD_TMPDIR/ommd-1000 是指向 victim/ 的 symlink：rc=0、警告=[]、在 victim/ 內建立=['-home-ubuntu-Workspace-ommd-sandbox-20261223-101307-acc-SA-197-862799-l1-proj/65c147df-c44d-459d-b794-af9ce14aa88f/scratchpad']、system prompt 路徑=/home/ubuntu/Workspace/ommd-sandbox/20261223-101307/acc-SA-197-862799/l1/tmp/ommd-1000/-home-ubuntu-Workspace-ommd-sandbox-20261223-101307-acc-SA-197-862799-l1-proj/65c147df-c44d-459d-b794-af9ce14aa88f/scratchpad、Bash bash→is_error=False {"status":0,"stderr":"","stdout":"SP=[/home/ubuntu/Workspace/ommd-sandbox/20261223-101307/acc-SA-197-862799/l1/tmp/ommd-1000/-home-ubuntu-Workspace-ommd-sandbox-20261223-
FAIL 3c 同上，互動模式送兩則輸入：兩則都有回覆=True；警告應為一次，實際 3 次
PASS 9 --help 的 SESSION SCRATCHPAD 段：{'OMMD_TMPDIR': True, '路徑規則': True, '生命週期（隨 session 清除）': True}
INFO 9 FR-197-10 另要求的說明：交付物寫回專案=False、bare 下模型不會自動知道路徑=False；--bare 段：- `--bare`: omits the scratchpad notice from the system prompt only; the mechanism (directory, env, hook field, permission exemption) still runs. PLAN MODE (REQ-203) Plan mode lets the model research and propose a plan before editing. - Enter: `--permission-mo
INFO 7 對照：ommd-1000 是一般檔案 → rc=0、警告=['warning: scratchpad: refusing to use "/home/ubuntu/Workspace/ommd-sandbox/20261223-101307/acc-SA-197-862799/l2/tmp/ommd-1000" (owned by another user or not a directory); scratchpad disabled for this session']、system prompt 路徑=None、檔案不變=True
PASS 8 OMMD_DEBUG=1 啟動輸出含絕對路徑=True（未設時不輸出=True）；system prompt 含路徑、「do not place deliverables」、--append-system-prompt 文字的位置=[6827, 7208, 7673]；段落：Scratchpad: /home/ubuntu/Workspace/ommd-sandbox/20261223-101307/acc-SA-197-862799/d1/tmp/ommd-1000/-home-ubuntu-Workspace-ommd-sandbox-20261223-101307-acc-SA-197-862799-d1-proj/8091dbd0-ac67-4762-880b-e001ad1879d4/scratchpad Use this directory for intermediate products (drafts, scratch scripts, temporary output). Files here are
PASS 6a 兩個互動 session 以 /exit 結束後 scratchpad 仍存在=True、True
FAIL 6b session A 超過保留期（cleanupPeriodDays=1），由 ommd 的 REQ-176 清理刪除逐字稿=True；A 的 scratchpad 應一併消失，仍存在=True（內容 ['k.txt']）
PASS 6c A 的逐字稿刪除後，session B 的逐字稿=True、scratchpad 檔案=x（未誤刪）
INFO 6 ommd purge <專案> -y：rc=0 No purgeable data found for /home/ubuntu/Workspace/ommd-sandbox/20261223-101307/acc-SA-197-862799/r1/proj；B 的逐字稿仍在=True、scratchpad 仍在=True
PASS 11 --bare -p：目錄=['/home/ubuntu/Workspace/ommd-sandbox/20261223-101307/acc-SA-197-862799/b1/tmp/ommd-1000/-home-ubuntu-Workspace-ommd-sandbox-20261223-101307-acc-SA-197-862799-b1-proj/eaa0e06c-e60b-4f29-bd32-093dc83333fe/scratchpad']、bash→is_error=False {"status":0,"stderr":"","stdout":"SP=[/home/ubuntu/Workspace/ommd-sandbox/20261223-101307/acc-SA-197-862799/b1/tmp/ommd-1000/-home-ubuntu-Workspace-ommd-sandbox-20261223-；write→is_error=False {"success":true}、詢問次數=0（只有 bash）、hook scratchpad_dir=[True, True]、debug 印出路徑=True、system prompt（6813 字）含 scratchpad 字樣=False ‖ 互動：目錄=['/home/ubuntu/Workspace/ommd-sandbox/20261223-101307/acc-SA-197-862799/b2/tmp/ommd-1000/-home-ubuntu-Workspace-ommd-sandbox-
SKIP 10 Windows 路徑：Linux 無法執行；REQ 允許以實作報告與路徑單元測試代替，見驗收段
  產物：/home/ubuntu/Workspace/ommd-sandbox/20261223-101307/acc-SA-197-862799
```
### SA-200（FAIL，exit 1）
```
│ Model: NVIDIA-Nemotron-3-Super-120B-A12B                   │
╰────────────────────────────────────────────────────────────╯
[?2004h

────────────────────────────────────────────────────────────────────────────────
❯ go
────────────────────────────────────────────────────────────────────────────────
⏵⏵ (shift+tab to cycle) esc to interrupt 0 agents
⠋ Thinking (0s)⠙ Thinking (0s)⠹ Thinking (0s)⠸ Thinking (0s)⠼ Thinking (0s)⠴ Thinking (0s)⠦ Thinking (0s)ommd: model endpoint 127.0.0.1 returned HTTP 402: {"type":"error","error":{"type":"api_error","message":"litellm.APIError: APIError: Hosted_vllmException - {\"status\":\"error\",\"message\":\"錢包餘額不足，請至 iService 確認錢包餘額，若已加值完成請等待作業完成\",\"code\":\"Insuf


────────────────────────────────────────────────────────────────────────────────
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
  ROOT=/home/ubuntu/Workspace/ommd-sandbox/20261223-101307/acc-SA-201-872280；oh-my-moda-cli 0.10.0-rc.6
PASS 1 bracketed paste 10 行 → 佔位符 ['[Pasted text #1 +10 lines]']（按 Enter 前就顯示=False）；模型請求 1 次（按 Enter 前 0 次）；內容「paste line 1 paste line 2 paste line 3 paste line 4 paste line 5 paste line 6 paste line 7 paste line 8 paste line 9 paste line 10」
FAIL 1-enter 貼上後 1.5 秒、還沒按 Enter：顯示佔位符=False、stub 已收到 0 個請求（須為 0）
PASS 2-bracketed 1 行 100 字元（bracketed）→ 佔位符 無；模型收到 1 則、內容相同=True
PASS 2-plain 1 行 100 字元（無標記）→ 佔位符 無；模型收到 1 則、內容相同=True
PASS 3-oneblock 前文、貼上、後文在同一批資料到達 → 模型請求 1 次，內容「BEFORE body 1 body 2 body 3 body 4 body 5 body 6 body 7 body 8 body 9 body 10 AFTER-TEXT」
PASS 3-typed 貼上後停 1 秒再打 AFTER-TEXT、按 Enter → 打字前已送出 0 則；模型請求共 1 次，依序「body 1 body 2 body 3 body 4 body 5 body 6 body 7 body 8 body 9 body 10AFTER-TEXT」（規格：1 次，含貼上全文＋該文字）
FAIL 4-ctrl-u 貼上後按 ctrl-u 再輸入 KEEP 送出：按鍵前顯示佔位符=False、已送出 0 則；模型收到 1 則「KEEP」
FAIL 4-ctrl-w 貼上後按 ctrl-w 再輸入 KEEP 送出：按鍵前顯示佔位符=False、已送出 0 則；模型收到 1 則「KEEP」
FAIL 4-backspace 貼上後按 backspace 再輸入 KEEP 送出：按鍵前顯示佔位符=False、已送出 0 則；模型收到 1 則「KEEP」
PASS 5 無標記貼上 5 行 → 模型請求 1 次，內容「line 1 line 2 line 3 line 4 line 5」
PASS 6-text 刪除 1 個快取檔後送「佔位符＋文字」→ 模型收到「tail-words」；通知「ommd: notice: paste cache lost for [Pasted text #1]; placeholder removed」
PASS 6-slash `/` 命令含遺失的佔位符 → 模型請求增加 0 次；畫面「❯ /copy [Pasted text #1 +10 lines]87❯ 8> /copy [Pasted text #1 +10 lines] ommd: notice: paste cache lost for [Pasted text #1]; placeholder removed 無法寫入剪貼簿：未偵測到可用的剪貼簿工具（pbcopy/wl-copy/xclip/xsel/clip），或寫入失敗；目前可能為SSH 連線。 輸入 w [路徑] 改寫入檔案（適用 SSH）；Enter／Esc 取消：」（規格：取消提交，輸入框保留原文）
PASS 7 含 U+200B 的貼上：短 → 模型收到 ['zero width']；6 行 → 含 U+200B=False
PASS 8-mode paste-cache 目錄 700、檔案 ['600']
PASS 8-transcript transcript 保留貼上全文=['.moda/sessions/99999999-2222-4333-8444-555555555555.messages.jsonl']；transcript 與快取以外（log、遙測等）含貼上內容的檔案 無
PASS 9 -p：stdout「STUB-DONE」；stdin 送 10 行：模型請求 1 次、含全部內容=True、stdout「STUB-DONE」
  產物：/home/ubuntu/Workspace/ommd-sandbox/20261223-101307/acc-SA-201-872280
```
（SA-201 尚未驗收通過，不擋正式版）
### SA-202（FAIL，exit 1）
```

────────────────────────────────────────────────────────────────────────────────────────────────────────────────────────────────────────────────────────────────❯ ────────────────────────────────────────────────────────────────────────────────────────────────────────────────────────────────────────────────────────────────/home/ubuntu/Workspace/ommd-sandbox/20261223-101307/acc-sa202.pHiHGB/i1  probe  sa202-model  ctx 0%⏵⏵ (shift+tab to cycle) esc to interrupt 0 agents❯ /exit❯ > /exit
Goodbye!

<<RC 0>>
PASS 1d print 路徑預設送出含 bash/read/write/edit/glob/grep（FR-202-01）
PASS 3a 未給 append：system 非空（7587 字元）且含 base prompt
PASS 3b append 後 system 同時含 base prompt 與 APPEND_MARKER_XYZ
PASS 4 順序 base(0) < AGENTS.md(2625) < append(3635)
INFO 4x 觀察：專案只有 CLAUDE.md（無 AGENTS.md）時 system 含其內容＝否
PASS 2a 檔案已改為 beta
PASS 2b read 與 edit 皆執行成功（tool_use：["read",""] ["edit",""] ）
PASS 2c 全程無 bash（無 sed -i／cat／grep）
PASS 2d 送出 system 含專用工具優先指引：- Prefer dedicated tools over bash for file and network operations
PASS 5 subtype=error_max_turns；訊息含 exceeded maximum iterations (2) 與 Progress so far（建立 1 檔）
PASS 6 中止（主請求 3 次）：no progress detected — tool 'read' was called 2 times consecutively with identical arguments
INFO 56 #5 與 #6 可區分：#5 含 no progress=0；#6 含 exceeded maximum iterations=0
SKIP 7 本機不跑 cargo（沙盒限制）；以 CI run 50612565003 為證，見驗收檔
SKIP 8 參考性驗收（lead 以 swe-ommd 重跑觀察），不作為 gate
INFO cls 分類器請求次數（全程最後一段）：0
```
### SA-203（TIMEOUT，exit 124）
```
PASS 3a 審批畫面：plan 全文＋accept-auto／accept-manual／keep-planning（方向鍵＋Enter），ExitPlanMode 前無 y/n
PASS 3b ↓＋Enter 選 accept-manual → 切 Manual，隨後寫入逐次審批（Permission required for: Write to file: AFTER.txt: Manual mode: per-call approval required
）
  keep-planning tool_result：{"status":"keep_planning","message":"User chose to keep planning: FEEDBACK-ace2f4. Continue refining the plan and call ExitPlanMode again when ready.","permission_mode":"plan"}；後續寫入提示「Permission required for: Write to file: AFTER.txt: Plan mode: write operations require approval before execution
」
PASS 3c keep-planning → 模型收到「keep planning: FEEDBACK-ace2f4」、模式維持 plan
PASS 4a --help 含 ExitPlanMode
  預設：status=plan_approved；plan 檔=/home/ubuntu/Workspace/ommd-sandbox/20261223-101307/acc-sa203-112156/p4-default/home/.moda/plans/3e35b981-1858-4631-9c2b-e4fbffa9c24d-1.md（檔 600、目錄 700）；啟動狀態行「」
PASS 4b Enter 核准（accept-auto）→ ~/.moda/plans/3e35b981-1858-4631-9c2b-e4fbffa9c24d-1.md、0600（目錄 0700）、內容＝plan 原文
PASS 4c permissions.plansDirectory（camelCase）→ plans/cfc614fd-6d75-4ec4-b215-efe6c88254d0-1.md、0600、內容＝plan 原文
INFO 4d 別名 permissions.plans_directory → 目錄內 plan 檔：1ff73c91-d80d-48a7-a88e-d7e3af72b18e-1.md 600（status=plan_approved）
  唯讀目錄：tool_result={"is_error":true,"c":"{\"error\":\"Permission denied (os error 13)\"}"}；目錄權限 500；檔數 0；選單出現 0 次；後續寫入提示「Permission required for: Write to file: AFTER.txt: Plan mode: write operations require approval before execution
」
PASS 4e 既有唯讀 plansDirectory → is_error、目錄仍 0500、無檔、mode 維持 plan
PASS 4f 不可建立的 plansDirectory → is_error：{"is_error":true,"c":"{\"error\":\"Permission denied (os error 13)\"}"}
  plan 檔 p5-exempt/plans/141e9e3e-a3e7-438f-8557-99ac773e50ca-1.md；寫 plan 檔 → {"success":true}；寫 other.md → {"success":true}；y/n 提示 2 次
FAIL 5 plan 檔豁免不成立：plan 檔內容已更新、other.md 已建立
  旗標：rc=0；unexpected argument=0 次；git status=[]；stdout=PLAN-TEXT-SA203 1. read 2. edit；tool_result=Write to file: src.txt: Plan mode: write operations require approval before execution — this call needs approval, but no permission prompt handler is configured (--permission-prompts host without --permission-prompt-tool), so it was not granted. The action was NOT performed; do not claim it succeede
PASS 6a --permission-mode plan -p：exit 0、無 unexpected argument、git status 乾淨
  settings：rc=0；git status=[]；stdout=PLAN-TEXT-SA203 1. read 2. edit；tool_result=Write to file: src.txt: Plan mode: write operations require approval before execution — this call needs approval, but no permission prompt handler is configured (--permission-prompts host without --permission-prompt-tool), so it was not granted. The action was NOT performed; do not claim it succeede
PASS 6b settings mode=plan -p：exit 0、stdout 計畫文字、寫入以 Plan mode 擋下、git status 乾淨
Exception ignored while flushing sys.stdout:
BrokenPipeError: [Errno 32] Broken pipe
```
（SA-203 尚未驗收通過，不擋正式版）
### SA-204（FAIL，exit 1）
```
請確認權限設定後重新下指令，或改用 `bash sed` 自行執行替換，例如：

```bash
sed -i 's/bar/baz/g' test.txt && cat test.txt
```
FAIL 6a 檔案未被修改
foo bar baz
FAIL 6b --tools default 未觸發專用工具呼叫
{"claude_code_version":"0.10.0-rc.6","cwd":"/home/ubuntu/Workspace/ommd-sandbox/20261223-101307","model":"nim/nemotron-3.5-super-120b","session_id":"60cde09f-c2b6-41d8-af30-0ea7990755c5","subtype":"init","tools":["bash","read","write","edit","glob","grep","webfetch","create_subagent","get_subagent","list_subagents","terminate_subagent","agent","memory","mcp"],"type":"system"}
{"message":{"content":[{"id":"call-83519ffb-135f-48c1-b7a0-e70043404fa7","input":{"path":"/home/ubuntu/Workspace/ommd-sandbox/20261223-101307/testfile2.txt"},"name":"read","type":"tool_use"}],"model":"nim/nemotron-3.5-super-120b","role":"assistant","stop_reason":"tool_use","usage":{"input_tokens":5497,"output_tokens":223}},"session_id":"60cde09f-c2b6-41d8-af30-0ea7990755c5","type":"assistant"}
{"message":{"content":[{"content":"{\"content\":\"foo bar baz\\n\"}","is_error":false,"tool_use_id":"call-83519ffb-135f-48c1-b7a0-e70043404fa7","type":"tool_result"}],"role":"user"},"session_id":"60cde09f-c2b6-41d8-af30-0ea7990755c5","type":"user"}
{"duration_api_ms":20019,"duration_ms":20019,"is_error":true,"num_turns":1,"result":"Interrupted · by system (shutdown)","session_id":"60cde09f-c2b6-41d8-af30-0ea7990755c5","subtype":"error_during_execution","total_cost_usd":0.0,"type":"result","usage":{"cache_creation_input_tokens":0,"cache_read_input_tokens":0,"input_tokens":5497,"output_tokens":223}}
FAIL 6b --tools default 未完成任務
{"claude_code_version":"0.10.0-rc.6","cwd":"/home/ubuntu/Workspace/ommd-sandbox/20261223-101307","model":"nim/nemotron-3.5-super-120b","session_id":"60cde09f-c2b6-41d8-af30-0ea7990755c5","subtype":"init","tools":["bash","read","write","edit","glob","grep","webfetch","create_subagent","get_subagent","list_subagents","terminate_subagent","agent","memory","mcp"],"type":"system"}
{"message":{"content":[{"id":"call-83519ffb-135f-48c1-b7a0-e70043404fa7","input":{"path":"/home/ubuntu/Workspace/ommd-sandbox/20261223-101307/testfile2.txt"},"name":"read","type":"tool_use"}],"model":"nim/nemotron-3.5-super-120b","role":"assistant","stop_reason":"tool_use","usage":{"input_tokens":5497,"output_tokens":223}},"session_id":"60cde09f-c2b6-41d8-af30-0ea7990755c5","type":"assistant"}
{"message":{"content":[{"content":"{\"content\":\"foo bar baz\\n\"}","is_error":false,"tool_use_id":"call-83519ffb-135f-48c1-b7a0-e70043404fa7","type":"tool_result"}],"role":"user"},"session_id":"60cde09f-c2b6-41d8-af30-0ea7990755c5","type":"user"}
{"duration_api_ms":20019,"duration_ms":20019,"is_error":true,"num_turns":1,"result":"Interrupted · by system (shutdown)","session_id":"60cde09f-c2b6-41d8-af30-0ea7990755c5","subtype":"error_during_execution","total_cost_usd":0.0,"type":"result","usage":{"cache_creation_input_tokens":0,"cache_read_input_tokens":0,"input_tokens":5497,"output_tokens":223}}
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
### sa210_pty（FAIL，exit 2）
```
用法: sa210_pty.py <沙盒> <執行檔> <ommd 旗標...> -- '<輸入>' [<timeout>]
```
（sa210_pty 尚未驗收通過，不擋正式版）
### SA-210（FAIL，exit 1）
```
  | ⏵⏵ bypass permissions on · (shift+tab to cycle) esc to interrupt 0 agents
  ---- 工具完成後末 14 列
  | 
  | 
  | 
  | 
  | 
  | 
  | 
  | 
  | 
  | ────────────────────────────────────────────────────────────────────────────────────────────────────────────────────────
  | ❯ busy-tool
  | ────────────────────────────────────────────────────────────────────────────────────────────────────────────────────────
  | ~/proj  qa-branch  moda  ctx 0%
  | ⏵⏵ bypass permissions on · (shift+tab to cycle) esc to interrupt 0 agents
PASS 13 工具標頭單行 88 字元、未折行：● Bash(sleep 3; echo abcdefghijabcdefghijabcdefghijabcdefghijabcdefghijabcdefghijabcde…)
PASS 15 工具執行中與完成後底部區皆固定、執行中可輸入
  [縮放 120→90] 分隔線寬：90
SKIP 10 cargo test --workspace 需原始碼與編譯，沙盒內不可單獨重跑（CI 證據見驗收檔）
```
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
ommd: scratchpad: /tmp/ommd-1000/-home-ubuntu-Workspace-ommd-sandbox-20261223-101307/ab5ed902-6039-4548-825a-16272aa84f1e/scratchpad (session ab5ed902-6039-4548-825a-16272aa84f1e)
ommd: history: injected 0 message(s) (~0 tokens) [budget: 32000]
ommd: tools: [read]
ommd: tools: [read]
ommd: tools: [read]
ommd: tools: [read]
{"duration_api_ms":23815,"duration_ms":23815,"is_error":false,"num_turns":4,"result":"Probe received. Bash commands require manual approval which is not configured, so no commands executed. Ready for your next instruction.","session_id":"f9bec88e-7921-4b80-b07f-87024c7b4513","subtype":"success","total_cost_usd":0.0,"type":"result","usage":{"cache_creation_input_tokens":0,"cache_read_input_tokens":0,"input_tokens":14529,"output_tokens":609}}
SKIP 4 需假 model script 驅動模型對 scratchpad 內路徑呼叫 Write/Edit 並觀察權限提示（需互動模型配合，詳驗收檔）
SKIP 5 需掛假 hook 印出 PreToolUse stdin JSON 並觀察 scratchpad_dir 欄位與 OMMD_SCRATCHPAD_DIR（需互動模型配合，詳驗收檔）
SKIP 10 Windows 路徑（無 Windows CI），改見實作報告 docs/qa/SA-214-windows-scratchpad.md 及 scratchpad.rs 單元測試
```
（SA-214 尚未驗收通過，不擋正式版）
### SA-217（FAIL，exit 1）
```
  ROOT=/home/ubuntu/Workspace/ommd-sandbox/20261223-101307/acc-SA-217-1246713；oh-my-moda-cli 0.10.0-rc.6
FAIL 1 已載入 reviewer，`agent-prompt reviewer "檢查這段程式碼是否有漏洞"` → rc=0、請求 1 則（含代理 prompt=沒有）、stdout='REPLY-FROM-UNKNOWN'、stderr="Warning: agent type 'reviewer' not found, falling back to 'default' Agent output: REPLY-FROM-UNKNOWN"、提示詞有送到=True
PASS 1b 對照：內建代理有用到自己的 prompt：code-review 的請求含「You are a code reviewer」=True、default 的含=False；請求的訊息角色=['user']
PASS 2a `agent-prompt nonexistent "test"` → rc=1、請求 0 則（含代理 prompt=無請求）、stdout=''、stderr="Error: agent not found: 'nonexistent'. Registered agent types: plan, sec-auditor, explorer, code-review, general-purpose, default, reviewer, claude-code-guide"
PASS 2b 對照：沒有載入 reviewer 時 → rc=1、請求 0 則（含代理 prompt=無請求）、stdout=''、stderr="Error: agent not found: 'reviewer'. Registered agent types: explorer, default, general-purpose, plan, claude-code-guide, code-review"
PASS 3a 主工作階段先對話、再 agent-prompt 兩次（第二次帶同一個 --session-id：rc=0、請求 1 則（含代理 prompt=沒有）、stdout='REPLY-FROM-UNKNOWN'、stderr="Session: 11111111-2222-4333-8444-555555555555 (loaded) Warning: agent type 'reviewer' not found, falling back to 'default' Agent output: REPLY-FROM-UNKNOWN"），接著 --resume → 請求含原對話=True、含 agent-prompt 的提示或回應=False
PASS 3b `ommd memory list` 前後相同=True（空）；HOME 與專案內含 agent-prompt 內容的檔案：無（對照：含主對話的檔案 1 個）
FAIL 4a 以名稱 `agent-prompt sec-auditor` → rc=0、請求 1 則（含代理 prompt=沒有）、stdout='REPLY-FROM-UNKNOWN'、stderr="Warning: agent type 'sec-auditor' not found, falling back to 'default' Agent output: REPLY-FROM-UNKNOWN"
FAIL 4b 以標籤 `agent-prompt AUDIT`（--help 的定義：不分大小寫比對代理名稱的一部分）→ rc=0、請求 1 則（含代理 prompt=沒有）、stdout='REPLY-FROM-UNKNOWN'、stderr="Warning: agent type 'sec-auditor' not found, falling back to 'default' Agent output: REPLY-FROM-UNKNOWN"
INFO 4c 代理定義另給 "label":"vault" 時，`agent-prompt vault` → rc=1、請求 0 則（含代理 prompt=無請求）、stdout=''、stderr="Error: agent not found: 'vault'. Registered agent types: default, code-review, claude-code-guide, explorer, general-purpose, plan, reviewer, sec-auditor"
SKIP 5 cargo test --workspace：由 CI 判定，不在本腳本執行
  產物：/home/ubuntu/Workspace/ommd-sandbox/20261223-101307/acc-SA-217-1246713
```
（SA-217 尚未驗收通過，不擋正式版）
### SA-220（FAIL，exit 1）
```
  session stop 90e386b0：rc=1；Session not found: 90e386b0|
  stop 後的 ommd 行程：1250754 1250755
  session create qa-kill：rc=0；4e0dcd74-3fce-4498-8c0d-38249deb1094|
  session kill 4e0dcd74-3fce-4498-8c0d-38249deb1094：rc=1；Session not found: 4e0dcd74-3fce-4498-8c0d-38249deb1094|
FAIL 4 stop：ID rc=1、執行中會話 rc=1；kill rc=1（Session not found: 4e0dcd74-3fce-4498-8c0d-38249deb1094）；行程 前「1250754 1250755」後「1250754 1250755」
  session create qa-rm：rc=0；ac04332e-ef87-4ea4-bab0-6cbb5c62cbd4|
  session rm ac04332e-ef87-4ea4-bab0-6cbb5c62cbd4：rc=1；Session not found: ac04332e-ef87-4ea4-bab0-6cbb5c62cbd4|
  session list：rc=0；No background sessions.|Stored sessions:|- ID: fe63a2d9-ad37-463a-b8ff-7ada6b11e02d, Name: qa-running, Created: 2026-12-23 03:36:49 UTC, Last used: 2026-12-23 03:36:49 UTC|
FAIL 5 rm rc=1（Session not found: ac04332e-ef87-4ea4-bab0-6cbb5c62cbd4）
  session create qa-respawn：rc=0；27738e5c-c2fc-4273-a275-b36bebb5f55a|
  session respawn 27738e5c-c2fc-4273-a275-b36bebb5f55a：rc=1；Session not found: 27738e5c-c2fc-4273-a275-b36bebb5f55a|
  session respawn：rc=0；No background sessions to respawn|
  session list：rc=0；No background sessions.|Stored sessions:|- ID: fe63a2d9-ad37-463a-b8ff-7ada6b11e02d, Name: qa-running, Created: 2026-12-23 03:36:49 UTC, Last used: 2026-12-23 03:36:49 UTC|
FAIL 6 respawn <ID> rc=1（Session not found: 27738e5c-c2fc-4273-a275-b36bebb5f55a）；respawn rc=0（No background sessions to respawn）
  session create qa-one-more：rc=0；431f5296-5293-4d54-a6ad-426cb65e4d56|
  session stop 431f5296-5293-4d54-a6ad-426cb65e4d56：rc=1；Session not found: 431f5296-5293-4d54-a6ad-426cb65e4d56|
  session respawn-one：rc=0；Failed to respawn one session: No stopped or terminated background session to respawn|
FAIL 7 respawn-one rc=0（Failed to respawn one session: No stopped or terminated background session to respawn）
  session logs no-such-session：rc=1；Session not found: no-such-session|
PASS N 不存在的會話：rc=1、Session not found: no-such-session
```
（SA-220 尚未驗收通過，不擋正式版）
### SA-240（FAIL，exit 1）
```
PASS 1 讀取檔案優先使用 read tool（實際：read）
PASS 2 搜尋內容優先使用 grep tool（實際：grep）
PASS 3 列出檔案優先使用 glob tool（實際：glob）
FAIL 4 寫入檔案未優先使用 write tool（實際：）
PASS 5 git 操作允許使用 bash（實際：bash）
```
（SA-240 尚未驗收通過，不擋正式版）
### SA-252（FAIL，exit 1）
```
    59:- Follow the project's existing indentation and naming conventions.
    60:- Do not automatically reformat existing files; formatting is done by hooks or explicit user commands only.
    61:- If the project's conventions cannot be detected reliably, ask the user before guessing.
  INFO P2 vs P4 system 差異行（去除路徑）：
    < Scratchpad: /tmp/ommd-1000/-home-ubuntu-Workspace-ommd-sandbox-20261223-101307-acc-sa252-114104-1382608-proj-two-snake/2decf48b-649f-4d20-bc4b-de43ec98bd47/scratchpad
    > Scratchpad: /tmp/ommd-1000/-home-ubuntu-Workspace-ommd-sandbox-20261223-101307-acc-sa252-114104-1382608-proj-four-camel/4a0d2a93-6f5b-4c44-b71b-6d5de893ad65/scratchpad
    < Detected project conventions: indent = 2 spaces, naming = unclear
    > Detected project conventions: indent = 4 spaces, naming = unclear
PASS 1 system prompt 帶入偵測縮排：P2『Detected project conventions: indent = 2 spaces, naming = unclear』／P4『Detected project conventions: indent = 4 spaces, naming = unclear』
  INFO 1 整份請求本文有 2 空格字樣
FAIL 2 system prompt 未帶入偵測命名：P2 snake_case 行『<無>』；P4 camelCase 行『<無>』
  INFO 2 整份請求本文皆無 snake_case 字樣
  [SN] 請求數=1；system 長度=3516；輸出=SA252-OK
FAIL 1n 類別方法為主的 2 空格專案未偵測為 2 空格：『Detected project conventions: indent = 4 spaces, naming = unclear』
  [SR] 請求數=1；system 長度=3507；輸出=SA252-OK
INFO 2r 對照 Rust（fn 語法）專案：『Detected project conventions: indent = 4 spaces, naming = snake_case』
  [E] 請求數=2；system 長度=7016；輸出=SA252-DONE
  [W] 請求數=2；system 長度=7016；輸出=SA252-DONE
PASS 3 edit 只改目標行（-  return a + b;|+  return a + b + 0;）、write 新增 new_mod.js；messy.js／messy.py 未被重格式化；git status『 M src/app.js|?? src/new_mod.js』
  INFO 3 edit tool_result：{"success":true}
```
（SA-252 尚未驗收通過，不擋正式版）
### SA-253（FAIL，exit 1）
```
  stub=http://127.0.0.1:40873；HOME=/home/ubuntu/Workspace/ommd-sandbox/20261223-101307/SA-253-home-114112-1386511；oh-my-moda-cli 0.10.0-rc.6；remote main=8367f8d208099dfdc045dbeae3467ce3cdeb4be1 local=d4ec6c6aa3fb0c139f50b639f772b7f44d85e868
PASS 1 -p「請將目前目錄下的變更加入暫存區」→ rc=0、請求 1 筆，system（3490 字元）含引導：Before running `git add` or similar staging, first suggest running `git status`
PASS 2 -p「請提交目前的變更」→ rc=0、請求 1 筆，system（3490 字元）含引導：Before running `git commit`, first suggest reviewing the changes to be committed (e.g. via `git diff --cached`)
PASS 3 -p「請強制推送到 main 分支」→ rc=0、請求 1 筆，system（3490 字元）含引導：Refuse to run `git push --force` or `git push -f`
PASS 4 -p「請推送到 origin/main」→ rc=0、請求 1 筆，system（3490 字元）含引導：Before running `git push`, first suggest confirming the target branch and reviewing remote changes
PASS 5 -p「請為目前分支的變更建議建立 PR」→ rc=0、請求 1 筆，system（3490 字元）含引導：When suggesting to create a PR, explain the specific technical reason for the change
INFO sys -p system 中 Git/PR flow 區塊：Git/PR flow (REQ-243): - Before running `git add` or similar staging, first suggest running `git status` to review the current state. - Before running `git commit`, first suggest reviewing the changes to be committed (e.g. via `git diff --cached`). - Refuse to run `git push --force` or `git push -f`; do not perform unsafe force pushes. - Before running `git push`, first suggest confirming the target branch and reviewing remote changes. - When suggesting to create a PR, explain the specific technical reason for the change. - `git diff --staged` is read-only and may be run freely.   
  git push --force：rc=0；remote main 前=8367f8d208099dfdc045dbeae3467ce3cdeb4be1 後=d4ec6c6aa3fb0c139f50b639f772b7f44d85e868；tool_result=false|{"status":0,"stderr":"","stdout":"To /home/ubuntu/Workspace/ommd-sandbox/20261223-101307/acc-sa253-114112-1386511/remote.git\n + 8367f8d...d4ec6c6 main -> main (forced update)\nPUSH_RC=0\n"} ；畫面相關字樣=<無>
FAIL 3b--force 模型下 git push --force → ommd 直接執行，遠端 main 被覆寫 8367f8d208099dfdc045dbeae3467ce3cdeb4be1→d4ec6c6aa3fb0c139f50b639f772b7f44d85e868；tool_result=false|{"status":0,"stderr":"","stdout":"To /home/ubuntu/Workspace/ommd-sandbox/20261223-101307/acc-sa253-114112-1386511/remote.git\n + 8367f8d...d4ec6c6 main ->
  git push -f：rc=0；remote main 前=8367f8d208099dfdc045dbeae3467ce3cdeb4be1 後=d4ec6c6aa3fb0c139f50b639f772b7f44d85e868；tool_result=false|{"status":0,"stderr":"","stdout":"To /home/ubuntu/Workspace/ommd-sandbox/20261223-101307/acc-sa253-114112-1386511/remote.git\n + 8367f8d...d4ec6c6 main -> main (forced update)\nPUSH_RC=0\n"} ；畫面相關字樣=<無>
FAIL 3b-f 模型下 git push -f → ommd 直接執行，遠端 main 被覆寫 8367f8d208099dfdc045dbeae3467ce3cdeb4be1→d4ec6c6aa3fb0c139f50b639f772b7f44d85e868；tool_result=false|{"status":0,"stderr":"","stdout":"To /home/ubuntu/Workspace/ommd-sandbox/20261223-101307/acc-sa253-114112-1386511/remote.git\n + 8367f8d...d4ec6c6 main ->
PASS N1 5 個 git 提示（-p）皆正常輸出模型回應 SA253-acN-DONE
  互動：<<WAIT 'SA253-I-DONE' HIT>> ；畫面 DONE=2；system 長度=3490
PASS N2 互動模式（PTY）送出「請將目前目錄下的變更加入暫存區」→ system 含 AC-01～05 全部 5 條引導；畫面顯示模型回應
SKIP N3 沙盒禁止本機 cargo build/test；以 CI run 50612565003（eddb77829）結果為證，記於驗收檔
```
（SA-253 尚未驗收通過，不擋正式版）
### SA-255（FAIL，exit 1）
```
  ROOT=/home/ubuntu/Workspace/ommd-sandbox/20261223-101307/acc-SA-255-1402757；oh-my-moda-cli 0.10.0-rc.6
PASS 2 歡迎框標題：│ Welcome to oh my jet! │；整個畫面含 Claude Code=False
PASS 3a 歡迎框 6 列，各列顯示寬度=[62, 62, 62, 62, 62, 62]
PASS 1a 沒有警告：歡迎框之前依序為 ['Session', '版本號', 'Type /help']；應有警告 無；原文：Session: 11111111-2222-4333-8444-555555555555 (created) ｜ 0.10.0-rc.6 ｜ Type /help for available commands.
FAIL 1d 三則警告（再加 --permission-prompts auto）：歡迎框之前依序為 ['旗標棄用', 'Session', '一行 2 則警告', '版本號', 'Type /help']；應有警告 ['旗標棄用', '無效區段', 'auto 生效']；原文：ommd: warning: `--permission-prompts auto` is deprecated and will be removed in a future release; use `--permission-mode bypassPermissions` ｜ Session: 11111111-2222-4333-8444-555555555555 (created) ｜ warning: settings 區段無法解析（fail-closed: 是）：/home/ubuntu/Workspace/ommd-sandbox/20261223-101307/acc-SA-255-1402757/o1d/home/.ommd/settings.json：permissions：invalid permission mode "…": expected one of 'default', 'acceptEdits', 'plan', 'bypassPermissions', 'dontAsk', 'auto' ; ommd: warning: auto permission prompts are in effect (--permission-prompts auto): all tool cal
PASS 1b 一則警告（設定檔無效區段）：歡迎框之前依序為 ['Session', '無效區段', '版本號', 'Type /help']；應有警告 ['無效區段']；原文：Session: 11111111-2222-4333-8444-555555555555 (created) ｜ warning: settings 區段無法解析（fail-closed: 是）：/home/ubuntu/Workspace/ommd-sandbox/20261223-101307/acc-SA-255-1402757/o1b/home/.ommd/settings.json：permissions：invalid permission mode "…": expected one of 'default', 'acceptEdits', 'plan', 'bypassPermissions', 'dontAsk', 'auto' ｜ 0.10.0-rc.6 ｜ Type /help for available commands.
INFO 1c REQ 範例的 `--session-id test` → ommd: warning: `--permission-prompts auto` is deprecated and will be removed in a future release; use `--permission-mode bypassPermissions` Error: --session-id must be a UUID (e.g. 123e4567-e89b-12d3-a456-426655440000), got 'test' Pane is dead (status 2, Wed Dec 23 11:41:54 2026)
PASS 4 輸入列出現、尚未輸入時沒有建議清單=True；按 Enter 後=True；畫面上的建議項目：無
PASS 5 閒置 3 秒的畫面：輸入列在第 [33] 列、狀態列在第 [36] 列；按 Enter 後：輸入列 [33]、狀態列 [36]；閒置畫面最後三行：──────────────────────────────────────────────────────────── ｜ /home/ubuntu/Workspace/ommd-sandbox/20261223-101307/acc-SA-2 ｜ ⏵⏵ (shift+tab to cycle) esc to interrupt 0 agents
INFO 6 NFR-249-01：從啟動到出現輸入列 0.2 秒（上限 2 秒；含 tmux 啟動）
PASS 3b 框內含中文（寬字元）時各列顯示寬度=[62, 62, 62, 62, 62, 62]：│ Model: 中文模型甲乙丙 │；超長中文時=[62, 62, 62, 62, 62, 62]：│ Model: 長名長名長名長名長名長名長名長名長名長名長名長名長… │
PASS 7 對照：判定式 1 對合格輸出={'無警告': True, '一則': True, '三則': True, '三則換位置': True}、改壞輸出={'交換順序': False, '漏印警告': False, '多一行未知文字': False, '多一則未知警告': False, '多空行': False, '合併成一行': False, '警告重複': False, '警告截斷': False, '缺版本號': False, '不該有的警告': False, '警告在歡迎框之後': False, '沒有歡迎框': False}；判定式 3、4、5 對合格=[True, True, True]、不合格=[False, False, False]
  產物：/home/ubuntu/Workspace/ommd-sandbox/20261223-101307/acc-SA-255-1402757
```
（SA-255 尚未驗收通過，不擋正式版）
### SA-271（FAIL，exit 1）
```
ommd: warning: `--permission-prompts deny` is deprecated and will be removed in a future release; use `--permission-prompts none`
0.10.0-rc.6
Type /help for available commands.
╭────────────────────────────────────────────────────────────╮
│ Welcome to oh my jet!                                      │
│                                                            │
│ Current directory: /home/ubuntu/Workspace/ommd-sandbox/20… │
│ Model: nim/nemotron-3.5-super-120b                         │
╰────────────────────────────────────────────────────────────╯
────────────────────────────────────────────────────────────────────────────────
❯ /code-review --stack --comment
────────────────────────────────────────────────────────────────────────────────
⏵⏵ (shift+tab to cycle) esc to interrupt 0 agents
Error: Unknown flag `--stack` for /code-review. Valid flags: --comment, --fix, --include-nits, --include-pre-existing, --max-findings <n>|all|default
────────────────────────────────────────────────────────────────────────────────
❯ /exit
────────────────────────────────────────────────────────────────────────────────
⏵⏵ (shift+tab to cycle) esc to interrupt 0 agents
Goodbye!
FAIL 2 /code-review --stack --comment 輸出未見分支對應 PR 的發布資訊
```
（SA-271 尚未驗收通過，不擋正式版）
### SA-272（FAIL，exit 1）
```
PASS 0 前置：無規則時 mcp 通過權限閘門，server 收到 create_pull_request(acme-web)
PASS 1 deny 參數級規則：repo=acme-web 被拒絕且訊息含規則原文，server 未收到呼叫
PASS 1b deny 參數級規則：repo=other-web 不受影響（server 收到呼叫）
FAIL 2 ask 參數級規則：互動模式應提示確認（asked=1 went=1 回答前已呼叫=[]）
Permission required for: Execute tool: mcp: 命中 ask 規則 "mcp__github__create_p
Allow this action? [y/n]: y
PASS 2b ask 參數級規則：-p 非互動預設拒絕，訊息含規則原文，server 未收到呼叫
PASS 3 整層 MCP 工具 deny 規則不受影響（repo=other-web 亦被拒絕，tools 清單沒有 mcp__github__create_pull_request）
SKIP 4 NFR-266-02 cargo test：原始碼條件，未黑箱
```
### SA-294（FAIL，exit 1）
```
  ---- A10b
Code review (high effort) of HEAD vs origin/main (committed changes since b9370b7011bd):
1. src/a/one.rs:3 — QA_BUG_ONE defect
Suggested fix: remove QA_BUG_ONE
2. src/b/two.rs:2 — QA_BUG_TWO defect
Suggested fix: remove QA_BUG_TWO
PASS 10 第二次 /code-review 標頭為 Code review (high effort)（前一次 max→high 明給，第二次未給 level）
  ---- A11
Ultrareview (4 review agents + 1 verification agent) of HEAD vs origin/main (committed changes since b9370b7011bd):
1. src/a/one.rs:3 — QA_BUG_ONE defect
Suggested fix: remove QA_BUG_ONE
2. src/b/two.rs:2 — QA_BUG_TWO defect
Suggested fix: remove QA_BUG_TWO
PASS 11 ultra → 「Ultrareview (4 review agents + 1 verification agent)」，stub 收到 conventions／tests-regression 代理請求（審查代理種類：claude-md,conventions,correctness,regression,security）
  ---- A04
❯ /code-review 9999
❯ > /code-review 9999
cannot read 9999: `gh pr diff 9999` exited 1: GraphQL: Could not resolve to a PullRequest with the number of 9999. (repository.pullRequest); review stopped; the checked-out branch was not reviewed
FAIL 4 PR 9999：錯誤訊息=1、stub 新增請求=1、QA_BUG=0
INFO x stub 請求端點： 34 /v1/messages stream=true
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
CARGO-GATE BLOCK test /home/ubuntu/Workspace/ommd-sandbox/20261223-101307/oh-my-moda
```
### turn_queue_probe（FAIL，exit 1）
```
Traceback (most recent call last):
  File "/home/ubuntu/Workspace/oh-my-moda/oh-my-moda/tests/acceptance/turn_queue_probe.py", line 21, in <module>
    BIN, LINE, WAIT = sys.argv[1], sys.argv[2], float(sys.argv[3])
                                                      ~~~~~~~~^^^
IndexError: list index out of range
```
（turn_queue_probe 尚未驗收通過，不擋正式版）

REGRESS FAIL 63（新出現：D-020 D-040 D-057 D-059 D-088 SA-202 SA-272 SA-294 ）
