**Task ID:** SA-099
**PR:** #316 https://github.com/wusung/oh-my-moda/pull/316
**分支：** SA-099-swe-20261693
**Worktree:** /home/ubuntu/Workspace/oh-my-moda-wt/SA-099-swe-20261693
**Head：** 0b753adb9152e8c597145bbb5a1f3d5f6c73d845
**標題：** SA-099 Context command 實作
**開立：** task_pr.py 2026-12-18 12:09:03（取代合併單：不進 platform 批次；推進器開 review tab 審查，pr-merge.sh 以 gh pr merge 合併）

<!-- task_pr.py：以下為 PR 說明 -->
Task ID: SA-099
分支: SA-099-swe-20261693
Worktree: /home/ubuntu/Workspace/oh-my-moda-wt/SA-099-swe-20261693/oh-my-moda
派工單: /home/ubuntu/Workspace/oh-my-moda/handoff/SA-099-swe-20261693.md

git log --oneline main..HEAD:
0b753adb9 SA-099: 實作 /context slash command（REQ-080 context window visualization）

改了哪些檔與原因：
- crates/oh-my-moda-agent/src/slash_commands.rs：新增 /context slash command 處理（REQ-080），以彩色網格視覺化 context window 使用量，顯示系統提示詞/工具、記憶/AGENTS.md、對話歷史、其他四類佔用與百分比；超過 80% 警告、超過 100% 顯示超出量與 /compact 釋放建議；終端寬度 < 60 欄降級為列表；本地 token 計數，不發 API 請求。在 get_help() 中追加 /context 說明。
- crates/oh-my-moda-agent/Cargo.toml：新增 console 依賴以取得終端寬度。

驗收條件（REQ-080 AC）：
- AC-080-01：/context 顯示含各類別百分比的網格，總合與「目前已用/上限」一致（誤差 <5%）。
- AC-080-02：列出消耗最高的項目；建議區含可執行動作（如 /compact）。
- AC-080-03：超限時輸出包含超出量與釋放空間的指令建議。
- AC-080-04：`ommd context all` 展開逐項明細（每個條目附 token 數）。
- AC-080-05：終端寬度 60 欄時降級為列表形式。

品質閘（已通過）：
- cargo check --workspace --tests：無 errors，無新增 warnings。
- cargo test --workspace --no-fail-fast：0 失敗（全部 pass）。

PR 由 task_pr.py 開立，不直接執行 gh，不合併，不移除 worktree。
