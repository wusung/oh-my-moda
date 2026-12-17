# REQ-269：`sandbox.network.allowLocalPorts` 沙箱本地埠允許

**狀態：** 草案（2026-12-18，SA）

## 功能描述
Claude Code 2.1.352 新增 `sandbox.network.allowLocalPorts`，讓沙箱化命令在 macOS 上可連線到特定的 localhost 埠。

## Claude Code 行為（來源）
- Claude Code 2.1.352 changelog：「Added `sandbox.network.allowLocalPorts` to let sandboxed commands on macOS connect to specific localhost ports」【來源: https://code.claude.com/docs/en/changelog】

## 使用者故事
作為在沙箱化環境中執行命令的開發者，我希望能允許沙箱命令連線到特定的 localhost 埠，以便在受控制的網路環境中進行本地開發與測試。

## 功能需求 (FR)
FR-269-01：系統必須支援 `sandbox.network.allowLocalPorts` 設定。
FR-269-02：設定後，沙箱化命令必須能在 macOS 上連線到指定的 localhost 埠。

## 非功能需求 (NFR)
NFR-269-01：本地埠允許不得繞過沙箱的其他網路限制。
NFR-269-02：現有測試（`cargo test --workspace`）必須全綠。

## 驗收條件（可測試）
AC-269-01：設定 `sandbox.network.allowLocalPorts` 後，沙箱命令能連線到指定的 localhost 埠。
AC-269-02：未設定的本地埠仍受沙箱網路限制。

## 相依
- REQ-073 沙箱（沙箱隔離）

## 建議里程碑
M3 —— 實際排程由 PM 決定。

## 優先序與規模
- 優先序：P3
- 規模：S

## 依賴關係圖（Mermaid）
```mermaid
graph TD
    REQ-073[REQ-073 沙箱] --> REQ-269[REQ-269 sandbox.network.allowLocalPorts 沙箱本地埠允許]
```

## 開放問題（待裁決）
- OQ-1：ommd 沙箱是否支援網路埠層級控制，由 lead 裁決。

## 變更紀錄
- 2026-12-18：新建，根據 Claude Code 2.1.352 changelog，定義 `sandbox.network.allowLocalPorts` 沙箱本地埠允許需求。
