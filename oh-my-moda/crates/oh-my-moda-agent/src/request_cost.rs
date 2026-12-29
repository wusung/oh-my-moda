//! 把端點回報的用量換成計價用的用量（D-238）。

use oh_my_moda_config::price_table::ModelUsage;
use oh_my_moda_model::traits::Usage;

/// 一次請求的計價用量。快取寫入沒有細分時全部以 5 分鐘計。
pub fn request_usage(usage: &Usage) -> ModelUsage {
    ModelUsage {
        input_tokens: usage.input_tokens,
        output_tokens: usage.output_tokens,
        cache_read_tokens: usage.cache_read_input_tokens,
        cache_write_tokens: usage.cache_creation_input_tokens,
        cache_write_1h_tokens: usage.cache_creation.ephemeral_1h_input_tokens.min(usage.cache_creation_input_tokens),
        long_prompt: None,
    }
}
