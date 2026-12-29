**Task ID:** D-311
**PR:** #966 https://github.com/wusung/oh-my-moda/pull/966
**分支：** D-311-swe-20262605
**Worktree:** /home/ubuntu/Workspace/oh-my-moda-wt/D-311-swe-20262605
**Head：** 85a4224971fc2a122cc6f52c6350c9bc3ff35f76
**標題：** /resume 支援會話 id
**開立：** task_pr.py 2026-12-29 14:21:06（取代合併單：不進 platform 批次；推進器開 review tab 審查，pr-merge.sh 以 gh pr merge 合併）

<!-- task_pr.py：以下為 PR 說明 -->
**Task ID:** D-311
**分支:** D-311-swe-20262605
**Worktree:** /home/ubuntu/Workspace/oh-my-moda-wt/D-311-swe-20262605
**派工單:** /home/ubuntu/Workspace/oh-my-moda/handoff/D-311-swe-20262605.md

## 內容
互動模式 `/resume <參數>`：參數非空時先以 `Uuid::parse_str` 以會話 id 解析；該會話存在（`SessionStore::read_existing` 唯讀）則 `load(id)` 切換過去；不存在則以名稱精確比對（既有行為保留）。`read_existing` 錯誤時印出錯誤並維持原會話，不改用名稱比對。重名時訊息列出每個會話 id（每行兩個空格），並說明可用 `/resume <會話 id>` 或選單選取。指定目前會話自己的 id：沿用 `load` 既有行為（不重新切換，印 `(loaded)`）。

## 行為變更
此前 `/resume <id>` 僅以名稱比對，輸入合法但不存在的會話 id 會回「找不到會話」；現在可直接以 id 切換。名稱比對作為後備（會話名稱本身可能長得像 UUID）。

## 改了哪些檔與原因
- `oh-my-moda/crates/oh-my-moda-cli/src/interactive/session_switch.rs`：重寫 `Switch::resume`，先以 id 解析再以名稱比對；更新註解（D-311）。
- `oh-my-moda/crates/oh-my-moda-cli/tests/it/d311_resume_id.rs`（新）：整合測試 6 項（以 id 切換、大寫 id、不存在 UUID、名稱為 UUID 字串、重名列出 id、runs 僅加 1）。
- `oh-my-moda/crates/oh-my-moda-cli/tests/it/main.rs`：依字母序註冊 `mod d311_resume_id;`（d297_resume_name 之後、d313_subagent_mode 之前）。
- `docs/usage.md`：記錄 v0.12.0 起 `/resume` 支援會話 id。
- `docs/notes/swe/D-311.md`（新）：swe 筆記。

## `git log --oneline main..HEAD`
85a422497 D-311: 修正 /resume 名稱為 UUID 字串的測試（避免重名）
77cf876bc D-311: 修正 /resume 名稱為 UUID 字串的測試
3d79d3dd2 D-311: 修正 /resume 先以會話 id 解析，再以名稱比對
cd3690eb1 D-311: 測試 /resume 支援會話 id 先以 id 解析再以名稱比對

## 驗收條件
- `/resume <OLD_ID>` 切換成功：狀態列 session_id 變成 OLD_ID；下一則請求含舊會話訊息、不含目前會話訊息；新訊息寫進 `<OLD_ID>.messages.jsonl`。
- 同一 id 大寫輸入結果相同。
- 格式正確但不存在的 UUID → `找不到會話: <該 UUID>`，仍在原會話，未建立該 id 的會話檔。
- 會話名稱為不存在的 UUID 字串時，`/resume <該字串>` 以名稱切換成功。
- 兩個會話同名 → 訊息列出兩個 id，不切換；接著以 id 可切換過去。
- 以 id 切換一次，runs 只加 1。

## 測試 run 編號（GitHub quick-test，QUICK PASS）
- d311_：https://github.com/wusung/oh-my-moda/actions/runs/52461641411（6 passed）
- d297_：https://github.com/wusung/oh-my-moda/actions/runs/52462044281（4 passed）
- d124_：https://github.com/wusung/oh-my-moda/actions/runs/52462370558（16 passed）
- resume：https://github.com/wusung/oh-my-moda/actions/runs/52462691097（70 passed）

本機 check：QUICK PASS local 85a422497；module_lint：MODULE-LINT OK 1263。
lead 審查已通過（3d79d3dd2）。

🤖 Generated with [Claude Code](https://claude.com/claude-code)

**已合入：** PR #966 51e06ae29804774cd0bf1943daafad260cb57a4a（pr_merge.py）
