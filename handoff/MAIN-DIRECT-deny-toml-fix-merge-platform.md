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
