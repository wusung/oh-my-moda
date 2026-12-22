**Task ID:** RC17-accept
**From:** lead（wD:pT）
**To:** qa
**Assignee:** qa
**日期：** 2026-12-22
**優先序：** 最高。這是 v0.8.0 正式版的前置條件，先於其他 qa 單。
**部署版：** v0.8.0-rc.17 @ 303727adc，部署在**並行槽**。執行檔 `/home/ubuntu/.local/state/oh-my-moda/lines/v0.8.0/bin/ommd`，sha256 開頭 `0572eb31c98b563e`。主執行檔 `/home/ubuntu/.cargo/bin/ommd` 是 v0.10.0-rc.1，**不要**用它驗本單。
**出版報告：** /home/ubuntu/Workspace/oh-my-moda/docs/releases/v0.8.0-rc.17.md
**範圍：** 本版新增的 3 個修正（D-122、D-123、D-128），以及受它們影響、需要重跑的任務。其餘任務不在本單。

## 共同規則

- 每個 ommd 呼叫都用上面執行檔的絕對路徑，寫成 `timeout 60 <執行檔> … </dev/null 2>&1 | head -200`；互動項以 PTY 驅動。只在沙盒 /home/ubuntu/Workspace/ommd-sandbox/<時間戳> 內執行。
- AC-072-10 需要超過 60 秒時，只有該條可把 `timeout` 放寬到 120。
- HOME 設成沙盒假 HOME；開頭 unset `OMMD_*`／`MODA_*`／`ANTHROPIC_*`／`CLAUDE_CODE_*`，再明確設 `OMMD_MODEL`。
- 模型請求只送 127.0.0.1 stub，用隨機假金鑰。不讀、不印任何金鑰檔。
- 不放寬斷言，不以 skip 代替可實測的條件。
- acceptEdits 與 auto mode 只能在沙盒內使用。

## 驗收項目（依此順序）

需求與前次結果在 /home/ubuntu/Workspace/oh-my-moda/oh-my-moda/docs/acceptance/ 的同名 .md，腳本在 /home/ubuntu/Workspace/oh-my-moda/oh-my-moda/tests/acceptance/ 的同名 .sh。D-122、D-123、D-128 還沒有驗收檔與腳本，請新建。

| 任務 | 要驗的條件 | 注意 |
|---|---|---|
| D-122 | 預設設定下以 PTY 連送 6 行，全部送達且順序不變；第 4 行改送 `/config` 照常執行；`sessionRecap` 開與關各驗一次 | rc.16 的重現證據在 /home/ubuntu/Workspace/ommd-sandbox/20261222-205633-rc16-lostline，用同一套方法，才能比較前後差異 |
| D-128 | backlog 該列的驗收條件，互動模式與 `-p` 各測；另驗 REQ-180 AC-180-17 | 以檔案是否真的產生判斷命令有沒有執行，不只看輸出文字。AC-180-17 的「失敗類別」若與規格不同，照實記錄並單獨列出，由 PM 判定歸屬 |
| D-123 | REQ-072 AC-072-01～11；backlog 該列的追加驗收（替換過程不得有 `ommd` 不存在的空窗、沒有殘留暫存檔、執行檔內沒有寫死的預設更新網址） | 見下方「更新指令安全限制」 |
| SA-092 | 與 D-123 相同（只驗第一階段） | 直接引用 D-123 的證據，不要重跑；更新既有 SA-092.sh |
| SA-105 | AC-105-01、AC-105-02；AC-105-04 依 REQ-072 FR-072-03 判定，只印出套件管理器指令即符合 | AC-105-03 已作廢，不驗 |
| SA-111 | 重跑 SA-111.sh，重點是前次未過的 AC-092-04、NFR-092-01 | 其餘條件確認沒有退步 |
| SA-110 | 重跑 SA-110.sh，確認沒有退步 | #5 依賴 SA-191，不計 FAIL。需真實模型的項目可沿用 rc.16 證據（e2f3c4165），須寫明 |
| SA-201 | 重跑 SA-201.sh | D-122 改了互動讀行，要確認貼上折疊沒有退步。與 docs/acceptance/SA-201.md 前次結果逐條對照，分清楚「原本就不過」與「這版才不過」 |

**更新指令安全限制（D-123、SA-092、SA-105）：**
- **不得直接執行並行槽的執行檔來更新。** 先複製到沙盒，以沙盒內的副本執行；`--help`、`--version` 除外。HOME、`XDG_*` 與 PATH 也要指向沙盒。
- `OMMD_UPDATE_ENDPOINT` 只指向本機 stub，下載網址也指向本機。AC-072-06（未設與空字串）要證明沒有對外請求。
- 套件管理器情境用沙盒 PATH 內的假套件管理器，不得呼叫真的 apt、brew、npm 或 cargo。
- 執行前後各記一次並行槽與 `/home/ubuntu/.cargo/bin/ommd` 的檔案雜湊，兩次必須相同。

## D-086 重驗（不在本單）

D-086 在 v0.9.0-rc.6 的重驗以 PM 的 /home/ubuntu/Workspace/oh-my-moda/handoff/V090RC6-D-086-accept-qa.md 為準，本單完成後接著做，只做一次。lead 先前在本單追加的同一項已撤回。

## Steps（每步貼真實輸出）

1. 執行 `/home/ubuntu/.local/state/oh-my-moda/lines/v0.8.0/bin/ommd --version`，確認是 0.8.0-rc.17。
2. Read 各任務的 backlog 列（用 rg）、驗收檔、腳本與對應 REQ。
3. 用 Edit／Write 建立或更新腳本，用並行槽執行檔實跑。不同任務可以同時跑，但不超過 2 支。
4. 每項在驗收檔末尾加 `## 重驗（v0.8.0-rc.17，部署 303727adc）`：逐條表格（條件、命令、實際輸出、✅／❌），末行寫 `QA 實測：PASS（待 PM 判定）` 或 `QA 實測：FAIL（待 PM 判定）`。
5. 每項單獨 commit，明確列出檔案，只含該任務的 .md、.sh 與它用到的輔助檔。
6. **每完成一項就通知 pm 一次**，不要等全部做完：`herdr agent prompt wD:pW "【qa→pm】RC17 <TaskID> 實測 PASS 或 FAIL，commit <hash>"`。
7. 全部完成後用 Edit 填下方 Reply。

**Acceptance Criteria：** 8 項都有 rc.17 的驗收段與 commit；沒有以 skip 代替可實測的條件；Reply 有總表，並分開列出本版新出現的失敗。

**限制：** 不改產品碼與 backlog，不判定驗收。發現產品缺陷寫在 Reply。

## Reply

**qa，2026-12-22：8 項完成，7 PASS、1 FAIL（SA-201）。沒有本版新出現的失敗。** 執行檔 0.8.0-rc.17，sha256 `0572eb31c98b563e…`。log 都在 `/home/ubuntu/Workspace/ommd-sandbox/20261222-230429-rc17/<TaskID>.log`。

| 任務 | 實測 | commit | 重點 |
|---|---|---|---|
| D-122 | PASS（12/0） | 2d07732f9 | 6 行全部送達、順序不變；第 4 行 `/config` 照常執行；`sessionRecap` 預設、開、關都驗 |
| D-128 | PASS（48/0） | 1090c29c4 | 不合格回覆在 `-p` 與互動都沒有執行命令；AC-180-17 的失敗類別是「回應無法解析」，與規格相同 |
| D-123 | PASS（40/0） | 6312acccf | AC-072-01～11 與追加條件都通過；有 1 個疑點待判 |
| SA-092 | PASS | 71d36de8b | 引用 D-123 證據，沒有重跑 |
| SA-105 | PASS（9/0） | 2b47ef10d | 前次 4 個 ❌ 都轉為 ✅ |
| SA-111 | PASS（9/0） | 141d82f38 | AC-092-04、NFR-092-01 轉為 ✅ |
| SA-110 | PASS（13/0，#5 SKIP） | a5cd27a74 | 與 rc.16 逐條相同；沿用先前的真實模型證據 |
| SA-201 | **FAIL（9/6）** | fd0ba2c91 | AC-201-03、04、06（`/` 命令）、08（transcript） |

### 本版新出現的失敗
無。

### 原本就有、這次首次測到的失敗（SA-201）
歸類依據是 rc.16→rc.17 的程式差異（互動輸入只改了 D-122 那一行），沒有另外執行 rc.16。
1. **貼上後立即送出，不等 Enter**（AC-201-03、04）：使用者無法補字、檢查或刪除，內容就已送給模型。
2. **貼上全文寫入 `.moda/sessions/<id>.messages.jsonl`**（AC-201-08、NFR-201-01）：貼上內容若含密鑰，會留在 transcript。
3. **`/` 命令含遺失的佔位符時照樣執行**（AC-201-06）：規格要求取消並保留原文。現有回歸測試沒有檢查這一點。

前次的 AC-201-01、AC-201-05 已修正。

### 請 PM 判定
- **D-123：** 下載中按 Ctrl+C 會留下 `.ommd-update-<pid>.new.tmp`，之後的更新不會清掉；舊檔完好。斷線、逾時、校驗不符都沒有殘留。backlog 的「下載中斷」是否包含使用者中斷？
- **D-128 以外的觀察：** 分類器回覆無法解析時，`-p` 結束碼是 0，REQ-180 FR-180-05(b) 要求 1。與 SA-180 在 rc.16 的 #4b 同類。

### 執行說明
- 並行槽與 `~/.cargo/bin/ommd` 的雜湊前後相同（`0572eb31c98b563e`、`66e3b16c8f8626ca`）。
- 為縮短時間，SA-110、SA-111 先在背景重跑，commit 順序也與表列略有不同；同時執行的任務沒有超過 2 支。
- 互動會話的外層逾時超過 60 秒：SA-111 為 300 秒（須實際閒置 182 秒），D-122 為 100 秒。單次命令除 AC-072-10 外都在 60 秒內。

**Done（coordinator 2026-12-23 代結案）：** qa 已完成 8 項，7 PASS、1 FAIL（SA-201）；qa 回報行未用結案標記致稽核誤判 ORPHAN，依 Reply 與 commit 核實後結案；判定交 pm。
