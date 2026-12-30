**Task ID:** SA-331
**PR:** #1020 https://github.com/wusung/oh-my-moda/pull/1020
**分支：** SA-331-swe-20262673
**Worktree:** /home/ubuntu/Workspace/oh-my-moda-wt/SA-331-swe-20262673
**Head：** 24a60ae7ee5aa13752739b924dc81d937f2b90d2
**標題：** 執行技能與自訂命令內文的內嵌命令
**開立：** task_pr.py 2026-12-30 07:35:08（取代合併單：不進 platform 批次；推進器開 review tab 審查，pr-merge.sh 以 gh pr merge 合併）

<!-- task_pr.py：以下為 PR 說明 -->
## 摘要（SA-331 第 2 批，REQ-302 FR-302-01～07、10、12）

技能與自訂命令的內文可以寫 `` !`命令` `` 或 ` ```! ` 區塊。送給模型之前，ommd 先執行命令並換成輸出，與 Claude Code 相同。以前模型收到的是字面的 `` !`git diff` ``。

- 輸入 `/<名稱>`（互動模式）與模型以 `Skill` 載入都適用；使用者、專案、外掛技能與 `.claude/commands/` 相同。
- 每個命令用與 Bash 工具相同的權限判定、沙箱、逾時與輸出上限，另外計入該技能 `allowed-tools` 的規則。`deny` 與 `ask` 優先。
- 不詢問使用者。任一命令沒有放行、失敗或逾時，整個技能中止，不送請求；所有命令放行後才開始執行。
- 執行期間按 Esc 可以中止，子程序一併停止。
- 設定 `disableSkillShellExecution` 可停用，命令換成固定文字，技能照常送出。

## 安全

- 先在技能檔原文中找命令，再代入參數。參數值、變數值與命令輸出中的 `` !`…` `` 只是文字。
- 權限以代入參數後的完整命令判定。
- `allowed-tools` 代入的目錄含萬用字元時，該條規則不採用。
- `allowed-tools` 只放行這個技能的內嵌命令，不影響模型之後的工具呼叫。
- 互動模式在未受信任的資料夾不執行專案技能的命令。

## 行為變更（需列入 v0.12.0 changelog）

- 內文原本就有 `` !`…` `` 寫法的技能，現在會執行該命令；沒有放行時技能不再送出。

## 限制

- `-p "/<技能>"` 仍當成一般文字（REQ-296 未實作）；`-p` 可經由 `Skill` 工具使用。AC-302-02 的「`-p` 結束碼 1」留給 REQ-296。
- auto 模式中需要核准的命令直接中止，不由模型改為自行執行（FR-302-12，規格列為暫時差距）。
- 互動模式不信任資料夾就不會啟動，所以 AC-302-13 由 agent 的整合測試驗證，沒有 pty 測試。

## 測試（GitHub Actions）

- 單元測試：設定層判定（S11、S12、S19～S22）、語法切分、參數與規則、輸出格式。
- 端到端 `sa331_`（pty 與本機 stub）：AC-302-01～09、11、12，以及 Esc 中止。
- agent 整合測試：AC-302-13。
- 執行版本：config `settings::`、agent 的 `--lib skill`、`--lib bash`、`sa331_`、`d102`、`sa191_` 在 `0825f1ed7` 通過；最終 commit `24a60ae7e` 只改一個 cli 測試檔，cli 整套（2844 項）與 `sa331_` 兩次都通過。

🤖 Generated with [Claude Code](https://claude.com/claude-code)

**已合入：** PR #1020 a6d231a554bc30e123f30873e4148f804d1afd34（pr_merge.py）
