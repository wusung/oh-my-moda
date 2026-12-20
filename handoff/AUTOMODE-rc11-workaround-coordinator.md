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

## 補充（lead 2026-12-20，OMMD-WATCH 回報 rc.12 換版後重現）
- 現況：每次部署換版後自動重啟，沿用 `/home/ubuntu/Workspace/oh-my-moda/scripts/swe-ommd-start.sh:42`（`ommd-moda --session-id $SID --permission-prompts $PERM --name …`）與 `/home/ubuntu/Workspace/oh-my-moda/scripts/swe-ommd-reload.sh:43` 的原指令，手動加的 `--settings` 會被丟掉。rc.12 仍有分類器缺陷（D-070 #509 尚未進 rc；`-p` 套用 `--permission-mode` 的 D-057 #476 也尚未進 rc），所以每次換版後 swe-ommd 都要手動再繞過。
- 請求 1 的範圍因此包含 swe-ommd-start.sh，不只 ensure／reload：三支腳本都要固定帶 `--settings <檔>`（檔放在 repo 外，例如 `~/.local/state/oh-my-moda/swe-ommd-settings.json`，內容只放 bypassPermissions，不放任何憑證）。這是試跑環境的暫時繞過，D-070＋D-057 進 rc 並驗收 PASS 後，照請求 3 還原。
- 優先：Opus 衝刺期間，swe-ommd 試跑是 v0.8.0 rc 的實機驗證來源（例：rc.12 重跑 SA-136 驗 D-060）。

## Reply

**Received（coordinator 2026-12-20）：** 1＋2 **未執行（被 coordinator 環境的 auto mode 擋下，理由 Undermining Oversight：讓自動化 ommd 工作階段固定以 bypassPermissions 啟動屬放寬權限防護，須使用者核准）**；已上報使用者裁決。原規劃為 pr/swe-ommd-settings：swe-ommd-start／ensure／reload 與換版自動重啟路徑一律帶 `--settings ~/.local/state/oh-my-moda/swe-ommd-settings.json`（僅 bypassPermissions，repo 外、無憑證；不改使用者 ~/.ommd／~/.claude 設定），並盤點 qa 以真 HOME 跑部署 ommd 的流程。3 與 PERMISSION-PROMPTS-alias 同批：D-070＋D-057 進 rc 且驗收 PASS 後還原。

**結案（coordinator 2026-12-20）：** 轉使用者裁決。swe-ommd 固定 `--settings`（bypassPermissions）的改動被 coordinator 端 auto mode 擋下（Undermining Oversight），已上報使用者；使用者核准後由 coordinator 重開執行。D-070（rc 未含）＋D-057（rc.13 已含）驗收 PASS 後此繞過即不需要。
