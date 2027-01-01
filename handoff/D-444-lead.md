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

**更正（lead 2027-01-01 審查）：`-p` 的核准工具不是 `local_approver`。** `local_approver` 只有遠端控制設定（`remote_control/session.rs:86`）。`--permission-prompt-tool` 走 `permissions.prompt_tool` 加 `headless`，由 `loop_/prompt_answer.rs` 的 `ask_prompt_tool` 詢問（約 128-135、228 行）。

1. plan 判定（`tool_permission.rs` 的 `gate_sync`，函式放 `plan_gate.rs`）：`headless` 且 `prompts == User` 且 `prompt_tool.is_some()` 且 `local_approver.is_none()` 且工具是 `write`／`edit` 且非受保護路徑時，不套 plan 拒絕。
2. 之後的結果必須是詢問：allow 規則、`--allowedTools`、PreToolUse `allow` 得到的 `Allow`／`HookAllow` 一律改成詢問（沿用 D-384 修法 3 的做法）。否則略過 plan 拒絕後會直接寫入。`Deny`、`HookAsk` 不動。
3. 詢問沿用既有的 headless 分支，交 `ask_prompt_tool`，不新增路徑。不帶 prompt tool 時維持 `Deny`（`Cannot write to … while in plan mode.`）。
4. 受保護路徑與遠端（`local_approver`）維持 D-384 的拒絕。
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

另測：`--permission-prompts none`（自動拒絕）下 plan `-p` write 維持拒絕；`--allowedTools Write` 與 PreToolUse hook 回 `allow` 兩種都仍詢問核准工具；子代理 `write` 同主會話。

上表的「core_approver」指 `--permission-prompt-tool` 指到的假 MCP 工具（stub MCP 伺服器）。

隔離 HOME、本機 stub、假金鑰。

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

### Lead（2027-01-01 09:20）

仍未派：前置 D-384（PR #1193）與 main 衝突（僅測試清單），已啟動放行腳本併 main 重推。合入後派。

### Lead 定案（2027-01-01）

本單只處理 plan 模式 `-p` 寫**一般檔案**且帶 `--permission-prompt-tool` 時交核准工具；受保護路徑維持 D-384 拒絕。`allow` 規則仍不能略過。測試不要寫死成永久規格，因 D-384 已註明 D-444 會改。

### Lead 審查（2027-01-01）：修法更正後通過，排在 D-384 之後

原修法以 `local_approver` 判斷，`-p` 永遠不成立；已改正文「修法」節。D-384 合入前不派。

**前置解除（2027-01-01）：** D-384（PR #1193）已合入（`d203a6a3f58d`），可派，只缺 swe 名額。開工前重核行號。

**Done：** 已派 /home/ubuntu/Workspace/oh-my-moda/handoff/D-444-swe-20263014.md
