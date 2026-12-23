use anyhow::{Result, ensure};
use chacha20poly1305::{
    XChaCha20Poly1305, XNonce,
    aead::{Aead, KeyInit, Payload},
};
use zeroize::Zeroizing;

/// Размер nonce XChaCha20.
pub(crate) const NONCE_LENGTH: usize = 24;

/// Размер Poly1305 authentication tag.
pub(crate) const AUTH_TAG_LENGTH: usize = 16;

/// Шифруем данные с дополнительными аутентифицируемыми данными.
pub(crate) fn encrypt(key: &[u8; 32], plaintext: &[u8], aad: &[u8]) -> Result<Vec<u8>> {
    let cipher = XChaCha20Poly1305::new_from_slice(key)
        .map_err(|_| anyhow::anyhow!("Некорректный ключ XChaCha20-Poly1305"))?;

    // Для каждого шифрования создаётся новый случайный nonce.
    let mut nonce_bytes = [0_u8; NONCE_LENGTH];

    getrandom::fill(&mut nonce_bytes).map_err(|error| {
        anyhow::anyhow!("Системный генератор случайных чисел недоступен: {error}")
    })?;

    // TryFrom проверяет размер nonce без deprecated from_slice и без panic.
    let nonce = XNonce::try_from(&nonce_bytes[..])
        .map_err(|_| anyhow::anyhow!("Некорректная длина nonce XChaCha20"))?;

    let ciphertext = cipher
        .encrypt(
            &nonce,
            Payload {
                msg: plaintext,
                aad,
            },
        )
        .map_err(|_| anyhow::anyhow!("Не удалось зашифровать данные XChaCha20-Poly1305"))?;

    // Формат конверта: nonce || ciphertext || authentication tag.
    let mut envelope = Vec::with_capacity(NONCE_LENGTH + ciphertext.len());

    envelope.extend_from_slice(&nonce_bytes);
    envelope.extend_from_slice(&ciphertext);

    Ok(envelope)
}

/// Расшифровываем конверт и проверяем его подлинность.
pub(crate) fn decrypt(key: &[u8; 32], envelope: &[u8], aad: &[u8]) -> Result<Zeroizing<Vec<u8>>> {
    ensure!(
        envelope.len() >= NONCE_LENGTH + AUTH_TAG_LENGTH,
        "Зашифрованный блок имеет некорректную длину"
    );

    let cipher = XChaCha20Poly1305::new_from_slice(key)
        .map_err(|_| anyhow::anyhow!("Некорректный ключ XChaCha20-Poly1305"))?;

    // TryFrom проверяет размер nonce без deprecated from_slice и без panic.
    let nonce = XNonce::try_from(&envelope[..NONCE_LENGTH])
        .map_err(|_| anyhow::anyhow!("Некорректная длина nonce XChaCha20"))?;

    let ciphertext = &envelope[NONCE_LENGTH..];

    let plaintext = cipher
        .decrypt(
            &nonce,
            Payload {
                msg: ciphertext,
                aad,
            },
        )
        .map_err(|_| anyhow::anyhow!("Не удалось проверить целостность зашифрованных данных"))?;

    // Расшифрованные данные очищаются при выходе из области видимости.
    Ok(Zeroizing::new(plaintext))
}

#[cfg(test)]
mod tests {
    use super::{AUTH_TAG_LENGTH, NONCE_LENGTH, decrypt, encrypt};

    #[test]
    fn encrypted_payload_can_be_decrypted() {
        let key = [7_u8; 32];
        let plaintext = b"Vaultix cryptographic test";
        let aad = b"vaultix:test:v1";

        let encrypted = encrypt(&key, plaintext, aad).expect("Encryption must succeed");

        let decrypted = decrypt(&key, &encrypted, aad).expect("Decryption must succeed");

        assert_eq!(decrypted.as_slice(), plaintext);
    }

    #[test]
    fn encrypted_payload_rejects_modified_ciphertext() {
        let key = [9_u8; 32];
        let plaintext = b"authenticated data";
        let aad = b"vaultix:tamper-test:v1";

        let mut encrypted = encrypt(&key, plaintext, aad).expect("Encryption must succeed");

        let last_index = encrypted.len() - 1;
        encrypted[last_index] ^= 0x01;

        assert!(decrypt(&key, &encrypted, aad).is_err());
    }

    #[test]
    fn encrypted_payload_rejects_wrong_aad() {
        let key = [11_u8; 32];

        let encrypted =
            encrypt(&key, b"payload", b"vaultix:correct-context").expect("Encryption must succeed");

        assert!(decrypt(&key, &encrypted, b"vaultix:wrong-context",).is_err());
    }

    #[test]
    fn decrypt_rejects_truncated_envelope() {
        let key = [13_u8; 32];
        let truncated = vec![0_u8; NONCE_LENGTH + AUTH_TAG_LENGTH - 1];

        assert!(decrypt(&key, &truncated, b"vaultix:test:v1").is_err());
    }
}
