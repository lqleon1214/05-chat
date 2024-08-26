mod user;
mod workspace;
mod chat;
mod file;
mod messages;

use serde::{Deserialize, Serialize};
pub use chat::CreateChat;
pub use messages::{CreateMessage, ListMessages};
pub use user::{CreateUser, SigninUser};



#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ChatFile {
    pub ws_id: u64,
    pub ext: String,    // extract ext from filename or mime type
    pub hash: String,
}

