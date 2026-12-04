# 模組化工具框架設計

## 目標與範圍

此框架旨在為 `ommd` agent 提供一種標準化、易於擴充的方式來開發、註冊和使用工具。工具應該是獨立的、可重複使用的元件，能夠透過統一的介面與 agent 互動。

核心目標：
- 定義清晰的工具介面（Trait）
- 提供工具開發的最佳實踐與指南
- 支援工具的動態註冊與發現
- 確保工具的文件與說明的一致性
- 保持與現有 `ommd` agent 的相容性

## 核心概念

### 工具 (Tool)
工具是實作 `Tool` trait 的結構體，提供特定功能（如檔案操作、指令執行、API 調用等）。每個工具應該有：
- 靜態名稱 (`name`)
- 功能描述 (`description`)
- 異步呼叫方法 (`invoke`)，接受 JSON 參數並回傳 JSON 結果

### 工具註冊 (Tool Registry)
工具註冊負責管理可用工具的集合，允許 agent 在運行時查詢、載入和執行工具。

### 工具元資料 (Tool Metadata)
除了基本的 `name` 和 `description` 外，工具可以選擇提供額外的元資料用於文件生成、工具探索和自動化測試。

## 工具介面規格

現有的 `Tool` trait (位於 `oh_my_moda_agent::tool::Tool`) 已經定義了基本契約：

```rust
#[async_trait]
pub trait Tool: Send + Sync {
    fn name(&self) -> &'static str;
    fn description(&self) -> &'static str;
    async fn invoke(&self, args: Value) -> Result<Value, anyhow::Error>;
}
```

我們建議保持此介面不變，但可以透過以下方式擴充：
- 使用選擇性的元資料 trait（如 `ToolMetadata`）來提供額外資訊。
- 提供宏或輔助函式來簡化常見工具模式的實作（例如，CRUD 工具）。

## 工具開發指南

### 1. 命名與描述
- 工具名稱應該是小寫、使用底線分隔的靜態字串（例如 `fs`, `bash`, `git`）。
- 描述應該簡潔地說明工具的主要用途，限制在一到兩句話內。

### 2. 參數與回傳值
- 所有參數與回傳值應該使用 `serde_json::Value` 來確保與 agent 的 JSON-based 通訊相容。
- 建議在工具文件中明確定義參數 schema（使用 JSON Schema 描述），即使程式碼中不強制執行，也應該在 docstring 中提供。
- 參數驗證應該在 `invoke` 方法內進行，並回傳描述性的錯誤訊息。

### 3. 錯誤處理
- 工具應該返回 `Result<Value, anyhow::Error>`。
- 錯誤訊息應該提供足夠的資訊來除錯，但不要洩漏敏感資訊。
- 對於可預期的錯誤（例如，檔案不存在），應該返回具體的錯誤訊息。

### 4. 執行緒安全
- 由於工具必須實作 `Send + Sync`，所有內部狀態必須是執行緒安全的，或使用適當的同步原語。

### 5. 依賴管理
- 工具應該將第三方依賴降到最低，並明確在 `Cargo.toml` 中宣告。
- 若工具需要特殊的運行時依賴（例如，特定的 CLI 工具），應該在文件中說明，並在 `invoke` 方法中優雅地處理缺失依賴的情況。

## 工具註冊與發現

### 靜態註冊
在應用程式啟動時，透過 `Agent::register_tool` 方法手動註冊工具。這是目前的做法，適合於內建工具。

### 動態註冊（未來擴充）
為了支援插件式架構，我們可以考慮：
1. 定義一個 `ToolPlugin` trait，允許從動態庫載入工具。
2. 提供一個工具目錄（tool catalog）來掃描指定目錄或 crate 中的工具。
3. 使用 Rust 的 `plugin` 功能（儘管目前仍實驗性）或透過介紹動態載入的機制（例如，`dylib`）。

然而，考慮到複雜度與安全性，第一階段我們建議保持靜態註冊，並在文件中清晰地說明如何新增工具。

## 工具文件與說明

每個工具應該包含：
1. 程式內文件（docstring）說明工具的用途、參數格式、回傳值範例和可能的錯誤。
2. 一個範例呼吸（example）展示典型用法。
3. （選擇性）一個單元測試套件來驗證工具的行為。

我們建議使用 `rustdoc` 標準來撰寫文件，並透過 `cargo doc` 生成文件。

## 範例：實作一個新工具

以下是實作一個簡單的 `echo` 工具的步驟：

1. 建立新的工具檔案：`crates/oh-my-moda-agent/src/tool/echo.rs`
2. 實作 `EchoTool` 結構體和 `Tool` trait。
3. 在 `tool/mod.rs` 中公開新工具。
4. 在 `main.rs` 中註冊工具（若需要）。

### EchoTool 實作範例

```rust
use crate::tool::Tool;
use async_trait::async_trait;
use serde_json::{json, Value};

/// 一個簡單的回聲工具，返回傳入的訊息。
pub struct EchoTool;

impl EchoTool {
    pub fn new() -> Self {
        Self
    }
}

#[async_trait]
impl Tool for EchoTool {
    fn name(&self) -> &'static str {
        "echo"
    }

    fn description(&self) -> &'static str {
        "Returns the input message unchanged. Useful for testing."
    }

    async fn invoke(&self, args: Value) -> Result<Value, anyhow::Error> {
        let message = args.get("message")
            .and_then(|v| v.as_str())
            .ok_or_else(|| anyhow::anyhow!("Missing or invalid 'message' argument"))?;

        Ok(json!({ "echo": message }))
    }
}
```

### 註冊工具

在 `main.rs` 的 `run` 分支中，加入：
```rust
agent.register_tool(EchoTool::new());
```

## 與現有系統的整合

此框架設計為向下相容：
- 現有的 `FsTool` 和 `BashTool` 無需修改即可繼續使用。
- 新工具只需實作 `Tool` trait 並透過 `Agent::register_tool` 註冊即可。
- Agent 的 `run` 方法不需要變更，因為它只依賴於 `Tool` trait。

未來，我們可以考慮將工具註冊抽象為一個 `ToolRegistry` 結構體，以支援更複雜的場景（如工具群組、版本控制等），但這不是第一階段的必要步驟。

## 結論

此模組化工具框架提供了：
- 一個穩定且簡單的工具介面
- 清楚的開發指南以確保品質與一致性
- 一條清晰的路徑來貢獻新工具到專案
- 與現有 `ommd` agent 的無縫整合

透過遵循此設計，我們可以建立一個豐富的工具生態系統，增強 `ommd` agent 的能力，同時保持代碼的可維護性和擴充性。