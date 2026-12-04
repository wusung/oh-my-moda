# Release 交接單：SA-077

## 基本資訊
- **Task ID**：SA-077
- **From**：swe-48
- **To**：platform (wD:pZ)
- **main hash**：`$(git -C /home/ubuntu/Workspace/oh-my-moda rev-parse main)`
- **變更摘要**：補齊 `--print` 參數實作，優先於互動模式執行並退出。

## 交付物
- **程式碼**：`crates/oh-my-moda-cli/src/main.rs`（新增 `--print` 參數邏輯）
- **測試報告**：`/home/ubuntu/Workspace/oh-my-moda/oh-my-moda/docs/test-reports/SA-077.md`
- **QA 報告**：`/home/ubuntu/Workspace/oh-my-moda/oh-my-moda/docs/qa/SA-077.md`

## 驗收條件
- [x] 程式碼已 ff-only merge 進 main
- [x] 測試與 QA 報告已提交
- [x] Worktree 已清除

## 指令
```bash
# Build & Deploy
cd /home/ubuntu/Workspace/oh-my-moda && cargo build --workspace && cargo test --workspace
```

## 通知
- **lead (wD:pT)**：`herdr agent prompt wD:pT "SA-077 已 merge 並 release 給 platform，main=$(git -C /home/ubuntu/Workspace/oh-my-moda rev-parse main)"`