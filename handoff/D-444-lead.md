**Task ID:** D-444
**From：** lead（triage 擬稿）　**To：** swe-20262796
**執行者：** swe-20262796
**優先度：** Low（涉 plan 權限，D-384 已定案，本單是追蹤項）
**Worktree：** `/home/ubuntu/Workspace/oh-my-moda-wt/D-444-swe-20262796`（`<wt>`，分支 `D-444-swe-20262796`，從 main 建）

# plan 模式 `-p` 寫一般檔案，帶 `--permission-prompt-tool` 時交核准工具

## 問題（讀碼；REQ-203 末節 PM 2027-01-01 裁決）

`plan_gate.rs::plan_denial`（約 12-27）在 `mode == Plan` 下，`write`/`edit` 非受保護、非本會話 plan 檔時一律 `Deny`（D-314 / D-384），不會把 `-p` 帶 `--permission-prompt-tool`（`local_approver`）的一般檔案寫入交給核准工具。CC 2.1.358 實測（`docs/architecture/SA-203-ppt/`）：`-p` plan + 核准工具 `allow` → 呼叫工具寫入；`deny` → 不寫；不帶工具 → `Cannot write to <路徑> while in plan mode.`。`allow` 規則仍不能略過 plan 檢查。

D-384 保留 `-p` 一律拒絕，測試註明 D-444 會改（D-384-lead.md 修法 5 與 PM 裁決）。本單排在 D-384 之後、同一個檔 `plan_gate.rs`（`tool_permission.rs` 相關），條件在 REQ-203 末節。

## 修法

1. `plan_gate.rs` `gate_sync` 的 plan 判定（約 163-170）：加條件——當 `mode == Plan` 且 headless（`-p`）且 `self.local_approver.is_some()` 且 非受保護路徑（`!plan_guarded`）且 非本會話 plan 檔（`!plan_exempt`）且 工具為 `write`/`edit` 時，不回 `Deny`，回 `None`，讓後續 `decide_with_hook` → `tool_call.rs::ask_local_approver`（REQ-047）由核准工具決定。
2. `tool_call.rs::ask_local_approver` 已存在（`loop_.rs:162` `local_approver` 欄位）：`Verdict::Approved` → 執行；`Refused` → 拒絕，不寫入。不需新增工具，只確保 plan 路徑不先擋掉。
3. allow 規則仍不能略過 plan 檢查：plan_denial 在 allow 規則之前（deny → plan → 詢問）。不帶 `local_approver` 時維持 `Deny`（`-p` 一般檔案 `Cannot write to … while in plan mode.`）。
4. 受保護路徑（`plan_guarded`、`.git/hooks`、`.claude` 等）維持 D-384 拒絕，`local_approver` 不得放行（D-384 修法 5 與 PM 裁決，安全例外，不在本單）。
5. 互動模式（非 `-p`）：plan 下 `write`/`edit` 一律詢問（D-384 修法 2），不受本單影響。

## 衝突與行數

- 與 D-384 同檔 `plan_gate.rs`，D-384 先合入再做本單，後合者解衝突。D-384 修法 5（遠端/local_approver write/edit 一律 plan 拒絕）不在本單範圍。
- `plan_gate.rs` 45 行、`tool_permission.rs` 218 行，皆不在 module-baseline。邏輯盡量放 `plan_gate.rs`。

## 測試（先寫、確認舊碼失敗）

`cli/tests/it/d444_plan_prompt_tool_write.rs`（依字母序登記 `tests/it/main.rs`），以核准工具是否收到詢問與檔案是否被修改判定。

| 不寫入 | 對照（只改一項，會寫入） |
|---|---|
| `-p` plan 一般檔 `write` + prompt_tool `allow` → core_approver 收到詢問，Approved | 同一設定拿掉 plan 模式 → 直接寫入 |
| `-p` plan 一般檔 `write` + prompt_tool `deny` → core_approver 收到詢問，Refused | prompt_tool `allow` |
| `-p` plan 一般檔 `write` + 不帶 prompt_tool → `Cannot write to … while in plan mode.`, exit 0，不寫 | 帶 prompt_tool allow |
| `-p` plan 一般檔 `write` + allow 規則 + prompt_tool → allow 不能略過，仍問核准工具 | 拿掉 allow 規則 |
| `-p` plan `.git/hooks/x` `write` + prompt_tool `allow` → 不寫（受保護），核准工具未收到詢問 | 一般檔 + prompt_tool allow |
| `-p` plan `edit` 一般檔 + prompt_tool `allow` → 寫入 | prompt_tool `deny` |

另測：`--permission-prompts none`（自動拒絕）下 plan `-p` write 維持拒絕。

隔離 HOME、本機 stub、假金鑰、假 core_approver。

## 限制與步驟

- Commit（`D-444:`）：測試 → 修正 → `<wt>/docs/usage.md` plan mode 章節補 `-p` 帶核准工具行為（標「v0.12.0 起，尚未出版」）；筆記 `<wt>/docs/notes/swe/D-444.md`。
- 在 `<wt>/oh-my-moda` 執行 `bash /home/ubuntu/Workspace/oh-my-moda/scripts/cargo-limit.sh check -p oh-my-moda-agent -p oh-my-moda-cli --tests` 與 `python3 -I <wt>/scripts/py/module_lint.py`。
- 本機不跑 `cargo test`／`cargo build`。以 `python3 -I /home/ubuntu/Workspace/oh-my-moda/scripts/py/quick_test.py test oh-my-moda-cli d444_`（項數大於 0）。隔離 HOME、本機 stub、假金鑰。
- 不執行 `task_pr.py`、不合併、不移除 worktree；不用 `git add -A`、`git stash`、`git reset --hard`；不放寬既有斷言。
- 結果寫在 `## Reply` 之後（`###` 標題），通知 lead，停下等審查。

## 派工前確認

- **lead：** D-384 已定案 `-p` 一般檔案帶核准工具時照 CC 交核准工具，另立 D-444；本單只實作該追蹤項，受保護路徑不改。
- **PM：** REQ-203 末節已裁決（2027-01-01），不再回報。

## Reply

### Lead 定案（2027-01-01）

本單只處理 plan 模式 `-p` 寫**一般檔案**且帶 `--permission-prompt-tool` 時交核准工具；受保護路徑維持 D-384 拒絕。`allow` 規則仍不能略過。測試不要寫死成永久規格，因 D-384 已註明 D-444 會改。
