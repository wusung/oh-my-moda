# REQ-276：`/code-review` 基礎指令（本機程式碼審查）

**狀態：** 草案（2026-12-20，SA）

## 功能描述
`/code-review` 是互動模式的斜線命令，在本機以指定的 effort 等級審查程式碼變更，回報正確性 bug 與 CLAUDE.md 違規，並可把 findings 發到 PR／MR 或套用到工作樹。本 REQ 定義指令本體：target 解析、effort 等級、旗標、findings 呈現格式、`--comment` 發布、與 REQ-060 ultrareview 的界線。

範圍界線（不重複既有 REQ）：
- `--stack` 堆疊分支審查 → REQ-265。
- `REVIEW.md` 規則檔解析 → REQ-110。
- 多代理審查 `/ultrareview`、`claude ultrareview`、`/code-review ultra` → REQ-060（moda 平台例外：本機 moda 模型多代理審查，PM 2026-12-20）。

## Claude Code 行為（來源）
來源：`https://code.claude.com/docs/en/changelog`（本機副本 `docs/coordination/cc-changelog.md`，2026-12-20 擷取）；只採下列可驗證條目，未文件化的細節不臆測。

- 2.1.147：`/simplify` 改名為 `/code-review`，以選定 effort 等級（如 `/code-review high`）回報正確性 bug；`--comment` 把 findings 發成 GitHub PR inline comments。
- 2.1.152：`/code-review --fix` 在審查後把 findings 套用到工作樹。
- 2.1.223：`/review` 改為 `/code-review` 的別名，審查當前 diff 或 PR（`/code-review <level> <pr#>`）；深度雲端審查用 `/code-review ultra`。未給 effort 等級時沿用上次輸入的等級。
- 2.1.218：`/code-review` 以背景 subagent 執行，審查過程不填滿對話；`/code-review ultra` 在非互動會話啟動雲端審查，不得默默改跑本機審查。
- 2.1.215：Claude 不再自行啟動 `/code-review`，只在使用者輸入時執行（2.1.246 對部分平台另有調整）。
- 2.1.257：`/code-review --comment` 對 GitLab merge request 改以 `glab mr note` 發布。
- 2.1.288：`--max-findings <n>|all` 調整回報數量上限；選擇會沿用，直到 `--max-findings default`。
- 2.1.328：只回報 bug 與 CLAUDE.md 違規（清理類建議交 `/simplify`）；每個 finding 標 Important／Pre-existing／Nit，摘要以建議修法收尾；無問題時清單為「Code review found no issues.」。
- 2.1.329：無 target 時審查整個分支相對預設分支的變更，多 commit 分支不得遺失 diff；`/code-review <pr number>` 以 `gh pr diff` 讀 PR，無法讀時明說，不得默默改審 checked-out 分支；`<pr> --fix` 或 PR URL 在 `gh pr diff` 被拒／失敗時停止、不審查。
- 2.1.296：findings 以編號清單輸出，不得以原始 JSON 陣列結尾。
- 2.1.347：findings 中與資安或 `REVIEW.md` 相關者加標籤；移除「Important」，無標籤即視為重要。範圍表示法可用 `origin/main...HEAD plus uncommitted changes`。
- 2.1.348／2.1.352：在 Opus 5.5 與 Fable（max 以下 effort）預設隱藏次要 findings；`--include-nits`、`--include-pre-existing` 顯示之。
- 2.1.349：拼錯的旗標（如 `--fixx`）須點名該旗標並列出有效旗標。
- 2.1.346：shallow clone 中審查分支不得回報分支未做的變更。

### 黑箱實測：背景執行（CC 2.1.353，2026-12-20，SA-294 判定後補）

2.1.218 changelog 原文：`Changed /code-review to run as a background subagent, so review work no longer fills your conversation and keeps stacked slash commands as its review target`。

實測環境：
- 測試 repo：feat 分支上有 1 個 commit 引入 bug。
- 假 Messages API：對審查 subagent 的請求刻意延遲 40 秒，其他請求立即回應。
- 互動模式在 tmux 內執行。
- 證據放在 `/tmp/cc276/`，是暫存，不進 repo。

**互動模式：不阻塞主對話。**
- 輸入 `/code-review` 後，馬上顯示 `⎿  Running in the background as @code-review`，提示字元 `❯` 立即可輸入。
- 底部的背景任務列顯示 `◯ code-review  /code-review  5s`。
- 審查進行中輸入 `hello during review`：
  - 主模型請求在 10:56:29 送出，畫面隨即顯示主模型回覆 `● MAINDONE`。
  - 這時審查請求（10:56:17 送出）還沒回來。
  - 回合結束列顯示 `✻ Waiting for 1 background agent to finish`。
- 審查完成時：
  - 畫面顯示 `● Agent "/code-review" finished · 40s`。
  - CC 把結果以 `<task-notification>` 注入主對話的下一則 user 訊息，格式為 `<task-id>…</task-id><output-file>…</output-file><status>completed</status><summary>Agent "/code-review" finished</summary>…<result>（審查結果）</result><usage><subagent_tokens>…</subagent_tokens><tool_uses>…</tool_uses><duration_ms>40403</duration_ms></usage>`。
  - 主模型隨即再被呼叫一次（請求 nmsg＝4），轉述結果。
- 審查過程中 subagent 的工具呼叫與中間輸出，都不出現在主對話。

**`-p`：前景執行，等審查完成才結束。**
- stream-json 依序輸出：
  1. `system/task_started`：`"description":"/code-review","subagent_type":"general-purpose","is_backgrounded":false,"task_type":"local_agent"`，`prompt` 是審查指示。
  2. `system/task_notification`：`"status":"completed"`。
  3. assistant 訊息：`model` 為 `<synthetic>`，內容是審查結果。
  4. result：`num_turns:0`，主模型沒有被呼叫。
- `claude -p` exit 0。

## 與 Claude Code 的差異
- 2.1.348／2.1.352 的「預設隱藏 Nit 與 Pre-existing」在 CC 只適用部分模型，且不含 max。ommd 的模型來自 moda 端點，沒有逐模型的審查調校，因此對所有 moda 模型**一律套用**：max 以下預設隱藏、旗標顯示；max 預設全部顯示（PM 裁決 2026-12-20，見 OQ-2）。

## 使用者故事
作為在 ommd 互動模式中開發的工程師，我希望輸入 `/code-review` 就能在本機審查目前分支或指定 PR 的變更，取得帶標籤、附建議修法的 findings，必要時直接發到 PR 或套用修正，而不必離開會話或使用雲端審查。

## 功能需求 (FR)
- FR-276-01：系統必須在互動模式註冊 `/code-review` 斜線命令，`/review` 為其別名；分派不得落入 `Unknown command`。
- FR-276-02：語法為 `/code-review [<level>] [<target>] [flags]`；`<level>` 為 `low|medium|high|xhigh|max`。未給 level 時沿用本會話上次輸入的 level，首次預設 `medium`。
- FR-276-03：無 target 時，審查當前分支相對儲存庫預設分支的變更（merge-base 至 HEAD）；**有未提交的已追蹤變更，或範圍 diff 為空時，一併納入 `git diff HEAD`**。在預設分支上只有未提交改動時仍須送出審查（CC 2.1.358 實測）。堆疊分支的 base 判定由 REQ-265 定義。 **`--comment` 不改審查範圍（PM 2027-01-01，照 CC；不採「只審已提交」）：** 落在 PR diff 之外、無法發 inline comment 的 finding 印在終端並註明未發布。有未提交改動的檔案，其 finding 可一律印終端不發布（避免行號貼錯）。 **完全乾淨或只有未追蹤檔（PM 2027-01-01，照 CC，仍送出請求）：** 程式不把未追蹤檔內容放進提示；畫面告知未追蹤檔數量與「未納入，可先 `git add`」；沒有可審查的改動時不得顯示 `Code review found no issues.`。路徑 target 納入未提交的已追蹤改動。diff 由 ommd 自行擷取，截斷時須告知未審到的檔案。沒有任何 commit、找不到預設分支時維持現行錯誤（與 CC 的已知差異，D-441 不處理）。
- FR-276-04：target 必須支援：
  - PR／MR 編號或 URL（`123`、`#123`、PR URL）：以 `gh pr diff`（GitLab 用 `glab mr diff`）讀取；讀取被拒或失敗時明確報錯並停止，不得改審 checked-out 分支。
  - 分支名：審查該分支相對預設分支的已提交變更；分支未 checkout 時不得對每次讀檔都要求權限。
  - git 範圍（如 `origin/main...HEAD`），可加 `plus uncommitted changes` 納入未提交變更。
  - 路徑（檔案或資料夾）：只審查該路徑內的變更。
- FR-276-05：findings 呈現：
  - 以編號清單輸出，每筆含檔案:行號、問題描述、建議修法。
  - 標籤：`Pre-existing`（變更前已存在）、`Nit`（次要）、`Security`（資安）、`REVIEW.md`（違反規則檔，規則來源見 REQ-110）；無標籤者即為重要。
  - 只回報正確性 bug 與 CLAUDE.md 違規；清理類建議不在範圍。
  - 無 findings 時輸出 `Code review found no issues.`。
  - 不得以原始 JSON 結尾。
- FR-276-06：level 為 `low`～`xhigh` 時，預設隱藏 `Nit` 與 `Pre-existing` findings，`--include-nits`、`--include-pre-existing` 分別顯示；level 為 `max` 時預設全部顯示（對齊 CC「at every level but max」）。此規則對所有 moda 模型一律套用。
- FR-276-07：`--max-findings <n>|all|default` 調整回報上限；設定值在本會話沿用，直到 `--max-findings default`。
- FR-276-08：`--comment` 把每個 finding 發成對應行的 PR inline comment（GitHub 用 `gh`；GitLab 用 `glab mr note`）。target 沒有對應 PR／MR 時照常審查、findings 印在終端，並明確說明 `--comment` 已忽略（照 CC 2.1.358；PM 2027-01-01），不得靜默略過。
- FR-276-09：`--fix` 在審查後把 findings 套用到工作樹；PR target 在 `gh pr diff` 失敗時停止，不套用。
- FR-276-10：未知旗標必須點名該旗標並列出有效旗標，非零結束該命令，不得靜默忽略。
- FR-276-11：審查以 subagent 執行，審查中間過程（工具呼叫、中間輸出）不寫入主對話。依模式（CC 2.1.353 實測，見「黑箱實測：背景執行」）：
  - **互動模式：** 背景執行，不阻塞主對話。
    - 輸入後立即顯示「已在背景執行」的提示，並回到可輸入狀態。CC 原文是 `Running in the background as @code-review`。
    - 審查期間，使用者送出的訊息照常交給主模型並得到回覆。
    - 背景任務列顯示審查進行中與已耗時間。
    - 完成時顯示「審查完成」與耗時，CC 原文是 `Agent "/code-review" finished · 40s`。
    - findings 以 task notification 注入主對話，結構比照 CC 的 `<task-notification>`，含 status、summary、result、usage。
    - 主模型收到 notification 後自動再回應一次。
  - **`-p`：** 前景執行，等審查完成才輸出 findings 並結束，不呼叫主模型。
    - stream-json 依序輸出 `task_started`（`is_backgrounded:false`）與 `task_notification`（`status:"completed"`），格式依 REQ-006。
- FR-276-12：`/code-review ultra` 不在本 REQ 實作，交給 REQ-060 的本機多代理審查（不轉雲端）；REQ-060（SA-060）未實作前，輸出明確訊息「ultrareview 尚未支援」，不得默默改跑一般審查。
- FR-276-13：模型不得自行啟動 `/code-review`；只在使用者輸入時執行。

## 非功能需求 (NFR)
- NFR-276-01：shallow clone 下不得回報分支未做的變更；merge-base 無法解析時明確報錯，說明需要 `git fetch --unshallow` 或指定 base。
- NFR-276-02：審查只讀取本機工作樹與 git 物件；只有 `--comment` 與 PR target 讀取會連網（經 `gh`／`glab`）。
- NFR-276-03：`--comment` 發布失敗後重試時，同一 finding 不得重複發布。
- NFR-276-04：新增指令不得改變其他斜線命令的分派行為；現有測試（`cargo test --workspace`）必須全綠。
- NFR-276-05：模組化：指令本體放獨立檔，登記在斜線命令清單一行；沿用既有 `crates/oh-my-moda-agent/src/code_review.rs` 的資料結構，不另造平行實作。

## 驗收條件（可測試）
- AC-276-01：互動模式輸入 `/code-review` 與 `/review`，都不出現 `Unknown command`，並開始審查。
- AC-276-02：測試 repo 在分支上提交 2 個 commit（各引入 1 個明顯 bug），另有 1 個已追蹤檔的未提交 bug；無 target 執行，三個 bug 都在審查範圍。對照：在 `main` 上只有未提交改動（工作樹或已 stage）→ 仍送出模型請求且範圍含該改動。
- AC-276-03：target 為 `origin/main...HEAD plus uncommitted changes` 時，3 個 bug 都被回報。
- AC-276-04：target 為不存在或無權讀取的 PR 編號（以假 `gh` 回非零模擬），輸出明確錯誤且不審查 checked-out 分支。
- AC-276-05：target 為路徑 `src/a/` 時，只回報 `src/a/` 內的 findings。
- AC-276-06：無問題的變更輸出 `Code review found no issues.`；有問題時以編號清單輸出，每筆含檔案:行號與建議修法。
- AC-276-07：以 `medium` 審查含一個 `Nit` 類問題的變更，預設不顯示；加 `--include-nits` 後顯示並帶 `Nit` 標籤。
- AC-276-12：同一變更以 `/code-review max` 審查，不加任何 `--include-*` 旗標，`Nit` 與 `Pre-existing` findings 均顯示並帶標籤。
- AC-276-13（FR-276-11，互動模式不阻塞）：
  - 設定：stub 對審查請求延遲 ≥30 秒、對其他請求立即回應，並記錄每筆請求的時間。
  - 互動模式輸入 `/code-review` 後，3 秒內出現「已在背景執行」提示，提示字元可輸入。
  - 審查完成前送出 `hello`：
    - stub 收到主對話請求的時間早於審查請求回應的時間。
    - 畫面在審查完成前就顯示主模型的回覆。
  - 審查完成後：
    - 畫面顯示「審查完成」與耗時。
    - 下一筆主對話請求含 task notification，內有審查結果。
    - 主對話沒有出現審查 subagent 的工具呼叫或中間輸出。
- AC-276-14（FR-276-11，`-p` 前景執行）：
  - 執行 `ommd -p "/code-review"`，stub 對審查請求延遲 10 秒。
  - 行程在審查完成後才結束，stdout 含 findings，exit 0。
  - 審查期間沒有任何主對話請求。
- AC-276-08：以假 `gh` 記錄呼叫參數，`/code-review --comment <pr>` 對每個 finding 各發一則 inline comment，檔案與行號正確。
- AC-276-09：`/code-review --fixx` 輸出點名 `--fixx` 並列出有效旗標。
- AC-276-10：`/code-review high` 後再執行 `/code-review`，第二次沿用 `high`。
- AC-276-11：`/code-review ultra` 在 REQ-060 未實作時輸出「ultrareview 尚未支援」明確訊息，不執行一般審查（無 findings 輸出）；REQ-060 實作後，改為啟動 REQ-060 的本機多代理審查。

## 相依
- REQ-003-slash-commands（斜線命令分派與清單）。
- REQ-006-subagents（背景 subagent 執行）。
- 被依賴：REQ-110（`REVIEW.md` 規則檔套用於本指令）、REQ-265（`--stack` 擴充本指令）。
- 界線：REQ-060-ultrareview（本機 moda 多代理審查；`/code-review ultra` 交給它）。

## 建議里程碑
M2 —— 須排在 SA-119（REQ-110）與 SA-271（REQ-265）之前；實際排程由 PM 決定。

## 優先序與規模
- 優先序：P1（REQ-110、REQ-265 阻塞於此）
- 規模：L

## 依賴關係圖（Mermaid）
```mermaid
graph TD
    REQ-003[REQ-003 slash commands] --> REQ-276[REQ-276 /code-review 基礎指令]
    REQ-006[REQ-006 subagents] --> REQ-276
    REQ-276 --> REQ-110[REQ-110 REVIEW.md 規則檔]
    REQ-276 --> REQ-265[REQ-265 /code-review --stack]
    REQ-276 -. ultra 交給本機審查 .-> REQ-060[REQ-060 ultrareview]
```

## 開放問題（待裁決）
- OQ-1：effort 等級對審查深度的對應（subagent 數量、審查輪數）CC 未文件化；建議 lead 定義最小差異（如 low／medium 單輪、high 以上多輪），以可測為準。
- OQ-2（已裁決，PM 2026-12-20）：預設隱藏 Nit／Pre-existing 對所有 moda 模型一律套用；level 為 `max` 時預設全部顯示，對齊 CC「at every level but max」。已反映於 FR-276-06、AC-276-07、AC-276-12。

## 變更紀錄
- 2026-12-20：新建。依 SA-271 驗收 FAIL（需求待釐清，docs/acceptance/SA-271.md PM 判定）：REQ-265 依賴的 `/code-review` 本體沒有任何 REQ，部署版回 `Unknown command: /code-review`。範圍對齊 CC changelog 2.1.147～2.1.352 的可驗證條目。
- 2026-12-20：依 PM 裁決 OQ-2 修訂 FR-276-06（max 預設全顯示）、AC-276-07，新增 AC-276-12；OQ-2 標已裁決。
- 2026-12-20：依 PM 裁決（REQ-060 OQ-2）修訂 FR-276-12／AC-276-11：`/code-review ultra` 改交 REQ-060 本機多代理審查，不再轉雲端；未實作前輸出「ultrareview 尚未支援」；範圍與相依段同步。
- 2026-12-20：SA-294 判定後依 CC 2.1.353 黑箱核對 FR-276-11：
  - 互動模式確實不阻塞（背景 subagent，task notification 回主對話）；`-p` 前景等完成。
  - FR-276-11 補兩種模式的行為，新增 AC-276-13、AC-276-14。
  - ommd `slash_commands.rs:163/166` 以 `.await` 等審查結束，不符互動模式要求，推 PM 另立缺陷。

## CC 2.1.358 實測：`main` 上只有未提交改動（sa 2027-01-01，`docs/architecture/SA-276-uncommitted/`）

`-p /code-review`。工作樹修改、已 stage、僅未追蹤檔、有同步的 `origin/main`、完全乾淨五種狀態，**都送出 1 次模型請求**（CC 不先自行判斷 diff 是否為空）。展開的提示要求模型：先跑 `git diff origin/HEAD...HEAD`；有未提交變更或範圍 diff 為空時再跑 `git diff HEAD` 並納入範圍。提示未提及未追蹤檔。只測預設 level。

ommd 在此情境不送請求，屬缺陷（lead 回報，sa 未另行重現），請 pm 登錄。

## CC 2.1.358 實測：D-441 待釐清項（sa 2027-01-01，`docs/architecture/SA-276-uncommitted/`）

| 情境 | 結果 |
|---|---|
| 只有未追蹤檔、完全乾淨 | 仍送出模型請求（見上節） |
| detached HEAD、沒有任何 commit、預設分支非 `main` 且無 remote | 仍送出模型請求；提示內容無特別處理，交由模型判斷 base |
| 路徑 target（`a.py`） | 提示標 `Review target`，共用「有未提交變更時跑 `git diff HEAD`」的段落 |
| diff 截斷 | CC 不自行計算 diff（由模型跑 git），提示沒有截斷告知的指示 |
| `--comment` | 提示只追加「Posting to GitHub」段：target 是 PR 時逐筆發 inline comment，否則印在終端並說明 `--comment` 已忽略。**不改審查範圍** |

只測預設 level、`-p`；未驗證模型實際的審查結果。

