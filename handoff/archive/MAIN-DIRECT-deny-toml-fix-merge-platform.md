**Task ID:** MAIN-DIRECT-deny-toml-fix
**PR:** #127 https://github.com/wusung/oh-my-moda/pull/127
**分支：** MAIN-DIRECT-deny-toml-fix
**Worktree:** /home/ubuntu/Workspace/oh-my-moda-wt/MAIN-DIRECT-deny-toml-fix
**Head：** 3ca077011392ef7ac3022c0b232f65e5fae6f4d1
**標題：** deny.toml 移除 daemonize RUSTSEC-2025-0069 ignore
**開立：** task_pr.py 2026-12-14 13:49:53（取代合併單：不進 platform 批次；推進器開 review tab 審查，pr-merge.sh 以 gh pr merge 合併）

<!-- task_pr.py：以下為 PR 說明 -->
Task ID: MAIN-DIRECT-deny-toml-fix
分支: MAIN-DIRECT-deny-toml-fix
worktree: /home/ubuntu/Workspace/oh-my-moda-wt/MAIN-DIRECT-deny-toml-fix/oh-my-moda
派工單: /home/ubuntu/Workspace/oh-my-moda/handoff/MAIN-DIRECT-deny-toml-fix-lead.md

**純文件：** 是

`git log --oneline main..HEAD`:
3ca07701 security: deny.toml 移除 daemonize RUSTSEC-2025-0069 ignore（已評估/替換，不再需忽略）

改了哪些檔與原因:
- oh-my-moda/deny.toml (改): [advisories] ignore 列表移除 "RUSTSEC-2025-0069"（daemonize，未維護，已評估/替換，不再需忽略）；同時將 "RUSTSEC-2024-0449"（unsafe-libyaml）註解改為「no maintained replacement identified」。

驗收條件:
- CI deps job（cargo deny check advisories）通過；若移除後 daemonize 再次被 flag，視為 needfix，交 lead 評估是否保留 ignore。
- 不改程式碼行為，僅調整安全審計白名單。

本機不編譯、不跑 cargo test（無 cargo），由 GitHub Actions cargo test --workspace 與 deps job 判定。

**已合入：** PR #127 dbe59fe391ad613fc42e1c31e7830ff612fa7ae5（pr_merge.py）

## 封存（lead，2026-12-14）
合併單已過期：PR #127 已合併至 main（merge commit dbe59fe3 IS ancestor of main，實際改動 3ca07701 IS ancestor of main）。分支 MAIN-DIRECT-deny-toml-fix 無本地 worktree，main 上已有對應程式碼 commit，本合併單無進一步處理必要，移至 handoff/archive/ 作廢。

## Reply
**AGENTS.md:** hash=3cbf2f27603cae4259ab311e2f4ccb32238142563147b715ed016fc538237ead, 行數=45
**Decision:** MERGE-UNKNOWN 裁決：作廢。MAIN-DIRECT-deny-toml-fix-merge-platform.md 對應的 PR #127 已合併至 main（merge commit dbe59fe391ad613fc42e1c31e7830ff612fa7ae5、改動 commit 3ca077011392ef7ac3022c0b232f65e5fae6f4d1 均為 main 祖先），分支 MAIN-DIRECT-deny-toml-fix 無本地 worktree，main 上已有程式碼 commit。合併單無進一步處理必要，移至 handoff/archive/ 作廢，無需續做、無需派工。
**派給誰:** 無需派工（PR #127 已合併，合併單已封存）
**不需修:** 是（分支已合入 main，改動已過期，作廢無需修正）
**交接單路徑:** /home/ubuntu/Workspace/oh-my-moda/handoff/archive/MAIN-DIRECT-deny-toml-fix-merge-platform.md
**預計驗證方式:** 
- 確認 `git merge-base --is-ancestor 3ca077011392ef7ac3022c0b232f65e5fae6f4d1 main` 為 IS ancestor，
- 確認 `git merge-base --is-ancestor dbe59fe391ad613fc42e1c31e7830ff612fa7ae5 main` 為 IS ancestor，
- 確認 `handoff/archive/MAIN-DIRECT-deny-toml-fix-merge-platform.md` 存在，
- 確認 `handoff/MAIN-DIRECT-deny-toml-fix-merge-platform.md` 不再存在，
