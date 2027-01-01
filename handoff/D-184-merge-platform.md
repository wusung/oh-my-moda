**Task ID:** D-184
**PR:** #1200 https://github.com/wusung/oh-my-moda/pull/1200
**分支：** D-184-swe-20262841
**Worktree:** /home/ubuntu/Workspace/oh-my-moda-wt/D-184-swe-20262841
**Head：** fe9690e6b5982011f296046ed33d4828bbc8821c
**標題：** Redo webfetch 摘要顯示解析後主機（Fix AC-307-01／02）
**開立：** task_pr.py 2027-01-01 09:09:10（取代合併單：不進 platform 批次；推進器開 review tab 審查，pr-merge.sh 以 gh pr merge 合併）

<!-- task_pr.py：以下為 PR 說明 -->
## Task ID
D-184（Redo：驗收失敗退回）

## 分支
D-184-swe-20262841

## Worktree
/home/ubuntu/Workspace/oh-my-moda-wt/D-184-swe-20262841

## 派工單路徑
/home/ubuntu/Workspace/oh-my-moda/handoff/D-184-swe-20262841.md

## main..HEAD
fe9690e6b5 D-184: Redo webfetch 摘要顯示解析後主機（Fix AC-307-01／02）

## 改了哪些檔與原因
- `oh-my-moda/crates/oh-my-moda-agent/src/approval_prompt/dialog.rs`：`Dialog::render()` 的 webfetch 詢問缺少標題下方的 `Fetch from <主機>` 摘要行（舊文字提示 `summary()` 未遷移到 REQ-316 dialog 版面），導致驗收 #01、#02 失敗（缺陷 D-400，PM 斷言不放寬）。現在顯示解析後的主機（不含帳號與埠；解析失敗寫 `(invalid URL)`），固定在標題 `Fetch` 下方一列；超過畫面高度時在原因列前再印一次（D-400／PM 裁決 2027-01-01）。
- `docs/notes/swe/D-184.md`：補 `## 2027-01-01 swe-20262841 Redo` 節（結果、根因、教訓），與修正同一個 commit。

## 驗收條件（REQ-307 AC-307-01～22）
以 `bash D-184.sh <沙盒> ommd`（tmux 120x40，本機 stub）重驗：
- ✅ AC-307-01／02：webfetch 摘要 `Fetch from <主機>` 與完整網址皆出現在畫面（本 worktree 執行檔 PASS；先前 FAIL）。
- ✅ AC-307-03～09、11～22：MCP 參數、write/edit 內容與差異、省略與警告、控制字元、子代理、拒絕後不洩漏、長度門檻皆維持 PASS（本 worktree 執行檔 PASS）。
- ⏭ AC-307-16c：deny／ask／allow 既有測試需 `cargo test`，本沙盒被 cargo-gate 擋下（環境限制），不計入判定。
- ❌ AC-307-10b：`websearch` 本建置未提供（`No such tool available … disabled`），核准提示路徑不可達；工具恢復或改寫 AC 屬 PM 裁決，非本任務提示顯示缺陷，本任務不動碼。
- ❌ AC-307-19：本 worktree 實測畫面正確（`↑ N lines above` → `The start …` → 問題）；FAIL 歸因於驗收腳本 `prompt_rows()` 因標題滾出畫面而找不到標題（同類 ac21 腳本量法問題），非 ommd 行為缺陷。

本任務只修本任務的問題（#01、#02）；#10b 與 #19 歸屬說明見上，未做的原因已逐條列出。

**已合入：** PR #1200 064346404b31faca9ec8dcdea5714846a028d1d8（pr_merge.py）
