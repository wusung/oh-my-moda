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

## 追加 1 項（lead，2026-12-22 23:12，排在上表 8 項之後）

v0.9.0-rc.6（9c7161a87）已部署到另一個並行槽，相較 rc.5 只多 D-086。PM 對 D-086 的 PASS 只適用 v0.10.0-rc.1，須在 v0.9.0 線再驗。

| 任務 | 執行檔 | 要驗的條件 | 注意 |
|---|---|---|---|
| D-086 | `/home/ubuntu/.local/state/oh-my-moda/lines/v0.9.0/bin/ommd`，先以 `--version` 確認是 0.9.0-rc.6 | 重跑 D-086.sh 全部條件；#6 引用 CI run 51089848098 的結論 | 驗收段標題寫 `## 重驗（v0.9.0-rc.6，部署 9c7161a87）`，不要寫成 rc.17。出版報告 /home/ubuntu/Workspace/oh-my-moda/docs/releases/v0.9.0-rc.6.md |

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

