use data_encoding::BASE64URL_NOPAD;
use sha2::Digest;

pub fn hash_secret(secret: &[u8]) -> Vec<u8> {
    let hash = sha2::Sha256::digest(secret);
    hash.to_vec()
}

pub fn encode_session_id(session_id: &[u8]) -> String {
    BASE64URL_NOPAD.encode(session_id)
}

pub fn encode_session_secret(secret: &[u8]) -> String {
    BASE64URL_NOPAD.encode(secret)
}

pub fn decode_session_secret(secret: &str) -> Option<Vec<u8>> {
    BASE64URL_NOPAD.decode(secret.as_bytes()).ok()
}
