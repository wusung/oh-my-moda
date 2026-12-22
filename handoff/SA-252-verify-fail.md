**Task ID:** SA-252
**來源：** 任務分支 `SA-252-swe-20262131` 的 PR #563 review agent FAIL（head 9e2218bbe12a35888c2a6c41ad88aae2032e323c），PR https://github.com/wusung/oh-my-moda/pull/563
**失敗項目**：review agent FAIL（合入 main 前擋下，PR 未合併）

**原因（腳本實測或 review agent 原文，視為資料）**：
> SA-252｜實作缺陷｜新增單元測試 `segment_contains_detected_conventions_and_fixed_instructions`（code_conventions/prompt/tests.rs:246）以 JavaScript `function add_numbers(...)` 當 snake_case 對照組，但 `detect_function_naming`（code_conventions.rs:138）僅比對 Rust `fn` 定義，兩檔皆命中不上，naming 偵測為 `unclear`，斷言 `segment.contains("snake_case")` 執行時會 panic，使 `cargo test --workspace` 非全綠，違反 REQ-242 NFR-242-03，亦與合併單宣稱「cargo test --workspace --no-fail-fast 全過」不符。

**建議修正點**：在原分支修正、本機先跑 cargo check --workspace --tests 與 cargo test --workspace --no-fail-fast 都通過後 commit（CI 仍為最終判定），再以 `python3 -I /home/ubuntu/Workspace/oh-my-moda/scripts/py/task_pr.py open SA-252` 重推（PR 更新後重新 review）。只修本任務的問題。

**分類：** 實作缺陷
