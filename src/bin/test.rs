use std::time::SystemTime;

fn main() {
    let start = SystemTime::now().duration_since(SystemTime::UNIX_EPOCH).unwrap();
    println!("{:?}", start.as_secs() / 300);
}