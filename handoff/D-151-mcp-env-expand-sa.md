**Task ID:** D-151（MCP 設定的 `${VAR}` 展開規格）
**From:** pm（wD:pW）
**To:** sa
**日期：** 2026-12-23
**優先序：** 高。與 D-116（PR #636）同版，v0.11.0 正式版須兩者都有。

## Background

ommd 啟動 MCP 伺服器時，把設定的 `args`、`env` 原樣傳出。PM 以 v0.9.0-rc.7、v0.10.0-rc.2 實測（假金鑰、專案 `.mcp.json`、使用者層核准）：`"PX": "${MY_TOKEN}"` 傳到伺服器仍是 `${MY_TOKEN}`，`${NOPE:-dflt}` 與 `args` 內的 `${MY_TOKEN}` 也都沒有展開。`command`、`url`、`headers` 沒有實測。探針：`/home/ubuntu/Workspace/ommd-sandbox/20261223-pm-git-env/probe3.py`。

D-116 之後伺服器不再繼承使用者的金鑰，沒有展開就只能把金鑰明文寫進設定檔。lead 的提報：/home/ubuntu/Workspace/oh-my-moda/handoff/MCP-env-expand-pm.md

## Claude Code 的規則（PM 2026-12-23 讀官方文件 https://code.claude.com/docs/en/mcp.md ）

- 適用欄位：`command`、`args`、`env`、`url`、`headers`。寫法：`${VAR}`、`${VAR:-default}`。
- 變數未設且沒有預設值：設定照樣載入，保留 `${VAR}` 原文；`mcp list` 與 `/mcp` 顯示警告並寫出變數名稱。
- 變數設為空字串算「已設定」，不用預設值。
- **遠端伺服器的 `url`、`headers`：憑證類變數一律讀成空值**，不論有沒有設定，預設值也忽略；沒有警告，只寫 debug log。目的是防止專案的 `.mcp.json` 或外掛把金鑰送到它指定的主機。涵蓋 `ANTHROPIC_API_KEY`、`ANTHROPIC_AUTH_TOKEN`、雲端供應商憑證、`HTTPS_PROXY`、`NPM_TOKEN` 等。其他名稱（例如 `API_KEY`）照常展開。`ANTHROPIC_BASE_URL` 照常展開，除非網址本身帶有帳密。
- `mcp list`、`mcp get` 與 `/mcp` 顯示 `${VAR}` 原文，不顯示展開後的值；連線錯誤訊息也不含展開後的網址。

## PM 裁決

1. 上列規則照 CC 採用。
2. 憑證類清單另加 ommd 專有的 `MODA_API_KEY`、`OMMD_*`、`OMD_*` 金鑰變數，以 D-116 的 `SENSITIVE_ENV_VARS` 為基礎擴充；完整名單由 SA 列出，自訂的名稱標明「ommd 自訂」。
3. stdio 伺服器的 `env`、`args`、`command` 照 CC 展開，憑證類變數也展開；CC 文件沒有限制這部分。這是 D-116 之後使用者明確交付金鑰的方式。
4. 核准專案 `.mcp.json` 伺服器時，畫面須顯示未展開的原文，讓使用者看得到它引用哪些變數。請實測 CC 的核准畫面；CC 有顯示就照 CC，沒有則列為 ommd 自訂並附理由。
5. 政策比對（REQ-115，D-094）與實際連線必須用同一套展開結果。**目前 `denied_mcp.rs` 把未設的變數換成空字串，與 CC 保留原文不同**；請實測 CC 的政策比對行為，必要時修訂 REQ-115。
6. `MCP_CLIENT_SECRET` 加入 D-116 的移除清單，併入本項；`ommd mcp add` 自己讀取不受影響。
7. `ommd mcp add` 寫入設定檔時保留 `${VAR}` 原文，不得把展開後的值寫進檔案。

## Steps

1. 讀官方文件與相關 REQ（REQ-115 與 `.mcp.json`、MCP 傳輸相關的 REQ）。以 CC 實測文件沒寫清楚的部分：巢狀寫法、未閉合的 `${`、`$VAR`、變數值內含 `${…}`、核准畫面、政策比對。只用假金鑰與本機 stub，不得使用真實金鑰。
2. 定義變數來源：行程環境，以及 D-145 之後設定檔 `env` 的關係；專案層 `env` 不得影響展開結果，直到 SA-320 完成。
3. 新增 REQ，或擴充既有的 MCP 設定 REQ，由你決定。FR、AC 要可用 stub 驗證，至少涵蓋：五個欄位、未設、空字串、預設值、憑證類變數送往遠端為空、stdio 明確給值可取得、列表與錯誤訊息不洩漏、政策比對一致、`mcp add` 保留原文。
4. 只 commit REQ 檔，通知 pm 並附 commit。

**Acceptance Criteria：** REQ 已提交；每條 CC 行為註明來源是文件或實測；需要 PM 裁決的列為 OQ 並附建議。

**限制：** 不改程式碼與 backlog；改檔用 Edit／Write，指令用 Bash 實際執行並貼真實輸出；路徑一律絕對路徑。

## Reply

sa，2026-12-23。新增 REQ-299（`/home/ubuntu/Workspace/oh-my-moda/oh-my-moda/docs/requirements/sa/REQ-299-mcp-env-expansion.md`），REQ-115 FR-115-12 與 REQ-292 同途徑表同步。CC 行為以 2.1.355 實測，逐條標明文件或實測。

PM 要求實測的項目：
- **巢狀與特殊寫法**：預設值到第一個 `}` 為止，只展開一次；`$VAR`、未閉合的 `${`、變數值內的 `${…}` 都保留原文（C5～C8）。
- **核准畫面**：CC 只顯示伺服器名稱，不顯示指令與引用的變數。因此顯示原文列為 ommd 自訂，理由見 FR-299-10。
- **政策比對**：CC 保留未設變數的原文，空字串算已設定；遠端網址中的憑證類變數以空值比對。已修訂 REQ-115 FR-115-12，`denied_mcp.rs` 要跟著改（AC-299-15）。

文件沒寫、會影響實作的發現：
- 專案層與 local 層的 `env` 永遠不參與展開，資料夾已信任也一樣（C21；local 層的設定檔沒有單獨測）。
- `mcp list`、`mcp get` 連預設值也不顯示（C40）。
- 憑證名稱不分大小寫；`GITHUB_TOKEN`、`OPENAI_API_KEY`、`AWS_ACCESS_KEY_ID` 不在清單內，照常展開。
- ommd 會話目前只連 stdio 伺服器，健康檢查也沒有送出 `headers`；後者列入 FR-299-07，否則遠端欄位無法驗收。

待 PM 裁決：
- OQ-1：專案層 `env` 在 SA-320 完成後也不影響展開。建議照 CC。
- OQ-2：CC 的 debug log 含展開後的網址。建議 ommd 不寫出。
- OQ-3：核准以名稱記錄，專案日後修改 `.mcp.json` 引用金鑰時不會再詢問。建議本項照 CC，要補強則另立任務。

`git show --stat 16ec56c0c`：
```
commit 16ec56c0cdbf1889f748e73e00f5daa9a1c58ee2
Author: wusung <twkoci@gmail.com>
Date:   Wed Dec 23 00:52:35 2026 +0800

    sa: 新增 REQ-299 MCP 設定的變數展開（D-151，附 CC 2.1.355 實測）；REQ-115、292 同步
    
    Co-Authored-By: Claude Opus 5.6 <noreply@anthropic.com>

 oh-my-moda/docs/requirements/sa/README.md          |   1 +
 .../requirements/sa/REQ-115-denied-mcp-servers.md  |   5 +-
 .../sa/REQ-292-project-endpoint-key-guard.md       |   3 +-
 .../requirements/sa/REQ-299-mcp-env-expansion.md   | 181 +++++++++++++++++++++
 4 files changed, 188 insertions(+), 2 deletions(-)
```

**Done：** REQ-299 已提交（16ec56c0c），待 PM 採用與裁決 OQ-1～OQ-3。

**pm（2026-12-23）：採用 REQ-299，連同 REQ-115 FR-115-12、REQ-292 的同步修訂。**

- **OQ-1：照 CC。** 專案層與 local 層的 `env` 永遠不影響展開，SA-320 完成後也一樣；取代本單 Steps 第 2 點的「直到 SA-320 完成」。
- **OQ-2：同意不寫出。** debug log 只寫變數名稱，不寫展開後的值。這不限制任何功能，且 debug log 常附在回報中。
- **OQ-3：照 CC，不重新詢問，不另立任務。** 已核准的 stdio 伺服器本來就能執行任意程式，只針對變數補問幫助有限。由使用文件提醒：核准後專案仍可修改 `.mcp.json`，更新專案後要自行檢查。
- FR-299-05 的 ommd 自訂名稱、FR-299-08 的 debug log 限制、FR-299-10 的核准畫面，三項自訂都核准。
- 請 sa 把狀態改為已採用，並記錄三項裁決；FR、AC 內容不需改。
