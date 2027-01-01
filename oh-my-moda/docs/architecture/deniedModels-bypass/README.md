# D-409 重現：managed `deniedModels` 裸名繞過

2027-01-01，triage。部署版 `0.0.0-main.gb696c428b`（sha256 `48156767933ca8dc…`）。腳本 `probe.py`，完整輸出 `results.txt`。

## 方法

隔離 HOME、127.0.0.1 兩個 stub（預設端點與自訂供應商 `acme`）、假金鑰。managed 設定用 `OMMD_MANAGED_SETTINGS_FILE` 指向拋棄式檔案（本機沒有系統 managed 檔，該變數生效）。每案跑 `deniedModels: ["m1"]` 與對照 `["m2"]`。

## 結果（`deny=m1`）

| 入口 | 擋下 | 送到 `acme` 的 `m1` |
|---|---|---|
| `OMMD_MODEL=acme/m1` | 否 | 1 |
| 同上，enforce＋清單含 `acme/m1` | 否 | 1 |
| 同上，未開 enforce、清單不含它 | 否 | 1 |
| 使用者 settings `env.OMMD_MODEL` | 否 | 1 |
| 別名 `opus`→`OMMD_DEFAULT_OPUS_MODEL=acme/m1` | 否 | 1 |
| `ANTHROPIC_MODEL=acme/m1` | 否 | 1 |
| enforce 改道，首個條目 `acme/m1`（`first_available`） | 否 | 1 |
| 同上，清單還有 `stub`（應跳到 `stub`） | 否 | 1 |
| enforce＋清單只有 `stub` | 是（改道 `stub`） | 0 |
| settings `model` | 是 | 0 |
| `--model` | 是 | 0 |
| `--fallback-model`／settings `fallbackModel`（主模型 529） | 是（條目被移除） | 0 |
| `--agent` 定義的 `model`（含 `--continue` 還原） | 是 | 0 |
| `--model` 建立會話後 `--continue` | 不還原該模型，用 `stub` | 0 |

對照 `deny=m2`：上列「是」的入口除 `--fallback-model` 外也都能送到 `acme`（fallback 對照同樣切到 `acme`），證明擋下來自 `m1` 條目。

## 要保留的現行行為

未開 `enforceAvailableModels` 時，預設模型 `acme/m1` 不在 `availableModels` 仍可啟動（`noenforce-outside`，`deny=m2` 送出 1 次）。

## 其他入口（`results-entrypoints.txt`，`deny=m1`）

| 入口 | 擋下 | 預設端點收到 `m1` |
|---|---|---|
| `--model moda/m1`（已定義任一自訂供應商） | **否** | 1 |
| `--model m1`（對照） | 是 | 0 |
| 使用者 `modelOverrides: {"ok":"m1"}`＋`--model ok` | **否** | 1 |
| `CLAUDE_CODE_AUTO_MODE_MODEL=m1`（auto 模式分類器） | **否** | 1 |
| `--model m1[1m]`、`M1` | 擋在端點模型清單，非政策（清單若含該字串則未驗證） | 0 |

## 只讀碼、未實測

- 沒有任何政策檢查：safeguard 替代模型（`agent/src/loop_/generate.rs:228`）、沙箱網路判定（`loop_/block_gate.rs:99`）、goal 評估（`goal/evaluator.rs:30`）、resume 時原代理已不存在（`cli/src/session_agent.rs:128`）。
- moda 代理模型在取模型清單失敗時跳過政策（`session_agent.rs:197`）。
- 遠端控制疑似未跑啟動檢查（`cli/src/remote_control/host_tools.rs:47`）。
- exact 模式不涵蓋 `-latest`、`-v1` 等後綴。

## 讀碼缺口的實測（`probe2.py`、`results-gaps.txt`）

| 路徑 | 結果（deny 目標模型） |
|---|---|
| safeguard 替代：deny `Opus 5`，`--model "Opus 5.5"`，端點回密碼分析標記 | **繞過**：切換並送出 `Opus 5` |
| 代理模型取清單失敗（`/v1/models` 回 500）：`--agent`，model `m1` | **繞過**：送出 `m1`。清單成功時擋下 |
| `--continue`，原代理已刪除，紀錄中的模型 `m1` | **繞過**：送出 `m1` |
| goal 評估（`OMMD_DEFAULT_HAIKU_MODEL=m1`、`-p "/goal …"`） | 未重現：`-p` 下沒有發出評估請求 |
| 沙箱網路判定 | 未重現：指令先被分類器拒絕，沒走到沙箱（`m1` 是分類器請求，屬已知項） |
| 遠端控制 | 未實測 |

三條繞過都經過正式用戶端送出，送出前單一把關可一併涵蓋。

## 未涵蓋

- `CLAUDE_CODE_SUBAGENT_MODEL`：原始碼沒有讀這個變數，子代理沿用 `stub`。
- 互動 `/model`、`/resume`、背景會話：未實測。
