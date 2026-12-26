//! Keep the optional conversation out of config exports, actions and logs.
use std::io::Read;

const HOME: &str = "https://chatgpt.com/";
const LIMIT: u64 = 256;

fn destination(input: &str) -> &str {
    let url = input.trim();
    let Some(id) = url.strip_prefix("https://chatgpt.com/c/") else { return HOME };
    if url.len() <= LIMIT as usize && !id.is_empty() && id.bytes().all(|b| b.is_ascii_alphanumeric() || b == b'-' || b == b'_') {
        url
    } else {
        HOME
    }
}

pub fn open() {
    let mut input = String::new();
    if let Ok(file) = std::fs::File::open(crate::app::file("bit-url.txt")) {
        if !matches!(file.take(LIMIT + 1).read_to_string(&mut input), Ok(n) if n <= LIMIT as usize) {
            input.clear();
        }
    }
    smooth_platform::util::open(destination(&input));
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn accepts_a_single_conversation_line() {
        assert_eq!(destination("https://chatgpt.com/c/example-123_abc\r\n"), "https://chatgpt.com/c/example-123_abc");
    }

    #[test]
    fn falls_back_to_the_official_home() {
        for input in [
            "",
            "http://chatgpt.com/c/example",
            "https://chatgpt.com.evil.invalid/c/example",
            "https://chatgpt.com@evil.invalid/c/example",
            "https://chatgpt.com:8443/c/example",
            "https://chatgpt.com/c/",
            "https://chatgpt.com/c/../redirect",
            "https://chatgpt.com/c/example%2Fother",
            "https://chatgpt.com/c/example?next=other",
            "https://chatgpt.com/c/example#other",
            "https://chatgpt.com/c/example\nother",
            "https://chatgpt.com/c/example\\other",
            "https://chatgpt.com/c/example\0other",
            "file:///example",
        ] {
            assert_eq!(destination(input), HOME);
        }
        assert_eq!(destination(&format!("https://chatgpt.com/c/{}", "a".repeat(256))), HOME);
    }
}
