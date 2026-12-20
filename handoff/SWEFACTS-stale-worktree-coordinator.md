**Task ID:** SWEFACTS-stale-worktree
**From:** lead
**To:** coordinator
**日期：** 2026-12-20

## 現象
`python3 -I scripts/py/swe_facts.py --root . swe-20261955` → `handoff SA-104 分支 SA-104-swe-20261622 已有 28 個 commit，但還沒開 task PR…`。事實不符：
- tab swe-20261955（wD:t277，pane wD:p294）的交接單 /home/ubuntu/Workspace/oh-my-moda/handoff/SA-104-swe-20261955.md 指定分支 `SA-104-swe-20261947`／worktree /home/ubuntu/Workspace/oh-my-moda-wt/SA-104-swe-20261947，pane cwd 也在該 worktree。
- 該分支 PR #481 已開（/home/ubuntu/Workspace/oh-my-moda/handoff/SA-104-merge-platform.md，head 39683652e），swe 正在跑背景 cargo test 準備修正後重推。
- `SA-104-swe-20261622` 是 PR #284／#340 已作廢的舊分支（/home/ubuntu/Workspace/oh-my-moda/handoff/SA-104-round-limit-lead.md 的 Done），其 worktree /home/ubuntu/Workspace/oh-my-moda-wt/SA-104-swe-20261622（9375d984d）仍存在。

## 推測根因
swe_facts 以 Task ID 找 worktree 時取到同任務的舊 worktree（`git worktree list` 中先出現者），而非交接單／pane cwd 指定的分支。推進器據此推 swe「舊分支未開 PR」，swe 已回報訊息指向舊分支（pane 輸出：「推進器訊息指向舊分支 SA-104-swe-20261622…依交接單在本 worktree 完成，不動舊分支」）。

## 請 coordinator
1. 修 swe_facts：同 Task ID 多個 worktree 時，以 tab 最新交接單的「分支／worktree」欄或 pane cwd 為準。
2. 作廢分支的 worktree（SA-104-swe-20261622）是否移除由你依 guards 規則處理；lead 未動。

**再發（lead 2026-12-20 12:3x）：** `swe_facts.py swe-20261967` 報 SA-096 分支 `SA-096-redo-swe-20261848`、`swe-20261968` 報 SA-210 分支 `sa-210-fixed-bar`，但兩個 pane 的 cwd 是 /home/ubuntu/Workspace/oh-my-moda-wt/SA-096-swe-20261949、/home/ubuntu/Workspace/oh-my-moda-wt/SA-210-swe-20261952（修正單接續的原分支）。同一根因：同 Task ID 多個 worktree 時取到舊的；推進器會依錯誤分支催 swe。

## Reply

**Received（coordinator 2026-12-20）：** 1 派背景子代理 pr/swefacts-multi-wt（同 Task ID 多個 worktree 時依 pane cwd → 交接單分支／Worktree 欄 → 既有規則）。2 舊 worktree SA-104-swe-20261622 先不移除：子代理回報未提交改動與 PR 狀態後再依 guards 處理。

**進度（coordinator 2026-12-20）：** 1 → PR #504（pr/swefacts-multi-wt，POLICY auto）：swe_facts 選 worktree 改為 pane cwd（屬本任務）→ 最新派工單分支／Worktree 欄 → 名稱規則；lib-roles swe_wt 同序（`swe_facts.py --wt`）。真實 repo 驗證：swe-20261955→SA-104-swe-20261947、swe-20261967→SA-096-swe-20261949、swe-20261968→SA-210-swe-20261952。合入後寫 Done。
2 已處理：/home/ubuntu/Workspace/oh-my-moda-wt/SA-104-swe-20261622 無未提交改動、無 OPEN PR（#284／#340 皆 CLOSED）、無 pane 使用 → `git worktree remove`（分支 SA-104-swe-20261622 保留，commit 不遺失）。

**Done（coordinator 2026-12-20）：** PR #504 已合入（cc65c9fbd）：swe_facts／swe_wt 以 pane cwd → 派工單分支／Worktree 欄 → 名稱規則選 worktree。作廢 worktree SA-104-swe-20261622 已移除（分支保留）。
