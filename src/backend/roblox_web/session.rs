#[derive(Clone)]
pub struct Session {
    cookie: String,
}

impl Session {
    pub fn new(value: String) -> Option<Self> {
        let can_be_sent = !value.is_empty()
            && value
                .chars()
                .all(|character| character.is_ascii_graphic() && !matches!(character, ';' | ','));
        can_be_sent.then(|| Self {
            cookie: format!(".ROBLOSECURITY={value}"),
        })
    }

    pub(super) fn cookie(&self) -> &str {
        &self.cookie
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn refuses_values_that_could_add_headers_or_cookies() {
        assert!(Session::new("abc|_DEF-1".to_owned()).is_some());
        for value in ["", "a;b=c", "a\r\nHost: x", "a b"] {
            assert!(Session::new(value.to_owned()).is_none());
        }
    }
}
