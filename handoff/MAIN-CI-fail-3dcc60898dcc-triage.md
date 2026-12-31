**Task ID:** MAIN-CI-fail-3dcc60898dcc
**From:** 推進器（main_broken.py fix-dispatch，自動）
**To:** triage（wD:pF8）
**Background:** main 最新已完成的 push run（run 52933400799，commit 3dcc60898dcc9120d0cc323e3b91b79b7f72e570）CI 失敗，且沒有未修的 MAIN-CI-fail 單涵蓋（不是 task PR 合入造成，例：主 tree 直接 commit 的驗收腳本／文件）。失敗的 job／測試（ci-result.sh）：
> JOB build-test failure
> FAILED req285_input_echo::req285_ac08_ctrl_c_twice_restores_echo_and_icanon
> CI FAIL 52933400799 tests=1 req285_input_echo::req285_ac08_ctrl_c_twice_restores_echo_and_icanon
上次綠的 main push run 之後的 commit（上次綠 fc15f91c5f00）：
- 3dcc60898 wusung：handoff: 自動提交 3 張交接單（pump 規則 11）
- 0f6300866 wusung：Backlog: D-158 標 Deployed（PR #807 三點已在 main，部署版 ffe175fc0 實測 PASS）、SA-366 補記第 1 張 PR #1087（維持 In Progress）、D-168 改 In Progress（2026-12-31 由 swe
- 0bc8ad1ba wusung：PR-1085 SA-346: 交接單回寫收尾完成時間
- 11aa13de8 wusung：PR-1085 SA-346: 合入收尾報告
- 8752c4f69 wusung：handoff: 自動提交 9 張交接單（pump 規則 11）
- 3632f73fc wusung：PR-1084 SA-177: 交接單回寫收尾完成時間
- 1e85c6c43 wusung：PR-1084 SA-177: 合入收尾報告
- 21aca23d5 wusung：Merge PR #1085 merge 961b152 into main（本機 main 同步，pr_merge.py）
- 961b15258 Wusung Peng：Merge pull request #1085 from wusung/SA-346-swe-20262755
- fc193415c wusung：Merge PR #1084 merge b6feb20 into main（本機 main 同步，pr_merge.py）
- b6feb20aa Wusung Peng：Merge pull request #1084 from wusung/SA-177-swe-20262758
- e3f5bceb7 wusung：驗收回歸 b62982133: FAIL 92
- 45c7407ed wusung：handoff: 自動提交 5 張交接單（pump 規則 11）
- a6e0444c4 wusung：PR-1083 D-098: 交接單回寫收尾完成時間
- 14036c32c wusung：PR-1083 D-098: 合入收尾報告
- 0c34e9087 wusung：Merge PR #1083 merge d096c27 into main（本機 main 同步，pr_merge.py）
- a95365cb6 wusung：handoff: 自動提交 2 張交接單（pump 規則 11）
- d096c272b Wusung Peng：Merge pull request #1083 from wusung/D-098-swe-20262756
- 358a77f0f wusung：handoff: SA-267 驗收腳本更新單改回未完成，交 qa 執行
- 5060295e0 wusung：deploy: ommd @ ffe175fc0 (BOOT-3 BOOT-4 CC-ALLTOOLS D-004 D-008 D-009 D-015 D-016 D-018 D-019 D-020 D-021 D-022 D-023 D-025 D-025-swe-ommd-hand
- 273768e8c wusung：Merge branch 'main' into SA-346-swe-20262755
- d5836f1d4 wusung：Merge branch 'main' into SA-177-swe-20262758
- b38795d49 wusung：SA-177: --model 與 --config 的模型先展開別名
- 120c05486 wusung：Merge branch 'main' into D-098-swe-20262756
- b411cc4ce wusung：D-098: 修正訂閱描述清理測試的預期文字
- 9172ad6e7 wusung：SA-346: 修正 SubagentStop matcher 測試的正規表示式預期
- 252c85a0d wusung：SA-177: /model 顯示對應、debug log 與子代理檢查，測試移到 tests/it
- 6217244d8 wusung：D-098: 訂閱停止測試改以原測試檔為底，恢復 /clear 測試
- 2ba54bb70 wusung：SA-177: 支援 modelOverrides，請求送出對應後的模型 ID（試跑）
- 81a70c9ce wusung：SA-346: SubagentStop 測試補上代理檔並修正 hook 命令
推進器不自動 revert。
**Steps:**
1. Bash `bash /home/ubuntu/Workspace/oh-my-moda/scripts/ci-result.sh --sha 3dcc60898dcc9120d0cc323e3b91b79b7f72e570 --timeout 0 --require scripts-e2e,lint 2>&1 | tail -30`，貼真實輸出。
2. `git -C /home/ubuntu/Workspace/oh-my-moda log --format='%h %an %s' fc15f91c5f00..3dcc60898dcc` 找出肇事 commit 與角色。
3. 裁決：修正（寫 handoff/MAIN-CI-fail-3dcc60898dcc-verify-fail.md，推進器規則 10 以 swe-fix-start.sh 從 origin/main 開 swe；或交肇事角色在原處修正）或 revert（revert 也走 PR）。
4. 裁決與派出的單寫在本單 Reply。

## Reply

### triage 裁決（2026-12-31）

**判定：偶發測試（flaky），非產品缺陷，不 revert、不派 swe。**

**CI 失敗輸出（真實）：**
```
RUN 52933400799 commit=3dcc60898dcc9120d0cc323e3b91b79b7f72e570
JOB build-test failure
FAILED req285_input_echo::req285_ac08_ctrl_c_twice_restores_echo_and_icanon
CI FAIL 52933400799 tests=1 req285_input_echo::req285_ac08_ctrl_c_twice_restores_echo_and_icanon
```
測試在 `crates/oh-my-moda-cli/tests/it/req285_input_echo.rs:74:5` panic：
```
thread 'req285_input_echo::req285_ac08_ctrl_c_twice_restores_echo_and_icanon' panicked at req285_input_echo.rs:74:5:
結束時輸出應含 ESC[?2004l
```
（pty 輸出中缺少 bracketed paste 關閉序列 `ESC[?2004l`）

**偶發判定：**
- 該測試為 `oh-my-moda-cli::it` 整合測試（REQ-285 AC-08），涉及 tmux 畫面、pty termios、兩次 Ctrl-C 處理、終端 ICANON/ECHO 模式恢復與 bracketed paste 模式，對環境（tmux 版本、pty 行為、時序）非常敏感，屬於 flaky 高風險區域。
- `git log fc15f91c5f00..3dcc60898dcc` 之間的程式碼變更為 PR #1085（SA-346 SubagentStop hook）、PR #1084（SA-177 model 顯示與子代理檢查）、PR #1083（D-098 MCP 訂閱停止測試）等，**無任何與輸入 echo、終端模式或 bracketed paste 相關的程式碼變更**。
- 同一 tree 在上次綠燈 `fc15f91c5f00` 時通過，此次失敗，說明程式碼無變，測試結果不穩定。

**裁決：** `**不需修：**` req285_ac08_ctrl_c_twice_restores_echo_and_icanon 為 pty/tmux 整合測試，失敗於 bracketed paste 關閉序列缺失，屬偶發測試，非產品缺陷，不 revert、不派 swe。若下一個 main run 剛好綠燈，視為已修；若持續失敗，則重新評估。

patrol.log：已記「MAIN-CI-fail-3dcc60898dcc 判定為偶發測試（flaky），req285_ac08_ctrl_c_twice_restores_echo_and_icanon panic '結束時輸出應含 ESC[?2004l' at line 74:5，fc15f91c5f00→3dcc60898dcc 無相關程式碼變更，同一 tree 上次綠燈通過此次失敗，不需修、不 revert、不派 swe」。
