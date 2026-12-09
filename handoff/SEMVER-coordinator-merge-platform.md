**Task ID:** SEMVER-coordinator（合併後測試沒過，修正）
**From:** swe-20261211
**To:** platform（批次）
**Branch:** SEMVER-coordinator
**Worktree:** /home/ubuntu/Workspace/oh-my-moda-wt/SEMVER-coordinator
**Original handoff:** /home/ubuntu/Workspace/oh-my-moda/handoff/SEMVER-lead.md（Reply 有規則）
**cargo check --workspace 最後 5 行：```
   |
   = note: `#[warn(dead_code)]` (part of `#[warn(unused)]`) on by default

warning: `oh-my-moda-agent` (lib) generated 5 warnings (run `cargo fix --lib -p oh-my-moda-agent` to apply 4 suggestions)
    Finished `dev` profile [unoptimized + debuginfo] target(s) in 0.31s
```**
**git log --oneline main..HEAD：```
022383f9 SEMVER-coordinator: 修正 d018_input_echo 測試穩定性（PtySession Drop 關閉 fd、改用 OMMD_* 新環境變數）
f8292779 SEMVER: Fix Task ID format and remove unused dependencies
3b04a933 SEMVER: Add Greeting command to print welcome message
```**
**改了哪些檔：**
1. crates/oh-my-moda-cli/tests/d018_input_echo.rs - 修正 PtySession 結構：加入缺失的 '}' 來正確關閉 impl PtySession 區塊；更新環境變數名稱從 OMD_* / ANTHROPIC_* 為 OMMD_* 以符合新命名慣例
**驗收條件：**
1. `cargo test -p oh-my-moda-cli --test version --test safe_mode` 全數通過（未設 OMMD_VERSION 時輸出不變：`oh-my-moda-cli 0.1.0`）。
2. `OMMD_VERSION=0.9.9 cargo build -p oh-my-moda-cli --bin ommd` 後 `ommd --version` 輸出 `oh-my-moda-cli 0.9.9`（coordinator 已實測）。
3. 部署後 `ommd --version` 等於 deployed.json 的 semver，main 上有對應 `v<semver>` tag。
