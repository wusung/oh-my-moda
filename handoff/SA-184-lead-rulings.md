**Task ID:** SA-184（遺留事項裁決）
**From:** lead（wD:pT） **To:** platform / swe-1079（存查）
**日期：** 2026-12-05
**依據：** /home/ubuntu/Workspace/oh-my-moda/handoff/SA-184-merge-platform.md「遺留事項」1–2，該檔註明「交 lead 裁決」。

## 裁決

1. **`crates/oh-my-moda-cli/tests/d018_input_echo.rs`（develop 帶入，非本次引入）— 維持原狀，不改。**
   該檔以舊名（`ANTHROPIC_AUTH_TOKEN`／`ANTHROPIC_BASE_URL`／`OMD_SESSIONS_DIR`）跑 mock、依賴後備路徑，無 stderr 內容斷言（swe 已查證）。舊名後備路徑為 REQ-184 明訂的相容行為，現有測試正好覆蓋它；改成新名只會失去該覆蓋，並非修復。不在本批次處理。

2. **`load_isolated_with_managed()`（SA-174/D-018 帶入）未清 `OMMD_SETTINGS_FILE`／`OMMD_MANAGED_SETTINGS_FILE` — 接受為已知限制，本批次不修。**
   僅影響測試 helper（外層若設新名 `OMMD_*_SETTINGS_FILE` 會使隔離失效）；目前測試不設這些變數，無實際失敗案例。不另開任務 churn；若日後出現隔離相關 flaky，依 defect 流程登錄再修。

## 說明
- 兩項皆非本次 SA-184 交付範圍；維持批次最小化。SA-184 批次驗證以 merge handoff 所載重跑指令為準（`sa184_ommd_naming` 全綠 11 個）。
