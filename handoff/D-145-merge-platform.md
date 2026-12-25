**Task ID:** D-145
**PR:** #783 https://github.com/wusung/oh-my-moda/pull/783
**分支：** D-145-swe-20262386
**Worktree:** /home/ubuntu/Workspace/oh-my-moda-wt/D-145-swe-20262386
**Head：** ae2ca446004bd5555f4e3a2c2466192841507799
**標題：** D-145: 設定檔 env 區段在啟動時套用（階段 A）
**開立：** task_pr.py 2026-12-24 18:48:27（取代合併單：不進 platform 批次；推進器開 review tab 審查，pr-merge.sh 以 gh pr merge 合併）

<!-- task_pr.py：以下為 PR 說明 -->
設定檔的 `env` 以前只有少數變數有作用：有效的代理不會使用，ommd 直接連線、沒有提示；自訂變數也不會傳給 Bash 等子程序。現在 managed、`--settings`、使用者設定的 `env` 在啟動時合併並寫入行程環境。

**行為變更（v0.12.0）**
- 同名變數改為設定檔優先於 shell，包括端點、金鑰與分類器模型。命令列旗標仍最優先。
- 自訂變數會傳給所有子程序；D-116 清單的金鑰變數仍會移除。
- 設定檔的代理開始生效。代理變數大小寫都有值時用小寫，與 Claude Code 2.1.358 實測相同；shell 的代理變數也一樣。
- 設定檔換了端點、金鑰仍在 shell 時，shell 的金鑰會送往設定檔的端點。lead 已裁決接受，usage.md 已寫明。

**檢視重點**
- 合併與套用只在 `config/src/settings_env.rs`，並保留啟動環境與每個變數的來源檔。原本各自讀檔的 `claude_env.rs`、`classifier_model.rs`、`proxy_env.rs` 已刪除。
- 決定讀哪些設定、是否信任的變數不能由設定檔設定（`settings_env/blocked.rs`）。
- `HOME` 只交給子程序；Bash 權限分析同時考慮兩個 `HOME`，取較嚴格的結果（`loop_/protected_paths.rs` 的 `stricter`）。
- 背景 worker、`respawn`、`attach` 先還原啟動環境，再由子行程重新套用。`respawn` 停止舊行程前會檢查該工作階段的代理。
- D-242、REQ-292 的金鑰與端點限制維持不變，各種來源組合都有測試。

**併入 main 之後（第二輪）**
- `classify` 以 main（D-095）為準，再加上兩個 `HOME` 的比較。
- 修正 `stricter`：兩邊都是受保護操作時，原本取第一個，可能選到 allow 規則可以核准的那個；改為依嚴重程度取，並加單元測試。

**未做**：階段 B（執行中變更）、階段 C（專案層與 local 層）。

**測試**：併入 main 後，`cargo check --workspace --tests`、`module_lint`、全部 d145 測試與 D-095、D-144、D-172、D-180、D-242、D-245、D-248、D-249、D-250、D-268、SA-180 相關測試，以及 agent、config、hooks、model 的單元測試都通過。併入前跑過完整測試；併入後的完整測試由 CI 判定。改變期待值的既有測試列在交接單 Reply。

🤖 Generated with [Claude Code](https://claude.com/claude-code)

**已合入：** PR #783 cb9a864fe4deef1910148bad2266849885788f72（pr_merge.py）
