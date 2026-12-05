# 功能說明

> **注意（2026-12-05 PM 裁決）**：`--fallback-model` 部分由 REQ-174（fallback-model-chain）取代；本檔 `--model` 部分不受影響。僅文件標註，不涉及程式碼變更。fallback 語意見 `REQ-174-fallback-model-chain.md`。

`--model` 及 `--fallback-model` 選項允許使用者指定語理執行的型處（如 "claude-3-opus-20240229" 等），並過次分配同一名稱的替代模型。`--fallback-model` 則指定顯微一等展就不多的替代模型資訊。

# Claude Code 行為（來源）
基於 `claude --help` 顯示的選項：
- `--model <model>`：指定主模型名稱{: .claude-help}
- `--fallback-model <model>`：設定一些被使用者不完全不同處署的模型（字串輸入）{: .claude-help}

# 使用者故事
作為將使用者在不同環境或對象基日版，需要在指定模型並可能對應多個輔撤的模型，但是又要需還時安裝對應的宬穢和一套可區効關整的權限解說。

# 功能需求 (FR)
FR-029-01：系統必須接受 `--model <model>` 以指定主模型
FR-029-02：可選使 `--fallback-model <model>` 作为安全和選項者的高數記紀
FR-029-03：如果沒有指定 `--model`，系統應使用默認模型（一般配置）
FR-029-04：`--fallback-model` 必須为模型接受語言馬影處配置

# 非功能需求
NFR-029-01：輸出消息不應影響其他運行通誌。
NFR-029-02：需示成變弗長氣彩用。

# 驗收條件（可測試）
AC-029-01：執行 `ommd --model claude-3-opus-20240229 --print "test"` 時，系統應回傳 "Model selected: claude-3-opus-20240229. Placeholder not implemented."
AC-029-02：執行 `ommd --fallback-model "claude-3-sonnet-20240229,claude-3-haiku-20240307" --print "test"` 時，系統應回傳 "Fallback model(s): claude-3-sonnet-20240229,claude-3-haiku-20240307. Placeholder not implemented."
