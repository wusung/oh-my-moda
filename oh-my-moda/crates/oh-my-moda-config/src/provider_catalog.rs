//! 內建供應商型錄（REQ-325、SA-369）。資料由 `scripts/py/provider_catalog.py` 產生，壓縮後內嵌；
//! 第一次呼叫時才解壓與解析，一般啟動不碰它。名稱與網址是外部資料，顯示前仍要過濾控制字元。

use serde::Deserialize;
use std::collections::BTreeMap;
use std::io::Read;
use std::sync::OnceLock;

/// models.dev 的 MIT 授權全文。
pub const LICENSE: &str = include_str!("../data/provider-catalog/LICENSE");

const EMBEDDED: &[u8] = include_bytes!(concat!(env!("OUT_DIR"), "/provider-catalog.gz"));

#[derive(Debug, Deserialize)]
pub struct Meta {
    pub date: String,
    pub source: String,
    pub sha256: String,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum Group {
    Cloud,
    Local,
}

#[derive(Debug, Deserialize)]
pub struct Provider {
    pub id: String,
    pub name: String,
    pub group: Group,
    pub verified: bool,
    #[serde(rename = "baseURL")]
    pub base_url: String,
    pub api: String,
    pub doc: String,
    pub env: Vec<String>,
    #[serde(deserialize_with = "models_by_id")]
    pub models: BTreeMap<String, Model>,
}

/// 價格依序為 input、output、cache read、cache write（每百萬 token 美元）。
pub type Price = [Option<f64>; 4];

#[derive(Debug, Deserialize)]
pub struct Model {
    pub name: Option<String>,
    pub context: Option<u32>,
    pub output: Option<u32>,
    #[serde(default)]
    pub image: bool,
    /// `None`＝不支援推理。
    pub effort: Option<Vec<String>>,
    pub price: Option<Price>,
    /// (超過此 token 數, 該級價格)。
    #[serde(default, deserialize_with = "tiers")]
    pub tiers: Vec<(u64, Price)>,
}

struct Catalog {
    meta: Meta,
    providers: Vec<Provider>,
}

pub fn meta() -> &'static Meta {
    &catalog().meta
}

/// 依快照順序（選單順序的依據）。
pub fn providers() -> &'static [Provider] {
    &catalog().providers
}

pub fn get(id: &str) -> Option<&'static Provider> {
    providers().iter().find(|p| p.id == id)
}

fn catalog() -> &'static Catalog {
    static CATALOG: OnceLock<Catalog> = OnceLock::new();
    // 內嵌資料由單元測試保證可解析；損壞代表建置有問題。
    CATALOG.get_or_init(|| parse(&text()).unwrap_or_else(|e| panic!("provider catalog is corrupt: {e}")))
}

fn text() -> String {
    test_text().unwrap_or_else(|| {
        let mut text = String::new();
        let read = flate2::read::GzDecoder::new(EMBEDDED).read_to_string(&mut text);
        read.unwrap_or_else(|e| panic!("provider catalog is corrupt: {e}"));
        text
    })
}

#[cfg(feature = "test-provider-catalog")]
fn test_text() -> Option<String> {
    let path = std::env::var_os("OMMD_TEST_PROVIDER_CATALOG")?;
    Some(std::fs::read_to_string(path).unwrap_or_else(|e| panic!("provider catalog is corrupt: {e}")))
}

#[cfg(not(feature = "test-provider-catalog"))]
fn test_text() -> Option<String> {
    None
}

/// 第 1 行是中繼資料，之後一行一個供應商。
fn parse(text: &str) -> Result<Catalog, serde_json::Error> {
    let mut lines = text.lines();
    let meta = serde_json::from_str(lines.next().unwrap_or_default())?;
    let providers = lines.map(serde_json::from_str).collect::<Result<_, _>>()?;
    Ok(Catalog { meta, providers })
}

fn models_by_id<'de, D: serde::Deserializer<'de>>(input: D) -> Result<BTreeMap<String, Model>, D::Error> {
    #[derive(Deserialize)]
    struct Entry {
        id: String,
        #[serde(flatten)]
        model: Model,
    }
    let entries = Vec::<Entry>::deserialize(input)?;
    Ok(entries.into_iter().map(|e| (e.id, e.model)).collect())
}

fn tiers<'de, D: serde::Deserializer<'de>>(input: D) -> Result<Vec<(u64, Price)>, D::Error> {
    type Row = (u64, Option<f64>, Option<f64>, Option<f64>, Option<f64>);
    let rows = Vec::<Row>::deserialize(input)?;
    Ok(rows.into_iter().map(|r| (r.0, [r.1, r.2, r.3, r.4])).collect())
}

#[cfg(test)]
mod tests;
