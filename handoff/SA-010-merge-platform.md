# 合併單：SA-010（Session resume Redo）→ swe-1081

- **狀態：無新變更可合併（worktree 與 develop 零差異）**。本交接單如實記錄，不製造空 commit。
- **Task ID:** SA-010
- **From:** swe-1081（pane wD:pDJ，tab wD:tCY） **To:** lead / 推進器（**不要 prompt platform**）
- **日期：** 2026-12-05
- **Worktree:** `/home/ubuntu/Workspace/oh-my-moda-wt/SA-010-swe-1081`（分支 `SA-010-swe-1081`，自 develop `dd83ca8` 開；HEAD = `dd83ca8`）
- **分支指令依據：** 本任務交接單 `/home/ubuntu/Workspace/oh-my-moda/handoff/SA-010-swe-1081.md`

## 結論先行

本交接單的前提（「`--continue`／`--resume` 旗標不存在、歷史不注入模型」）**對當前 develop 不成立**。SA-010 的完整實作已於 2026-12-05 由 swe-1065 完成並合入 develop，且已部署、經 probe 實測注入有效：

- 實作 commit `a1e2793`（`SA-010: session resume — history injection, --continue/--resume, budget truncation`，2026-12-05 16:27）→ 整合 `bbd803d`（`integration: develop @ a1e2793 PASS（SA-010）`）→ 部署 `af1e7ba`（`deploy: ommd @ bbd803d (SA-010)`）；其後 develop 又經 8a95f74（D-018，目前 deployed.json 指向 `8a95f74`，tasks=D-018）與 dd83ca8（BOOT-4 報告），均含 a1e2793。
- `git merge-base --is-ancestor a1e2793 HEAD` → 成立（本 worktree 含完整實作）。
- BOOT-4 probe `docs/bootstrap/probe-c8b6c3d.md`（2026-12-05 21:21，沙盒 `20261205-211427`）S8：`ommd -p "請記住數字 42…"` → `ommd -c -p "剛剛的數字？"` → `Session: 5c5baffa-… (loaded)` → `42`；`ommd -r 5c5baffa-… -p …` → `42`。**上下文注入實測 PASS**。
- `cargo check --workspace`：**exit 0**（35.70s；僅既有 `oh-my-moda-ui` unused dependency 警告，與本任務無關）。真實輸出末行：`Finished `dev` profile [unoptimized + debuginfo] target(s) in 35.70s`。
- `cargo test` 依交接單禁令未執行（平台統一跑）；既有證據沿用 `docs/test-reports/SA-010.md`（343 passed / 0 failed / 10 ignored，rebase 後 2026-12-05）與 `docs/qa/SA-010.md`。

## Step 1–2 盤點結果（本 worktree，develop `dd83ca8`）

| 功能需求 | 狀態 | 位置（相對 `crates/`） |
|---|---|---|
| FR-010-07 注入 system 之後、當前輸入之前；含 tool_use/tool_result | ✅ 已實作 | `oh-my-moda-agent/src/history.rs`（JSONL store＋`HistoryEntry`）、`agent.rs`（注入點）、`loop_.rs` |
| FR-010-08 預算 min(50% ctx, 32000)、`OMD_HISTORY_BUDGET`（0=不限；非法值→預設＋stderr 警告） | ✅ | `history.rs::resolve_history_budget`（`DEFAULT_HISTORY_BUDGET = 32_000`，`DEFAULT_CONTEXT_WINDOW = 128_000`） |
| FR-010-09 整組截斷、tool 配對不拆、保留段首非孤兒 tool_result、標記 `\u{0}ommd:history-truncated\u{0}`（system 通道，NFR-010-06） | ✅ | `history.rs::truncate_to_budget` / `TRUNCATION_MARKER_PREFIX` |
| FR-010-10 `--continue` cwd 限定、last_used 最新、無候選→非互動 exit 1／互動提示後開新會話、`--session-id` 優先＋stderr 提示 | ✅ | `oh-my-moda-cli/src/main.rs:478-485, 1289-1320`；`session.rs::most_recent_for_cwd` |
| FR-010-11 bare `--resume`：互動選單（TTY 限定，最近活動排序、ID 前 8 碼＋時間＋摘要）／非互動 exit 2 | ✅ | `main.rs` `pick_session_interactive`、`1321-1330`；非互動 `exit 2` |
| FR-010-12 `--resume <id>`：存在→載入；不存在→`session not found: <id>` exit 1；非 UUID→（經 PM 裁決 4 走名稱路徑） | ✅ | `main.rs` `1352-1405` |
| FR-010-13 `<name>` 精確比對；唯一載入／零命中 exit 1／多重命中列候選 exit 2 | ✅ | `session.rs::find_by_name`；`main.rs` 多重命中分支 |
| FR-010-14 `--session-id` 載入路徑同樣注入 | ✅ | `attach_history`（`main.rs:49-61`），所有 session 解析後統一呼叫 |
| 可觀測性 `OMD_DEBUG=1` | ✅ | `agent.rs:321` stderr 輸出 `injected N message(s) (~T tokens)…` |

`--bg`／`--background`（FR-010-03～06）依交接單明確排除，未實作。

## 與 develop 的差異

```
$ git log --oneline develop..HEAD
（空）
$ git status --short --branch
## SA-010-swe-1081
```

**無 commit，無改動檔案。** 若照交接單「git add -A && commit」執行，只會產生空 commit；已省略（如要求可補一個 `--allow-empty` commit，但不建議）。

## 合併請求

**無需合併。** develop `dd83ca8` 已含 SA-010 全部實作且已部署（deployed.json → `8a95f74`）並經 BOOT-4 probe S8 實測通過。本分支 `SA-010-swe-1081` 可直接關閉。

## 待 lead 裁決 / 澄清

1. 本次派工疑似重複（交接單描述的是 SA-010 合入前的狀態）。若目的是「驗收用的重跑」，請說明要驗證的缺陷；目前程式碼與 REQ-010 對應表如上，無待修項。
2. Backlog 中 SA-010 仍標 `Redo` 且無 `docs/acceptance/SA-010.md`——SA-010 的 PM 驗收尚未落檔。本單不取代驗收；若需 PM 驗收，請以已部署的 `8a95f74` 執行。
3. 交接單 Step 6 要求的「改動檔案與原因」：無。

## 已知限制（沿用既有報告）

- 互動路徑（`--continue` 無候選提示、`--resume` 選單、`--resume` pty）未自動化測試（無 pty 框架）；AC-010-01/06/11 互動分支為實作未自動驗證（見 `docs/qa/SA-010.md`）。
- AC-010-02「非 UUID → exit 2」依 PM 裁決 4 改走名稱路徑（零命中 exit 1），與 REQ 原文不一致，為已裁決偏差。
- `OMD_HISTORY_BUDGET` 預算為字元/4 估算，非精確 tokenizer。

## 驗證指令與真實輸出

```
$ cargo check --workspace
    Finished `dev` profile [unoptimized + debuginfo] target(s) in 35.70s   # exit 0（僅 oh-my-moda-ui unused-dep 警告）
$ git log --oneline develop..HEAD   # 空
$ git merge-base --is-ancestor a1e2793 HEAD && echo IN   # IN
```

（`cargo test` 依交接單未執行。）
