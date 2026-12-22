//! Algorithm preference lists (PuTTY's SSH > Kex / Cipher / Host keys).
//!
//! russh's algorithm `Name` types cannot be built from arbitrary strings, so
//! each supported algorithm is listed here with its constant. Entries flagged
//! `weak` sit below the "warn below here" line in the UI and are disabled by
//! default.

use std::borrow::Cow;

use russh::keys::key;
use russh::{cipher, compression, kex, mac, Preferred};
use serde_json::{json, Value};

use crate::models::options::{AlgorithmEntry, AlgorithmOptions};

pub struct Algo<N: 'static> {
    pub name: N,
    pub label: &'static str,
    pub weak: bool,
}

macro_rules! algo {
    ($n:expr, $label:expr) => {
        Algo { name: $n, label: $label, weak: false }
    };
    ($n:expr, $label:expr, weak) => {
        Algo { name: $n, label: $label, weak: true }
    };
}

pub static KEX: &[Algo<kex::Name>] = &[
    algo!(kex::CURVE25519, "Curve25519 (curve25519-sha256)"),
    algo!(kex::CURVE25519_PRE_RFC_8731, "Curve25519 (libssh.org name)"),
    algo!(kex::ECDH_SHA2_NISTP521, "ECDH NIST P-521"),
    algo!(kex::ECDH_SHA2_NISTP384, "ECDH NIST P-384"),
    algo!(kex::ECDH_SHA2_NISTP256, "ECDH NIST P-256"),
    algo!(kex::DH_G16_SHA512, "Diffie-Hellman group 16 (SHA-512)"),
    algo!(kex::DH_G14_SHA256, "Diffie-Hellman group 14 (SHA-256)"),
    algo!(kex::DH_G14_SHA1, "Diffie-Hellman group 14 (SHA-1)", weak),
    algo!(kex::DH_G1_SHA1, "Diffie-Hellman group 1 (SHA-1)", weak),
];

/// Protocol extension markers that always ride along with the kex list.
static KEX_EXTENSIONS: &[kex::Name] = &[
    kex::EXTENSION_SUPPORT_AS_CLIENT,
    kex::EXTENSION_OPENSSH_STRICT_KEX_AS_CLIENT,
];

pub static CIPHERS: &[Algo<cipher::Name>] = &[
    algo!(cipher::CHACHA20_POLY1305, "ChaCha20-Poly1305"),
    algo!(cipher::AES_256_GCM, "AES-256-GCM"),
    algo!(cipher::AES_256_CTR, "AES-256-CTR"),
    algo!(cipher::AES_192_CTR, "AES-192-CTR"),
    algo!(cipher::AES_128_CTR, "AES-128-CTR"),
    algo!(cipher::AES_256_CBC, "AES-256-CBC", weak),
    algo!(cipher::AES_192_CBC, "AES-192-CBC", weak),
    algo!(cipher::AES_128_CBC, "AES-128-CBC", weak),
    algo!(cipher::TRIPLE_DES_CBC, "Triple-DES-CBC", weak),
];

pub static MACS: &[Algo<mac::Name>] = &[
    algo!(mac::HMAC_SHA512_ETM, "HMAC-SHA-512 (ETM)"),
    algo!(mac::HMAC_SHA256_ETM, "HMAC-SHA-256 (ETM)"),
    algo!(mac::HMAC_SHA512, "HMAC-SHA-512"),
    algo!(mac::HMAC_SHA256, "HMAC-SHA-256"),
    algo!(mac::HMAC_SHA1_ETM, "HMAC-SHA-1 (ETM)", weak),
    algo!(mac::HMAC_SHA1, "HMAC-SHA-1", weak),
];

pub static HOST_KEYS: &[Algo<key::Name>] = &[
    algo!(key::ED25519, "Ed25519"),
    algo!(key::ECDSA_SHA2_NISTP521, "ECDSA NIST P-521"),
    algo!(key::ECDSA_SHA2_NISTP384, "ECDSA NIST P-384"),
    algo!(key::ECDSA_SHA2_NISTP256, "ECDSA NIST P-256"),
    algo!(key::RSA_SHA2_512, "RSA with SHA-512"),
    algo!(key::RSA_SHA2_256, "RSA with SHA-256"),
    algo!(key::SSH_RSA, "RSA with SHA-1 (ssh-rsa)", weak),
];

/// The default preference list: every algorithm, safe ones enabled.
pub fn default_entries<N: AsRef<str>>(table: &[Algo<N>]) -> Vec<AlgorithmEntry> {
    table
        .iter()
        .map(|a| AlgorithmEntry {
            name: a.name.as_ref().to_string(),
            enabled: !a.weak,
        })
        .collect()
}

/// Map the user's ordered list onto russh names. Unknown and disabled
/// entries are dropped; if nothing is left, the defaults are used so a
/// misconfiguration cannot make every connection fail outright.
fn pick<N: AsRef<str> + Copy>(table: &[Algo<N>], entries: &[AlgorithmEntry]) -> Vec<N> {
    let mut out: Vec<N> = Vec::new();
    for e in entries.iter().filter(|e| e.enabled) {
        if let Some(a) = table.iter().find(|a| a.name.as_ref() == e.name) {
            if !out.iter().any(|n| n.as_ref() == e.name) {
                out.push(a.name);
            }
        }
    }
    if out.is_empty() {
        out = table.iter().filter(|a| !a.weak).map(|a| a.name).collect();
    }
    out
}

pub fn build_preferred(opts: &AlgorithmOptions) -> Preferred {
    let mut kex_list = pick(KEX, &opts.kex);
    kex_list.extend_from_slice(KEX_EXTENSIONS);
    let compression_list: Vec<compression::Name> = if opts.compression {
        vec![compression::ZLIB_LEGACY, compression::ZLIB, compression::NONE]
    } else {
        vec![compression::NONE]
    };
    Preferred {
        kex: Cow::Owned(kex_list),
        key: Cow::Owned(pick(HOST_KEYS, &opts.host_key)),
        cipher: Cow::Owned(pick(CIPHERS, &opts.cipher)),
        mac: Cow::Owned(pick(MACS, &opts.mac)),
        compression: Cow::Owned(compression_list),
    }
}

fn catalog_list<N: AsRef<str>>(table: &[Algo<N>]) -> Value {
    Value::Array(
        table
            .iter()
            .map(|a| json!({ "name": a.name.as_ref(), "label": a.label, "weak": a.weak }))
            .collect(),
    )
}

/// Algorithm metadata for the preferences UI.
pub fn catalog() -> Value {
    json!({
        "kex": catalog_list(KEX),
        "cipher": catalog_list(CIPHERS),
        "mac": catalog_list(MACS),
        "host_key": catalog_list(HOST_KEYS),
    })
}

#[cfg(test)]
mod tests {
    use super::*;

    fn names<N: AsRef<str>>(v: &[N]) -> Vec<String> {
        v.iter().map(|n| n.as_ref().to_string()).collect()
    }

    #[test]
    fn honours_order_and_enabled_flags() {
        let mut opts = AlgorithmOptions::default();
        opts.cipher = vec![
            AlgorithmEntry { name: "aes128-ctr".into(), enabled: true },
            AlgorithmEntry { name: "chacha20-poly1305@openssh.com".into(), enabled: false },
            AlgorithmEntry { name: "bogus".into(), enabled: true },
            AlgorithmEntry { name: "aes256-ctr".into(), enabled: true },
        ];
        let p = build_preferred(&opts);
        assert_eq!(names(&p.cipher), vec!["aes128-ctr", "aes256-ctr"]);
    }

    #[test]
    fn empty_list_falls_back_to_safe_defaults() {
        let mut opts = AlgorithmOptions::default();
        opts.mac.iter_mut().for_each(|e| e.enabled = false);
        let p = build_preferred(&opts);
        assert!(!p.mac.is_empty());
        assert!(!names(&p.mac).contains(&"hmac-sha1".to_string()));
    }

    #[test]
    fn kex_always_carries_extensions() {
        let p = build_preferred(&AlgorithmOptions::default());
        let k = names(&p.kex);
        assert!(k.contains(&"ext-info-c".to_string()));
        assert!(k.contains(&"kex-strict-c-v00@openssh.com".to_string()));
    }

    #[test]
    fn compression_toggle() {
        let mut opts = AlgorithmOptions::default();
        assert_eq!(names(&build_preferred(&opts).compression), vec!["none"]);
        opts.compression = true;
        assert_eq!(names(&build_preferred(&opts).compression)[0], "zlib@openssh.com");
    }
}
