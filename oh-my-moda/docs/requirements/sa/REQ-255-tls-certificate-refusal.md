# REQ-255：TLS 拒絕非授權中心憑證

**狀態：** 草案（2026-12-15，SA）

## 功能描述
TLS 變更為拒絕未標示為憑證授權單位（CA）的受信根與中繼憑證，或限定為其他用途的憑證；需重新簽發並移除舊副本。

## Claude Code 行為（來源）
- Claude Code 2.1.347 changelog：「Changed (breaking) TLS to refuse trusted root and intermediate certificates that aren't marked as a certificate authority, or that are limited to another use. Reissue them and remove old copies」【來源: https://code.claude.com/docs/en/changelog】

## 使用者故事
作為 ommd 使用者，我希望 TLS 僅信任正確標示為 CA 的根與中繼憑證，以避免誤用非 CA 憑證導致的安全風險。

## 功能需求 (FR)
FR-255-01：系統必須拒絕未標示為憑證授權單位（CA）的受信根憑證。
FR-255-02：系統必須拒絕未標示為 CA 的受信中繼憑證。
FR-255-03：系統必須拒絕限定為其他用途（非 CA）的憑證。

## 非功能需求 (NFR)
NFR-255-01：變更為 breaking change，升級文件須說明重新簽發與移除舊副本的步驟。
NFR-255-02：現有測試（`cargo test --workspace`）必須全綠。

## 驗收條件（可測試）
AC-255-01：未標示為 CA 的根憑證應被 TLS 拒絕。
AC-255-02：未標示為 CA 的中繼憑證應被 TLS 拒絕。
AC-255-03：限定為非 CA 用途的憑證應被 TLS 拒絕。

## 相依
- REQ-162 OTel 遙測（若涉及 TLS 連線追蹤）

## 建議里程碑
M3 —— 實際排程由 PM 決定。

## 優先序與規模
- 優先序：P1
- 規模：M

## 依賴關係圖（Mermaid）
```mermaid
graph TD
    REQ-255[REQ-255 TLS 拒絕非 CA 憑證]
```

## 開放問題（待裁決）
- OQ-1：ommd 現行 TLS 憑證驗證邏輯位於何處，需由 lead 裁決修改點。

## 變更紀錄
- 2026-12-15：新建，根據 Claude Code 2.1.347 changelog，定義 TLS 拒絕非授權中心憑證需求。