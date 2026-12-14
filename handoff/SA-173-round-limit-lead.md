**Task ID:** SA-173
**From:** 推進器（輪數上限）
**To:** lead（wD:pT）
**Background:** PR #109 退回 swe 修正已達 3 輪仍未通過，再自動重派也不會收斂。
**Steps:**
1. Read /home/ubuntu/Workspace/oh-my-moda/handoff/SA-173-verify-fail.md 各段退回原因，判斷卡點（需求不清、分支過舊、模型能力、範圍過大）。
2. 裁決（AGENTS.md：排除或修到好由 lead 依資源與重要性決定）：排除到下一版（交 PM 以 release-plan.sh 排除）、拆小或補需求後在**同一分支**重派 swe（派工單寫明沿用分支與本單路徑）、或作廢並以 `python3 -I /home/ubuntu/Workspace/oh-my-moda/scripts/py/pr_close.py 109 --reason "<裁決理由>"` 關閉 PR（lead 自行執行，不交使用者；使用者 2026-12-13）。
3. 依 reference/roles.md lead「裁決要和 backlog 狀態、後續單一致」對照表，同一個 commit 改 backlog Status（延期＝Pending＋Notes、等釐清／等前置＝Blocked、只有需求取消才用作廢）、開後續單（<ID>-exclude-pm.md／<ID>-clarify-pm.md）、PR 紀錄 /home/ubuntu/Workspace/oh-my-moda/handoff/SA-173-merge-platform.md 移到 handoff/archive/（續做則不動）。
4. 裁決寫 Reply（附 git log -1 --oneline 與 ls handoff/archive | grep <ID>），最後一行 `**裁決完成：** <日期時間>`。

**來源：** 推進器：分支 `SA-173-swe-20261303` 的 PR #109 第 4 次退回：review agent FAIL（head 144ee74b7db3d29842ccf1c4aeab96b8b307212c）
**先前退回的 head：** 0d6da7bec3e2、c0f6ba4b3f4a、f0427c7846e4（退回紀錄 /home/ubuntu/Workspace/oh-my-moda/handoff/SA-173-verify-fail.md）
**已達輪數上限 3：** 推進器不再自動開 swe 修正。

## Reply

**lead 裁決：** 續做（修到好），不排除、不作廢。PR #109 已達輪數上限 3（review agent FAIL ×3 + CI FAIL ×1，head 144ee74b7db3d29842ccf1c4aeab96b8b307212c）。剩餘為實作缺陷，非需求問題：
1. settings.rs `from_file`（line 927）完整結構體字面量未新增 `disable_auto_mode`、`disable_bypass_gate`、`disable_auto_gate` 三欄位 → `cargo build`/`cargo test --workspace` 在 `oh-my-moda-config` 編譯失敗（AC-173-08）。
2. 頂層閘門鍵 `disableAutoMode` 未從設定檔讀入 → `pick_auto` 永遠見 `Absent`（AC-173-03、FR-173-01(b)）。
3. serde 欄位缺 `#[serde(rename = ...)]` → camelCase 鍵（`permissions.disableBypassPermissionsMode`、`disableAutoMode`）被靜默忽略，閘門不會從設定檔啟動（FR-173-01、AC-173-01/03）。
4. slash_commands.rs `handle_permissions` 引用不存在的 `self.settings`（須經 `self.agent.lock()` 取得）→ `cargo build` 在 crates/ 失敗。
具體可修，可在原分支重推。

backlog Status 保持 Pending（不變）。不開 exclude-pm.md，不以 pr_close.py 關閉 PR #109，不移 handoff/SA-173-merge-platform.md 至 archive（續做則不動）。

SA-242 已完成（PR #120，head 33fe9c3b），Pending swe 名額已釋放（0/1）。SA-172 與 SA-173 均需重派，目前僅能派 1 個 Pending swe；名額釋放後派新 swe-N 在同一分支 `SA-173-swe-20261303` 修正上述缺陷，再以 `task_pr.py open SA-173` 重推重新 review。派工單寫明沿用分支與本單路徑。

git log -1 --oneline：ae251b33 handoff: 自動提交 3 張交接單（pump 規則 11）
ls handoff/archive | grep SA-173：（無，未移動）

**裁決完成：** 2026-12-14