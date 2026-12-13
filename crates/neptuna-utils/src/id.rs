use data_encoding::BASE64URL_NOPAD;

use crate::random::generate_random_secure_bytes;

pub fn generate_id() -> String {
    BASE64URL_NOPAD.encode(&generate_random_secure_bytes(32))
}
