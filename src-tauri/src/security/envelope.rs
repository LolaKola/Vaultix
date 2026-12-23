use anyhow::{Result, ensure};
use zeroize::Zeroizing;

use super::crypto;

/// Версия формата отдельных зашифрованных записей.
pub(crate) const RECORD_PAYLOAD_VERSION: i64 = 2;

/// Создаём независимый DEK для каждой записи и оборачиваем его Master Key.
/// AAD связывает оба конверта с ID, типом и версией записи.
pub(crate) fn seal_record(
    master_key: &[u8; 32],
    record_id: &str,
    record_type: &str,
    plaintext: &[u8],
) -> Result<(Vec<u8>, Vec<u8>)> {
    let mut dek = Zeroizing::new([0_u8; 32]);

    getrandom::fill(&mut dek[..])
        .map_err(|error| anyhow::anyhow!("Не удалось создать ключ записи: {error}"))?;

    let payload_aad = build_aad("payload", record_id, record_type);
    let dek_aad = build_aad("dek", record_id, record_type);

    let encrypted_payload = crypto::encrypt(&dek, plaintext, &payload_aad)?;
    let wrapped_dek = crypto::encrypt(master_key, &dek[..], &dek_aad)?;

    Ok((wrapped_dek, encrypted_payload))
}

/// Раскрываем DEK и проверяем привязку ciphertext к конкретной записи.
pub(crate) fn open_record(
    master_key: &[u8; 32],
    record_id: &str,
    record_type: &str,
    wrapped_dek: &[u8],
    encrypted_payload: &[u8],
) -> Result<Zeroizing<Vec<u8>>> {
    let dek_aad = build_aad("dek", record_id, record_type);
    let payload_aad = build_aad("payload", record_id, record_type);

    let unwrapped_dek = crypto::decrypt(master_key, wrapped_dek, &dek_aad)?;

    ensure!(
        unwrapped_dek.len() == 32,
        "Зашифрованный DEK имеет некорректную длину"
    );

    let mut dek = Zeroizing::new([0_u8; 32]);
    dek.copy_from_slice(unwrapped_dek.as_slice());

    crypto::decrypt(&dek, encrypted_payload, &payload_aad)
}

/// AAD не содержит секретов, но не позволяет подменить ID или тип записи.
fn build_aad(purpose: &str, record_id: &str, record_type: &str) -> Vec<u8> {
    format!("vaultix:record-envelope:v{RECORD_PAYLOAD_VERSION}:{purpose}:{record_type}:{record_id}")
        .into_bytes()
}

#[cfg(test)]
mod tests {
    use super::{open_record, seal_record};

    #[test]
    fn each_record_gets_an_independent_dek_and_roundtrips() {
        let master_key = [17_u8; 32];
        let plaintext = b"private credential payload";

        let (wrapped_dek, ciphertext) = seal_record(
            &master_key,
            "00112233445566778899aabbccddeeff",
            "login",
            plaintext,
        )
        .expect("record encryption must succeed");

        let decrypted = open_record(
            &master_key,
            "00112233445566778899aabbccddeeff",
            "login",
            &wrapped_dek,
            &ciphertext,
        )
        .expect("record decryption must succeed");

        assert_eq!(decrypted.as_slice(), plaintext);
    }

    #[test]
    fn record_envelope_rejects_wrong_record_id_and_type() {
        let master_key = [23_u8; 32];

        let (wrapped_dek, ciphertext) = seal_record(&master_key, "record-a", "login", b"secret")
            .expect("record encryption must succeed");

        assert!(open_record(&master_key, "record-b", "login", &wrapped_dek, &ciphertext).is_err());
        assert!(
            open_record(
                &master_key,
                "record-a",
                "secure_note",
                &wrapped_dek,
                &ciphertext
            )
            .is_err()
        );
    }

    #[test]
    fn record_envelope_rejects_modified_wrapped_dek_and_payload() {
        let master_key = [29_u8; 32];

        let (mut wrapped_dek, ciphertext) =
            seal_record(&master_key, "record-c", "login", b"secret")
                .expect("record encryption must succeed");

        let last_index = wrapped_dek.len() - 1;
        wrapped_dek[last_index] ^= 1;
        assert!(open_record(&master_key, "record-c", "login", &wrapped_dek, &ciphertext).is_err());

        let (wrapped_dek, mut ciphertext) =
            seal_record(&master_key, "record-d", "login", b"secret")
                .expect("record encryption must succeed");
        ciphertext[0] ^= 1;
        assert!(open_record(&master_key, "record-d", "login", &wrapped_dek, &ciphertext).is_err());
    }
}
