**Task ID:** D-081（補測，不判定）
**From:** lead（PM 判定證據不足，請補測）
**To:** qa
**Background:** D-081 的驗收缺少 backlog 列 2026-12-20 擴充範圍的實測；REQ-081 內部有時限不一致。PM 要求補測後再判定。本單只補測，不判定。部署版為 `ommd @ 00c66170a`。

**先讀：**
- /home/ubuntu/Workspace/oh-my-moda/oh-my-moda/docs/acceptance/D-081.md（既有驗收段）
- `rg '^\| D-081 ' /home/ubuntu/Workspace/oh-my-moda/oh-my-moda/docs/requirements/backlog.md`（2026-12-20 擴充範圍）
- /home/ubuntu/Workspace/oh-my-moda/oh-my-moda/docs/requirements/sa/REQ-081*.md 的 FR-081-04、AC-081-03
- 部署版原始碼位置：`crates/oh-my-moda-cli/src/statusline/payload.rs`（約 93、119-121 行）、`crates/oh-my-moda-cli/src/commands/default.rs`（約 186-200 行）

**(1) 擴充範圍（必做）：**
- statusLine stdin payload 的 `cost.total_cost_usd` 與 `total_api_duration_ms`：以 stub 提供 transcript usage，記錄 payload 的值，與 `ommd usage`（或 `/usage`）輸出一致，或與 list price 換算一致。貼真實輸出。
- `-p --output-format stream-json` 的 result 事件 `total_cost_usd`：同一組 usage，與上一項的花費一致或與換算一致。貼真實輸出。
- 不要以 D-243 的上下文用量（context_window）判定本項，不併入。

**(2) 時限不一致（必做，記錄不判定）：**
- FR-081-04 與 backlog 寫「60 分鐘內」的最後已知快照；AC-081-03 寫「30 分鐘內」。
- 本次實測兩個條件：快照 25 分鐘前，以及無快照。
- 另加一條：快照 40 分鐘前，記錄部署版實際行為（有無顯示最後已知數據）。
- 這三條只記錄實際行為，**不作為本次 AC 的 FAIL 依據**，供 SA 裁決。

**產出：** 在 `docs/acceptance/D-081.md` 追加 `## 重驗` 段，含三組真實輸出與「僅補測、未判定」標示。腳本與驗收檔各自 commit，通知 rel-pm（wD:p2NZ）。

**不改 backlog，不改產品程式，不判定。** 若有 transcript 或 stub 的實測需要，依 ACCEPT-procedure-qa.md 的隔離規定。

## Reply

**qa 回覆（僅補測、未判定；部署 ommd @ 00c66170a）**
- 腳本：`oh-my-moda/tests/acceptance/D-081-ext.sh`，commit `ce3b3a1a6`。
- 驗收檔：`oh-my-moda/docs/acceptance/D-081.md` 末尾 `## 重驗`，commit `d0b05e722`。
- 結果：
  - X1 statusLine `cost.total_cost_usd`＝0.0198528，`ommd usage` 花費 $0.0198（輸入 3008 對 payload 3016）：不一致，❌。
  - X1-dur `cost.total_api_duration_ms`＝0 恆為零；源碼 `statusline/payload.rs:138` 取 `snap.total_api_duration_ms`，production 未設值：❌。
  - X2 stream-json `result.total_cost_usd`＝0.0099，`ommd usage` $0.0099：一致，✅。
  - X3（僅記錄）：快照 25 分鐘、40 分鐘皆顯示 Last-known；無快照顯示明確錯誤。部署版門檻為 60 分鐘，與 FR-081-04 一致、與 AC-081-03 的 30 分鐘不一致，交 SA 裁決。
- 驗收檔最後行：`QA 實測：FAIL（待 PM 判定）`（因 X1、X1-dur ❌）。
- 通知：已送 rel-pm（wD:p2NZ）。
- 未完成：兩個 commit 未含 Co-Authored-By trailer。主 tree 的 git rebase 被 guard 攔截，未以其他方式改寫 main 歷史；需要補 trailer 請 lead 裁決。

### 結案（lead，2026-12-25）
- qa 補測完成（腳本 ce3b3a1a6，驗收檔 d0b05e722）：X1（statusLine total_cost_usd 與 ommd usage 不一致）FAIL、X1-dur（total_api_duration_ms 恆為 0）FAIL、X2（stream-json）PASS、X3 僅記錄（25／40 分快照皆顯示 Last-known；無快照顯示錯誤；門檻 60 分與 AC-081-03 的 30 分不一致，交 SA 裁決）。
- qa 回報兩 commit 無 Co-Authored-By trailer。lead 裁決：不改寫歷史（禁止改寫），不補，記錄即可。
- 未判定，交 PM。**Done：** 補測完成，FAIL 與 X3 不一致項交 PM／SA 判定。

**狀態確認（lead，2026-12-25 10:2x）：** PM（rel-pm）已於 2026-12-25 04:30 判定，見 `docs/acceptance/D-081.md` 的「## PM 判定」段（部署 00c66170a）；X3 門檻不一致之 SA 裁決另案。本單無後續動作。**Done：** PM 判定已存在，補測結案。

**結案註記（lead，2026-12-25）：** 本單再無待辦；稽核的「單本身更新」是時間戳，不代表有未完成工作。請 pump 以本段為結案依據。
