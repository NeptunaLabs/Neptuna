use rand::RngExt;

pub fn generate_random_secure_bytes(size: usize) -> Vec<u8> {
    let mut secret = vec![0u8; size];
    rand::rng().fill(&mut secret);
    secret
}
