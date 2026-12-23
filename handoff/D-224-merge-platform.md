**Task ID:** D-224
**PR:** #735 https://github.com/wusung/oh-my-moda/pull/735
**分支：** D-224-swe-20262346
**Worktree:** /home/ubuntu/Workspace/oh-my-moda-wt/D-224-swe-20262346
**Head：** 664975bf239ea3d88832b06b4afa2107a9033214
**標題：** D-224: markdown 呈現細節與 Claude Code 對齊
**開立：** task_pr.py 2026-12-23 22:33:37（取代合併單：不進 platform 批次；推進器開 review tab 審查，pr-merge.sh 以 gh pr merge 合併）

<!-- task_pr.py：以下為 PR 說明 -->
**Task ID:** D-224
**分支：** D-224-swe-20262346
**Worktree:** /home/ubuntu/Workspace/oh-my-moda-wt/D-224-swe-20262346
**交接單：** /home/ubuntu/Workspace/oh-my-moda/handoff/D-224-swe-20262346.md

互動模式的 markdown 呈現細節改為與 Claude Code 2.1.357 相同（REQ-315 FR-315-06、AC-315-16），並修正三個邊界情況。

**改動**
- 編號清單：下一層對齊上一層的內容，第二層 `a.`、第三層 `i.`、更深用數字（`markdown/number.rs`）。
- 程式碼長列由 ommd 折行，續列與區塊同樣縮排；`/copy` 仍是原文。
- 清單後緊接引用不空列；表格每欄至少 3 格；`www.` 補 `http://`；`&nbsp;` 顯示為空白；256 色強調色為 174。
- 寬度與折行改以組合字元為單位，修正 U+FE0F 多算一格；新增直接相依 `unicode-segmentation`。
- 保留行首的全形空白；清單符號後的 Tab 依所在欄位計算。

**驗收**
- L1：同一份內容與 Claude Code 並排，100 欄與 40 欄的文字與縮排都相同；`/copy` 與原文逐位元組相同。
- L2：三個邊界情況都先以測試重現，再修正。
- L3：D-213 的測試全部通過；更新的期待值與理由在交接單 Reply。
- L4：列舉測試 10.9 秒、隨機測試 12.6 秒（debug 建置）。

**測試**
- `cargo check --workspace --tests` 通過；`oh-my-moda-cli` 全部測試目標通過。
- 其他 crate 有一項秒數測試在高負載時失敗（已登錄為 D-231，1.075 秒，上限 1 秒），重跑整個 agent lib 通過（614 passed）。

與 Claude Code 仍不同的地方列在 `docs/notes/swe/D-224.md`，由 PM 決定是否處理。

**Commits**
664975bf2 D-224: 降低清單項目的處理成本；新增筆記
74abbf544 Merge branch 'main' into D-224-swe-20262346
4f211da2c D-224: markdown 的編號、程式碼折行、引用、表格欄寬、www. 與 &nbsp; 對齊 Claude Code

🤖 Generated with [Claude Code](https://claude.com/claude-code)

**已合入：** PR #735 724d8740d9f18eed14540edcb733a97d34352597（pr_merge.py）
