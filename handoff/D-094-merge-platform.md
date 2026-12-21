**Task ID:** D-094
**PR:** #558 https://github.com/wusung/oh-my-moda/pull/558
**分支：** D-094-swe-20262116
**Worktree:** /home/ubuntu/Workspace/oh-my-moda-wt/D-094-swe-20262116
**Head：** 7e03489a72bf39a575937e9cf294650a607a63e7
**標題：** D-094: deniedMcpServers 支援 serverCommand 陣列與 serverUrl 萬用字元
**開立：** task_pr.py 2026-12-21 08:52:05（取代合併單：不進 platform 批次；推進器開 review tab 審查，pr-merge.sh 以 gh pr merge 合併）

<!-- task_pr.py：以下為 PR 說明 -->
**Task ID:** D-094
**分支:** D-094-swe-20262116
**Worktree:** /home/ubuntu/Workspace/oh-my-moda-wt/D-094-swe-20262116
**派工單:** handoff/D-094-swe-20262116.md

## 本次修正與原因

PR #558（head 7684ea98e）被 review agent 判 FAIL（實作缺陷），合入 main 前擋下，依 handoff/D-094-verify-fail.md 修正：

1. serverUrl `*` 萬用字元不符合 AC-115-07／FR-115-10：
   - `url_matches` scheme 僅做 `eq_ignore_ascii_case` 精確比對，`*://staging.example.com:*/*` 永遠不會命中任何實際 scheme → 改為 scheme `*` 比對任意 scheme。
   - port 段的 `*` 被 `split_url` 併入 host（非純數字），`host:*` 的 host glob 與實際主機名不匹配，「host 含 `*` 時比對所有 port」失效 → `split_url` 將 `*` 視為獨立 port 欄；port `*` 比對所有 port；host 含 `*` 時 port 不比較。
   - AC-115-07 第三例（`*://staging.example.com:*/*` 下的兩台 staging server 皆應隱藏）現在通過。
2. `${VAR}`／`${VAR:-default}` 僅展開政策項目（pattern），server 的實際 url/command（候選值）不展開，違反 AC-115-09 → `url_matches` 與命令型比對兩端皆展開；URL 也不再在展開前正規化（避免變數名大小寫被改掉）。
   - policy `["${HOME}/bin/server"]` 現在會隱藏 `.mcp.json` 中寫 `["${HOME}/bin/server"]` 的 stdio server（AC-115-09 第一例）。

只修本任務的問題；未動 .github/、scripts/，未整檔格式化。

## `git log --oneline main..HEAD`

7e03489a7 D-094: 修正 serverUrl * 萬用字元 scheme/port 比對，serverUrl 與 serverCommand 兩端皆展開環境變數
7684ea98e D-094: deniedMcpServers 支援 serverCommand 陣列與 serverUrl 萬用字元

## 改了哪些檔與原因

- oh-my-moda/crates/oh-my-moda-config/src/denied_mcp.rs：deniedMcpServers 比對邏輯修正（見上）。
- oh-my-moda/crates/oh-my-moda-config/src/denied_mcp/tests.rs：補 AC-115-07 第三例與 AC-115-09 兩端展開測試（共 5 筆新測試；denied_mcp 共 19 測試皆通過）。
- docs/notes/swe/D-094.md：本輪結果／根因／教訓筆記（使用者 2026-12-13 要求），與修正同一個 commit。

## 驗收條件（AC-115-06～09）

- serverCommand 以完整命令陣列精確比對 stdio server（FR-115-08／AC-115-06；非字串元素／空陣列於載入時報錯）
- serverUrl 支援 `*` 萬用字元（host 不分大小寫、path 分大小寫，port 視 host 是否含 `*`）— FR-115-10／AC-115-07
- ${VAR}/${VAR:-default} 展開，serverName 不展開（AC-115-09）
- `cargo check --workspace --tests` 與 `cargo test --workspace --no-fail-fast` 在 worktree 本機通過（非 D-094 相關既有紅燈除外：auth/login 區塊既存失敗；d018 輸入回音測試為 flaky，單獨重跑通過）

**已合入：** PR #558 7a400044417fddbb6ad57fd47882831fc405a963（pr_merge.py）

**已合入：** PR #558 7a400044417fddbb6ad57fd47882831fc405a963（pr_merge.py）
