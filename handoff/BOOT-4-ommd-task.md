# BOOT-4 ommd 自舉任務（ommd 執行用）

**工作目錄**：`/home/ubuntu/Workspace/oh-my-moda-wt/BOOT-4-selfhost/oh-my-moda`（分支 `BOOT-4-selfhost`，基於 develop `a146276`）
**執行者**：已部署的 ommd（`--print` + `--permission-prompts auto`），不是 moda agent

## 任務（只做這些，不做其他事）

1. Read `crates/oh-my-moda-agent/src/tool/fs.rs`，確認第 6 行是 `use std::path::{Path, PathBuf};`。
2. Edit：刪除該行（兩個 import 都未使用）。不改其他任何檔案、不修其他警告。
3. Bash：`cargo check --workspace`，確認不再出現 `fs.rs` 的 unused import 警告。
4. Bash：`cargo test --workspace`，確認全部通過（0 failed）。
5. Bash：`git add crates/oh-my-moda-agent/src/tool/fs.rs && git commit -m "BOOT-4: 移除 fs.rs 未使用的 Path/PathBuf import"`
6. 回報：commit hash、`cargo test --workspace` 末尾含 "test result" 的行。

## 禁止

- 不修改第 6 行以外的任何檔案；不修其他 warning；不改測試；不 push；不碰其他分支；不刪除任何檔案。
