# 功能說明
`--effort` 選項允許使用者指定當前會話的運算資源與回應品質（low、medium、high、xhigh、max），以平衡速度與精確度。

# Claude Code 行為（來源）
基於 `claude --help` 顯示的選項：
- `--effort <level>`：設定會話的努力等級（預設 medium）{: .claude-help}

# 使用者故事
作為開發者，我希望在資源受限的情況下降低 `effort` 以加快回應速度；或在需要高品質回覆時提升 `effort`，以取得更精確的結果。

# 功能需求 (FR)
FR-028-01：系統必須接受 `--effort <level>` 參數並在會話初始化時設定對應的運算等級。
FR-028-02：若未提供 `--effort`，系統須使用預設的 `medium` 等級。
FR-028-03：不允許在同一會話中動態變更 `effort` 等級（需重新啟動會話）。

# 非功能需求
NFR-028-01：調整 `effort` 應該不會顯著增加啟動時間。
NFR-028-02：系統應提供清晰訊息說明選取的 `effort` 等級。

# 驗收條件（可測試）
AC-028-01：執行 `claude --effort low --print "test"` 時，系統應回傳「Effort level set to low. Placeholder not implemented.」
AC-028-02：執行 `claude --effort high --print "test"` 時，系統應回傳相應訊息。
AC-028-03：未指定 `--effort` 時，系統應使用預設 `medium` 並回傳提示訊息。
