# 設計：以 Claude Code 內建 agent 管理取代 watchdog（使用者 2026-12-12 核定方向：Claude Code agent 管理＋herdr 只當終端；P0 驗證中）

## 目標與原則
- 使用者 2026-12-12：改用 Claude Code 內建 agent 管理（`claude --bg`／`claude agents`），最終移除 watchdog；只補 Claude Code 做不到的。
- 所有 `omm-*` session 統一 bypass（使用者裁決），跨 session 訊息不用放寬 `crossSessionInbound`。
- 推進器的「事實核對 → 動作」邏輯保留（pump.sh／py），只換「觸發來源」與「動作的執行方式」。

## 已實測（2026-12-12）
| 項目 | 結果 |
|---|---|
| `moda --bg -n <名>` 走 NIM | ✅ 回應正常（bypass、nim/nemotron-3.5-super-120b） |
| `claude agents --json` 狀態 | ✅ 背景 session 有 `state`＝working／blocked／done 與 `status`＝busy／idle；可 `--cwd` 濾專案 |
| 檔案信箱叫醒閒置 session | ✅ Stop hook `asyncRewake` 等信箱，寫檔即喚醒並處理；處理完自動重掛 |
| SendMessage 跨權限模式 | ❌ 被 hold 後逾時（故統一 bypass） |
| 腳本直接送訊息的 CLI | ❌ 沒有（故用檔案信箱） |

## 架構
```mermaid
flowchart TB
  subgraph CC[Claude Code 背景 session（omm-角色，bypass）]
    L[omm-lead] & P[omm-pm] & S[omm-swe-N] & R[omm-review-N] & C[omm-coordinator]
  end
  IB[(信箱 ~/.local/state/oh-my-moda/inbox/角色/)] -- Stop hook asyncRewake：有新檔→喚醒 --> CC
  CC -- Stop hook（同步）：自己的單沒結→擋下續做（≤3 次） --> CC
  CC -- Stop／寫入 handoff 的 hook（async，不喚醒）→ pump_once --> PU[pump（事實核對）]
  T[systemd timer 每 10 分（唯一補丁）] --> PU
  PU -- inbox-send.sh --> IB
  PU -- omm-session.sh start/stop --> CC
  PU -- gh --> GH[(GitHub CI／PR)]
```

## watchdog／推進器職責對照
| 現在 | 改成 | Claude Code 機制 |
|---|---|---|
| herdr 分頁＝角色、開關分頁 | `omm-session.sh start/stop/ensure <角色>`：在正確 cwd（swe＝worktree）執行 `OMM_ROLE=<角色> moda --bg -n omm-<角色>`；關＝`claude stop`＋`claude rm` | `--bg`、`-n`、`stop`、`rm` |
| herdr agent 狀態（idle／done／blocked） | `claude agents --json --cwd <repo 與 -wt>`，名稱 `^omm-` | agent view |
| `herdr agent prompt`（推送） | `inbox-send.sh <角色> <訊息>` 寫信箱檔（原子寫入、帶來源與時間）；agent 也可用 SendMessage 給 `omm-<角色>` | Stop hook `asyncRewake` |
| event-watch（herdr events＋inotify）觸發推進器 | 每個 session 的 Stop hook 與「寫入 handoff／git commit」的 PostToolUse hook 以 `async: true` 呼叫 `pump_once`（flock，不喚醒） | hooks（async） |
| patrol 閒置提醒、watch-files 忘了通知 | 各角色 Stop hook 核對自己的交接單／任務：沒結 → `decision: block` 請它續做（自訂計數 ≤3，另有官方 8 次上限）；做完沒交棒 → 擋下要它交棒 | Stop hook |
| 推進器規則 2／9／9b 關 tab | pump 改呼叫 `omm-session.sh stop` | `claude stop`／`rm` |
| 規則 3／3c／6／10 等開 swe／rel-*／qa／review | pump 改呼叫 `omm-session.sh start` | `claude --bg` |
| 卡在權限對話框（blocked） | pump 讀 `state=blocked` → 推 coordinator | agent view |
| 600 秒備援、GitHub CI／PR、逾時稽核、額度 | **systemd user timer**（每 10 分跑 `omm-tick.sh`：ensure 常駐角色、pump_once、quota-watch） | ❌ 做不到（session 內 cron 會吃模型額度、session 掛了就停） |
| 機器重開 | **systemd**：開機跑 `omm-session.sh ensure-all` | ❌ 做不到（背景 session 隨機器停止） |
| 身分判定（platform 才能合併等，現在看 HERDR_PANE_ID→tab label） | 啟動時注入 `OMM_ROLE`，hook 以 `claude agents --json` 的 pid 祖先核對 session 名＝`omm-<角色>`，fail-closed | `claude agents` pid／name |
| 人看畫面 | herdr 分頁跑 `claude agents`（agent view）／`claude attach omm-<角色>` | attach（終端＝herdr） |

## 補丁清單（Claude Code 做不到的，只留這些）
1. `omm-tick.sh` systemd timer：時間型與 GitHub 事件的推進（不呼叫模型）。
2. 開機 `ensure-all`。
3. 檔案信箱（inbox-send／inbox-wait 兩支小腳本）：腳本沒有送訊息的 CLI。
4. 終端一律用 herdr（使用者 2026-12-12）：swe-ommd（ommd 產品，非 Claude Code）留在 herdr 分頁；人看 agent 用 herdr 分頁跑 `claude agents`（agent view）或 `claude attach omm-<角色>`。herdr 只當終端，不再負責 agent 定址、狀態、推送與開關。

## 移除
`coordinator-watch.sh`、`event-watch.sh`、`patrol.sh`、`watch-files.sh`、`watch-idle.sh`、`watch-errors.sh`、watchdog 分頁、herdr-prompt-guard（改 omm-session 守門）、腳本裡的 `herdr agent`／`herdr tab` 控制呼叫（herdr 只留作終端：swe-ommd 與人看畫面的分頁）。

## 待驗證（實作前 spike）
1. asyncRewake hook 的 timeout 上限；逾時後沒被叫醒時如何重掛（候選：timer 偵測沒有等待程式的閒置 session → 寫一個無害的 ping）。
2. hook 內取得 session 名／pid 祖先核對身分的可靠性。
3. `claude respawn`（升級後重啟）與 `--resume` 後信箱 hook 是否續掛。
4. 15 個 session 同時 asyncRewake 等待的資源占用。

## 分階段（每階段一個 PR，hooks／settings／lib-roles 屬使用者合併；`OMM_SESSIONS=herdr|claude` 開關可退回）
| 階段 | 內容 | 驗收 |
|---|---|---|
| P0 | 上面 4 項 spike | 每項附實測輸出 |
| P1 | 基礎元件：omm-session、inbox-send/wait、Stop 角色核對、身分判定；先用短命角色 review／rel-* 試行 | review 單從開 session 到關閉全自動 |
| P2 | swe-N 改用背景 session；pump 開關 swe 改走 omm-session；守門改 OMM_ROLE | 一張任務從派工到 PR、關 session |
| P3 | 常駐角色 lead／pm／sa／triage／platform／qa／coordinator 搬過去（coordinator 改 bypass） | 24 小時無漏推、無重複推 |
| P4 | 事件改由 hooks 觸發＋systemd timer；移除 watchdog 與 herdr 呼叫 | watchdog 分頁關閉 24 小時，稽核無新增 STALE |

## 風險
- coordinator 改 bypass：少了權限提示，安全改靠 hooks（git-guard、憑證保護等照舊）。
- 每次喚醒都是一輪模型呼叫：與現在 herdr 推送 1:1，不增加 NIM 用量；Stop 擋下續做會多幾輪，以 ≤3 次控制。
- 背景 session 沒有終端：卡住要靠 `state=blocked` 與 `claude attach` 人工介入。
