//! Strict allowlist for browser links. This module needs no Windows APIs.
const HOME: &str = "https://chatgpt.com/";
pub const LIMIT: usize = 1024;

fn dot_id(value: &str) -> bool {
    let mut bytes = value.bytes();
    let mut has_alnum = false;
    while let Some(mut byte) = bytes.next() {
        if byte == b'%' {
            let mut hex = || char::from(bytes.next()?).to_digit(16);
            let (Some(high), Some(low)) = (hex(), hex()) else { return false };
            byte = (high * 16 + low) as u8;
        }
        // Only identifier characters survive one decoding pass. This also
        // excludes encoded delimiters, a second escape layer and controls.
        if byte.is_ascii_alphanumeric() {
            has_alnum = true;
        } else if !matches!(byte, b'-' | b'_' | b'~') {
            return false;
        }
    }
    has_alnum
}

fn dot_query(query: &str) -> bool {
    let (mut id, mut message) = (false, false);
    for pair in query.split('&') {
        let Some((key, value)) = pair.split_once('=') else { return false };
        match key {
            "id" if !id => id = true,
            "message_id" if !message => message = true,
            _ => return false,
        }
        if !dot_id(value) {
            return false;
        }
    }
    id
}

pub fn destination(input: &str) -> &str {
    if input.len() > LIMIT {
        return HOME;
    }
    let url = input.strip_suffix("\r\n").or_else(|| input.strip_suffix('\n')).unwrap_or(input);
    let Some(path) = url.strip_prefix(HOME) else { return HOME };
    let valid = if let Some(id) = path.strip_prefix("c/") {
        !id.is_empty() && id.bytes().all(|b| b.is_ascii_alphanumeric() || b == b'-' || b == b'_')
    } else {
        path.strip_prefix("dots?").is_some_and(dot_query)
    };
    if valid {
        url
    } else {
        HOME
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn accepts_dot_and_optional_message_without_rewriting() {
        for url in ["https://chatgpt.com/dots?id=example-123", "https://chatgpt.com/dots?id=example~dot&message_id=demo%7Emsg_1", "https://chatgpt.com/dots?message_id=a%2Db&id=demo%7e%41%5F1"] {
            assert_eq!(destination(url), url);
            assert_eq!(destination(&format!("{url}\r\n")), url);
        }
    }

    #[test]
    fn rejects_ambiguous_dot_links() {
        for path in [
            "dots",
            "dots/?id=a",
            "dots?id=",
            "dots?id=~",
            "dots?message_id=a",
            "dots?id=a&message_id=",
            "dots?id=a&id=b",
            "dots?id=a&message_id=b&message_id=c",
            "dots?id=a&next=b",
            "dots?id=a&",
            "dots?id=a#b",
            "dots?id=a&message_id=https://example.invalid",
            "dots?id=https%3A%2F%2Fexample.invalid",
            "dots?id=a%26id%3Db",
            "dots?id=a%252Fb",
            "dots?id=a%0d%0A",
            "dots?id=a%00",
            "dots?id=a%ff",
            "dots?id=%",
            "dots?id=a%7",
            "dots?id=a%xy",
            "dots?id=a\t",
            "dots?id=a\n\n",
            "dots?id=a+b",
            "dots?id=a%20b",
            "dots?id=a/b",
            "dots?id=a;b",
            "dots?id=á",
        ] {
            assert_eq!(destination(&format!("{HOME}{path}")), HOME);
        }
        assert_eq!(destination("https://chatgpt.com.evil.invalid/dots?id=a"), HOME);
    }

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
        assert_eq!(destination(&format!("https://chatgpt.com/c/{}", "a".repeat(LIMIT))), HOME);
    }
}

// Only allow top-level pages on these exact HTTPS origins. WebView2 supplies
// canonical URIs. Never pass a URL back to the shell, the UI or a log.
pub const DOTS: &str = "https://chatgpt.com/dots";

pub fn start(input: &str) -> &str {
    match destination(input) {
        HOME => DOTS,
        configured => configured,
    }
}

pub fn origin(uri: &str) -> Option<&'static str> {
    let authority = uri.strip_prefix("https://")?.split('/').next()?;
    match authority {
        "chatgpt.com" => Some("chatgpt.com"),
        "auth.openai.com" => Some("auth.openai.com"),
        _ => None,
    }
}

pub fn can_prompt_for_mic(uri: &str, user_gesture: bool) -> bool {
    user_gesture && origin(uri) == Some("chatgpt.com")
}

#[cfg(test)]
mod embedded_tests {
    use super::*;

    #[test]
    fn defaults_to_dots_and_preserves_explicit_destinations() {
        for url in ["", "https://example.invalid", "https://chatgpt.com/dots?id=x&next=y"] {
            assert_eq!(start(url), DOTS);
        }
        for url in ["https://chatgpt.com/dots?id=demo&message_id=test", "https://chatgpt.com/c/example"] {
            assert_eq!(start(url), url);
        }
    }

    #[test]
    fn only_official_origins_can_navigate() {
        assert_eq!(origin(DOTS), Some("chatgpt.com"));
        assert_eq!(origin("https://auth.openai.com/log-in"), Some("auth.openai.com"));
        for uri in ["http://chatgpt.com/", "https://chatgpt.com@evil.invalid/", "https://chatgpt.com.evil.invalid/", "https://chatgpt.com:8443/", "file:///local", "javascript:alert(1)"] {
            assert_eq!(origin(uri), None);
            assert!(!can_prompt_for_mic(uri, true));
        }
    }

    #[test]
    fn only_a_user_gesture_in_chatgpt_can_request_a_microphone_prompt() {
        assert!(can_prompt_for_mic("https://chatgpt.com/", true));
        assert!(!can_prompt_for_mic(DOTS, false));
        assert!(!can_prompt_for_mic("https://auth.openai.com/", true));
    }
}
