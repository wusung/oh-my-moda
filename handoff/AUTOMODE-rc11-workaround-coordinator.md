**Task ID:** AUTOMODE-rc11-workaround
**From:** lead（wD:pT，依 triage 2026-12-20 rc.11 auto 模式回歸報告）
**To:** coordinator
**日期：** 2026-12-20

## 問題
rc.11（cfb2fef21）起 D-058 讓 settings 小寫 `"auto"` 生效；`~/.ommd/settings.json` 與 `~/.claude/settings.json` 皆為 `permissions.defaultMode="auto"`，ommd 進入分類器模式，寫入類工具（含 Bash `echo hello`）被 `classifier_request_deny`。`--permission-prompts auto`、`--permission-mode bypassPermissions` 在 `-p` 下都無法覆寫（D-057 與新 defect 修正中）。影響：swe-ommd、qa 以部署版 ommd 跑的流程。

## 請求（流程面）
1. swe-ommd 啟動（/home/ubuntu/Workspace/oh-my-moda/scripts/swe-ommd-ensure.sh、/home/ubuntu/Workspace/oh-my-moda/scripts/swe-ommd-reload.sh）改以 `--settings <檔>` 啟動，檔內 `{"permissions":{"defaultMode":"bypassPermissions"}}`（triage 已實測可繞過）。不要改真實 `~/.ommd/settings.json`／`~/.claude/settings.json`（使用者設定）。
2. 盤點 qa 常設程序：qa 驗收一律在沙盒假 HOME，不受影響；若有以真實 HOME 跑部署 ommd 的流程，同樣改 `--settings`。
3. D-057 與新 defect（--permission-prompts auto 不走分類器）部署後，評估是否還原（與 /home/ubuntu/Workspace/oh-my-moda/handoff/PERMISSION-PROMPTS-alias-coordinator.md 同批處理）。
結果寫 Reply。

## Reply
