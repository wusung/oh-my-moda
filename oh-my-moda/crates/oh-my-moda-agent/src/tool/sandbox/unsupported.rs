//! 尚未支援沙箱的平台；`availability` 一律回報不可用，所以不會執行到這裡。

use super::availability::Availability;
use crate::tool::bash::Finished;
use oh_my_moda_config::settings::sandbox::SandboxSettings;

pub struct SandboxRun(std::convert::Infallible);

impl SandboxRun {
    pub(crate) fn finish(self, _output: &Finished) -> Option<String> {
        match self.0 {}
    }
}

pub(super) fn fix_paths(_: &SandboxSettings) {}

pub(super) fn prepare(_: &Availability, _: &str, _: &SandboxSettings, _: oh_my_moda_config::settings::PermissionMode, _: Option<super::judge::Judge>, _: super::consent::Consent) -> anyhow::Result<(std::process::Command, SandboxRun)> {
    anyhow::bail!("這個平台尚未支援沙箱")
}
