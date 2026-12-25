# swe tab 派工／停放／關閉生命週期的 TLA+ 規格

`SweLifecycle.tla` 描述推進器（`pump.sh`）、lead 與 swe 並行時的派工、停放與關 tab。
改動這幾段邏輯時，先改規格並跑 TLC，再改腳本；`scripts/tests/test_swe_lifecycle_tla.py` 是反例對照真實腳本的回歸測試（CI 會跑，TLC 不會）。

## 執行

需要 Java 17+ 與 `tla2tools.jar`（取自 github.com/tlaplus/tlaplus releases）。本次使用 v1.8.0，
sha256 `146093074e502bcb04763af8c32bb70d29f7ce7bc1a0f1107b139725385dcf89`，放在 `~/.local/share/tlaplus-v1.8.0/`；
其他位置以 `TLA2TOOLS=<jar>` 指定。TLC 固定最多 2 workers、heap 2g（`TLC_HEAP`）。

```
python3 -I scripts/formal/run.py --suite                      # 全部；約 15 分鐘（高負載主機）
python3 -I scripts/formal/run.py --suite base|mutation|limit  # 分段，可同時跑兩段
python3 -I scripts/formal/run.py fixed_park.cfg G_DispatchParkAware=FALSE --inv NoRedispatchParked --no-live --trace
python3 -I -m unittest discover -s scripts/tests -p test_swe_lifecycle_tla.py
```

| cfg | 內容 |
|---|---|
| `fixed_park.cfg` | 2 任務、3 tab、名額 2；停放、背景工作、PR 退回、lead 派工 |
| `fixed_reassign.cfg` | 同上規模；改派、背景工作、無變更裁決（無停放） |
| `fixed_cap4.cfg` | 名額 4、5 任務、5 tab；只看名額、持有數與 Redo 保留名額（swe 不改碼） |
| `live_park.cfg` | 活性 `ParkedResumes`；2 任務、2 名額 |

## 常數的意義

- `G_*`：現行腳本的防護，對應的程式寫在規格的常數說明。設 FALSE（mutation）必須出現反例，否則該性質是空真。
- `F_AtomicClose`、`DeferCapExpires`：已接受的限制，見下。

## 性質

| 性質 | 意義 | 關掉後會出現反例的防護 |
|---|---|---|
| `NoDoubleHold` | 同一任務不被兩個開著的 swe tab 持有 | `G_Dedupe`＋`G_DedupeSeesJob`、`G_DedupeSeesJob`、`G_ResumeAfterClose` |
| `CapRespected` | 開著的 tab 不超過名額 | `G_Cap`、`G_AtomicCap` |
| `NoCloseBg` | 不關有背景工作的 tab | `G_Busy`、`G_DecideGuarded` |
| `NoCloseWorking` | 不關執行中的 tab | `G_Status`＋`G_FreshStatus`；非原子關閉時 `G_FreshStatus` |
| `NoCloseReassigned` | 不關改派未完成的 tab | `G_Reassign` |
| `NoRepushParked` | 停放任務不被催開 PR | `G_ParkHold` |
| `NoRedispatchParked` | 停放任務不被自動重派 | `G_DispatchParkAware` |
| `ReserveKept` | 有 Redo 待派時，lead 不用最後一個名額派 Pending | `G_LeadReserve` |
| `ParkedResumes` | 停放任務的前置 PR 合入／關閉後，終會有 swe 接手、或目前版本的 PR 已開、或 lead 停止 | `G_Scan`、`G_ScanHeadAware` |

`ParkedResumes` 的公平性假設：推進器已開始的動作會完成（WF）；2b 掃描不會永遠輪不到（SF）；
lead 收到通知且有名額時終會處理（SF）。swe、PR 合併、前置 PR 沒有公平性假設。

## 抽象方式

- 推進器是單一行程：先讀狀態、之後動作。關 tab 前重新查一次 `agent_status`（`G_FreshStatus`）。
- lead 的名額檢查在 hook，建 tab 在之後；`G_AtomicCap` 以預約佔住名額（`swe_slot.py`）。預約 60 秒過期沒有建模。
- tab 是可重用的槽位；「派工單編號較大」以「新派工單清掉舊單的停放標記」表示。
- `swe_facts.py` 的階段簡化為 wt（zero／dirty／commit）、PR 紀錄（none／cur／old）、verify-fail、派工單較新。
- 改派、背景工作的**偵測**視為完美；偵測的漏洞不在模型內（見下）。
- 每個任務的 PR 最多退回一次（限制狀態數）。

## 沒有建模

- `reassigned()`／`busy()` 的啟發式：prompt 掃描、「執行者」行、畫面樣式、`/proc` 掃描。
  讀碼另發現較新的無關 prompt 會遮住改派（`swe_close.py` `prompt_tickets()`）。
- 延後計時、各種冷卻、300 秒的 PR 狀態快取、裁決行快照（`decided_after_marker`）。
- `**暫停：**` 行、MAIN-CI 修正單的 CAP+1、rel-swe、swe-ommd、backport／prep／seal、衝突退回。
- 未追蹤檔造成的 HOLD（推進器不催也不關、沒有人被通知），以及名額被占滿時的飢餓；活性只在 2 任務 2 名額下檢查。
- `G_Dirty`：模型中 handoff 階段已排除未 commit 改動，此防護沒有獨立驗證。
- 有界模型檢查：結果只對上表的任務數與名額成立，不是一般性證明。

## 反例與修正

| # | 性質 | 反例 | 處理 |
|---|---|---|---|
| 1 | `NoRedispatchParked` | 停放關 tab 後，自動派修不看停放標記又重派 | `swe-fix-start.sh` 以 `park_wait.py parked` 判定 |
| 2 | `ParkedResumes` | 舊的（或已歸檔的）PR 紀錄讓 2b 以為已開 PR，不通知 lead | `park_wait.py` 比對紀錄的 head |
| 3 | `NoDoubleHold` | 前置 PR 關閉時原 tab 仍開著，lead 另派一個 swe | 仍會通知（PR #778 裁決），訊息要求先由原 swe 收尾 |
| 4 | `NoCloseBg` | decide 逾時關 tab 沒有核對背景工作與改派 | `swe_close.py` `decide` 階段 |
| 5 | `NoDoubleHold` | 派工去重看不到已改派到該任務的 tab | `swe_close.py holder` |
| 6 | `CapRespected` | lead 通過 hook 檢查、還沒建 tab 時，推進器也建了一個 | `swe_slot.py`：檢查與預約在同一把鎖內 |
| 7 | `NoCloseWorking` | 以本輪開頭的狀態判斷閒置，之後 agent 被喚醒仍關 tab | 關 tab 前重新查詢（`swe_close.py` `tab_working`） |
| 8 | `ReserveKept` | Redo 保留名額只寫在給 lead 的訊息裡 | `herdr-prompt-guard.sh` `check_cap` 會擋 |

## 已接受的限制

- **`F_AtomicClose`**：「最後一次查詢 → `herdr tab close`」不是原子的。其間若 tab 被改派、開始背景工作或被喚醒，仍會被關；窗口是一次指令呼叫的時間，herdr 沒有「條件成立才關」的指令。worktree 與分支都保留。
- **`DeferCapExpires`**：有背景工作或改派時最多延後 3600／7200 秒，之後照關（`swe_close.py`），避免名額被永久占用。
- **`ReserveKept` 只限制 lead**：自動修正單（`swe-fix-start.sh`）仍可用最後一個名額，因為修好已開的 PR 比新的 Redo 優先。
