//! Keep the optional conversation out of config exports, actions and logs.
use std::io::Read;

mod links;
use links::{destination, LIMIT};

pub fn open() {
    let mut input = String::new();
    if let Ok(file) = std::fs::File::open(crate::app::file("bit-url.txt")) {
        if !matches!(file.take((LIMIT + 1) as u64).read_to_string(&mut input), Ok(n) if n <= LIMIT) {
            input.clear();
        }
    }
    smooth_platform::util::open(destination(&input));
}
