**Task ID:** D-231
**PR:** #741 https://github.com/wusung/oh-my-moda/pull/741
**分支：** D-231-swe-20262349
**Worktree:** /home/ubuntu/Workspace/oh-my-moda-wt/D-231-swe-20262349
**Head：** de2d9ca9edd02961756cf0a357d206fc6a2e8d92
**標題：** D-231: 計時與瀏覽器測試不受機器負載影響（含 D-178、D-234）
**開立：** task_pr.py 2026-12-24 00:12:19（取代合併單：不進 platform 批次；推進器開 review tab 審查，pr-merge.sh 以 gh pr merge 合併）

<!-- task_pr.py：以下為 PR 說明 -->
修正三項偶發失敗的測試，只改測試，不改產品程式。

- **D-231** `replacing_five_thousand_lines_takes_less_than_a_second`：原本量經過時間，機器忙碌時會超過 1 秒。改量執行緒的 CPU 時間，保留 1 秒上限（NFR-307-01），另檢查 5,000 行對 1,000 行的比例小於 8（實測 0.9～2.3，平方級為 21.65）。非 Linux 平台只檢查內容。
- **D-178** `g_no_browser_only_prints_url`：shell 的 `>` 先建立空檔才寫入，因此改為等到檔案有內容；逾時印出實際內容。
- **D-234** `ac_315_16_copy_keeps_the_source`：第二次 `/copy` 會把畫面上的舊提示當成新的，答案在選單出現前就送出。改為等到新的提示與寫檔訊息，逾時以 assert 失敗並印出畫面。

**驗證**
- D-231：負載 40 以上 65 次全過；把差異計算改成平方級、加上固定的額外計算，兩者都會使測試失敗。
- D-178：CPU 滿載下 50 次全過。
- D-234：在輸入迴圈加 300 ms 延遲可穩定重現 CI 的失敗（3/3），修正後 6/6 通過；還原後 50 次全過。
- agent lib 622 項、d053_mcp_scope 13 項、d224_markdown_details 2 項通過；`cargo check --workspace --tests` 與 module_lint 通過。

🤖 Generated with [Claude Code](https://claude.com/claude-code)

**已合入：** PR #741 c6f0d19370e52a8d16878215f4c6efe6c3368eed（pr_merge.py）

**已合入：** PR #741 c6f0d19370e52a8d16878215f4c6efe6c3368eed（pr_merge.py）
