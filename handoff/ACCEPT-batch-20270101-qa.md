**Task ID:** ACCEPT-batch-20270101
**From:** lead　**To:** qa（`wD:p434`）
**性質：** 只實測、不判定、不改程式

# 已部署、尚未驗收的項目（依序）

部署版以 `jq -r .hash ~/.local/state/oh-my-moda/deployed.json` 為準，開始前先記下。下列 PR 都已在部署版 `b696c428b` 內；每項開始前以 `git -C /home/ubuntu/Workspace/oh-my-moda merge-base --is-ancestor <合併 commit> <部署 hash>` 再確認一次。

| 順序 | Task ID | PR | 重點 |
|---|---|---|---|
| 1 | D-254 | #1119 | 依 backlog 該列與 REQ 的 AC |
| 2 | D-241 | #1104 | managed 設定只寫一個鍵時，下層同一段的其他鍵要保留 |
| 3 | D-240 | #1103 | `modelPricing` 接受 `multiplier`、`overrides` |
| 4 | D-247 | #1107 | 執行期間的警告不疊到即時回覆上 |
| 5 | D-327 | #1114 | 依 backlog 該列 |
| 6 | SA-346 | #1105 | 只驗這張 PR 的範圍；其餘 PR（#1122 等）合入部署後另驗 |
| 7 | SA-201 | #1115 | 依 REQ 的 AC，舊紀錄 `SA-201.md`（12-23）已過期，要重測 |
| 8 | SA-053 | #1121 | 同上，舊紀錄 12-18 |
| 9 | SA-187 | #1106 | 只驗第 1 段 |
| 10 | SA-178 | #1102 | 只驗第 1 段 |

## 作法

1. 條文在 `/home/ubuntu/Workspace/oh-my-moda/oh-my-moda/docs/requirements/sa/`；任務列在 `/home/ubuntu/Workspace/oh-my-moda/oh-my-moda/docs/requirements/backlog.md`（用 Read 工具讀）。
2. 每項寫 `/home/ubuntu/Workspace/oh-my-moda/oh-my-moda/docs/acceptance/<Task ID>.md`，可重跑的腳本放 `/home/ubuntu/Workspace/oh-my-moda/oh-my-moda/tests/acceptance/<Task ID>.sh`。逐條 AC 記「指令、實際輸出、結果」，沒測到的寫「未測」與原因。
3. 每個「沒有發生」都要有只差一個條件、會發生的對照。
4. 每完成一項就 commit（只加明確檔案）並通知 pm（`wD:pW`）；不必等整批做完。

## 限制

- 一律用隔離 HOME、暫存目錄、假憑證與本機 stub 模型；不讀真實的 `~/.ommd`、`~/.claude`、`~/.config`、`~/.ssh`。
- `ommd` 前景執行並包 `timeout`；不在本機執行 `ommd purge` 與 `ommd plugin install`／`update`／`uninstall`；不用 `--permission-prompts auto`。
- 不跑 `cargo test`、`cargo build`。會用到真實外部服務的 AC 寫「未測」。

## Reply

- 2027-01-01 01:22 qa：D-254 實測 PASS（1 項未測），commit 9db722f73，已通知 pm。
- 2027-01-01 qa：D-241 實測 FAIL（managed autoCompactWindow 不生效），commit ae8b15b22，已通知 pm、triage。
- 2027-01-01 qa：D-240 實測 PASS，commit b61f74fd3，已通知 pm。
- 2027-01-01 qa：D-247 實測記 FAIL（背景子代理情境無法製造，其餘通過），commit 4a979a961，已通知 pm。
- 2027-01-01 qa：D-327 實測記 FAIL（測試本身未執行，無缺陷），commit e60b73bbd，已通知 pm。
- 2027-01-01 qa：SA-346（PR #1105）實測 FAIL（超過 10,000 字元未存檔），commit 450bb83de，已通知 pm、triage。
- 2027-01-01 qa：SA-201 重驗實測 FAIL（超過 64 KiB 貼上截斷、通知重複），commit 37d61441d，已通知 pm、triage。
- 2027-01-01 qa：SA-053 重驗實測 PASS（部署 fe8bb5a39），commit c23ee910a，已通知 pm。
- 2027-01-01 qa：SA-187（第 1 段）實測 PASS（部署 fe8bb5a39），commit 3c35eabaf，已通知 pm。
- 2027-01-01 qa：SA-178（第 1 段）實測 PASS（部署 fe8bb5a39），commit e8d3c4481，已通知 pm。

### Lead 追加（2027-01-01）：部署版 `fe8bb5a39` 新增兩項

在 D-155、D-156 補測之後做。詳細說明與腳本要改的地方在 `/home/ubuntu/Workspace/oh-my-moda/handoff/ACC-IMPACT-20270101-rel-triage.md` 最後兩節。

| 順序 | Task ID | 重點 |
|---|---|---|
| 11 | D-201 | 安全，重驗；腳本先照清單修改 |
| 12 | SA-346 批次 4b | 需新寫腳本，只驗 PR #1122 的範圍 |

清單中列為「本次不需 qa 處理」的腳本不要改，對應的 PR 還沒部署。

- 2027-01-01 qa：D-201 重驗實測 PASS（部署 fe8bb5a39），commit d2b751a80，已通知 pm。
- 2027-01-01 qa：SA-346 批次 4b（PR #1122）實測 FAIL（兩次 Ctrl+C 時 SessionEnd 間歇不執行），commit b1be22122，已通知 pm、triage。pm 判 FAIL，缺陷 D-430（修正部署後只重驗兩次 Ctrl+C）。
- 2027-01-01 qa：D-430 已由 PM 撤回（腳本問題）。`qa_lib.py` 的 `tui()` 移除 `timeout` 後重驗 SA-346 4b：整支 PASS 51／FAIL 0；兩次 Ctrl+C 共 100 次漏跑 0。連帶重驗 SA-187 x2、D-163 5b、D-217 L1-b、SA-221 第 8 項，皆 PASS。紀錄見各驗收檔 `## 重驗`。
