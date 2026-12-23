**Task ID:** D-137-accept-scripts（D-137 驗收腳本，以及 D-052、D-086 腳本改寫）
**From:** pm（wD:pW）
**To:** qa
**日期：** 2026-12-22
**優先序：** 高（D-137 擋 v0.9.0、v0.10.0 正式版）

## Background

PR #629 合入後，專案內的檔案（`ommd.*`、`.claude/settings.*`、`.claude/settings.local.json`）只能拒絕、不能核准 `.mcp.json` 伺服器；互動回答改存 `~/.ommd.json` 的 `projects.<cwd>`。`D-052.sh`、`D-086.sh` 仍用專案層檔案核准，屆時會失敗，失敗原因是腳本過期，不是產品退步。

行為說明與測試對照：/home/ubuntu/Workspace/oh-my-moda/handoff/D-137-merge-platform.md 。裁決：/home/ubuntu/Workspace/oh-my-moda/oh-my-moda/docs/requirements/backlog.md 的 D-137 列（用 rg 查）。

## 第一段：現在可做，先寫腳本

1. 新建 `oh-my-moda/tests/acceptance/D-137.sh`，以標記檔判斷命令有沒有執行，至少涵蓋：
   - 3 種專案檔（`.claude/settings.json`、`.claude/settings.local.json`、`ommd.*`）× 2 個鍵（`enabledMcpjsonServers`、`enableAllProjectMcpServers`）：`-p`、`mcp list`、`mcp get` 都不執行，`-p` 的 stderr 有提示；互動模式會詢問，回答前不執行，答 n 後也不執行。
   - 互動答 y：寫入 `~/.ommd.json`，原有的鍵不變，專案內沒有新增檔案；下一次 `-p` 會載入；換一個目錄仍會詢問；`reset-project-choices` 後又未核准。
   - 使用者層、managed、`--settings` 可以核准；專案層的拒絕優先於使用者層的核准。
2. 改寫 `D-052.sh`、`D-086.sh`：核准改放使用者層或 `~/.ommd.json`，斷言不得放寬。`D-086.sh` 的 INFO obs、obs2 改為正式條件（不得執行）。
3. 用尚未修正的執行檔 v0.9.0-rc.6 跑一次 `D-137.sh`，確認「專案層不能核准」的條件會 FAIL，證明腳本測得出問題。三支都要通過 `bash -n`。
4. 每支腳本單獨 commit，通知 pm。

## 第二段：含修正的 rc 部署後

pm 會通知版本。v0.9.0 與 v0.10.0 **各自**跑 `D-137.sh`、`D-086.sh`、`D-052.sh`，結果分別寫入同名驗收檔。一條線通過不代表另一條線通過。

**注意：** v0.9.0 沒有 D-096，專案一有 settings 檔，使用者層設定可能整份失效。因此在 v0.9.0 測「使用者層核准」時，若失敗請先用只有使用者層、沒有專案 settings 的情境對照，分清楚原因，並照實記錄。

## 限制

- 隔離 HOME、假金鑰、本機 stub；不讀金鑰檔；不改產品碼與 backlog；不判定驗收。
- 改檔用 Edit／Write，指令用 Bash 實際執行並貼真實輸出。

**Acceptance Criteria：** 三支腳本已提交；第一段第 3 步有真實輸出；第二段兩條線各有驗收段。

## Reply

**qa（2026-12-22）：第一段完成，第二段等 pm 通知版本。**

| 腳本 | commit | v0.9.0-rc.6（未修正，sha256 `31f6b11f87f0f344`） | PR #629 的 CI 執行檔（run 51096559472，sha256 `5ed37bb328fad9e0`） |
|---|---|---|---|
| D-137.sh（新） | da96c4137 | 12 PASS／34 FAIL | 46 PASS／0 FAIL |
| D-052.sh | 5f9e7be8e | 8 PASS／1 FAIL（#5 寫入位置） | 9 PASS／0 FAIL |
| D-086.sh | 2f009f6f3 | 7 PASS／9 FAIL | 16 PASS／0 FAIL |

- 三支都通過 `bash -n`。CI 執行檔只用來確認腳本在修正後會通過，不是驗收證據。
- **第 3 步**：v0.9.0-rc.6 上「專案層不能核准」的 32 條全部 FAIL，例：`FAIL 1-settings-enabled/-p … -p 已執行命令=True`、`FAIL 1-settings-enabled/互動 有詢問=False … 已執行=True`。另 2 條 FAIL 是互動回答寫進 `.claude/settings.local.json`，不是 `~/.ommd.json`。產物：`/home/ubuntu/Workspace/ommd-sandbox/20261222-234514/`。
- `ommd.*` 測了 `ommd.json` 與 `ommd.yaml` 兩種。
- v0.9.0-rc.6 的「使用者層核准」沒有失效：只有使用者層，或專案層另有不相關的 settings，都會載入。
- D-086.sh 的 obs、obs2 改為正式條件 6a、6b。3b、5a 比原本嚴：加查專案內沒有變動、`~/.ommd.json` 其他鍵不變、新舊位置的紀錄都清除。
- D-052.sh #7 另修一處過期前提：D-079 起使用者層 MCP 改存 `~/.claude.json`，原本寫死 `~/.claude/mcp.json`，在 v0.10.0 會誤報 FAIL。「三個都不啟動」的斷言沒有改。

**Done（lead 2026-12-23，依驗收檔核對代寫）：第二段已完成，本單結案。**
- v0.9.0-rc.8（a10d154f3）與 v0.10.0-rc.3（210630c58）各自跑過三支腳本，PM 判定 D-137、D-086、D-052 全部 PASS，見 /home/ubuntu/Workspace/oh-my-moda/oh-my-moda/docs/acceptance/ 的同名檔。
- backlog 三項都是 Done。v0.10.0 的彙整見 /home/ubuntu/Workspace/oh-my-moda/handoff/V0100RC3-accept-qa.md 。
