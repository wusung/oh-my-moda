/// ommd 不會自動安裝相依的外掛，因此沒有可移除的項目（D-263、REQ-331 FR-331-20）。
pub(crate) fn run() {
    println!("沒有可移除的項目：ommd 不會自動安裝相依的外掛。要移除已安裝的外掛，請執行 ommd plugin uninstall <名稱>");
}
