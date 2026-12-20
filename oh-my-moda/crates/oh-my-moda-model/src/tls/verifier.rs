//! 套用 REQ-255 CA 憑證政策的 rustls `ServerCertVerifier`。
//!
//! 做法：
//! 1. 載入信任錨時以 [`policy::check`] 過濾：不合格的 root 不進信任庫（FR-255-01、03），
//!    另存起來只供錯誤說明；
//! 2. 標準驗證（鏈、名稱、時效、簽章）交給 rustls 的 `WebPkiServerVerifier`，
//!    它已拒絕無 CA 旗標或 EKU 不含 serverAuth 的中繼（FR-255-02、03）；
//! 3. 標準驗證通過後，以 webpki 重建鏈並用 `verify_path` 回呼檢查實際路徑上的中繼
//!    （補 webpki 不檢查的 keyUsage keyCertSign）；
//! 4. 驗證失敗時，若鏈能接到被排除的 root、或伺服器送來的中繼不合格，
//!    改回報 [`CertPolicyError`]（訊息含 `certificate is not a CA`／
//!    `certificate not valid for this usage`），不吞成泛用錯誤。

use std::cell::RefCell;
use std::sync::Arc;

use rustls::client::WebPkiServerVerifier;
use rustls::client::danger::{HandshakeSignatureValid, ServerCertVerified, ServerCertVerifier};
use rustls::crypto::{
    CryptoProvider, WebPkiSupportedAlgorithms, verify_tls12_signature, verify_tls13_signature,
};
use rustls::pki_types::{CertificateDer, ServerName, TrustAnchor, UnixTime};
use rustls::{
    CertificateError, DigitallySignedStruct, Error, OtherError, RootCertStore, SignatureScheme,
};
use webpki::{EndEntityCert, KeyUsage, VerifiedPath};

use super::policy::{self, CertPolicyError, CertRole};

#[derive(Debug)]
pub(super) struct CaPolicyVerifier {
    /// 只含合格 root 的標準驗證器；沒有任何合格 root 時為 `None`。
    inner: Option<Arc<WebPkiServerVerifier>>,
    accepted: Vec<TrustAnchor<'static>>,
    rejected_anchors: Vec<TrustAnchor<'static>>,
    /// 與 `rejected_anchors` 同序。
    rejected_errors: Vec<CertPolicyError>,
    algs: WebPkiSupportedAlgorithms,
}

impl CaPolicyVerifier {
    pub(super) fn new(roots: Vec<CertificateDer<'static>>, provider: Arc<CryptoProvider>) -> Self {
        let mut store = RootCertStore::empty();
        let mut rejected_anchors = Vec::new();
        let mut rejected_errors = Vec::new();
        for der in roots {
            match policy::check(der.as_ref(), CertRole::Root) {
                Ok(()) => {
                    let _ = store.add(der);
                }
                Err(error) => {
                    if let Ok(anchor) = webpki::anchor_from_trusted_cert(&der) {
                        rejected_anchors.push(anchor.to_owned());
                        rejected_errors.push(error);
                    }
                }
            }
        }
        let accepted = store.roots.clone();
        let algs = provider.signature_verification_algorithms;
        let inner = WebPkiServerVerifier::builder_with_provider(Arc::new(store), provider)
            .build()
            .ok();
        Self {
            inner,
            accepted,
            rejected_anchors,
            rejected_errors,
            algs,
        }
    }

    /// 標準驗證通過後，確認實際路徑上的中繼都合格。
    fn check_issuers(
        &self,
        end_entity: &CertificateDer<'_>,
        intermediates: &[CertificateDer<'_>],
        now: UnixTime,
    ) -> Result<(), Error> {
        let cert = EndEntityCert::try_from(end_entity)
            .map_err(|e| Error::InvalidCertificate(CertificateError::Other(OtherError(Arc::new(e)))))?;
        let found: RefCell<Option<CertPolicyError>> = RefCell::new(None);
        let check_path = |path: &VerifiedPath<'_>| -> Result<(), webpki::Error> {
            for issuer in path.intermediate_certificates() {
                if let Err(e) = policy::check(issuer.der().as_ref(), CertRole::Intermediate) {
                    found.borrow_mut().get_or_insert(e);
                    return Err(webpki::Error::UnknownIssuer);
                }
            }
            Ok(())
        };
        let verified = cert.verify_for_usage(
            self.algs.all,
            &self.accepted,
            intermediates,
            now,
            KeyUsage::server_auth(),
            None,
            Some(&check_path),
        );
        match (verified, found.into_inner()) {
            (Ok(_), _) => Ok(()),
            (Err(_), Some(policy_err)) => Err(policy_error(policy_err)),
            (Err(e), None) => Err(Error::InvalidCertificate(CertificateError::Other(
                OtherError(Arc::new(e)),
            ))),
        }
    }

    /// 標準驗證失敗時，若原因是 CA 憑證政策，改回報政策錯誤。
    fn explain(
        &self,
        err: Error,
        end_entity: &CertificateDer<'_>,
        intermediates: &[CertificateDer<'_>],
        now: UnixTime,
    ) -> Error {
        let chain_related = matches!(
            &err,
            Error::InvalidCertificate(
                CertificateError::UnknownIssuer
                    | CertificateError::InvalidPurpose
                    | CertificateError::InvalidPurposeContext { .. }
                    | CertificateError::Other(_)
            )
        );
        if !chain_related {
            return err;
        }
        let Ok(cert) = EndEntityCert::try_from(end_entity) else {
            return err;
        };
        if let Some(root_err) = self.rejected_root_for(&cert, intermediates, now) {
            return policy_error(root_err);
        }
        for der in intermediates {
            if let Err(e) = policy::check(der.as_ref(), CertRole::Intermediate) {
                return policy_error(e);
            }
        }
        err
    }

    /// 鏈若能接到被排除的 root，回傳該 root 的不合格原因。
    fn rejected_root_for(
        &self,
        cert: &EndEntityCert<'_>,
        intermediates: &[CertificateDer<'_>],
        now: UnixTime,
    ) -> Option<CertPolicyError> {
        if self.rejected_anchors.is_empty() {
            return None;
        }
        let path = cert
            .verify_for_usage(
                self.algs.all,
                &self.rejected_anchors,
                intermediates,
                now,
                KeyUsage::server_auth(),
                None,
                None,
            )
            .ok()?;
        let anchor = path.anchor();
        self.rejected_anchors
            .iter()
            .position(|a| {
                a.subject == anchor.subject
                    && a.subject_public_key_info == anchor.subject_public_key_info
            })
            .map(|i| self.rejected_errors[i].clone())
    }
}

fn policy_error(e: CertPolicyError) -> Error {
    Error::InvalidCertificate(CertificateError::Other(OtherError(Arc::new(e))))
}

impl ServerCertVerifier for CaPolicyVerifier {
    fn verify_server_cert(
        &self,
        end_entity: &CertificateDer<'_>,
        intermediates: &[CertificateDer<'_>],
        server_name: &ServerName<'_>,
        ocsp_response: &[u8],
        now: UnixTime,
    ) -> Result<ServerCertVerified, Error> {
        let verified = match &self.inner {
            Some(inner) => inner.verify_server_cert(
                end_entity,
                intermediates,
                server_name,
                ocsp_response,
                now,
            ),
            None => Err(Error::InvalidCertificate(CertificateError::UnknownIssuer)),
        };
        match verified {
            Ok(ok) => {
                self.check_issuers(end_entity, intermediates, now)?;
                Ok(ok)
            }
            Err(err) => Err(self.explain(err, end_entity, intermediates, now)),
        }
    }

    fn verify_tls12_signature(
        &self,
        message: &[u8],
        cert: &CertificateDer<'_>,
        dss: &DigitallySignedStruct,
    ) -> Result<HandshakeSignatureValid, Error> {
        verify_tls12_signature(message, cert, dss, &self.algs)
    }

    fn verify_tls13_signature(
        &self,
        message: &[u8],
        cert: &CertificateDer<'_>,
        dss: &DigitallySignedStruct,
    ) -> Result<HandshakeSignatureValid, Error> {
        verify_tls13_signature(message, cert, dss, &self.algs)
    }

    fn supported_verify_schemes(&self) -> Vec<SignatureScheme> {
        self.algs.supported_schemes()
    }
}
