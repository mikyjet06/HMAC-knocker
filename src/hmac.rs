use rust256::Hasher;

pub fn hmac<H: Hasher>(key: &[u8], message: &[u8]) -> H::Output {
    let b_size = H::BLOCK_SIZE;
    let mut k0: Vec<u8> = Vec::new();

    if key.len() > b_size {
        k0.extend_from_slice(H::digest(key).as_ref());
    } else {
        k0.extend_from_slice(key);
    }

    while k0.len() < b_size {
        k0.push(0);
    }

    let mut ipad_key: Vec<u8> = Vec::new();
    for i in 0..k0.len() {
        ipad_key.push(k0[i] ^ 0x36);
    }
    ipad_key.extend_from_slice(message);

    let mut opad_key: Vec<u8> = Vec::new();
    for i in 0..k0.len() {
        opad_key.push(k0[i] ^ 0x5c);
    }

    opad_key.extend_from_slice(H::digest(&ipad_key).as_ref());

    H::digest(opad_key.as_ref())
}