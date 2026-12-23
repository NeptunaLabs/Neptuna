use rand::RngExt;
use sha2::Digest;

pub fn generate_random_secure_bytes(size: usize) -> Vec<u8> {
    let mut secret = vec![0u8; size];
    rand::rng().fill(&mut secret);
    secret
}

pub fn generate_auth_secret() -> Vec<u8> {
    generate_random_secure_bytes(32)
}

pub fn hash_auth_secret(secret: &[u8]) -> Vec<u8> {
    let hash = sha2::Sha256::digest(secret);
    hash.to_vec()
}
