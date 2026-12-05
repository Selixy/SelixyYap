use minisign_verify::{PublicKey, Signature};

use super::Release;
use selixyyap_core::i18n::{later, tr};

pub const FILE: &str = "SHA256SUMS.txt.minisig";

pub const LIMIT: u64 = 4 << 10;

pub struct Keys {
    pub stable: &'static [&'static str],
    pub nightly: &'static [&'static str],
}

#[cfg(not(test))]
pub const KEYS: Keys = Keys {
    stable: &[
        include_str!("../../../../../packaging/keys/stable.pub"),
        include_str!("../../../../../packaging/keys/stable-backup.pub"),
    ],
    nightly: &[include_str!("../../../../../packaging/keys/nightly.pub")],
};

#[cfg(test)]
pub const KEYS: Keys = Keys {
    stable: &[include_str!("testdata/stable.pub")],
    nightly: &[include_str!("testdata/nightly.pub")],
};

pub fn comment(tag: &str) -> String {
    format!("selixyyap {tag} SHA256SUMS.txt")
}

pub fn verify(keys: &Keys, sums: &[u8], signature: &str, release: &Release) -> Result<(), String> {
    const BAD: &str = later("The release's signature doesn't check out, so nothing was installed.");
    let signature = Signature::decode(signature).map_err(|_| tr(BAD))?;
    let keys = if release.version.is_nightly() {
        keys.nightly
    } else {
        keys.stable
    };
    let signed = keys.iter().any(|key| {
        PublicKey::decode(key).is_ok_and(|key| key.verify(sums, &signature, false).is_ok())
    });
    if !signed {
        return Err(tr(BAD).into());
    }
    if signature.trusted_comment() != comment(&release.tag) {
        return Err(tr(
            "The release's signature is for another release, so nothing was installed.",
        )
        .into());
    }
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::Version;

    fn release(tag: &str) -> Release {
        Release {
            version: Version::parse(tag).unwrap(),
            tag: tag.into(),
            page: String::new(),
            notes: String::new(),
            assets: Vec::new(),
        }
    }

    const SUMS: &[u8] = include_bytes!("testdata/sums.txt");

    #[test]
    fn each_kind_of_release_takes_only_its_own_key() {
        let stable = release("v0.4.1");
        let nightly = release("v0.5.0-nightly.20261114.3");
        let signed = include_str!("testdata/stable.minisig");
        assert_eq!(verify(&KEYS, SUMS, signed, &stable), Ok(()));
        let signed = include_str!("testdata/nightly.minisig");
        assert_eq!(verify(&KEYS, SUMS, signed, &nightly), Ok(()));
        let signed = include_str!("testdata/nightly-as-stable.minisig");
        assert!(
            verify(&KEYS, SUMS, signed, &stable)
                .unwrap_err()
                .contains("doesn't check out")
        );
    }

    #[test]
    fn a_signature_holds_only_for_its_file_and_its_release() {
        let signed = include_str!("testdata/stable.minisig");
        let changed = [SUMS, b"0000  extra\n"].concat();
        assert!(
            verify(&KEYS, &changed, signed, &release("v0.4.1"))
                .unwrap_err()
                .contains("doesn't check out")
        );
        for tag in ["v0.4.2", "v0.4.0"] {
            assert!(
                verify(&KEYS, SUMS, signed, &release(tag))
                    .unwrap_err()
                    .contains("another release")
            );
        }
        assert!(verify(&KEYS, SUMS, "not a signature", &release("v0.4.1")).is_err());
        assert!(verify(&KEYS, SUMS, "", &release("v0.4.1")).is_err());
    }

    #[test]
    fn the_built_in_keys_are_keys_and_the_kinds_share_none() {
        let built_in = [
            include_str!("../../../../../packaging/keys/stable.pub"),
            include_str!("../../../../../packaging/keys/stable-backup.pub"),
            include_str!("../../../../../packaging/keys/nightly.pub"),
        ];
        let keys: Vec<PublicKey> = built_in
            .iter()
            .map(|key| PublicKey::decode(key).expect("a minisign public key"))
            .collect();
        assert!(keys[0] != keys[1] && keys[1] != keys[2] && keys[0] != keys[2]);
    }
}
