//! Безопасная диспетчеризация уже аутентифицированных IPC-запросов.
//!
//! Transport обязан завершить challenge-response до вызова этой функции.
//! Этот слой повторно проверяет request, ограничивает сессию и выполняет
//! поиск только через VaultManager — Native Messaging Host не получает доступ к БД.

use anyhow::Result;

use crate::{
    browser_autofill::{
        ClientHello, ClientProof, IPC_PROTOCOL_VERSION, IpcErrorCode, IpcOperation, IpcRequest,
        IpcResponse, IpcResult, IpcSessionGuard, ServerChallenge, verify_client_proof,
    },
    vault::manager::VaultManager,
};

/// Маркер сессии, который невозможно создать без успешного challenge-response.
pub struct AuthenticatedIpcSession {
    guard: IpcSessionGuard,
}

/// Проверяем proof до создания объекта, допускающего выполнение IPC-команд.
pub fn authenticate_ipc_session(
    token: &[u8; 32],
    hello: &ClientHello,
    challenge: &ServerChallenge,
    proof: &ClientProof,
) -> Result<AuthenticatedIpcSession> {
    verify_client_proof(token, hello, challenge, proof)?;
    Ok(AuthenticatedIpcSession {
        guard: IpcSessionGuard::default(),
    })
}

/// Выполняем одну операцию внутри основного процесса Vaultix.
///
/// session должен быть создан только после успешной проверки ClientProof.
/// Ошибка не содержит внутренних деталей БД, расшифрованных данных или секретов.
pub fn dispatch_authenticated_request(
    manager: &VaultManager,
    session: &mut AuthenticatedIpcSession,
    request: IpcRequest,
) -> IpcResponse {
    let request_id = request.request_id.clone();

    let result = if session.guard.is_at_capacity() {
        IpcResult::Error {
            code: IpcErrorCode::RateLimited,
        }
    } else if session.guard.register_request(&request).is_err() {
        IpcResult::Error {
            code: IpcErrorCode::InvalidRequest,
        }
    } else {
        match request.operation {
            IpcOperation::ListCandidates { origin } => {
                if manager.ensure_unlocked().is_err() {
                    IpcResult::Error {
                        code: IpcErrorCode::VaultLocked,
                    }
                } else {
                    match manager.list_browser_autofill_candidates(&origin) {
                        Ok(items) => IpcResult::Candidates { items },
                        Err(_) => IpcResult::Error {
                            code: IpcErrorCode::Internal,
                        },
                    }
                }
            }
        }
    };

    IpcResponse {
        protocol_version: IPC_PROTOCOL_VERSION,
        request_id,
        result,
    }
}
