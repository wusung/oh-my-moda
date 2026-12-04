**Task ID:** SA-049
**From:** swe-67
**To:** platform

## 變更摘要
實作 `ommd instance` 子命令，包含 `list`/`start`/`stop`/`restart`/`logs` 功能。

## 交付物
- 程式碼：
  - `/home/ubuntu/Workspace/oh-my-moda/oh-my-moda/crates/oh-my-moda-cli/src/instance.rs`
  - `/home/ubuntu/Workspace/oh-my-moda/oh-my-moda/crates/oh-my-moda-cli/src/main.rs`
  - `/home/ubuntu/Workspace/oh-my-moda/oh-my-moda/crates/oh-my-moda-cli/src/lib.rs`
  - `/home/ubuntu/Workspace/oh-my-moda/oh-my-moda/crates/oh-my-moda-cli/tests/instance.rs`
  - `/home/ubuntu/Workspace/oh-my-moda/oh-my-moda/crates/oh-my-moda-cli/README.md`
- 測試報告：`/home/ubuntu/Workspace/oh-my-moda/docs/test-reports/SA-049.md`
- QA 報告：`/home/ubuntu/Workspace/oh-my-moda/docs/qa/SA-049.md`

## main hash
`145c67b01695aa4bd3b0127db8187f51736e385a`

（`git rev-parse HEAD`：main = 145c67b「SA-049: 實作 ommd instance 子命令」，ff-only merge 自 SA-049-swe-67）

## 驗證步驟
1. ~~`git merge --ff-only SA-049-swe-67`~~（已完成：3ad042a → 145c67b）
2. `cd /home/ubuntu/Workspace/oh-my-moda/oh-my-moda && cargo test --workspace`（已在 merge 後執行，全部通過，instance 9/9）
3. `bash /home/ubuntu/Workspace/oh-my-moda/scripts/deploy-ommd.sh SA-049`

## 備註
- 所有測試皆通過
- QA 自審通過