**Task ID:** SA-060-swe-ommd-verify-fail
**PR:** #402 https://github.com/wusung/oh-my-moda/pull/402
**分支：** SA-060-swe-ommd-verify-fail-swe-20261851
**Worktree:** /home/ubuntu/Workspace/oh-my-moda-wt/SA-060-swe-ommd-verify-fail-swe-20261851
**Head：** 60a739f35fd0f4d1d143f055fda529866118329e
**標題：** SA-060: ommd grep regex parse error
**開立：** task_pr.py 2026-12-19 22:25:37（取代合併單：不進 platform 批次；推進器開 review tab 審查，pr-merge.sh 以 gh pr merge 合併）

<!-- task_pr.py：以下為 PR 說明 -->
**Task ID:** SA-060-swe-ommd-verify-fail
**From:** lead（wD:pT）
**To:** swe-20261851
**Assignee:** swe-20261851
**Background:** backlog SA-060-swe-ommd-verify-fail 列為 Pending、High（line 331），ommd 內部 grep 命令正則表達式錯誤導致解析失敗：regex parse error: unclosed counted repetition for pattern 'Ultrareview {'，需修復 ommd grep 工具的正則處理，避免回傳該解析錯誤。
**Scope:** 修改 ommd grep 相關代碼，正確處理 'Ultrareview {' 等正則模式，避免 'unclosed counted repetition' 解析錯誤。依 AGENTS.md 模組化規則（一個功能一個檔＋顯式清單一行一筆，字母序插入，禁止檔尾附加；main.rs/lib.rs ≤200 行、其他 .rs ≤800 行、單一函式 ≤100 行、inline tests ≤30 行）；測試放對應 tests.rs，不動既有實作檔（除非為修復必須）。
**Acceptance Criteria:** `cargo check --workspace --tests` 與 `cargo test --workspace --no-fail-fast` 通過；ommd grep 對 'Ultrareview {' 等正則模式不再回傳 'regex parse error: unclosed counted repetition' 錯誤。
**Artifact Location:** /home/ubuntu/Workspace/oh-my-moda-wt/SA-060-swe-ommd-verify-fail-swe-20261851/oh-my-moda
**Steps:**
1. Read /home/ubuntu/Workspace/oh-my-moda-wt/SA-060-swe-ommd-verify-fail-swe-20261851/docs/notes/swe/SA-060-swe-ommd-verify-fail.md — 有就讀之前被退回時 swe 自己寫的筆記，不要重犯；無則繼續。（該檔不存在，已跳過）
2. Read /home/ubuntu/Workspace/oh-my-moda-wt/SA-060-swe-ommd-verify-fail-swe-20261851/oh-my-moda/docs/requirements/backlog.md — 確認 SA-060-swe-ommd-verify-fail 列為 Pending、High。（已確認：line 331，Pending、High）
3. 在 worktree 的 oh-my-moda 內，依 AGENTS.md 模組化規則實作 grep 正則錯誤修復。（grep.rs 已含 escape_literal_braces 修複；本單補上對應單元測試與整合測試，不改既有實作邏輯）
4. 在 worktree 的 oh-my-moda 跑 cargo check --workspace --tests 與 cargo test --workspace --no-fail-fast 都通過。（已驗證；oh-my-moda-cli install_command_timed_out_sets_command_failed 為環境時序 flaky，單獨重跑通過）
5. commit（訊息必含 SA-060-swe-ommd-verify-fail）→ task_pr.py 開 task PR。（本訊息；PR 紀錄寫 handoff/SA-060-swe-ommd-verify-fail-merge-platform.md）

**改動檔：**
- crates/oh-my-moda-agent/src/tool/grep.rs：+1 行 `#[cfg(test)] mod tests;`（AGENTS.md 容許的單一模組宣告，無邏輯變更）
- crates/oh-my-moda-agent/src/tool/grep/tests.rs（新）：escape_literal_braces 單元測試，涵蓋 'Ultrareview {' 轉義、合法 {n}/{n,}/{n,m} 不變、無效大括號轉義、逃逸後 pattern 可編譯並匹配 literal '{'
- crates/oh-my-moda-agent/tests/tool/grep_test.rs（新）：grep_on 'Ultrareview {' 必須回傳 Ok 且命中含 literal '{' 的列（目錄與單一檔案）；'{3}' 合法計數重續仍作為 regex 生效
- crates/oh-my-moda-agent/Cargo.toml：登記 [[test]] grep_test 目標

**驗收結果：**
- cargo check --workspace --tests：EXIT=0
- cargo test -p oh-my-moda-agent：285 單元測試 + 全部整合測試通過
- cargo test --workspace --no-fail-fast：僅 install_command_timed_out_sets_command_failed 因進程 kill 時序失敗，單獨重跑兩次皆通過（環境 flaky，與本次改動無關）
- ommd grep 對 'Ultrareview {' 不再回傳 'regex parse error: unclosed counted repetition'（整合測試已鎖定）

Commit：60a739f35（分支 SA-060-swe-ommd-verify-fail-swe-20261851）
