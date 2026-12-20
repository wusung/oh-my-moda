**Task ID:** SA-111
**PR:** #535 https://github.com/wusung/oh-my-moda/pull/535
**分支：** SA-111-swe-20262057
**Worktree:** /home/ubuntu/Workspace/oh-my-moda-wt/SA-111-swe-20262057
**Head：** cf2d57541fc63256177aa3a0d125f9d8a6bd938e
**標題：** Redo 自動 recap 接上終端焦點偵測與 sessionRecap 開關
**開立：** task_pr.py 2026-12-20 23:52:21（取代合併單：不進 platform 批次；推進器開 review tab 審查，pr-merge.sh 以 gh pr merge 合併）

<!-- task_pr.py：以下為 PR 說明 -->
**Task ID:** SA-111（Redo：PM 更正判定 ACCEPTANCE FAIL，實作缺陷）
**分支:** SA-111-swe-20262057
**Worktree:** /home/ubuntu/Workspace/oh-my-moda-wt/SA-111-swe-20262057
**交接單:** /home/ubuntu/Workspace/oh-my-moda/handoff/SA-111-swe-20262057.md
**REQ:** docs/requirements/sa/REQ-092-session-recap.md

```
cf2d57541 SA-111: Redo 自動 recap 接上終端焦點偵測與 sessionRecap 開關
```

## 逐條對應退回原因（docs/acceptance/SA-111.md，PM 2026-12-20 08:55）

| 退回原文 | 修正 |
|---|---|
| 「`sessionRecap` 只出現在註解，沒有任何程式讀取這個設定（AC-04 開關）」 | 新增 `oh-my-moda-config/src/session_recap.rs`：讀頂層布林 `sessionRecap`（候選同 `autoCompactWindow`：OMMD_SETTINGS_FILE → .claude/settings.local.json → .claude/settings.json → ommd.json → ~/.ommd → ~/.claude；預設 on）。互動模式 `/config sessionRecap [on\|off]` 顯示／切換並寫回（已設此鍵的檔優先，否則 ~/.ommd/settings.json）。每次判定時即時讀取，切換立即生效；手動 `/recap` 不受開關影響（FR-092-04）。 |
| 「`should_show_auto_recap` 標了 `#[allow(dead_code)]`，沒有呼叫者」 | 移除 `allow(dead_code)`；`interactive/auto_recap.rs` 的 `AutoRecap::armed`／`on_focus_return` 以它判定（開關、≥3 回合、閒置 ≥3 分、未連續顯示）。舊的「迴圈頂端檢查閒置」刪除（剛完成回合時閒置恆 <3 分，實際永不觸發）。 |
| 「`FocusGained` 零命中，沒有偵測終端機失焦（AC-01、02 的觸發條件）」 | 提示列等待輸入且已具資格（開關 on、≥3 回合、上次回合後未顯示）時：送 `ESC[?1004h` 開啟焦點回報，暫關 ICANON／ECHO 即時讀 `ESC[O`／`ESC[I`；失焦後重新聚焦且閒置 ≥3 分 → 清掉提示列、印 `※ recap: <摘要>`、重印提示列。顯示後要再完成一個回合才可能再顯示（never twice in a row）。離開監看一律送 `ESC[?1004l` 並以 dup 的 tty fd 還原 termios（第二次 Ctrl+C 換掉 fd 0 時仍正確還原）。 |

### 監看期間的輸入（PTY 實測發現並修正）
監看時核心行規不處理輸入，第一版「一打字就交回」導致已讀走的字 Backspace 刪不掉（實測「中a＋Backspace」送出「中a/recap」）。改為監看期間由 `auto_recap/line_edit.rs` 代行行編輯：可列印字元回顯、Backspace（寬字元刪 2 欄）／Ctrl+U／Ctrl+W、Enter 送出整行、空行 Ctrl+D＝EOF、方向鍵略過；bracketed paste 開頭則原樣交回既有貼上流程（`drain_available_stdin` 先併入 stdin_gate pending）。已打一半時重新聚焦不插入 recap。

### 其他
- recap 摘要「最近使用者輸入」原本取的是第一則，改為最後一則（同功能內的錯誤）。
- 輸入行移除殘留焦點序列（終端／多工器在 1004l 後仍送事件時，避免污染指令）。
- `/help` 加 `/config sessionRecap [on|off]` 一行。
- module_lint：`interactive_loop` 237 → 235（基準下修）；新增檔皆在上限內。

## 驗證
- `cargo check --workspace --tests`：通過。
- `cargo test --workspace --no-fail-fast`：133 個 test result ok；失敗只有 `oh-my-moda-cli --test d060_max_tokens`（3）與 `oh-my-moda-model --test d060_max_tokens`（2），錯誤為本機環境「no model configured … 127.0.0.1 missing "data" array」，本 PR 未改 model crate、未改 d060。另一輪曾見 `plugin::install::tests::run_install_commands_aggregates_any_failure` 偶發失敗，單跑 3/3 通過，與本 PR 無關。CI 為最終判定。
- 新增單元測試：auto_recap（門檻、不連續顯示、開關、焦點序列解析）、line_edit（寬字元刪除、UTF-8 跨塊、Ctrl+U/W、Ctrl+D、方向鍵、貼上交回）、config session_recap（讀層優先、寫回保留其他鍵）、recap（`/config` 指令解析、最近輸入）。
- PTY 實測（target/debug/ommd＋本機 mock /v1/messages，模擬終端只在 1004h 開啟時送焦點事件）：
  - 3 回合後提示列送出 `ESC[?1004h` ✅；<3 分鐘回焦點不顯示 ✅
  - 閒置 185 秒、失焦→聚焦：`※ recap: 本會話共 6 個回合（使用者 3 / 助手 3）。 最近使用者輸入：「請只回答數字：3+3」…` ✅（AC-092-01）
  - 再回焦點不重複 ✅（AC-092-01）
  - `/config sessionRecap off` → 寫入 settings、再一回合＋閒置 185 秒回焦點不顯示 ✅；`/config sessionRecap on` → 回焦點恢復顯示 ✅（AC-092-04）
  - 監看中打「中a」＋2×Backspace＋`/recap` Enter → 正確執行 `/recap` ✅
  - 手動 `/recap` ✅（AC-092-03）

## 驗收條件（qa 以 herdr pane 黑箱重驗）
- AC-092-01：≥3 回合、閒置 ≥3 分、切走終端機再切回 → 出現一行 `※ recap: …`（≤400 字）；再切走切回不重複。
- AC-092-02：<3 回合時切走切回不顯示。
- AC-092-03：`/recap` 立即輸出摘要，≤400 字。
- AC-092-04：`/config sessionRecap off` 後閒置切回不顯示；`/config sessionRecap on` 後恢復。
- AC-092-05：`-p` 不出現 recap（未改非互動路徑）。
- 注意：需終端支援焦點回報（DECSET 1004）；tmux 需 `set -g focus-events on`。herdr 是否轉送焦點事件未驗，若不轉送屬環境限制，可用支援 1004 的終端或向 pane 直接寫入 `ESC[O`／`ESC[I` 模擬。

## 未做（範圍外）
- FR-092-05（Slack／Teams／雲端排程來源只回 notice）：ommd 無這些來源，依 backlog「REQ-090 雲端排程為條件相依，ommd 無雲端排程時可略過」，本輪不實作。
- recap 內容仍為本機統計摘要（不呼叫模型），與上一輪相同；退回原因未涉及。

🤖 Generated with [Claude Code](https://claude.com/claude-code)
