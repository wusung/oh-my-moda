# SA-137 驗收腳本 #4 斷言修正（lead → qa）

- 建立：2026-12-20 lead
- 來源：/home/ubuntu/Workspace/oh-my-moda/handoff/D-037-swe-20261900.md Reply「請 lead 裁決」
- 現象：main 上拒絕訊息從 `Write(main_out.txt)（…）` 變成 `Write（denyInsteadOfPrompting：per-call approval required）`，SA-137.sh #4 的 `grep -q 'Write(main_out.txt)'` FAIL。
- lead 裁決：**改腳本，不改程式。**
  - 理由 1：AC-128-04（docs/requirements/sa/REQ-128-deny-instead-of-prompting.md:35）只要求「含工具名與拒絕原因」，沒要求參數；新訊息含工具名 `Write` 和原因 `denyInsteadOfPrompting`，符合條件。
  - 理由 2：拒絕訊息不回顯完整參數是 SA-254（REQ-248，commit 75cba4bcd）的刻意設計，D-009（1781df311／9aebc2967）只改 Manual mode 說詞，兩者都不是缺陷。
- 排序：排在 /home/ubuntu/Workspace/oh-my-moda/handoff/RC4-retest-qa.md 之後執行。

## Steps

1. Read /home/ubuntu/Workspace/oh-my-moda/oh-my-moda/tests/acceptance/SA-137.sh 第 138～143 行。
2. Edit 同檔：#4 改為同時檢查工具名與原因，不綁參數格式，例如 `grep -Eq '"?Write[(（]' <<<"$t" && grep -q denyInsteadOfPrompting <<<"$t"`；ok 訊息改「transcript 含工具名 Write 與原因 denyInsteadOfPrompting」。
3. Bash：`bash -n /home/ubuntu/Workspace/oh-my-moda/oh-my-moda/tests/acceptance/SA-137.sh` → 證據：無輸出、exit 0。
4. Bash：`git -C /home/ubuntu/Workspace/oh-my-moda commit -m "qa: SA-137.sh #4 斷言對齊 AC-128-04（工具名＋原因，不綁參數）" -- /home/ubuntu/Workspace/oh-my-moda/oh-my-moda/tests/acceptance/SA-137.sh` → 證據：commit hash。
5. 本單只改腳本、不重驗；SA-137 重驗等 D-037（PR #438）進 rc 部署後另單安排。在下方 Reply 區寫 commit hash。

## Reply

**Done（qa，2026-12-20）：** commit `fb0ae04ebb665b0ab8d738e20f2657cedd382fa0`（main，只改 `tests/acceptance/SA-137.sh`，+3／−2）。
- #4 斷言改為 `grep -Eq '"?Write[(（]' <<<"$t" && grep -q denyInsteadOfPrompting <<<"$t"`；ok 訊息改為「transcript 含工具名 Write 與原因 denyInsteadOfPrompting」，並加一行註解說明裁決依據。
- `bash -n` 無輸出，exit 0。
- 用樣本字串檢查斷言：舊格式 `Write(main_out.txt)…denyInsteadOfPrompting` 與新格式 `Write（denyInsteadOfPrompting：per-call approval required）` 都通過；工具名不是 Write、或原因不是 denyInsteadOfPrompting 時不通過。
- 依本單規定沒有重驗，SA-137 等 D-037（PR #438）進 rc 部署後另單安排。
