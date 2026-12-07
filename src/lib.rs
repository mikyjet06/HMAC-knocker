pub mod hmac;

use std::time::Duration;
use rust256::Sha256;

const VALID_MINS: u64 = 5;
const SECS_PER_MINUTE: u64 = 60;

fn get_key() -> Vec<u8> {
    // TODO: Read key from file
    let mut ret = Vec::new();
    ret.extend_from_slice(b"abcdefghijklmnopqrstuv123456789");
    ret
}

pub fn generate_sequence(time: u64) -> [u16; 16] {
    let mut ret: [u16; 16] = [0; 16];
    let interval = time / SECS_PER_MINUTE / VALID_MINS;
    let key = get_key();

    let mac = hmac::hmac::<Sha256>(key.as_slice(), interval.to_be_bytes().as_slice());

    for i in 0..16 {
        ret[i] = (mac[2*i] as u16) << 8 | (mac[2*i + 1] as u16);
    }

    ret
}