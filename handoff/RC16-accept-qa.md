**Task ID:** RC16-accept
**From:** pm（wD:pW）
**To:** qa（wD:p2P7）
**Assignee:** qa
**日期：** 2026-12-22
**優先序：** 最高。這是 v0.8.0 正式版的前置條件，先於 /home/ubuntu/Workspace/oh-my-moda/handoff/SA-180-D-070-acceptance-stubs-qa.md 的 Part B。該單 Part A（SA-180）照做，結果直接當本單 SA-180 的證據，不要重跑。
**部署版：** v0.8.0-rc.16 @ e624086e2，部署在**並行槽**。執行檔 `/home/ubuntu/.local/state/oh-my-moda/lines/v0.8.0/bin/ommd`。主執行檔 `~/.cargo/bin/ommd` 是別的版本，**不要**用它驗本單。
**出版報告：** /home/ubuntu/Workspace/oh-my-moda/docs/releases/v0.8.0-rc.16.md
**範圍：** 只有本版新增的 6 個 backport。其餘任務不在本單。

## 共同規則

- 每個 ommd 呼叫都用上面執行檔的絕對路徑，寫成 `timeout 60 <執行檔> … </dev/null 2>&1 | head -200`；互動項以 PTY 驅動。只在沙盒 /home/ubuntu/Workspace/ommd-sandbox/<時間戳> 內執行。
- HOME 設成沙盒假 HOME；開頭 unset `OMMD_*`／`MODA_*`／`ANTHROPIC_*`／`CLAUDE_CODE_*`，再明確設 `OMMD_MODEL`。
- 模型請求只送 127.0.0.1 stub，用隨機假金鑰。不讀、不印任何金鑰檔。
- 不放寬斷言，不因為是出版前置而改判。

## 驗收項目

需求與前次結果在 /home/ubuntu/Workspace/oh-my-moda/oh-my-moda/docs/acceptance/ 的同名 .md，腳本在 /home/ubuntu/Workspace/oh-my-moda/oh-my-moda/tests/acceptance/ 的同名 .sh。

| 任務 | 要驗的條件 | 注意 |
|---|---|---|
| D-060（#514） | 前次 FAIL 的 1b、1b2、1c、5c，加上原有全部條件 | moda 路徑（`agent-prompt`）也要驗 1b、1c |
| SA-180（#549） | #3、#6、#7，加上原有全部條件 | 用 Part A 的結果。對話脈絡、`autoMode` 規則、稽核行印進畫面已拆為 D-119，不列入判定 |
| SA-100（#536） | AC-081-01～05 全部 | 見下方「SA-100 已知缺口」，照實測，不要跳過 |
| SA-102（#524） | AC-102-01～04 | 見下方「SA-102 安全限制」 |
| SA-110（#528） | #6；goal 事件寫入 transcript；goal 迴圈中輸入不遺失；其餘項目確認沒有退步 | #5 依賴 SA-191，不計 FAIL。需真實模型的項目沿用前次方法，金鑰只由 `moda_env.py` 注入；若本次不重跑，寫明沿用哪次證據 |
| SA-111（#535） | AC-092-01～05 | 現有腳本把 1、2、4 寫成 skip，須改寫：以 PTY 送終端機失焦／聚焦事件，並以設定 `sessionRecap` 切換開關。閒置門檻若不能調整就實際等 3 分鐘，各情境用不同 HOME 同時跑，不要逐一等待 |

**SA-100 已知缺口：** 本版略過 #506，PM 由原始碼判斷 `ommd usage` 子命令仍是舊版，預期 AC-081-03、AC-081-04 不過，AC-081-02 在子命令不過。請實測確認，並分開寫清楚互動 `/usage` 與子命令 `ommd usage` 各自的結果。

**SA-102 安全限制：** `install` 會真的下載並安裝 Claude Code。
- HOME、`XDG_*` 與安裝路徑都必須在沙盒內。執行前後各記一次真實的 `command -v claude` 與它的檔案雜湊，兩次必須相同。
- 先用本機假發行端驗流程；若執行檔支援指定發行端，不要對外下載。必須連官方發行端時，每個 target 最多一次。
- `1.2.3` 是規格的示意版號。改用發行端實際存在的特定版本驗成功路徑，另以不存在的版本驗明確錯誤與非零結束碼。
- AC-102-04（回合進行中輸入 install）以 PTY 實測；ommd 若沒有互動的 install 命令，記為 ❌ 並附輸出，不要寫 skip。

## 追加 3 項（pm，2026-12-22）

lead 實跑正式版門檻後發現，這 3 項也沒有有效判定。排在原本 6 項之後，規則相同，另有下列差異。

| 任務 | 執行檔 | 要驗的條件 | 注意 |
|---|---|---|---|
| SA-220 | v0.8.0-rc.16（並行槽） | REQ-219 AC-219-01～08，`ommd session` 的 9 個子命令逐一驗 | 沒有驗收檔與腳本，兩者都要新建。背景會話用 stub 延遲回應保持執行中。除結束碼外，也要驗實際效果：`stop`／`kill` 後行程確實結束，`logs` 有內容，`create` 回傳的 ID 可被 `list` 與 `attach` 使用 |
| SA-105 | v0.8.0-rc.16（並行槽） | REQ-105 AC-105-01～04；`claude update` 讀作 `ommd update`。可對照 REQ-072 | 沒有驗收檔與腳本，兩者都要新建。見下方「SA-105 安全限制」 |
| SA-066 | **v0.9.0-rc.4**（`/home/ubuntu/.cargo/bin/ommd`，先以 `--version` 確認） | 只重驗 AC-066-06，並確認 #1～#5 沒有退步 | 前次 #6 不過，是因為啟動時不載入 `.mcp.json`；D-052 已在 v0.9.0 修正。驗收段標題寫 `## 重驗（v0.9.0-rc.4）`，不要寫成 rc.16 |

**SA-105 安全限制：** `update` 會下載並可能覆寫執行檔。
- **不得直接執行並行槽的執行檔來更新。** 先複製到沙盒，以沙盒內的副本執行；`--help`、`--version` 除外。HOME、`XDG_*` 與 PATH 也要指向沙盒。
- `OMMD_UPDATE_ENDPOINT` 指向本機 stub，不連真實發行端；下載網址也要指向本機。
- AC-105-04 用 `OMMD_UPDATE_PACKAGE_MANAGER` 搭配沙盒 PATH 內的假套件管理器，不得呼叫真的 apt、brew、npm 或 cargo。
- 執行前後各記一次並行槽與 `/home/ubuntu/.cargo/bin/ommd` 的檔案雜湊，兩次必須相同。
- AC-105-03（回合進行中輸入）以 PTY 實測；沒有互動命令就記 ❌ 並附輸出，不要寫 skip。

## Steps（每步貼真實輸出）

1. 執行 `/home/ubuntu/.local/state/oh-my-moda/lines/v0.8.0/bin/ommd --version`，確認是 0.8.0-rc.16。
2. Read 各任務的驗收檔、腳本與對應 REQ。
3. 用 Edit／Write 更新腳本，用並行槽執行檔實跑。不同任務可以同時跑，但不超過 2 支。
4. 每項在驗收檔末尾加 `## 重驗（v0.8.0-rc.16，部署 e624086e2）`：逐條表格（條件、命令、實際輸出、✅／❌），末行寫 `QA 實測：PASS（待 PM 判定）` 或 `QA 實測：FAIL（待 PM 判定）`。
5. 每項單獨 commit，明確列出檔案，只含該任務的 .md、.sh 與它用到的輔助檔。
6. **每完成一項就通知 pm 一次**，不要等全部做完：`herdr agent prompt wD:pW "【qa→pm】RC16 <TaskID> 實測 PASS 或 FAIL，commit <hash>"`。
7. 全部完成後用 Edit 填下方 Reply。

**建議順序：** SA-180（進行中）→ D-060 → SA-110 → SA-100 → SA-111 → SA-102 → SA-220 → SA-105 → SA-066。

**Acceptance Criteria：** 原 6 項與追加 3 項都有對應版本的驗收段與 commit；沒有以 skip 代替可實測的條件；Reply 有總表。

**限制：** 不改產品碼與 backlog，不判定驗收。發現產品缺陷寫在 Reply。

## Reply

**qa，2026-12-22。9 項都已實測、寫驗收段並各自 commit。rc.16 的 8 項是 2 項 PASS、6 項 FAIL；SA-066（v0.9.0-rc.4）指定條件通過，整體記 FAIL。沒有用 skip 代替可實測的條件，唯一 SKIP 是 SA-110 #5（依賴 SA-191，PM 已裁決不計）。**

### 總表

| 任務 | 版本 | 結果 | 未通過的條件 | commit |
|---|---|---|---|---|
| SA-180 | rc.16 | FAIL | #1b、#3c、#4b、#7（PM 已判） | 977ab528a |
| D-060 | rc.16 | PASS | — | 44492d6c4 |
| SA-110 | rc.16 | PASS | — | e2f3c4165 |
| SA-100 | rc.16 | FAIL | AC-01、03、04；AC-02 只有子命令不過 | 4ba55f119 |
| SA-111 | rc.16 | FAIL | AC-04，原因是 D-122 | 16731f01b |
| SA-102 | rc.16 | FAIL | AC-04 | 367b5f667 |
| SA-220 | rc.16 | FAIL | AC-01～08 全部 | 59940a2e3 |
| SA-105 | rc.16 | FAIL | AC-01～04 全部 | 70ee0343f |
| SA-066 | v0.9.0-rc.4 | FAIL（指定的 AC-06 通過） | AC-04 (a)、(b)、(d)，依 12-20 改寫後的條文 | c625145f7 |

### 產品缺陷（依影響排序）

1. **輸入遺失（D-122，SA-111）**：預設設定下，滿 3 回合後使用者的下一行輸入消失。
2. **更新後無法啟動（SA-105）**：`ommd update`／`upgrade` 換上的新檔沒有執行權限，之後執行得 `Permission denied`。舊版留在 `ommd.prev`，可手動還原。
3. **rc 版收不到正式版（SA-105）**：`commands/update.rs:187` 的 `version_lt` 把 `0.8.0-rc.16` 解析成 `[0, 8, 16]`，所以發佈端是 0.8.0 或 0.8.1 時都回「已是最新版本」。main 的函式相同。
4. **`ommd session` 沒有作用（SA-220）**：會話只存在單次行程的記憶體，`create` 回傳的 ID 在下一個指令就找不到；`--background` 的會話列不出來，也停不掉。`respawn-one` 失敗時仍回 rc=0。
5. **互動模式沒有 `install`、`update`、`upgrade`（SA-102、SA-105）**：文字會送給模型；加 `/` 則回 `Unknown command`。
6. **`/usage`（SA-100）**：`/clear` 後花費不歸零；沒有方案用量與 Last-known；沒有列出 MCP server。子命令花費固定 `$0.00`。`/stats` 不是別名。
7. **SA-180**：四項見驗收檔，PM 已判定。

### 請 PM 判定
- **SA-105 AC-04**：REQ-105 要求委派給套件管理器，REQ-072 FR-072-03 要求只印出指令。目前依 REQ-105 記 ❌。
- **SA-066 AC-04**：不是退步，是條文改寫後的新要求。修正 `524ab8066`（D-053 Redo）已在 main，不在 v0.9.0-rc.4。

### 安全限制的執行結果
- SA-102：執行檔支援 `OMMD_INSTALL_ENDPOINT`，全程用本機假發行端，沒有下載官方執行檔，因此沒有驗證官方檔案能否安裝。另以 `curl` 唯讀查過官方的版本號與 manifest。真實 `claude` 的路徑與雜湊前後相同。
- SA-105：只執行沙盒內的副本；並行槽與 `~/.cargo/bin/ommd` 的雜湊前後相同；套件管理器都是沙盒內的假程式。

**Done（coordinator 2026-12-23 代結案）：** qa 已完成 9 項實測並逐項 commit（rc.16 2 PASS／6 FAIL、SA-066 通過）；qa 回報行未用結案標記致稽核誤判 ORPHAN，依 Reply 與 commit 核實後結案；判定交 pm。
