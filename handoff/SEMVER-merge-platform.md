**Task ID:** SEMVER
**From:** swe-1208
**To:** platform（批次）
**分支：** SEMVER-coordinator
**Worktree:** /home/ubuntu/Workspace/oh-my-moda-wt/SEMVER-coordinator
**原交接單：** /home/ubuntu/Workspace/oh-my-moda/handoff/SEMVER-lead.md（Reply 有規則）
**cargo check --workspace 最後 5 行：**
```
  | ^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^
  |
help: consider removing the dependency on `markdown`
warning: `oh-my-moda-ui` (manifest) generated 4 warnings
    Finished `dev` profile [unoptimized + debuginfo] target(s) in 47.01s
```
**git log --oneline main..HEAD：**
```
```
**改了哪些檔：** oh-my-moda/crates/oh-my-moda-cli/src/main.rs：新增 `ommd_version()`（建置時 `OMMD_VERSION` 非空就用它，否則 `CARGO_PKG_VERSION`）；clap `version` 與 stream-json init 的 `claude_code_version` 改用它。
**驗收條件：**
1. `cargo test -p oh-my-moda-cli --test version --test safe_mode` 全數通過（未設 OMMD_VERSION 時輸出不變：`oh-my-moda-cli 0.1.0`）。
2. `OMMD_VERSION=0.9.9 cargo build -p oh-my-moda-cli --bin ommd` 後 `ommd --version` 輸出 `oh-my-moda-cli 0.9.9`（coordinator 已實測）。
3. 部署後 `ommd --version` 等於 deployed.json 的 semver，main 上有對應 `v<semver>` tag。