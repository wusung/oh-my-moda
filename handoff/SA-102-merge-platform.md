**Task ID:** SA-102
**PR:** #524 https://github.com/wusung/oh-my-moda/pull/524
**分支：** SA-102-swe-20262043
**Worktree:** /home/ubuntu/Workspace/oh-my-moda-wt/SA-102-swe-20262043
**Head：** 4161cb442041b43c16f4688c2f30ca2dc4f5c6f9
**標題：** Redo 修 ommd install runtime panic 並改用 Claude Code 官方發行端
**開立：** task_pr.py 2026-12-20 19:25:08（取代合併單：不進 platform 批次；推進器開 review tab 審查，pr-merge.sh 以 gh pr merge 合併）

<!-- task_pr.py：以下為 PR 說明 -->
**Task ID:** SA-102（Redo：驗收失敗退回）
**分支:** SA-102-swe-20262043
**Worktree:** /home/ubuntu/Workspace/oh-my-moda-wt/SA-102-swe-20262043
**交接單:** /home/ubuntu/Workspace/oh-my-moda/handoff/SA-102-swe-20262043.md

```
4161cb442 SA-102: Redo 修 ommd install 巢狀 tokio runtime panic，改用 Claude Code 官方發行端
```

## 退回原因 → 修正

| 退回項目（docs/acceptance/SA-102.md） | 修正 |
|---|---|
| #1～#3 AC-102-01/02/03：`ommd install` panic exit 101「Cannot start a runtime from within a runtime」 | `install::run` 改 `async fn`，`fetch_release`／`apply_install` 直接 `.await`；`commands/dispatch.rs` 改 `.await`。不建新 runtime、不用 block_in_place（依 lead 指引）。 |
| 同上（未查詢／下載／安裝） | 原預設發行端 `api.oh-my-moda.dev` DNS 不存在，只修 panic 仍會失敗。依「對標 Claude Code」改用官方發行端 `https://downloads.claude.ai/claude-code-releases`（與 claude.ai/install.sh 相同）：`/stable`、`/latest` 取版本字串 → `/<v>/manifest.json` 取本平台 SHA-256 → 下載 `/<v>/<platform>/claude`。`OMMD_INSTALL_ENDPOINT` 仍可覆寫。 |
| 安裝位置 | 對標 Claude Code 原生版面：`~/.local/share/claude/versions/<v>`（0755），`~/.local/bin/claude` symlink 以暫存 symlink＋rename 原子切換；下載／校驗失敗只清暫存檔，不動現行安裝（NFR-102-02）。舊版本保留在 versions/。 |
| 進度（NFR-102-01） | stderr 顯示查詢、下載百分比（每 10%）與完成位元組數。 |

## 驗證

- `cargo test -p oh-my-moda-cli --test sa102_install`：6 passed（新增，實跑 `ommd install` 對本機 mock 發行端＋暫存 HOME：latest／stable／1.2.3、更新切換 symlink、版本不存在 exit 1 且 launcher 不變、無效 target exit 2；斷言 exit≠101、stderr 無 "Cannot start a runtime"）。
- 單元測試 `commands::install::tests`：通過。
- 實際發行端實測（暫存 HOME）：`ommd install stable` → 下載 319918768 bytes，`claude --version` = `2.1.352 (Claude Code)`，exit 0。
- `cargo check --workspace --tests`：Finished。
- `cargo test --workspace --no-fail-fast`：1739 passed、5 failed；失敗全在 `d060_max_tokens`（cli 3、model 2，`no model configured`），與 install 無關，本分支未動到該路徑。
- module_lint：`MODULE-LINT OK 454`。

## 驗收條件

- AC-102-01 `install latest`、AC-102-02 `install stable`：對真實發行端可成功安裝。
- AC-102-03 `install 1.2.3`：程式路徑已由測試覆蓋（mock 發行端成功安裝 1.2.3）。**注意：** Claude Code 官方發行端沒有 1.2.3 這個版本（`/1.2.3/manifest.json` 404），實機會明確回「Claude Code 版本 1.2.3 不存在於發行端」並 exit 1（NFR-102-02）。QA 實機驗收請改用存在的版本號，例如 `ommd install 2.1.352`，或以 `OMMD_INSTALL_ENDPOINT` 指向 mock。
- **QA 注意：** 實機安裝會切換 `~/.local/bin/claude`（與 `claude install` 相同）；驗收時請設暫存 `HOME`。
- AC-102-04（回應進行中佇列）：未實作，沿用驗收檔判定 ⏭（需互動會話，非本輪實作缺陷）。

🤖 Generated with [Claude Code](https://claude.com/claude-code)

**已合入：** PR #524 00d7bed7486ea6456c56afd5591f2dbf5c034ec0（pr_merge.py）
