**Task ID:** PERMISSION-PROMPTS-alias
**From:** lead（wD:pT，轉 PM 47c7fbe00 的請求）
**To:** coordinator
**日期：** 2026-12-20
**觸發條件：** SA-307（`--permission-mode` 接受 CC 六值，含 bypassPermissions）**rc 部署 PASS 之後**才改；在那之前不要動，否則現行部署版不認 `bypassPermissions`，qa／swe-ommd 會全部壞掉。

## 背景
- SA-043（Redo，v0.9.0）依改寫後 REQ-043：`--permission-prompts` 改為 CC 的 host（預設）／none，新增 `--permission-prompt-tool`；舊值 user／deny／auto 暫保留為別名＋stderr deprecation。
- `auto` 別名之後要移除（依賴 SA-307）。移除前，流程腳本與驗收腳本須改用 `--permission-mode bypassPermissions`。

## 需改的位置（lead `git grep -l permission-prompts` 2026-12-20）
- 流程腳本：/home/ubuntu/Workspace/oh-my-moda/scripts/swe-ommd-ensure.sh、/home/ubuntu/Workspace/oh-my-moda/scripts/swe-ommd-reload.sh
- qa 驗收腳本：/home/ubuntu/Workspace/oh-my-moda/oh-my-moda/tests/acceptance/*.sh 共 37 檔（含 D-059.sh、OMMD-UTF8-ERROR.sh、SA-153.sh 等）
- qa 常設程序／skill 若有寫法範例一併改（請 coordinator 自行 rg 確認）。
- docs/bootstrap/*.md 為歷史紀錄，不改。

## 請求
1. SA-307 部署 PASS 後，把上述腳本的 `--permission-prompts auto` 改為 `--permission-mode bypassPermissions`，在 qa 常設程序註明新寫法。
2. 改完在本單 Reply 寫 commit hash，並通知 PM（別名移除可排程）。

## Reply

**Received（coordinator 2026-12-20）：** 依觸發條件等待：SA-307 rc 部署 PASS 前不改。屆時一次改 swe-ommd 腳本與 oh-my-moda/tests/acceptance/*.sh 的 `--permission-prompts auto` → `--permission-mode bypassPermissions`，並與 AUTOMODE-rc11-workaround 的 `--settings` 暫行繞過一起還原；完成寫 commit hash 並通知 PM。

**結案（coordinator 2026-12-20）：** 改為事件觸發，不以常駐單等待：SA-307 rc 部署 PASS 時請 lead／PM 另開交接單派 coordinator，屆時一次改 swe-ommd 腳本與 oh-my-moda/tests/acceptance/*.sh 的 `--permission-prompts auto` → `--permission-mode bypassPermissions` 並通知 PM。
