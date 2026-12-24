//! Общие проверки origin и IPC-контракт для браузерных адаптеров Vaultix.
//!
//! Модуль задаёт единое правило доверия к адресу вкладки и безопасный контракт
//! обмена сообщениями для Firefox и Chromium. Сам transport реализуется отдельно.

mod origin;
mod protocol;
pub mod token;

pub use origin::{BrowserOrigin, parse_browser_origin, website_matches_origin};
pub use protocol::{
    ClientHello, ClientProof, IPC_PROTOCOL_VERSION, IpcErrorCode, IpcOperation, IpcRequest,
    IpcResponse, IpcResult, IpcSessionGuard, MAX_IPC_MESSAGE_BYTES,
    MAX_IPC_REQUESTS_PER_CONNECTION, ServerChallenge, create_client_hello, create_client_proof,
    create_server_challenge, decode_request, validate_request, verify_client_proof,
};

pub mod service;
pub use token::BrowserIpcToken;
pub use service::{
    AuthenticatedIpcSession, authenticate_ipc_session, dispatch_authenticated_request,
};
