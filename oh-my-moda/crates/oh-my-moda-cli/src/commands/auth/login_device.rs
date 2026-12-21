use oh_my_moda_agent::device_code_flow::DeviceCodeFlowHandler;
use oh_my_moda_config::settings::Settings;
use std::process;
use std::sync::Arc;

/// `ommd auth login --method device`：IdP 設備碼登入（REQ-252 FR-252-02／03）。
pub(crate) async fn run() {
    let settings = match Settings::load() {
        Ok(s) => s,
        Err(e) => {
            eprintln!("Error: 載入設定失敗：{e}");
            process::exit(1);
        }
    };
    let handler = DeviceCodeFlowHandler::new(Arc::new(settings));
    match handler.run().await {
        Ok(()) => println!("已登入提供者 'moda'（方式：device）"),
        Err(e) => {
            eprintln!("Error: 裝置碼登入失敗：{e}");
            process::exit(1);
        }
    }
}
