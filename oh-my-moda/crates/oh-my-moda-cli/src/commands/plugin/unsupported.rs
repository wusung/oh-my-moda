//! D-263（REQ-331 FR-331-01、02、20）：尚未支援的外掛子命令。不查詢外掛、不載入任何東西。

/// 說明 `ommd plugin <command>` 尚未支援並以結束碼 1 結束；`alternative` 為替代做法，沒有就不提。
pub(super) fn exit(command: &str, alternative: Option<&str>) -> ! {
    let hint = alternative.map(|a| format!("；{a}")).unwrap_or_default();
    eprintln!("Error: PLG_NOT_SUPPORTED 'ommd plugin {command}' 尚未支援，沒有執行任何動作{hint}");
    std::process::exit(1);
}
