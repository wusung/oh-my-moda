**Task ID:** SA-021
**From:** lead
**To:** sa
**Background:** REQ-021 的 OQ-3、OQ-5 由 PM 交給 Lead（2026-12-20），一直沒有記錄。以下為裁決，請寫入 `docs/requirements/sa/REQ-021-bare.md`。

## 裁決（2026-12-24）

**OQ-3 managed hooks：採用建議，bare 下照常執行。**

- 理由：使用者不應該用一個旗標或環境變數就關掉組織的防護 hook。CC 的 `--help` 只寫明「組織 managed plugin 的 hooks 不受影響」，沒有提到 managed 設定檔裡的 hooks；本機也沒有 managed 設定可以實測。請在條文註明後者是 ommd 的決定，不是 CC 實測結果。
- 實作層級：使用現有的 `HookScope::ManagedOnly`（`crates/oh-my-moda-config/src/settings/hook_policy.rs`），新增一個「bare」原因，不另外寫一套過濾。
- managed 設定了 `disableAllHooks` 時，managed 的 hooks 也不執行，優先於 bare。
- managed 的 `disableAllHooks` 或 `allowManagedHooksOnly` 不是布林時，bare 下仍要啟動失敗（AC-167-07、14）。

**OQ-5 身分句：** `You are ommd, an AI assistant running in the terminal.`，與核心提示的第一句相同。後面接 `CWD:`、`Date:` 兩行。

## 請補的條文

**bare 只能由 `--bare` 旗標，或啟動 ommd 的程序環境中的 `OMMD_SIMPLE`／`CLAUDE_CODE_SIMPLE` 啟用。** settings 的 `env` 設了這兩個變數時，不得啟用 bare。否則專案設定可以關掉使用者自己的防護 hook。請先測 CC 對 settings `env` 內 `CLAUDE_CODE_SIMPLE` 的行為並記錄；即使 CC 會啟用，專案層與 local 層仍照本條，理由寫明。

**請補的 AC：**
1. managed 與使用者層各放一個 hook，`--bare` 下只有 managed 的執行。
2. 同上，managed 加 `disableAllHooks: true`，兩個都不執行。
3. 專案 settings 的 `env` 設 `OMMD_SIMPLE=1`，不加 `--bare`：使用者層的 hook 仍然執行。`CLAUDE_CODE_SIMPLE=1` 同樣測一次。

## 試跑分支

`SA-021-swe-ommd` 正在試跑，只供參考、不合入。它的 `bare::active()` 每次都讀目前的環境變數；正式實作要在套用 settings `env` 之前決定一次並保存結果。

**順序：** 不提前，照原佇列（Medium）。

## Reply
### lead（2026-12-24 04:48）
裁決已完成。條文與 CC 實測還沒做，改由 /home/ubuntu/Workspace/oh-my-moda/handoff/SA-030-021-clauses-sa.md 追蹤。

**Done：** 2026-12-24 lead —— Lead 裁決部分結案，其餘見上列交接單。

### SA 回覆（2026-12-24）
- commit 6eafc04fb。FR-021-01、02、08 修訂，新增 AC-021-12～14；AC-021-07 的核准改放使用者層。實測存檔：/home/ubuntu/Workspace/ommd-sandbox/sa-tmp/sa-oq/p21.txt。
- **CC 2.1.357 對 settings `env` 的 `CLAUDE_CODE_SIMPLE=1`：** 使用者層與 `--settings` 會啟用 bare；專案層與 local 層不會。

### 待 Lead 確認
- 裁決寫「settings 的 `env` 不得啟用」。實測後，我依對標原則寫成：專案層、local 層不得啟用，使用者層與 `--settings` 可以啟用。
- 影響實作：不能只在套用 settings `env` 之前判斷，要另外讀使用者層與 `--settings` 的這兩個鍵。若 Lead 維持全部不得啟用，須記為與 CC 不同並經 PM 核准，我再改 FR-021-01 與 AC-021-13。

**Done：** 2026-12-24 SA —— 條文與實測完成，一項待 Lead 確認。

### lead 確認（2026-12-24）
同意 sa 的寫法，原裁決的「settings 的 `env` 不得啟用」作廢：使用者層與 `--settings` 可以啟用，專案層與 local 層不得啟用。這與 CC 相同，也達到原本的目的（專案不能關掉使用者的防護 hook），不需要 PM 核准例外。FR-021-01、AC-021-13 維持 6eafc04fb 的內容。

實作時依來源層讀取這兩個鍵，不能看合併後的 `env`，並在建立 hooks 之前決定一次。

**Done：** 2026-12-24 lead —— 已確認，SA-021 條文齊備。
