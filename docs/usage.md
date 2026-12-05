# ommd 使用教學（usage）

教你怎麼用 ommd。每批變更記在 `docs/changelog.md`（只列「改了什麼」）；本檔只講「怎麼用」，依**功能主題**組織（不是按版本堆疊）。

本檔初版（2026-12-05）對應 0.1.0，現行部署 `8a95f74`（tag `deploy-20261205-2230-8a95f74`；2026-12-05 22:30 起含 SA-174／BOOT-4／D-018 互動回顯修復）。範例輸出均以**已部署的 `~/.cargo/bin/ommd`** 於沙盒實測（2026-12-05）；未完成端到端實測的段落會明確標註。

---

## 1. 安裝與啟動

### 1.1 本機已安裝

輸入：

```bash
ommd --version
```

看到：

```
oh-my-moda-cli 0.1.0
```

### 1.2 用 `ommd-moda` 連線（本機 litellm proxy）

`ommd-moda`（`~/.local/bin/ommd-moda`）把 ommd 接到本機 proxy（`http://127.0.0.1:4000`，由 `litellm-moda.service` 提供）。它在啟動時讀取 `~/.config/litellm-moda/master_key` 作為憑證（不印出金鑰），並設好 `ANTHROPIC_BASE_URL`、`ANTHROPIC_MODEL` 等環境變數，再 `exec ommd "$@"`。

```bash
ommd-moda -p "1+1=?"        # 單次問答
ommd-moda                   # 進入互動模式
CLAUDE_MODA_MODEL=gpt-oss-120b ommd-moda   # 換模型
ommd-moda --model gpt-oss-120b             # 或直接用 --model
ommd-moda --list-models                    # 列出 proxy 提供的模型
```

若 proxy 沒在跑，腳本會先 `systemctl --user start litellm-moda.service` 再啟動。

注意：不經 `ommd-moda`、也未自行設定 `ANTHROPIC_BASE_URL`／憑證環境變數時，直接跑 `ommd` 會直接失敗：

```
ommd: no API key configured for model endpoint host 127.0.0.1
```

所以本文件所有會連線的範例一律使用 `ommd-moda`；若環境已自行設定好上述環境變數，直接用 `ommd` 亦可。

### 1.3 其他目錄／其他機器安裝此版

以部署 tag 安裝（以 `deploy-20261205-2132-037e1d4` 為例）：

```bash
git -C <repo> worktree add /tmp/ommd-deploy-20261205-2132-037e1d4 deploy-20261205-2132-037e1d4
cargo install --locked --path /tmp/ommd-deploy-20261205-2132-037e1d4/oh-my-moda/crates/oh-my-moda-cli --root <安裝目錄>
git -C <repo> worktree remove /tmp/ommd-deploy-20261205-2132-037e1d4
```

退回上一版：`bash /home/ubuntu/Workspace/oh-my-moda/scripts/deploy-ommd.sh --rollback`。

---

## 2. 互動模式與 `-p`（非互動）

### 2.1 互動模式

```bash
cd 你的專案目錄
ommd-moda
```

出現 `>` 提示後輸入問題。離開：`Ctrl-C` 或輸入 `/exit`。
互動模式為逐鍵回顯（核心行規程回顯；退格可修改；預打輸入不會重複印出）。本修復自 BATCH-20261205-2223 部署起生效（先前版本會整場 session 看不見自己打的字，見〈12. 已知問題〉）。

### 2.2 非互動（`-p` / `--print`）

```bash
ommd-moda -p "用一句話說明 git rebase 是什麼" </dev/null
```

會把答案印到 stdout 後結束。要點：

- `-p` 是**布林旗標**；`--print <值>` 舊寫法仍可用但已 deprecate（會警告，0.3.0 移除）。
- **非互動預設拒絕所有工具呼叫**（`--permission-prompts deny`）。模型仍可作答，但不能讀寫檔案／跑指令；stderr 會印出未經授權的工具呼叫提示。
- 輸出格式：`--output-format text|json|stream-json`（預設 `text`）。
  - `json`：單一 JSON 物件（含 `result`、`session_id`、`is_error`、`num_turns`、`usage`…）。
  - `stream-json`：NDJSON 事件流（`system(init)` → `assistant/user/stream_event*` → `result`）。
  - `--include-partial-messages` 僅能搭配 `stream-json`，否則 exit 2。
- stdin：未給位置引數且 stdin 不是 TTY 時，從 stdin 讀 prompt。

實測（2026-12-05，moda 上游正常時）：`ommd-moda -p "1+1=?"` 回 `2` 並結束；moda 上游異常時會回 503 錯誤（見〈11〉）。

---

## 3. 選擇模型

### 3.1 看有哪些模型

```bash
ommd-moda --list-models
```

實測輸出（2026-12-05，本機 proxy）：

```
NVIDIA-Nemotron-3-Super-120B-A12B
gpt-oss-120b
Mistral-Large-3-675B-Instruct-2512
gemma-4-31B-it
```

> 注意：`--list-models` **不套用** `availableModels` 過濾，印的是 endpoint 的完整清單（原始碼 main.rs `--list-models` 分支直接輸出）。過濾發生在啟動檢查、`--model` 檢查與互動中的 `/model`。

### 3.2 指定模型

```bash
ommd-moda --model gpt-oss-120b -p "你好"
```

`--model` 優先於 `model.name` 設定與 `ANTHROPIC_MODEL`。

### 3.3 互動中切換：`/model`

輸入 `/model` 列出（已套用政策過濾；`*` 標示目前模型），`/model <名稱>` 切換到下一輪請求起生效；指定不允許的模型會被拒絕並維持原模型。

> 本段 `/model` 行為依原始碼（main.rs REQ-175 區塊）整理；本次未逐項端到端實測。

---

## 4. 接續對話（`-c`、`-r`）

| 指令 | 行為 |
|---|---|
| `ommd-moda -c` | 接續「目前目錄」最近一次 session |
| `ommd-moda -r <session-id\|名稱>` | 接續指定 session；裸 `-r` 開互動選單（僅互動模式） |
| `ommd-moda --session-id <uuid>` | 指定 session id（不存在則新建） |
| `ommd-moda --name <名稱>` | 設定 session 顯示名稱 |
| `ommd-moda --no-session-persistence` | 不保存 session（無法續聊） |
| `ommd-moda --from-pr <PR>` / `--pr <PR>` | 綁定／還原 PR 對應的 session |

> 依 `--help` 與原始碼整理；本次未逐項端到端實測。

---

## 5. 權限（`--permission-prompts user|auto|deny`）

兩個正交的軸：

- `--permission-prompts`：**誰**回答權限提示。
  - `user`（預設）：互動詢問。
  - `auto`：**全部自動核准**（對應 CC 的 bypassPermissions，**不是** CC 的 auto）。**ommd 沒有沙盒、沒有路徑隔離**；`~/.config/` 等 cwd 外路徑**不受保護**。只在沙盒／拋棄式目錄使用。
  - `deny`：全部拒絕（非互動 `-p` 的預設）。
- `permissions.mode`（settings.json）：核准**政策矩陣**（manual / acceptEdits / plan / auto / dontAsk / bypassPermissions）。

決策順序：`deny 規則 > ask 規則 > allow 規則 > 模式預設`。deny 永遠優先，即使在 auto 之下。deny 規則目前**不會拆解複合指令**（`cd x && git stash` 可繞過 `Bash(git stash)`）——不要把 deny 規則當作複合指令的硬邊界。

實測（2026-12-05）：

```bash
$ ommd-moda --permission-prompts auto -p "用 bash 跑 sleep 10" ...
Permission auto-approved (--permission-prompts auto): Execute bash command: sleep 10 ...
```

另：parse 失敗的權限設定是 **fail-closed**（deny）。

---

## 6. CLAUDE.md（專案／個人指示）

omd 啟動時載入**五層** markdown，依序串接注入 system prompt（不去重、不覆蓋）：

1. `~/.claude/CLAUDE.md`（user）
2. `<根>/CLAUDE.md`（project）
3. `<根>/.claude/CLAUDE.md`（project）
4. `<根>/CLAUDE.local.md`（local）
5. `<根>/.claude/CLAUDE.local.md`（local）

`<根>` = 從 cwd 往上找到最近含 `.git`（目錄或 worktree 的 gitfile）的目錄；找不到就用 cwd。各層以 `<!-- <tag>: <路徑> -->` … `<!-- /<tag> -->` 標記包住。缺少的檔案靜默略過；讀不出來（權限／非 UTF-8）的檔案印一行 stderr 警告（不含內容）後繼續。

範例：在 repo 根目錄放 `CLAUDE.md`：

```markdown
回答一律使用繁體中文。
提交前先跑 cargo test。
```

之後在該 repo 內的任何子目錄啟動 ommd 都會吃到這些指示（root 往上找一次，與 cwd 深度無關）。原始碼：`crates/oh-my-moda-agent/src/claude_md.rs`（本節依原始碼整理，未端到端實測注入內容）。

---

## 7. Hooks（PreToolUse / Stop）

在 `.claude/settings.json`（專案）或 `~/.claude/settings.json`（個人）設定：

```json
{
  "hooks": {
    "PreToolUse": [
      { "matcher": "Bash", "hooks": [ { "type": "command", "command": "echo \"$(date) $TOOL_NAME\" >> /tmp/ommd-hook.log" } ] }
    ],
    "Stop": [
      { "hooks": [ { "type": "command", "command": "echo done >> /tmp/ommd-stop.log" } ] }
    ]
  }
}
```

要點（依原始碼 `oh-my-moda-hooks`）：

- 支援事件：`PreToolUse`、`Stop`（**沒有** PostToolUse / SessionStart 等）。
- `matcher` 是對 **Claude Code 工具名**（`Bash`、`Read`、`Write`、`Edit`、`Glob`、`Grep`、`WebFetch`、`Memory`）做 regex 搜尋；缺省 `*`。工具名小寫會先映射成 CC 名稱（`bash`→`Bash`）。
- Hook 的 stdin 收到 JSON：`{"hook_event_name","tool_name","tool_input","session_id","cwd"}`。
- `PreToolUse`：exit 0 且 stdout 無 deny 決定 → 放行；stdout 為 `{"hookSpecificOutput":{"hookEventName":"PreToolUse","permissionDecision":"deny","permissionDecisionReason":"…"}}` → 拒絕；exit 2 → 以 stderr 為理由拒絕；其他失敗 → **fail-closed（拒絕）**。
- `Stop`：exit 2 → 擋下結束並把原因回饋模型；連續擋 2 次後強制結束。
- 單一 hook 逾時 30 秒。

> 本節依原始碼整理，未於本輪端到端實測（需要一次完整 agent round-trip）。

---

## 8. Bash 工具逾時 — `OMD_BASH_TIMEOUT_SECS`（D-015）

bash 工具的命令逾時現在真正生效。預設 30 秒；用環境變數覆寫：

| 值 | 行為 |
|---|---|
| 未設定 | 30 秒 |
| 非數字／`0`／負數 | 30 秒 |
| 正整數 N | N 秒 |

實測（2026-12-05，沙盒、gemma-4-31B-it、`--permission-prompts auto`）：

```bash
$ OMD_BASH_TIMEOUT_SECS=2 ommd-moda -p "請用 bash 工具執行 sleep 10" --permission-prompts auto
...
Permission auto-approved (--permission-prompts auto): Execute bash command: sleep 10：Manual 模式：需逐次核准
執行 `sleep 10` 時觸發了逾時（deadline has elapsed）。
```

`sleep 10` 在約 2 秒被中止，模型如實回報逾時。

---

## 9. 模型可用清單治理（SA-175）

在 `~/.claude/settings.json`（或專案 `.claude/settings.json`）設定：

```json
{
  "availableModels": ["gpt-oss-120b"]
}
```

語意：

- `availableModels`：允許使用的模型清單（**file 層有效**）。未設＝不限制。
- `availableModelsMatch`、`deniedModels`、`enforceAvailableModels`：**僅 managed 層**（`$OMD_MANAGED_SETTINGS_FILE` 或 `/etc/oh-my-moda/managed-settings.json`）；寫在一般 settings 檔會被忽略並警告。
- 預設比對模式為**前綴**（`gpt-oss-120b` 允許 `gpt-oss-120b-…`）；`availableModelsMatch: "exact"` 為精確比對（純數字結尾的條目額外允許 `-YYYYMMDD` 日期後綴）。
- 保留字 `best`／`opusplan`／`default` 會被忽略。

不合規時的行為（啟動即拒絕，fail-closed）：

- `settings.model.name`（settings 指定的模型）不在清單內 → 啟動即結束，exit 1：

```
$ ommd-moda -p "hi"        # settings：{"model": "totally-not-allowed-model", "availableModels": ["gpt-oss-120b"]}
ommd: settings model.name 指定的模型不被允許。模型 'totally-not-allowed-model' 不在 availableModels 清單內或被 deniedModels 封鎖。允許清單：gpt-oss-120b；deniedModels：（無）
（exit 1）
```

- `--model <名稱>` 不合規 → 同上，exit 1，在連線前拒絕：

```
$ ommd-moda --model totally-not-allowed-model -p "say hi"
ommd: 模型 'totally-not-allowed-model' 不在 availableModels 清單內或被 deniedModels 封鎖。允許清單：gpt-oss-120b；deniedModels：（無）
（exit 1）
```

- 預設模型（未設 `model.name`，取 `ANTHROPIC_MODEL` 或 `moda`）在 `enforceAvailableModels` 下不在清單 → 啟動失敗；在 enforce 關閉時被 deny → 同樣啟動失敗。
- 互動 session 內 `/model` 只列出允許的模型；`/model <不允許>` 被拒絕、維持原模型。
- **注意**：`ommd --list-models`（CLI 旗標）印出 endpoint 原始清單、**不套用**此過濾。

以上輸出皆為 2026-12-05 實測。

---

## 10. 模型備援鏈 `fallbackModel`（SA-174）

主模型遇到 **HTTP 5xx** 時，依序切換到備援模型（最多 3 個），不中斷整個 session：

```json
{
  "fallbackModel": ["gemma-4-31B-it", "default"]
}
```

或以旗標（僅本次 session，覆寫 settings 的鏈）：

```bash
ommd-moda --fallback-model gemma-4-31B-it,default -p "say hi"
```

語意：

- **僅 5xx 觸發**；401／403／429／連線失敗不觸發，直接把原錯誤回給呼叫端。
- 依序嘗試鏈上條目；鏈上全部失敗才結束，錯誤訊息會列出各模型與對應 HTTP 狀態碼。
- `default` 會展開為 settings 的 `model.name`（未設則 `ANTHROPIC_MODEL`／moda 預設）。
- 條目去重、上限 3 個；非字串／空字串剔除並警告；全部剔除＝視為未設。
- `fallbackModel` 在 **managed settings** 中有設時，整體取代 file 層的鏈（不做合併）；managed 的值會先過模型政策過濾。
- 鏈上模型一樣受 `availableModels`／`deniedModels` 政策過濾，被剔除的條目會警告；全被剔除＝視為未設。
- 切換發生時，stderr 印一行 `notice: model-fallback from=<原模型> to=<新模型> reason=http_<狀態碼>`；**stdout 不被汙染**（`-p`／`--output-format json` 可安全解析）。
- 切換在**同一輪（turn）內黏著**：tool loop 繼續用備援模型；下一輪回到主模型重新嘗試。

狀態：已部署（2026-12-05，部署 `b698873`，含 SA-174）。單元測試驗證（fallback 系列 12/12、全套 512 passed）；**尚未以真實端點做端到端實測**（鏈上切換的實際 HTTP 行為以單元層為準）。驗收由 PM 依 REQ-174 執行。

---

## 11. 記憶目錄（D-016）

agent 的**自動記憶**（SA-046：每輪結束擷取對話中的 `"summary"` 寫入 project memory）現在依 **git 儲存庫根目錄** 派生目錄：

```
~/.claude/projects/<repo-root 路徑以 - 取代 />/memory/
```

- 從 repo 任一子目錄啟動，記憶都寫到**同一個**由 repo root 決定的目錄。
- linked worktree 與其主 repo **共用**同一份記憶。
- 不在 git 目錄下執行：退回以 cwd 派生。
- `OMD_MEMORY_DIR=<dir>`：完全覆寫（agent 自動記憶的目標目錄）。

實測（2026-12-05，沙盒 git repo，cwd=`repo-a/sub-dir`，0.1.0 已部署版）：

```
$ cd repo-a/sub-dir && ommd-moda -p '… {"summary": "d016-canary-gitroot"}' --permission-prompts deny
OK
$ cat ~/.claude/projects/-home-ubuntu-Workspace-ommd-sandbox-20261205-214646-repo-a/memory/d016-canary-gitroot.md
---
name: d016-canary-gitroot
description: d016-canary-gitroot
metadata:
  node_type: memory
  type: project
---
（本文：agent 依對話中的 "summary" 寫入的內容）
```

（寫入位置是 **repo root** 的編碼，不是 cwd 的。）設 `OMD_MEMORY_DIR=/tmp/d016-override` 後改寫到該目錄，實測成立。

兩個注意點：

1. `ommd memory` **CLI 子命令**（`list`／`read`／`write`／`delete`）仍以 **cwd 編碼**定位 `~/.claude/projects/<cwd-key>/memory/`，**不等於** agent 自動記憶的 git-root 目錄；且不吃 `OMD_MEMORY_DIR`。兩者在 cwd ≠ repo root 時會看到不同目錄（2026-12-05 實測確認）。
2. 自動記憶只記錄對話中出現的 `"summary": "…"` 片段；無 summary 不寫入。自動記憶失敗不影響 session。

---

## 12. 已知問題

目前無已知問題。

已修復：**互動模式打字不回顯**（[GitHub issue #1](https://github.com/wusung/oh-my-moda/issues/1)，SA-154 → D-018）——2026-12-05 起以部署 `8a95f74`（tag `deploy-20261205-2230-8a95f74`，BATCH-20261205-2223）修復：移除 session 級 ECHO 關閉，改由核心行規程逐鍵回顯；`--print`／非 TTY 路徑行為不變。若你使用的版本早於該部署，仍會遇到該問題：改用 `-p` 非互動模式，或升級。

---

## 附錄：本文件實測環境

- 已部署 ommd 0.1.0（`~/.cargo/bin/ommd`，sha256 `26f42f93a8abe9f7…`，`ommd --version` = `oh-my-moda-cli 0.1.0`），部署 tag `deploy-20261205-2230-8a95f74`（2026-12-05 22:30，含 SA-174／BOOT-4／D-018）。
- 本文 §10（SA-174）為單元測試層證據，未以真實端點端到端實測；其餘章節之實測時間見各節。
- 沙盒：`/home/ubuntu/Workspace/ommd-sandbox/20261205-214646`（main @ `b6fdb37` 的 clone，僅供測試）。
- moda 連線經本機 litellm proxy（`127.0.0.1:4000`）；2026-12-05 上午上游曾全面 503，當日稍晚恢復。
- 未端到端實測：CLAUDE.md 注入、hooks、`/model` 切換、`-c`／`-r`（依原始碼／`--help` 整理）；moda 上游不可用時所有「連線後」行為都會失敗。
