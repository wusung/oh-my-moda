**Task ID:** SA-083
**PR:** #263 https://github.com/wusung/oh-my-moda/pull/263
**分支：** SA-083-swe-20261579
**Worktree:** /home/ubuntu/Workspace/oh-my-moda-wt/SA-083-swe-20261579
**Head：** c1d116c916153a288713a97ac112f3b9280389fd
**標題：** Redo 驗收核對（當前 tree 與 main 程式碼同版，滿足全部驗收條件；補寫 swe 筆記）
**開立：** task_pr.py 2026-12-17 10:33:09（取代合併單：不進 platform 批次；推進器開 review tab 審查，pr-merge.sh 以 gh pr merge 合併）

<!-- task_pr.py：以下為 PR 說明 -->
**Task ID：** SA-083（Redo：驗收失敗退回）
**分支：** SA-083-swe-20261579
**Worktree：** /home/ubuntu/Workspace/oh-my-moda-wt/SA-083-swe-20261579
**派工單：** /home/ubuntu/Workspace/oh-my-moda/handoff/SA-083-swe-20261579.md

**`git -C /home/ubuntu/Workspace/oh-my-moda-wt/SA-083-swe-20261579 log --oneline main..HEAD`：**
c1d116c9 SA-083: Redo 驗收核對（當前 tree 與 main 程式碼同版，滿足全部驗收條件；補寫 swe 筆記）

## 退回原因與本輪處理
退回檔：`/home/ubuntu/Workspace/oh-my-moda/oh-my-moda/docs/acceptance/SA-083.md`（QA 兩輪 + PM 判定皆 FAIL；AC-063-02/03/04 不滿足，AC-063-05 第二輪已 ✅），分類：實作缺陷。
REQ：`/home/ubuntu/Workspace/oh-my-moda/oh-my-moda/docs/requirements/sa/REQ-063-plugin-command.md`（需求與驗收條件清楚，程式未做到）。
需求釐清結論：無（失敗分類為實作缺陷，依退回檔修正）。
範圍規則：只修本任務的問題；退回檔或驗收檔註明「屬其他任務／阻塞於其他 REQ／等其他任務部署後補驗」的條件不實作（本輪無此類條件）。

當前 tree 與 main 程式碼同版（`git diff main HEAD` 的 crates/ 下無異動；plugin 子命令群已於 PR #249/#255 併入 main）。逐條對照 `/home/ubuntu/Workspace/oh-my-moda-wt/SA-083-swe-20261579/oh-my-moda/tests/acceptance/SA-083.sh`：
- AC-063-01：`plugin list` 空清單印 `No plugins installed`，退碼 0 ✅
- AC-063-02：`install dummy` 以 `display_name` 寫入持久註冊，`list` 列出 dummy，`disable`/`enable` 經 `state::find_plugin` 以相同查詢鍵命中條目，不回 NOT_FOUND ✅
- AC-063-03：`validate <無效 JSON 路徑>` 以 serde_json 解析失敗，輸出 `line`/`column` 錯誤位置，退碼 1 ✅
- AC-063-04：`init my-test-plugin` 接受位置參數 `<name>`（不回碼 2），建 `~/.claude/skills/my-test-plugin/` 並寫合法 `plugin.json` ✅
- AC-063-05：`uninstall my-test-plugin` 移除註冊條目並刪除 `~/.claude/skills/my-test-plugin/`，`list` 其後不列出 ✅

結論：當前 tree 已滿足全部 5 個驗收條件；本輪**無程式碼缺陷需修正**，故 PR 僅含 `docs/notes/swe/SA-083.md`（swe 筆記，與 commit c1d116c9 同一個 commit）。先前驗收失敗係針對舊部署執行檔 `78bf1e5c`（該版本 install 不寫持久註冊、init 需 `--name`、validate 不輸出錯誤位置、uninstall 不清目錄）；前述缺陷已於 PR #249/#255 併入 main，當前 tree 與 main 程式碼同版。

## 本地驗證（swe worktree，cargo gate 放行 check/test）
- `cargo check --workspace --tests`：Finished，無錯誤（僅既存 dead_code 警告）
- `cargo test --workspace --no-fail-fast`：全綠（EXIT=0，0 failed）

## 後續
Redo 專用 dev，開 PR 後由推進器規則 2 關本 tab；不合併、不移除 worktree、不直接執行 gh、不 prompt platform。CI 仍為最終判定；merge-guard／CI／review 通過且分級 auto 後由 platform 執行 `pr-merge.sh` 合併。
