use std::time::{SystemTime, Instant, Duration, UNIX_EPOCH};

const VALID_MINS: u64 = 5;
const SECS_PER_MINUTE: u64 = 60;

struct Sequence {
    seq: Vec<u16>,
    valid_until: Duration,
}

impl Sequence {
    fn new(seq: Vec<u16>, time: u64) -> Sequence {
        self::Sequence { seq, valid_until: Duration::from_mins(VALID_MINS + time) }
    }
}

fn generate_sequence() -> Sequence {
    let ret: Vec<u16> = Vec::new();
    let time = SystemTime::now().duration_since(UNIX_EPOCH).unwrap().as_secs() / SECS_PER_MINUTE;
    let interval = time / VALID_MINS;

    Sequence::new(ret, time)
}

