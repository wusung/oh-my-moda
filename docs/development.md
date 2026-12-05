# 開發與建置指南

本文件面向貢獻者與維護者；使用者上手方式見 [README.md](../README.md)。
以下路徑皆以 **repo 根目錄**（本倉庫根目錄）為基準；程式碼位於 `oh-my-moda/` 子目錄。

## 前置條件

- Rust 工具鏈（建議使用 `rustup`；版本見 `oh-my-moda/rust-toolchain.toml`）
- Git

## 建置方式

```bash
# 複製倉儲
git clone <repository-url>
cd oh-my-moda   # repo 根目錄

# 建置專案（所有 crates）
cd oh-my-moda && cargo build --workspace
```

建置完成後，執行檔位於：

- `oh-my-moda/target/debug/ommd`（開發版本）
- 釋放版本：`cd oh-my-moda && cargo build --release --workspace`

## 測試

```bash
cd oh-my-moda && cargo test --workspace
```

## 部署腳本

部署由 `scripts/deploy-ommd.sh` 執行：

```bash
bash scripts/deploy-ommd.sh <TaskID>
```

此腳本會：

1. 以 main 分支建立臨時 worktree
2. 執行 `cargo install --locked --force`
3. 進行煙霧測試（`--version`／`--help`）
4. 寫入部署資訊至 `~/.local/state/oh-my-moda/deployed.json`
5. 更新 `DEPLOYMENTS.md` 並 commit
6. 打標籤 `deploy-<時間>-<hash>`

其他用法：

- `bash scripts/deploy-ommd.sh --status`：顯示目前部署的版本（hash 與執行檔路徑）
- `bash scripts/deploy-ommd.sh --rollback`：還原至上一版（`~/.cargo/bin/<執行檔>.prev`）

腳本最後一行輸出 `DEPLOY PASS <hash>` 或 `DEPLOY FAIL <原因>`。

## 目錄結構

以 repo 根目錄為基準：

```
/
├── AGENTS.md                 # 多角色協作規範
├── README.md                 # 專案簡介
├── DEPLOYMENTS.md            # 部署紀錄
├── docs/                     # repo 層級文件
│   ├── changelog.md          # 變更紀錄
│   ├── coordination/         # 協調與稽核紀錄
│   ├── qa/                   # 品質稽核報告
│   └── test-reports/         # 測試報告
├── handoff/                  # 角色間交接單
├── scripts/                  # deploy-ommd.sh、integrate.sh、hooks/ 等
├── skills/                   # 共享 agent skills
└── oh-my-moda/               # 程式碼工作區（cargo workspace）
    ├── Cargo.toml
    ├── main.rs               # 主入口點
    ├── rust-toolchain.toml   # Rust 工具鏈版本
    ├── TOOL_FRAMEWORK_DESIGN.md  # 工具框架設計文件
    ├── crates/               # 各功能 crate
    │   ├── oh-my-moda-agent  # 代理核心框架
    │   ├── oh-my-moda-cli    # CLI 介面實作
    │   ├── oh-my-moda-config # 配置管理
    │   ├── oh-my-moda-hooks  # Hooks 系統
    │   ├── oh-my-moda-model  # 模型介面
    │   ├── oh-my-moda-skills # 技能系統
    │   └── oh-my-moda-ui     # 使用者介面
    ├── docs/                 # 程式內部文件
    │   ├── requirements/sa/  # 需求規格（REQ-NNN-*.md）
    │   ├── acceptance/       # 驗收報告
    │   ├── qa/               # 品質保證報告
    │   ├── test-reports/     # 測試報告
    │   └── coordination/     # 協調記錄
    ├── examples/             # 使用範例
    └── target/               # 建置產出目錄
```
