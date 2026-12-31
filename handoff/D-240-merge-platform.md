**Task ID:** D-240
**暫緩合併：** 條文未做完（longPrompt、既有格式的警告等），lead 審查中；修正通過後由 lead 解除
**PR:** #1103 https://github.com/wusung/oh-my-moda/pull/1103
**分支：** D-240-swe-20262783
**Worktree:** /home/ubuntu/Workspace/oh-my-moda-wt/D-240-swe-20262783
**Head：** c65507ca3e6f8487bd3cdb315df95bd38e49aaf0
**標題：** D-240: modelPricing 接受 Claude Code 格式（multiplier/overrides）與 cacheWrite5m/1h
**開立：** task_pr.py 2026-12-31 20:33:33（取代合併單：不進 platform 批次；推進器開 review tab 審查，pr-merge.sh 以 gh pr merge 合併）

<!-- task_pr.py：以下為 PR 說明 -->
Task ID: D-240
分支：D-240-swe-20262783
Worktree：/home/ubuntu/Workspace/oh-my-moda-wt/D-240-swe-20262783
派工單：/home/ubuntu/Workspace/oh-my-moda/handoff/D-240-swe-20262783.md
改動（git log main..HEAD）：
c65507ca3 D-240: modelPricing 接受 Claude Code 格式（multiplier/overrides）與 cacheWrite5m/1h

改了哪些檔與原因：
- oh-my-moda/crates/oh-my-moda-config/src/model_pricing.rs：Rates 拆 cache_write_5m/cache_write_1h；新增 multiplier 欄位；物件含 multiplier/overrides 時以 Claude Code 格式解析，否則既有格式照舊；multiplier 須大於 0 且不超過 10，否則警告並忽略；overrides 每個模型須有 input/output/cacheRead/cacheWrite5m/cacheWrite1h，缺項的列捨棄並警告；無法辨識內容皆警告並忽略。
- oh-my-moda/crates/oh-my-moda-config/src/price_table.rs：effective_price 使用 cache_write_5m/cache_write_1h，並將全域 multiplier 套用於所有算出的費用（overrides 單價與 list price 均乘），標記為組織費率。
- oh-my-moda/crates/oh-my-moda-config/src/model_pricing/tests.rs：新增 CC 格式、multiplier 驗證、overrides 缺項捨棄、cacheWrite 回填、未認識鍵警告、既有格式相容等測試。
- oh-my-moda/crates/oh-my-moda-config/src/price_table/tests.rs：新增 overrides 乘 multiplier、只有 multiplier 套用 list price、invalid multiplier 忽略、cacheWrite 回填計價等測試。
- docs/notes/swe/D-240.md：記錄做法與測試結果。

驗收條件（REQ-081 FR-081-08～10、AC-081-06～12）：
- 接受 CC 的 {"multiplier": …, "overrides": {<模型>: …}}，以及 cacheWrite5m、cacheWrite1h。
- ommd 既有格式照舊可用（單一數字、{"<模型>": 倍率或費率, "*": …}、…PerMillion 別名、cacheWrite 兩種寫入同價）。
- 無法辨識的內容要警告（multiplier 0/-1/11/"x"、overrides 缺項、mis-typed/未認識鍵）。
- 每項皆有單元測試或實測輸出為證。

測試結果：
- cargo test -p oh-my-moda-config --lib：1309 passed，0 failed（含新增 D-240 測試）。
- cargo check -p oh-my-moda-config --tests：通過。
- python3 -I scripts/py/module_lint.py：MODULE-LINT OK，baseline 未調高。

PR 內不含 handoff/；未改 backlog／changelog；未合併 PR；未 amend/rebase/force push。
TASKPR OPEN
