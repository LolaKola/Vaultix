//! Версионированный протокол для будущего Native Messaging Host.
//!
//! Транспорт не передаёт мастер-ключ. Аутентификация выполняется proof-of-possession
//! случайного per-install token через challenge-response на XChaCha20-Poly1305.

use anyhow::{Result, ensure};
use chacha20poly1305::{
    XChaCha20Poly1305, XNonce,
    aead::{Aead, KeyInit, Payload},
};
use serde::{Deserialize, Serialize};
use std::collections::HashSet;
use zeroize::Zeroizing;

use super::parse_browser_origin;
use crate::core::dto::CredentialSummaryDto;

/// Версия контракта; несовместимые версии отклоняются до обработки запроса.
pub const IPC_PROTOCOL_VERSION: u16 = 1;
/// Максимальный размер JSON-сообщения между Host и приложением.
pub const MAX_IPC_MESSAGE_BYTES: usize = 64 * 1024;
/// Лимит операций на одно соединение.
pub const MAX_IPC_REQUESTS_PER_CONNECTION: u16 = 120;
const AUTH_AAD: &[u8] = b"Vaultix Browser Autofill IPC authentication v1";

#[derive(Debug, Clone, Deserialize, Serialize)]
#[serde(deny_unknown_fields, rename_all = "camelCase")]
pub struct ClientHello {
    pub protocol_version: u16,
    pub client_nonce: [u8; 32],
}

#[derive(Debug, Clone, Deserialize, Serialize)]
#[serde(deny_unknown_fields, rename_all = "camelCase")]
pub struct ServerChallenge {
    pub protocol_version: u16,
    pub server_nonce: [u8; 32],
}

#[derive(Debug, Clone, Deserialize, Serialize)]
#[serde(deny_unknown_fields, rename_all = "camelCase")]
pub struct ClientProof {
    /// Случайный XChaCha nonce; не является секретом и создаётся ОС.
    pub nonce: [u8; 24],
    /// AEAD ciphertext, содержащий оба nonce из handshake.
    pub ciphertext: Vec<u8>,
}

/// Запросы IPC не содержат полей для передачи пароля или мастер-ключа.
#[derive(Debug, Clone, Deserialize, Serialize)]
#[serde(deny_unknown_fields, rename_all = "camelCase")]
pub struct IpcRequest {
    pub protocol_version: u16,
    pub request_id: String,
    pub operation: IpcOperation,
}

#[derive(Debug, Clone, Deserialize, Serialize)]
#[serde(tag = "kind", rename_all = "snake_case", deny_unknown_fields)]
pub enum IpcOperation {
    /// Возвращаем только безопасные метаданные login-записей.
    ListCandidates { origin: String },
}

#[derive(Debug, Clone, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct IpcResponse {
    pub protocol_version: u16,
    pub request_id: String,
    pub result: IpcResult,
}

#[derive(Debug, Clone, Serialize)]
#[serde(tag = "status", rename_all = "snake_case")]
pub enum IpcResult {
    Candidates { items: Vec<CredentialSummaryDto> },
    Error { code: IpcErrorCode },
}

#[derive(Debug, Clone, Copy, Serialize)]
#[serde(rename_all = "snake_case")]
pub enum IpcErrorCode {
    VaultLocked,
    SiteNotAllowed,
    InvalidRequest,
    RateLimited,
    Internal,
}

/// Состояние лимитов одного аутентифицированного IPC-соединения.
/// Хранит не более MAX_IPC_REQUESTS_PER_CONNECTION идентификаторов.
#[derive(Debug, Default)]
pub struct IpcSessionGuard {
    accepted_requests: u16,
    request_ids: HashSet<String>,
}

impl IpcSessionGuard {
    /// Проверяем запрос, запрещаем повтор request_id и ограничиваем число операций.
    pub fn register_request(&mut self, request: &IpcRequest) -> Result<()> {
        validate_request(request)?;
        ensure!(
            self.accepted_requests < MAX_IPC_REQUESTS_PER_CONNECTION,
            "Превышен лимит IPC-запросов на соединение"
        );
        ensure!(
            self.request_ids.insert(request.request_id.clone()),
            "Повторный IPC request_id"
        );

        self.accepted_requests += 1;
        Ok(())
    }

    /// Позволяет transport вернуть отдельный код rate-limit до регистрации запроса.
    pub fn is_at_capacity(&self) -> bool {
        self.accepted_requests >= MAX_IPC_REQUESTS_PER_CONNECTION
    }
}

/// Создаём случайный nonce с помощью криптографического генератора ОС.
fn random_nonce<const N: usize>() -> Result<[u8; N]> {
    let mut nonce = [0_u8; N];
    getrandom::fill(&mut nonce)
        .map_err(|error| anyhow::anyhow!("Не удалось получить случайные байты ОС: {error}"))?;
    Ok(nonce)
}

/// Создаём hello с уникальным nonce клиента.
pub fn create_client_hello() -> Result<ClientHello> {
    Ok(ClientHello {
        protocol_version: IPC_PROTOCOL_VERSION,
        client_nonce: random_nonce()?,
    })
}

/// Создаём challenge только для поддерживаемой версии протокола.
pub fn create_server_challenge(hello: &ClientHello) -> Result<ServerChallenge> {
    ensure!(
        hello.protocol_version == IPC_PROTOCOL_VERSION,
        "Неподдерживаемая версия IPC-протокола"
    );
    Ok(ServerChallenge {
        protocol_version: IPC_PROTOCOL_VERSION,
        server_nonce: random_nonce()?,
    })
}

/// Проверяем размер до JSON-десериализации и дальнейшей обработки.
pub fn decode_request(bytes: &[u8]) -> Result<IpcRequest> {
    ensure!(
        !bytes.is_empty() && bytes.len() <= MAX_IPC_MESSAGE_BYTES,
        "Размер IPC-сообщения вне допустимых границ"
    );

    let request: IpcRequest = serde_json::from_slice(bytes)
        .map_err(|error| anyhow::anyhow!("Некорректный IPC-запрос: {error}"))?;
    validate_request(&request)?;
    Ok(request)
}

/// Повторно проверяем структуру и origin на границе Rust Backend.
pub fn validate_request(request: &IpcRequest) -> Result<()> {
    ensure!(
        request.protocol_version == IPC_PROTOCOL_VERSION,
        "Неподдерживаемая версия IPC-протокола"
    );
    ensure!(
        !request.request_id.is_empty()
            && request.request_id.len() <= 64
            && request
                .request_id
                .bytes()
                .all(|byte| byte.is_ascii_alphanumeric() || byte == b'-' || byte == b'_'),
        "Некорректный идентификатор IPC-запроса"
    );

    match &request.operation {
        IpcOperation::ListCandidates { origin } => {
            parse_browser_origin(origin)?;
        }
    }

    Ok(())
}

/// Формируем доказательство владения токеном, не отправляя сам токен по IPC.
/// XChaCha nonce генерируется внутри функции, чтобы вызывающая сторона не могла
/// случайно повторно использовать nonce с тем же токеном.
pub fn create_client_proof(
    token: &[u8; 32],
    hello: &ClientHello,
    challenge: &ServerChallenge,
) -> Result<ClientProof> {
    ensure!(
        hello.protocol_version == IPC_PROTOCOL_VERSION
            && challenge.protocol_version == IPC_PROTOCOL_VERSION,
        "Неподдерживаемая версия IPC-протокола"
    );

    let cipher = XChaCha20Poly1305::new_from_slice(token)
        .map_err(|_| anyhow::anyhow!("Некорректный ключ IPC-аутентификации"))?;
    let nonce = random_nonce()?;
    let mut proof_payload = Zeroizing::new([0_u8; 64]);
    proof_payload[..32].copy_from_slice(&hello.client_nonce);
    proof_payload[32..].copy_from_slice(&challenge.server_nonce);

    let ciphertext = cipher
        .encrypt(
            XNonce::from_slice(&nonce),
            Payload {
                msg: proof_payload.as_slice(),
                aad: AUTH_AAD,
            },
        )
        .map_err(|_| anyhow::anyhow!("Не удалось сформировать IPC proof"))?;

    Ok(ClientProof { nonce, ciphertext })
}

/// Proof привязан к обоим nonce; старое доказательство нельзя повторить
/// после нового handshake с другим server_nonce.
pub fn verify_client_proof(
    token: &[u8; 32],
    hello: &ClientHello,
    challenge: &ServerChallenge,
    proof: &ClientProof,
) -> Result<()> {
    ensure!(
        hello.protocol_version == IPC_PROTOCOL_VERSION
            && challenge.protocol_version == IPC_PROTOCOL_VERSION,
        "Неподдерживаемая версия IPC-протокола"
    );
    ensure!(
        proof.ciphertext.len() == 80,
        "Некорректный размер IPC proof"
    );

    let cipher = XChaCha20Poly1305::new_from_slice(token)
        .map_err(|_| anyhow::anyhow!("Некорректный ключ IPC-аутентификации"))?;
    let plaintext = Zeroizing::new(
        cipher
            .decrypt(
                XNonce::from_slice(&proof.nonce),
                Payload {
                    msg: &proof.ciphertext,
                    aad: AUTH_AAD,
                },
            )
            .map_err(|_| anyhow::anyhow!("IPC-аутентификация не пройдена"))?,
    );

    let mut expected = Zeroizing::new([0_u8; 64]);
    expected[..32].copy_from_slice(&hello.client_nonce);
    expected[32..].copy_from_slice(&challenge.server_nonce);
    let matches = plaintext.len() == expected.len()
        && plaintext
            .iter()
            .zip(expected.iter())
            .fold(0_u8, |difference, (left, right)| {
                difference | (left ^ right)
            })
            == 0;

    ensure!(matches, "IPC-аутентификация не пройдена");
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::{
        IPC_PROTOCOL_VERSION, IpcOperation, IpcRequest, IpcSessionGuard, create_client_hello,
        create_client_proof, create_server_challenge, decode_request, validate_request,
        verify_client_proof,
    };

    #[test]
    fn session_guard_rejects_duplicate_ids_and_enforces_request_quota() {
        let mut guard = IpcSessionGuard::default();

        for index in 0..super::MAX_IPC_REQUESTS_PER_CONNECTION {
            let request = IpcRequest {
                protocol_version: IPC_PROTOCOL_VERSION,
                request_id: format!("req-{index}"),
                operation: IpcOperation::ListCandidates {
                    origin: "https://example.test".to_owned(),
                },
            };
            assert!(guard.register_request(&request).is_ok());
        }

        let overflow = IpcRequest {
            protocol_version: IPC_PROTOCOL_VERSION,
            request_id: "req-overflow".to_owned(),
            operation: IpcOperation::ListCandidates {
                origin: "https://example.test".to_owned(),
            },
        };
        assert!(guard.register_request(&overflow).is_err());

        let mut duplicate_guard = IpcSessionGuard::default();
        let duplicate = IpcRequest {
            protocol_version: IPC_PROTOCOL_VERSION,
            request_id: "req-duplicate".to_owned(),
            operation: IpcOperation::ListCandidates {
                origin: "https://example.test".to_owned(),
            },
        };
        assert!(duplicate_guard.register_request(&duplicate).is_ok());
        assert!(duplicate_guard.register_request(&duplicate).is_err());
    }

    #[test]
    fn challenge_response_is_bound_to_both_nonces() {
        let token = [7_u8; 32];
        let hello = create_client_hello().expect("client nonce must be generated");
        let challenge = create_server_challenge(&hello).expect("server nonce must be generated");
        let proof =
            create_client_proof(&token, &hello, &challenge).expect("proof creation must succeed");

        assert!(verify_client_proof(&token, &hello, &challenge, &proof).is_ok());

        let mut replay_target = challenge.clone();
        replay_target.server_nonce[0] ^= 1;
        assert!(verify_client_proof(&token, &hello, &replay_target, &proof).is_err());
        assert!(verify_client_proof(&[6_u8; 32], &hello, &challenge, &proof).is_err());
    }

    #[test]
    fn ipc_request_rejects_unsupported_versions_and_invalid_origin() {
        let invalid_version = IpcRequest {
            protocol_version: IPC_PROTOCOL_VERSION + 1,
            request_id: "req-1".to_owned(),
            operation: IpcOperation::ListCandidates {
                origin: "https://example.test".to_owned(),
            },
        };
        assert!(validate_request(&invalid_version).is_err());

        let invalid_origin = IpcRequest {
            protocol_version: IPC_PROTOCOL_VERSION,
            request_id: "req-2".to_owned(),
            operation: IpcOperation::ListCandidates {
                origin: "https://example.test/login".to_owned(),
            },
        };
        assert!(validate_request(&invalid_origin).is_err());
    }

    #[test]
    fn ipc_decoder_rejects_oversized_and_unknown_fields() {
        assert!(decode_request(&vec![b'a'; 64 * 1024 + 1]).is_err());
        assert!(decode_request(
            br#"{"protocolVersion":1,"requestId":"req-1","operation":{"kind":"list_candidates","origin":"https://example.test","unexpected":true}}"#
        )
        .is_err());
    }

    #[test]
    fn ipc_decoder_accepts_a_valid_candidate_request() {
        let bytes = br#"{"protocolVersion":1,"requestId":"req_01","operation":{"kind":"list_candidates","origin":"https://example.test"}}"#;
        let request = decode_request(bytes).expect("valid request must decode");
        assert_eq!(request.request_id, "req_01");
    }

    #[test]
    fn proof_rejects_modified_ciphertext() {
        let token = [1_u8; 32];
        let hello = create_client_hello().expect("client nonce must be generated");
        let challenge = create_server_challenge(&hello).expect("server nonce must be generated");
        let mut proof =
            create_client_proof(&token, &hello, &challenge).expect("proof creation must succeed");
        proof.ciphertext[0] ^= 0x80;
        assert!(verify_client_proof(&token, &hello, &challenge, &proof).is_err());
    }
}
