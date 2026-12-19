# REQ-060：`ommd ultrareview` 子命令（本機多代理程式碼審查）

> **狀態：** 修訂（PM 2026-12-20 裁決走 moda 平台例外；依據 `docs/acceptance/SA-060.md` PM 判定，commit e0d6a4d14）

## 功能描述
`ommd ultrareview [options] [target]` 子命令：對目前分支（或指定的 PR 編號／基礎分支）做多代理程式碼審查，並印出 findings。子命令介面對標 `claude ultrareview`；審查在本機以 moda 模型執行多個審查代理，沿用 REQ-276（SA-294，`/code-review` 基礎命令）的審查引擎與輸出格式。

## Claude Code 行為（來源）
`claude ultrareview --help`（本機 Claude Code，2026-12-20 實跑）：

```
Usage: claude ultrareview [target] [options]

Run a cloud-hosted multi-agent code review of the current branch (or a PR number
/ base branch) and print the findings

Options:
  -h, --help           Display help for command
  --json               Print the raw bugs.json payload instead of formatted findings
  --no-post            Don't post the findings to the PR (the default)
  --post               Post the finished review's findings to the PR as you (PR
                       targets only; one plain comment, not a review)
  --timeout <minutes>  Maximum minutes to wait for the review to finish (default: 45)
  --trust-workspace    Trust the current folder for this run only, without asking
                       (for scripts and CI). Takes no value: put a PR number or
                       base branch before it.
```

## 與 Claude Code 的差異（moda 平台例外，PM 核准 2026-12-20）
| 項目 | Claude Code | ommd | 理由 |
|---|---|---|---|
| 審查執行位置 | Anthropic 雲端託管的多代理審查 | 本機以 moda 模型執行多個審查 subagent | moda 平台沒有 Anthropic 的雲端審查服務 |
| 審查引擎與輸出 | 雲端服務產生 bugs.json | 沿用 REQ-276 的審查引擎、findings 資料結構與格式 | 不另造平行實作 |
| 子命令介面 | `claude ultrareview [target] [options]` | 相同：參數、選項、預設值一致 | 對標原則 |

不做：串接任何雲端服務或遠端託管。

## 使用者故事
作為開發者，我想在終端機用一個子命令（不進互動模式）對目前分支或某個 PR 跑一次比 `/code-review` 更深入的多代理審查，並能在腳本與 CI 中取得機器可讀結果，以便在合併前抓到錯誤與資安問題。

## 功能需求 (FR)
- FR-060-01：`ommd ultrareview` 必須註冊為 CLI 子命令，列於 `ommd --help` 的命令清單；`ommd ultrareview ...` 不得被當作互動模式的 PROMPT 參數。
- FR-060-02：語法 `ommd ultrareview [target] [options]`，必須有專屬 `-h/--help`，列出本子命令的用法與全部選項（`--json`、`--post`、`--no-post`、`--timeout <minutes>`、`--trust-workspace`）。
- FR-060-03：審查在本機以 moda 模型執行多代理審查：由多個審查 subagent 並行審查同一份 diff，彙整、去重後輸出 findings。審查引擎、findings 資料結構與分類標籤沿用 REQ-276（`crates/oh-my-moda-agent/src/code_review.rs` 一系）；不得呼叫任何雲端審查服務。代理配置（Lead 裁決 OQ-3）：4 個並行審查代理，各自專責：① correctness（邏輯錯誤、邊界、錯誤處理）② security（注入、憑證外洩、權限、路徑穿越）③ 規範遵循（repo 的 AGENTS.md／CLAUDE.md／REVIEW.md）④ 測試與回歸（改動缺測試、既有行為被改變）；之後序列執行 1 個驗證代理，逐條對照 diff 驗證、合併重複 findings、剔除無法在程式碼中指認的項目，只輸出通過驗證者。實作以 REQ-276（SA-294）的 `ReviewPlan` 新增 `ultra` 方案（reviewers=4、verify=1、max_findings=all、show_minor=true），不另寫引擎；並行上限 4。
- FR-060-04：target 判定：
  - 純數字 → PR 編號，以 `gh pr diff <n>`（GitLab 為 `glab mr diff`）取得 diff；取得失敗時明確報錯並非零結束，不得改審 checked-out 分支。
  - 其他字串 → 基礎分支，審查 `merge-base(<base>, HEAD)..HEAD` 的變更；分支不存在時明確報錯並非零結束。
  - 未給 target → 審查目前分支相對儲存庫預設分支的變更（base 判定同 REQ-276 FR-276-03）。
- FR-060-05：審查完成後印出 findings，格式同 REQ-276 FR-276-05：編號清單，每筆含 `檔案:行號`、問題說明、建議修法與分類標籤；無問題時輸出 `Code review found no issues.`。結束碼：審查完成為 0（不論有無 findings），錯誤為非零。
- FR-060-06：`--json` 改為印出原始 findings JSON（REQ-276 findings 資料結構序列化），stdout 只含該 JSON，可被 `jq` 解析。
- FR-060-07：`--post` 只對 PR target 有效：審查完成後以一則一般留言（非 review、非 inline）把 findings 發到該 PR（`gh pr comment`／`glab mr note`）；非 PR target 加 `--post` 明確報錯。`--no-post` 為預設。
- FR-060-08：`--timeout <minutes>` 預設 45；總逾時涵蓋 4 個審查代理與驗證代理；逾時中止全部代理，輸出逾時訊息並非零結束，不得印出不完整結果冒充完成。
- FR-060-09：`--trust-workspace` 不接值，僅本次執行視為已信任目前資料夾、不詢問；未加且資料夾未受信任時，非互動環境（stdin 非 TTY）明確報錯並非零結束，不得卡住等待輸入。
- FR-060-10：未知選項必須點名該選項並非零結束，不得靜默忽略。
- FR-060-11：findings 不截斷（全部輸出）；`Nit` 與 `Pre-existing` findings 全部顯示並帶標籤（比照 REQ-276 FR-276-06 的 `max`），不提供 REQ-276 的 `--include-*`／`--max-findings` 選項（對標 `claude ultrareview` 選項集）。
- FR-060-12：審查代理部分失敗（逾時、模型錯誤）時：成功數 ≥ 2 → 繼續驗證與彙整，並在輸出與 `--json` 欄位註明失敗的代理；成功數 < 2 → 非零結束，不印不完整結果。

## 非功能需求 (NFR)
- NFR-060-01：審查只讀取本機工作樹與 git 物件；連網僅限 moda 端點（模型呼叫）與 PR target／`--post` 時的 `gh`／`glab`。
- NFR-060-02：模組化：子命令本體放 `cli/src/commands/ultrareview.rs`，在子命令清單依字母序登記一行；審查邏輯放 library crate，CLI 只做參數解析與輸出。
- NFR-060-03：審查過程（各代理中間輸出）不印到 stdout；`--json` 模式下 stdout 只含最終 JSON。
- NFR-060-04：新增子命令不得改變既有子命令與預設互動模式的行為；`cargo test --workspace` 全綠。

## 驗收條件（可在本機黑箱驗證）
驗證環境：沙盒 git repo＋本機假 moda 端點（固定回傳預設的審查結果）＋假 `gh`（記錄呼叫參數、回傳預設 diff 或非零）。

- AC-060-01：`ommd --help` 的命令清單列出 `ultrareview`；`ommd help ultrareview` 不出現 `unrecognized subcommand`。
- AC-060-02：`ommd ultrareview --help` 印出 `ultrareview` 專屬用法（含 `[target]`）與 `--json`、`--post`、`--no-post`、`--timeout`、`--trust-workspace` 五個選項；不得印出頂層 `Usage: ommd [OPTIONS] [PROMPT]...`。
- AC-060-03：沙盒 repo 在分支上提交 1 個含 bug 的 commit，無 target 執行 `ommd ultrareview --trust-workspace </dev/null`：不進互動模式，印出編號 findings（含 `檔案:行號` 與建議修法），結束碼 0；假 moda 端點收到 4 個審查代理請求（各自專責提示）與 1 個驗證代理請求，且驗證請求在 4 個審查請求之後。
- AC-060-04：`ommd ultrareview 123 --trust-workspace`：假 `gh` 紀錄到 `pr diff 123`，findings 針對該 diff；假 `gh` 回非零時輸出明確錯誤、非零結束，且未審查 checked-out 分支。
- AC-060-05：`ommd ultrareview main --trust-workspace` 只審查 `merge-base(main, HEAD)..HEAD` 的變更；`ommd ultrareview no-such-branch --trust-workspace` 明確報錯、非零結束。
- AC-060-06：無變更的分支執行，輸出 `Code review found no issues.`，結束碼 0。
- AC-060-07：加 `--json` 時 stdout 可被 `jq .` 解析，且欄位與 REQ-276 findings 資料結構一致。
- AC-060-08：`ommd ultrareview 123 --post --trust-workspace`：假 `gh` 紀錄到恰好一次 `pr comment 123`，內容含全部 findings；`ommd ultrareview main --post` 明確報錯（非 PR target）。
- AC-060-09：假 moda 端點延遲超過時限時，`--timeout 1` 在約 1 分鐘內輸出逾時訊息並非零結束，不印出 findings。
- AC-060-10：未加 `--trust-workspace` 且資料夾未受信任、stdin 為 `/dev/null` 時，明確報錯並非零結束，不卡住。
- AC-060-11：`ommd ultrareview --postt` 點名 `--postt` 並非零結束。
- AC-060-12：假 moda 端點對 4 個審查請求中的 2 個回錯誤：仍印出 findings、結束碼 0，輸出與 `--json` 註明 2 個失敗代理；對其中 3 個回錯誤：非零結束、不印 findings。
- AC-060-13：假 moda 端點回傳含 `Nit` 與 `Pre-existing` 的 findings（數量 > REQ-276 預設上限）：不加任何選項時全部輸出並帶對應標籤。

## 相依
- REQ-276（SA-294）：`/code-review` 基礎命令的審查引擎、findings 資料結構與輸出格式（硬相依）。
- REQ-006：subagent 機制（多個審查代理並行）。
- moda 端點模型呼叫（既有）。
- `gh`／`glab` CLI（PR target 與 `--post`；與 REQ-276 FR-276-08 共用）。

## 建議里程碑
M2：REQ-276 引擎合入後實作。

## 優先序與規模
P2／M（介面與引擎皆沿用，主要工作為 CLI 子命令、ReviewPlan ultra 方案、target 解析與選項）。

## 依賴關係圖（Mermaid）
```mermaid
graph LR
  REQ-006[REQ-006 subagent] --> REQ-060[REQ-060 ommd ultrareview]
  REQ-276[REQ-276 code-review 引擎 SA-294] --> REQ-060
  REQ-060 --> SA-060[SA-060 改回 Redo 派工]
```

## 開放問題（待裁決）
- OQ-1（已裁決，PM 2026-12-20）：moda 無 Anthropic 雲端審查服務 → 改為本機 moda 模型多代理審查，沿用 REQ-276 引擎；子命令介面對標 `claude ultrareview`。
- OQ-2（已裁決，PM 2026-12-20）：`/code-review ultra` 改為交給本 REQ 的本機多代理審查，不再轉雲端；本 REQ（SA-060）未實作前輸出明確的「ultrareview 尚未支援」訊息，不得默默改跑一般審查。已反映於 REQ-276 FR-276-12／AC-276-11。
- OQ-3（已裁決，Lead 2026-12-20，來源 `/home/ubuntu/Workspace/oh-my-moda/handoff/SA-060-lead.md`）：4 個並行審查代理（correctness／security／規範遵循 AGENTS.md・CLAUDE.md・REVIEW.md／測試與回歸）＋1 個驗證代理；findings 不截斷，Nit／Pre-existing 全顯示；沿用 SA-294 `ReviewPlan` 新增 `ultra` 方案；成功的審查代理 < 2 時非零結束。理由：ultrareview 定位比 `/code-review` 更深，SA-294 xhigh／max 為 3 並行＋1 驗證，ultra 多一個測試與回歸代理以區隔深度。已反映於 FR-060-03、FR-060-08、FR-060-11、FR-060-12、AC-060-03、AC-060-12、AC-060-13。

## 變更紀錄
- 2026-12-20：依 PM 裁決（SA-060 驗收 FAIL，commit e0d6a4d14）全面修訂：FR-060-03 改為本機 moda 模型多代理審查、沿用 REQ-276 引擎與輸出；子命令介面與選項對標 `claude ultrareview --help`；移除雲端通訊相依；AC 改為本機黑箱可驗證（假 moda 端點＋假 `gh`）。補齊標準段落（差異、NFR、依賴圖、優先序）。
- 2026-12-20：PM 採納修訂（backlog f52662ae3）；OQ-2 標已裁決（`/code-review ultra` 交本 REQ 本機審查），OQ-3 交 Lead。
- 2026-12-20：寫回 Lead OQ-3 裁決（SA-060-lead.md；SA-060 已改 Redo 5407e3031）：FR-060-03 由「≥ 2 個並行」改為 4 審查＋1 驗證與 `ReviewPlan` ultra 方案；FR-060-08 逾時涵蓋驗證代理；新增 FR-060-11（不截斷、Nit／Pre-existing 全顯示）、FR-060-12（部分失敗）；AC-060-03 改為 4＋1 請求；新增 AC-060-12、AC-060-13。
