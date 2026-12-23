# 驗收回歸 c840e208b（/home/ubuntu/.cargo/bin/ommd oh-my-moda-cli 0.10.0-rc.6（固定副本 sha256 d955a9987ce8）；2026-12-23 10:07:01；沙盒 /home/ubuntu/Workspace/ommd-sandbox/20261223-100128）
上一份：oh-my-moda/docs/bootstrap/regress-b192613bb.md。腳本：/home/ubuntu/Workspace/oh-my-moda/oh-my-moda/tests/acceptance（191 支）。

| Task | 結果 | PASS | FAIL | SKIP | 耗時 | 腳本 commit |
|---|---|---|---|---|---|---|
| BOOT-3 | PASS | 1 | 0 | 0 | 62s | c4a7fc21f |
| CC-ALLTOOLS | PASS | 2 | 0 | 5 | 3s | 06eccd6fb |
| D-004 | PASS | 3 | 0 | 2 | 3s | ba0214dea |
| D-005 | PASS | 8 | 0 | 1 | 66s | c4333f487 |
| D-008 | PASS | 4 | 0 | 0 | 10s | 41d9a2fd4 |
| D-009 | PASS | 4 | 0 | 2 | 10s | d833b03ac |
| D-017 | PASS | 5 | 0 | 2 | 7s | 5d8054802 |
| D-018 | FAIL | 1 | 5 | 0 | 2s | ff2396392 |
| D-019 | PASS | 3 | 0 | 9 | 1s | f752a5856 |
| D-020 | FAIL | 2 | 5 | 0 | 77s | d4b933250 |
| D-021 | PASS | 4 | 0 | 1 | 3s | ac4b55520 |
| D-022 | PASS | 7 | 0 | 0 | 4s | 5a4ba6f68 |
| D-023 | FAIL | 2 | 1 | 5 | 6s | c4a7fc21f |
| D-025 | PASS | 1 | 0 | 2 | 1s | c4a7fc21f |
| D-026 | PASS | 3 | 0 | 3 | 3s | a1a588e6a |
| D-027 | PASS | 10 | 0 | 2 | 22s | d833b03ac |
| D-028 | PASS | 4 | 0 | 5 | 3s | 27c6540ef |
| D-030 | PASS | 5 | 0 | 2 | 2s | 358759117 |
| D-031 | PASS | 4 | 0 | 1 | 4s | 52c8d53de |
| D-032 | PASS | 9 | 0 | 1 | 2s | f7329ca4c |
| D-033 | FAIL | 3 | 1 | 1 | 38s | d1f9804ce |

## 失敗明細
### D-018（FAIL，exit 1）
```
cargo-gate：oh-my-moda 的 Rust 編譯由 GitHub Actions 執行（使用者 2026-12-10）；本機只在 swe worktree（/home/ubuntu/Workspace/oh-my-moda-wt/）放行 cargo check／test（2026-12-14）。
  swe：在任務 worktree 的 oh-my-moda/ 內跑 cargo check --workspace --tests 與 cargo test --workspace --no-fail-fast，通過後 commit，以 python3 -I /home/ubuntu/Workspace/oh-my-moda/scripts/py/task_pr.py open <TaskID> 開／更新 PR；CI 仍是最終判定。
  出版／部署：用 CI 產出的執行檔（release-bin artifact），沒有可用的 CI 結果就 FAIL，不退回本機編譯。
CARGO-GATE BLOCK test /home/ubuntu/Workspace/ommd-sandbox/20261223-100128/oh-my-moda
FAIL 3 session 結束後 ECHO 恢復
cargo-gate：oh-my-moda 的 Rust 編譯由 GitHub Actions 執行（使用者 2026-12-10）；本機只在 swe worktree（/home/ubuntu/Workspace/oh-my-moda-wt/）放行 cargo check／test（2026-12-14）。
  swe：在任務 worktree 的 oh-my-moda/ 內跑 cargo check --workspace --tests 與 cargo test --workspace --no-fail-fast，通過後 commit，以 python3 -I /home/ubuntu/Workspace/oh-my-moda/scripts/py/task_pr.py open <TaskID> 開／更新 PR；CI 仍是最終判定。
  出版／部署：用 CI 產出的執行檔（release-bin artifact），沒有可用的 CI 結果就 FAIL，不退回本機編譯。
CARGO-GATE BLOCK test /home/ubuntu/Workspace/ommd-sandbox/20261223-100128/oh-my-moda
FAIL 4 --print／非 tty 路徑行為不變
cargo-gate：oh-my-moda 的 Rust 編譯由 GitHub Actions 執行（使用者 2026-12-10）；本機只在 swe worktree（/home/ubuntu/Workspace/oh-my-moda-wt/）放行 cargo check／test（2026-12-14）。
  swe：在任務 worktree 的 oh-my-moda/ 內跑 cargo check --workspace --tests 與 cargo test --workspace --no-fail-fast，通過後 commit，以 python3 -I /home/ubuntu/Workspace/oh-my-moda/scripts/py/task_pr.py open <TaskID> 開／更新 PR；CI 仍是最終判定。
  出版／部署：用 CI 產出的執行檔（release-bin artifact），沒有可用的 CI 結果就 FAIL，不退回本機編譯。
CARGO-GATE BLOCK test /home/ubuntu/Workspace/ommd-sandbox/20261223-100128/oh-my-moda
FAIL 5 cargo test --workspace 全套 0 failed
cargo-gate：oh-my-moda 的 Rust 編譯由 GitHub Actions 執行（使用者 2026-12-10）；本機只在 swe worktree（/home/ubuntu/Workspace/oh-my-moda-wt/）放行 cargo check／test（2026-12-14）。
  swe：在任務 worktree 的 oh-my-moda/ 內跑 cargo check --workspace --tests 與 cargo test --workspace --no-fail-fast，通過後 commit，以 python3 -I /home/ubuntu/Workspace/oh-my-moda/scripts/py/task_pr.py open <TaskID> 開／更新 PR；CI 仍是最終判定。
  出版／部署：用 CI 產出的執行檔（release-bin artifact），沒有可用的 CI 結果就 FAIL，不退回本機編譯。
CARGO-GATE BLOCK test /home/ubuntu/Workspace/ommd-sandbox/20261223-100128/oh-my-moda
PASS 6 PTY 測試納入測試套件並在此環境可跑
```
### D-020（FAIL，exit 1）
```
  ROOT=/home/ubuntu/Workspace/ommd-sandbox/20261223-100128/acc-D-020-2147954；oh-my-moda-cli 0.10.0-rc.6
INFO 3a （D-167，不計分）成立=False；非 TTY -p \xff\xfe\xe4\xb8\xad、stdin=空 → rc=101、送出請求 0 則；stderr：thread 'main' (2148193) panicked at /rustc/20ddd01716a87c0fcf06ae4752d85a4abc15bcdf/library/std/src/env.rs:877:51: called `Result::unwrap()` on an `Err` value: "\xFF\xFE中" note: run with `RUST_BACKTRACE=1` environment va
INFO 3b （D-167，不計分）成立=False；非 TTY -p、stdin=514120e4b80a → rc=2、送出請求 0 則；stderr：ommd: --print requires a prompt (positional argument, or stdin when it is not a terminal)
PASS 3c 非 TTY --interactive、stdin=e4b80a51412d4e4558540a → rc=1、送出請求 0 則；stderr：Error reading input: stream did not contain valid UTF-8
PASS 3d 對照：同一路徑輸入合法 UTF-8 → rc=0、stub 收到='QA 中文'
FAIL 2a 啟動前 IUTF8=False，出現提示後 IUTF8=True
FAIL 1a 沒有出現輸入提示：──────────────────────────❯ ────────────────────────────────────────────────────────────────────────────────────────────────────────────────────────/home/ubuntu/Workspace/ommd-sandbox/20261223-100128/acc-D-020-2147954/raw/proj probe moda ctx 0%⏵⏵ (shift+tab to cycle) esc to interrupt 0 agents87
FAIL 1c issue #3 原步驟（啟動時無 IUTF8，輸入「中」、退格、再輸入 QA-BS）→ stub 收到=None、rc=0
FAIL 1b 沒有出現輸入提示：───────────────────────────❯ ────────────────────────────────────────────────────────────────────────────────────────────────────────────────────────/home/ubuntu/Workspace/ommd-sandbox/20261223-100128/acc-D-020-2147954/bs/proj probe moda ctx 0%⏵⏵ (shift+tab to cycle) esc to interrupt 0 agents87
FAIL 2b tcsetattr 注入失敗（['2172845 ioctl(0, TCSETS2, {c_iflag=ICRNL|IXON|IUTF8, c_oflag=NL0|CR0|TAB0|BS0|VT0|FF0|OPOST|ONLCR, c_cflag=B38400|CS8|）→ IUTF8=False，仍可輸入，stub 收到=None、rc=0
  產物：/home/ubuntu/Workspace/ommd-sandbox/20261223-100128/acc-D-020-2147954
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
### D-033（FAIL，exit 86）
```
PASS 2 假後端不回應，read_timeout=5s 後明確失敗： [print rc=1 10s：ommd: request to 127.0.0.1 failed: read timeout, no data for 5s (OMMD_MODEL_READ_TIMEOUT_SECS): error sending request for url (http://127.0.0.1:41931/v1/message] [critique rc=1 5s：ommd auto-mode: request to 127.0.0.1 failed: read timeout, no data for 5s (OMMD_MODEL_READ_TIMEOUT_SECS): error sending request for url (http://127.0.0.1:41931/]
PASS 1 critique rc=0 耗時 35s（stub 沉默 35 秒，未被切斷），取得回饋 D033-SLOW-REPLY（stdout 16 bytes）
PASS 3 stream-json rc=0 耗時 36s（>30s 未被切斷），content_block_delta 36 個，首段到末段完整，result={"subtype":"success","is_error":false,"out":36,"chars":432}
SKIP 4 原始碼證據，未黑箱：tests/d033_client_timeouts.rs（見驗收檔）
FAIL HOME-GUARD 改動使用者 HOME 設定 ~/.claude/settings.json（內容改變；未還原，交使用者處理；中止本輪回歸）
```

REGRESS FAIL 4（新出現：D-020 D-033 ） HOME-GUARD 中止於 D-033，其餘腳本未跑
