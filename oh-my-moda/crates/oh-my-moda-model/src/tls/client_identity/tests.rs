use std::path::Path;
use std::sync::Arc;

use pkcs5::pbes2::Parameters;
use rcgen::{Certificate, CertificateParams, IsCa, KeyPair, KeyUsagePurpose};
use rustls::client::ResolvesClientCert;
use rustls::pki_types::PrivateKeyDer;
use rustls::sign::CertifiedKey;

use super::*;

fn make_cert_and_key() -> (Certificate, KeyPair) {
    let mut params = CertificateParams::new(vec!["localhost".to_string()]).unwrap();
    params.is_ca = IsCa::NoCa;
    params.key_usages = vec![KeyUsagePurpose::DigitalSignature, KeyUsagePurpose::KeyEncipherment];
    let key = KeyPair::generate().unwrap();
    let cert = params.self_signed(&key).unwrap();
    (cert, key)
}

fn cert_pem(cert: &Certificate) -> Vec<u8> {
    cert.pem().as_bytes().to_vec()
}

fn key_pem_unencrypted(key: &KeyPair) -> Vec<u8> {
    key.serialize_pem().as_bytes().to_vec()
}

fn env_none() -> impl Fn(&str) -> Option<std::ffi::OsString> {
    |_| None
}

fn loaded_cert(identity: &ClientIdentity) -> Arc<CertifiedKey> {
    identity.state.read().unwrap().current.as_ref().unwrap().key.clone()
}

#[test]
fn no_env_returns_none() {
    let id = ClientIdentity::load(env_none(), |_| Ok(Vec::new()));
    assert!(id.is_none());
}

#[test]
fn both_blank_returns_none() {
    let env = |name: &str| {
        if name == CERT_ENV || name == KEY_ENV {
            Some(std::ffi::OsString::from("   "))
        } else {
            None
        }
    };
    let id = ClientIdentity::load(env, |_| Ok(Vec::new()));
    assert!(id.is_none());
}

#[test]
fn cert_and_unencrypted_key_usable() {
    let (cert, key) = make_cert_and_key();
    let id = ClientIdentity::load(
        |name| {
            if name == CERT_ENV {
                Some(std::ffi::OsString::from("/cert.pem"))
            } else if name == KEY_ENV {
                Some(std::ffi::OsString::from("/key.pem"))
            } else {
                None
            }
        },
        |path| {
            if path == Path::new("/cert.pem") {
                Ok(cert_pem(&cert))
            } else {
                Ok(key_pem_unencrypted(&key))
            }
        },
    );
    let id = id.unwrap();
    assert!(id.problem().is_none());
    assert!(id.has_certs());
    assert!(loaded_cert(&id).keys_match().is_ok());
}

#[test]
fn cert_and_unencrypted_key_with_passphrase_usable() {
    let (cert, key) = make_cert_and_key();
    let id = ClientIdentity::load(
        |name| {
            if name == CERT_ENV {
                Some(std::ffi::OsString::from("/cert.pem"))
            } else if name == KEY_ENV {
                Some(std::ffi::OsString::from("/key.pem"))
            } else if name == PASSPHRASE_ENV {
                Some(std::ffi::OsString::from("some-passphrase"))
            } else {
                None
            }
        },
        |path| {
            if path == Path::new("/cert.pem") {
                Ok(cert_pem(&cert))
            } else {
                Ok(key_pem_unencrypted(&key))
            }
        },
    );
    let id = id.unwrap();
    assert!(id.problem().is_none());
    assert!(id.has_certs());
}

#[test]
fn cert_and_key_in_same_file_usable() {
    let (cert, key) = make_cert_and_key();
    let mut combined = cert_pem(&cert);
    combined.extend_from_slice(&key_pem_unencrypted(&key));
    let id = ClientIdentity::load(
        |name| {
            if name == CERT_ENV || name == KEY_ENV {
                Some(std::ffi::OsString::from("/combined.pem"))
            } else {
                None
            }
        },
        |path| {
            if path == Path::new("/combined.pem") {
                Ok(combined.clone())
            } else {
                Ok(Vec::new())
            }
        },
    );
    let id = id.unwrap();
    assert!(id.problem().is_none());
    assert!(id.has_certs());
}

#[test]
fn encrypted_key_with_correct_password_usable() {
    let (cert, key) = make_cert_and_key();
    let der = key.serialize_der();
    let encrypted_pem = encrypt_pkcs8_pem(&der, "correct-password");
    let id = ClientIdentity::load(
        |name| {
            if name == CERT_ENV {
                Some(std::ffi::OsString::from("/cert.pem"))
            } else if name == KEY_ENV {
                Some(std::ffi::OsString::from("/key.pem"))
            } else if name == PASSPHRASE_ENV {
                Some(std::ffi::OsString::from("correct-password"))
            } else {
                None
            }
        },
        |path| {
            if path == Path::new("/cert.pem") {
                Ok(cert_pem(&cert))
            } else {
                Ok(encrypted_pem.clone())
            }
        },
    );
    let id = id.unwrap();
    assert!(id.problem().is_none());
    assert!(id.has_certs());
}

#[test]
fn encrypted_key_with_bag_attributes_and_password_usable() {
    let (cert, key) = make_cert_and_key();
    let der = key.serialize_der();
    let encrypted_pem = encrypt_pkcs8_pem(&der, "correct-password");
    let mut pem_with_bag = b"Bag Attributes\n    localKeyName: test\n".to_vec();
    pem_with_bag.extend_from_slice(&encrypted_pem);
    let id = ClientIdentity::load(
        |name| {
            if name == CERT_ENV {
                Some(std::ffi::OsString::from("/cert.pem"))
            } else if name == KEY_ENV {
                Some(std::ffi::OsString::from("/key.pem"))
            } else if name == PASSPHRASE_ENV {
                Some(std::ffi::OsString::from("correct-password"))
            } else {
                None
            }
        },
        |path| {
            if path == Path::new("/cert.pem") {
                Ok(cert_pem(&cert))
            } else {
                Ok(pem_with_bag.clone())
            }
        },
    );
    let id = id.unwrap();
    assert!(id.problem().is_none());
    assert!(id.has_certs());
}

#[test]
fn only_cert_set() {
    let (cert, _) = make_cert_and_key();
    let id = ClientIdentity::load(
        |name| {
            if name == CERT_ENV {
                Some(std::ffi::OsString::from("/cert.pem"))
            } else {
                None
            }
        },
        |_| Ok(cert_pem(&cert)),
    );
    assert!(id.is_none());
}

#[test]
fn only_key_set() {
    let (_, key) = make_cert_and_key();
    let id = ClientIdentity::load(
        |name| {
            if name == KEY_ENV {
                Some(std::ffi::OsString::from("/key.pem"))
            } else {
                None
            }
        },
        |_| Ok(key_pem_unencrypted(&key)),
    );
    assert!(id.is_none());
}

#[test]
fn cert_file_unreadable() {
    let id = ClientIdentity::load(
        |name| {
            if name == CERT_ENV {
                Some(std::ffi::OsString::from("/cert.pem"))
            } else if name == KEY_ENV {
                Some(std::ffi::OsString::from("/key.pem"))
            } else {
                None
            }
        },
        |path| {
            if path == Path::new("/cert.pem") {
                Err(std::io::Error::new(std::io::ErrorKind::NotFound, "no such file"))
            } else {
                Ok(Vec::new())
            }
        },
    );
    let id = id.unwrap();
    assert_eq!(
        id.problem(),
        Some("CLAUDE_CODE_CLIENT_CERT: could not read /cert.pem: no such file".to_string())
    );
    assert!(!id.has_certs());
    assert!(problem_contains_no_secret(&id, ""));
}

#[test]
fn no_pem_certificate_in_cert_file() {
    let id = ClientIdentity::load(
        |name| {
            if name == CERT_ENV {
                Some(std::ffi::OsString::from("/cert.pem"))
            } else if name == KEY_ENV {
                Some(std::ffi::OsString::from("/key.pem"))
            } else {
                None
            }
        },
        |path| {
            if path == Path::new("/cert.pem") {
                Ok(b"not a certificate".to_vec())
            } else {
                Ok(Vec::new())
            }
        },
    );
    let id = id.unwrap();
    assert_eq!(
        id.problem(),
        Some("CLAUDE_CODE_CLIENT_CERT: no PEM certificate in /cert.pem".to_string())
    );
    assert!(!id.has_certs());
    assert!(problem_contains_no_secret(&id, ""));
}

#[test]
fn no_usable_private_key_in_key_file() {
    let (cert, _) = make_cert_and_key();
    let id = ClientIdentity::load(
        |name| {
            if name == CERT_ENV {
                Some(std::ffi::OsString::from("/cert.pem"))
            } else if name == KEY_ENV {
                Some(std::ffi::OsString::from("/key.pem"))
            } else {
                None
            }
        },
        |path| {
            if path == Path::new("/cert.pem") {
                Ok(cert_pem(&cert))
            } else {
                Ok(b"not a key".to_vec())
            }
        },
    );
    let id = id.unwrap();
    assert_eq!(
        id.problem(),
        Some("CLAUDE_CODE_CLIENT_KEY: no usable PEM private key in /key.pem".to_string())
    );
    assert!(!id.has_certs());
    assert!(problem_contains_no_secret(&id, ""));
}

#[test]
fn encrypted_key_without_passphrase() {
    let (cert, key) = make_cert_and_key();
    let der = key.serialize_der();
    let encrypted_pem = encrypt_pkcs8_pem(&der, "secret");
    let id = ClientIdentity::load(
        |name| {
            if name == CERT_ENV {
                Some(std::ffi::OsString::from("/cert.pem"))
            } else if name == KEY_ENV {
                Some(std::ffi::OsString::from("/key.pem"))
            } else {
                None
            }
        },
        |path| {
            if path == Path::new("/cert.pem") {
                Ok(cert_pem(&cert))
            } else {
                Ok(encrypted_pem.clone())
            }
        },
    );
    let id = id.unwrap();
    assert_eq!(
        id.problem(),
        Some(format!("CLAUDE_CODE_CLIENT_KEY: /key.pem is encrypted; set {PASSPHRASE_ENV}"))
    );
    assert!(!id.has_certs());
    assert!(problem_contains_no_secret(&id, "secret"));
}

#[test]
fn encrypted_key_wrong_passphrase() {
    let (cert, key) = make_cert_and_key();
    let der = key.serialize_der();
    let encrypted_pem = encrypt_pkcs8_pem(&der, "correct-password");
    let id = ClientIdentity::load(
        |name| {
            if name == CERT_ENV {
                Some(std::ffi::OsString::from("/cert.pem"))
            } else if name == KEY_ENV {
                Some(std::ffi::OsString::from("/key.pem"))
            } else if name == PASSPHRASE_ENV {
                Some(std::ffi::OsString::from("wrong-password"))
            } else {
                None
            }
        },
        |path| {
            if path == Path::new("/cert.pem") {
                Ok(cert_pem(&cert))
            } else {
                Ok(encrypted_pem.clone())
            }
        },
    );
    let id = id.unwrap();
    assert_eq!(
        id.problem(),
        Some(format!(
            "CLAUDE_CODE_CLIENT_KEY: could not decrypt /key.pem; check {PASSPHRASE_ENV}"
        ))
    );
    assert!(!id.has_certs());
    let problem = id.problem().unwrap();
    assert!(!problem.contains("correct-password"));
    assert!(!problem.contains("wrong-password"));
    assert!(problem_contains_no_secret(&id, "wrong-password"));
}

#[test]
fn cert_and_key_do_not_match() {
    let (cert1, key1) = make_cert_and_key();
    let (_, key2) = make_cert_and_key();
    let id = ClientIdentity::load(
        |name| {
            if name == CERT_ENV {
                Some(std::ffi::OsString::from("/cert.pem"))
            } else if name == KEY_ENV {
                Some(std::ffi::OsString::from("/key.pem"))
            } else {
                None
            }
        },
        |path| {
            if path == Path::new("/cert.pem") {
                Ok(cert_pem(&cert1))
            } else {
                Ok(key_pem_unencrypted(&key2))
            }
        },
    );
    let id = id.unwrap();
    assert_eq!(
        id.problem(),
        Some("CLAUDE_CODE_CLIENT_CERT and CLAUDE_CODE_CLIENT_KEY do not match".to_string())
    );
    assert!(!id.has_certs());
}

#[test]
fn reload_same_content_no_change() {
    let (cert, key) = make_cert_and_key();
    let id = ClientIdentity::load(
        |name| {
            if name == CERT_ENV {
                Some(std::ffi::OsString::from("/cert.pem"))
            } else if name == KEY_ENV {
                Some(std::ffi::OsString::from("/key.pem"))
            } else {
                None
            }
        },
        |path| {
            if path == Path::new("/cert.pem") {
                Ok(cert_pem(&cert))
            } else {
                Ok(key_pem_unencrypted(&key))
            }
        },
    )
    .unwrap();
    let before = loaded_cert(&id);
    assert!(!id.reload(|path| {
        if path == Path::new("/cert.pem") {
            Ok(cert_pem(&cert))
        } else {
            Ok(key_pem_unencrypted(&key))
        }
    }));
    assert!(Arc::ptr_eq(&before, &loaded_cert(&id)));
    assert!(id.problem().is_none());
}

#[test]
fn reload_new_keypair_changes() {
    let (cert1, key1) = make_cert_and_key();
    let (cert2, key2) = make_cert_and_key();
    let id = ClientIdentity::load(
        |name| {
            if name == CERT_ENV {
                Some(std::ffi::OsString::from("/cert.pem"))
            } else if name == KEY_ENV {
                Some(std::ffi::OsString::from("/key.pem"))
            } else {
                None
            }
        },
        |path| {
            if path == Path::new("/cert.pem") {
                Ok(cert_pem(&cert1))
            } else {
                Ok(key_pem_unencrypted(&key1))
            }
        },
    )
    .unwrap();
    let before = loaded_cert(&id);
    assert!(id.reload(|path| {
        if path == Path::new("/cert.pem") {
            Ok(cert_pem(&cert2))
        } else {
            Ok(key_pem_unencrypted(&key2))
        }
    }));
    let after = loaded_cert(&id);
    assert!(!Arc::ptr_eq(&before, &after));
    assert!(id.problem().is_none());
}

#[test]
fn reload_only_cert_changes_no_change() {
    let (cert1, key) = make_cert_and_key();
    let cert2 = CertificateParams::new(vec!["localhost".to_string()]).unwrap();
    let cert2 = cert2.self_signed(&KeyPair::generate().unwrap()).unwrap();
    let id = ClientIdentity::load(
        |name| {
            if name == CERT_ENV {
                Some(std::ffi::OsString::from("/cert.pem"))
            } else if name == KEY_ENV {
                Some(std::ffi::OsString::from("/key.pem"))
            } else {
                None
            }
        },
        |path| {
            if path == Path::new("/cert.pem") {
                Ok(cert_pem(&cert1))
            } else {
                Ok(key_pem_unencrypted(&key))
            }
        },
    )
    .unwrap();
    let before = loaded_cert(&id);
    assert!(!id.reload(|path| {
        if path == Path::new("/cert.pem") {
            Ok(cert_pem(&cert2))
        } else {
            Ok(key_pem_unencrypted(&key))
        }
    }));
    assert!(Arc::ptr_eq(&before, &loaded_cert(&id)));
    assert!(id.problem().is_none());
}

#[test]
fn reload_file_gone_keeps_original() {
    let (cert, key) = make_cert_and_key();
    let id = ClientIdentity::load(
        |name| {
            if name == CERT_ENV {
                Some(std::ffi::OsString::from("/cert.pem"))
            } else if name == KEY_ENV {
                Some(std::ffi::OsString::from("/key.pem"))
            } else {
                None
            }
        },
        |path| {
            if path == Path::new("/cert.pem") {
                Ok(cert_pem(&cert))
            } else {
                Ok(key_pem_unencrypted(&key))
            }
        },
    )
    .unwrap();
    let before = loaded_cert(&id);
    assert!(!id.reload(|_| {
        Err(std::io::Error::new(std::io::ErrorKind::NotFound, "gone"))
    }));
    assert!(Arc::ptr_eq(&before, &loaded_cert(&id)));
    assert!(id.problem().is_none());
}

#[test]
fn reload_fixes_problem() {
    let (cert, key) = make_cert_and_key();
    let id = ClientIdentity::load(
        |name| {
            if name == CERT_ENV {
                Some(std::ffi::OsString::from("/cert.pem"))
            } else if name == KEY_ENV {
                Some(std::ffi::OsString::from("/key.pem"))
            } else {
                None
            }
        },
        |path| {
            if path == Path::new("/cert.pem") {
                Ok(b"not a cert".to_vec())
            } else {
                Ok(key_pem_unencrypted(&key))
            }
        },
    )
    .unwrap();
    assert!(id.problem().is_some());
    assert!(!id.has_certs());

    assert!(id.reload(|path| {
        if path == Path::new("/cert.pem") {
            Ok(cert_pem(&cert))
        } else {
            Ok(key_pem_unencrypted(&key))
        }
    }));
    assert!(id.problem().is_none());
    assert!(id.has_certs());
}

#[test]
fn debug_and_summary_do_not_leak_secret() {
    let (cert, key) = make_cert_and_key();
    let der = key.serialize_der();
    let encrypted_pem = encrypt_pkcs8_pem(&der, "super-secret-password");
    let id = ClientIdentity::load(
        |name| {
            if name == CERT_ENV {
                Some(std::ffi::OsString::from("/cert.pem"))
            } else if name == KEY_ENV {
                Some(std::ffi::OsString::from("/key.pem"))
            } else if name == PASSPHRASE_ENV {
                Some(std::ffi::OsString::from("super-secret-password"))
            } else {
                None
            }
        },
        |path| {
            if path == Path::new("/cert.pem") {
                Ok(cert_pem(&cert))
            } else {
                Ok(encrypted_pem.clone())
            }
        },
    )
    .unwrap();

    let debug_str = format!("{id:?}");
    assert!(!debug_str.contains("super-secret-password"));
    assert!(!debug_str.contains(String::from_utf8_lossy(&encrypted_pem).as_ref()));

    let summary = client_identity_summary();
    let summary_text = summary.join("\n");
    assert!(!summary_text.contains("super-secret-password"));
    assert!(!summary_text.contains(String::from_utf8_lossy(&encrypted_pem).as_ref()));
    assert!(summary_text.contains("/cert.pem"));
    assert!(summary_text.contains("/key.pem"));
}

#[test]
fn encrypted_key_problem_contains_no_secret() {
    let (cert, key) = make_cert_and_key();
    let der = key.serialize_der();
    let encrypted_pem = encrypt_pkcs8_pem(&der, "not-for-repo-9f3a");
    let id = ClientIdentity::load(
        |name| {
            if name == CERT_ENV {
                Some(std::ffi::OsString::from("/cert.pem"))
            } else if name == KEY_ENV {
                Some(std::ffi::OsString::from("/key.pem"))
            } else {
                None
            }
        },
        |path| {
            if path == Path::new("/cert.pem") {
                Ok(cert_pem(&cert))
            } else {
                Ok(encrypted_pem.clone())
            }
        },
    )
    .unwrap();
    assert!(problem_contains_no_secret(&id, "not-for-repo-9f3a"));
}

fn problem_contains_no_secret(identity: &ClientIdentity, password: &str) -> bool {
    let problem = identity.problem().unwrap_or_default();
    password.is_empty() || !problem.contains(password)
}

/// 以 PKCS#8 PBKDF2-SHA256 + AES-256-CBC 加密私鑰 DER，回傳 PEM bytes（與 `openssl pkcs8 -topk8` 預設相同）。
fn encrypt_pkcs8_pem(key_der: &[u8], password: &str) -> Vec<u8> {
    let pki = pkcs8::PrivateKeyInfo::try_from(key_der).expect("PKCS#8 DER should parse");
    let params = Parameters::pbkdf2_sha256_aes256cbc(10000, b"saltysalt", &[0u8; 16])
        .expect("pbkdf2 params should build");
    let encrypted = pki
        .encrypt_with_params(params, password.as_bytes())
        .expect("encryption should work");
    let pem = encrypted
        .to_pem("ENCRYPTED PRIVATE KEY", Default::default())
        .expect("pem encoding should work");
    pem.as_bytes().to_vec()
}

#[test]
fn resolve_returns_current() {
    let (cert, key) = make_cert_and_key();
    let id = ClientIdentity::load(
        |name| {
            if name == CERT_ENV {
                Some(std::ffi::OsString::from("/cert.pem"))
            } else if name == KEY_ENV {
                Some(std::ffi::OsString::from("/key.pem"))
            } else {
                None
            }
        },
        |path| {
            if path == Path::new("/cert.pem") {
                Ok(cert_pem(&cert))
            } else {
                Ok(key_pem_unencrypted(&key))
            }
        },
    )
    .unwrap();
    let resolved = id.resolve(&[], &[]);
    assert!(resolved.is_some());
    assert!(Arc::ptr_eq(&resolved.unwrap(), &loaded_cert(&id)));
    assert!(id.has_certs());
}
