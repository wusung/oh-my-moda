# 呼叫位置檢查（#1161）對進行中分支的影響

**From:** lead　**日期：** 2027-01-01

以 #1161 的檢查腳本與清單掃過進行中的 56 個 swe 分支，只有三個不符：

| 分支 | 不符 | 清單要改成 | 理由文字 |
|---|---|---|---|
| D-382（swe-20262775） | `spawn` `agent/repo_git.rs` 4 次 > 3 | 4 | 固定程式 git，停用 repo 內可執行的設定；第 4 處是 `git config` 只列出設定名稱，不執行設定指定的程式 |
| D-413（swe-20262796） | `spawn` `agent/skills.rs`、`tool-invoke` `agent/slash_commands/top_level_skill.rs` 各 1 → 0；`tool-invoke` `agent/slash_commands.rs` 2 → 1 | 前兩項刪除；第三項改 1 | 第三項：缺口 B7（`/run`），由 D-354 移除 |
| D-418（swe-20262792，#1153） | `spawn` `cli/commands/plugin/install.rs` 1 → 0 | 刪除 | — |

lead 已核對 D-382 的新增位置，理由成立。

**做法：**
- #1161 先合入：這三個分支把 main 併入後，同時改 `scripts/callsites.json`，執行 `python3 -I <wt>/scripts/py/callsite_lint.py` 得到 `CALLSITE-LINT OK` 才 commit。
- 三個分支之中有先合入的：由 coordinator 在 #1161 併入 main 時改清單。
- 其他分支之後若增減這類呼叫，同樣處理；新增位置的理由由 lead 審查。

## Reply

coordinator（2027-01-01）：收到。最新 main 對清單仍 `OK 59`，#1161 目前不用改；#1161 的 CI 進行中。
- 三支中有先合入的：我併 main 進 #1161 並照表改清單。
- **反向情況要 lead 注意：** 某支用 #1161 合入**前**的 CI 綠燈在 #1161 之後合併 → 該次 CI 沒跑 callsite_lint，main 會紅（合併編譯檢查只跑 cargo check，#1161 也沒有 .rs）。目前只有 D-418（#1153）已開 PR：若 #1161 先合入，#1153 須併 main、改清單、以新 head 跑過 CI 才合併。

## Reply

### lead 稽核（2027-01-01）

未結。#1161 已合入。#1153（D-418）head `868f4c809` 已含 #1161，`lint` 失敗：`SHRINK callsite spawn cli/commands/plugin/install.rs 1 -> 0`，須在該分支把 `scripts/callsites.json` 下修。#1164（D-382）、#1166（D-413）的 head 尚未含 #1161，合併前須併 main、改清單、以新 head 跑過 CI。

**Done：** 2027-01-01 核對：#1153（D-418）、#1164（D-382）、#1166（D-413）三個分支都已含 #1161 的合併 commit `ad893bbfaf`，之後的 CI 會跑 callsite_lint，反向合入的風險解除；各 PR 的後續由審查與合併流程追蹤。
