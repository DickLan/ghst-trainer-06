//! A short pattern of bytes (`??`: any byte) and its search: how the places of the title's code are named.
//!
//! Taken 2026-11-30 for leonida-trainer from ProjectLeonida/mandy 17d47959,
//! d3d12/crates/leonida-loader/src/vipatch.rs (GPL-3.0-or-later): the `Pattern` type only; the game patches
//! around it were left out. `fixed` was dropped (nothing here uses it).

/// A run of bytes to look for; `None` is any byte.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Pattern(Vec<Option<u8>>);

impl Pattern {
    /// From text like `"8B 86 ?? ?? 00 00"`: two hexadecimal digits a byte, `??` any byte. A pattern with no
    /// byte to look for is none.
    pub fn parse(text: &str) -> Option<Pattern> {
        let bytes = text
            .split_ascii_whitespace()
            .map(|token| match token {
                "??" => Some(None),
                t if t.len() == 2 && t.bytes().all(|c| c.is_ascii_hexdigit()) => {
                    u8::from_str_radix(t, 16).ok().map(Some)
                }
                _ => None,
            })
            .collect::<Option<Vec<_>>>()?;
        bytes.iter().any(Option::is_some).then_some(Pattern(bytes))
    }

    /// Whether `bytes` begins with the pattern.
    pub fn matches(&self, bytes: &[u8]) -> bool {
        bytes.len() >= self.0.len()
            && self
                .0
                .iter()
                .zip(bytes)
                .all(|(want, have)| want.is_none_or(|w| w == *have))
    }

    /// The offsets in `code` the pattern is at, in order, `limit` of them at most.
    pub fn find(&self, code: &[u8], limit: usize) -> Vec<usize> {
        let mut found = Vec::new();
        // The first byte that is not `??` leads the search.
        let Some((lead, byte)) = self
            .0
            .iter()
            .enumerate()
            .find_map(|(i, b)| b.map(|b| (i, b)))
        else {
            return found;
        };
        let mut from = lead;
        while found.len() < limit && from < code.len() {
            let Some(step) = code[from..].iter().position(|&b| b == byte) else {
                break;
            };
            let start = from + step - lead;
            if self.matches(&code[start..]) {
                found.push(start);
            }
            from += step + 1;
        }
        found
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_pattern_reads_and_finds_its_places() {
        assert!(Pattern::parse("").is_none());
        assert!(Pattern::parse("?? ??").is_none(), "nothing to look for");
        assert!(Pattern::parse("8B 1").is_none() && Pattern::parse("GG").is_none());
        let p = Pattern::parse("8B ?? 00").unwrap();
        let code = [0x8B, 0x01, 0x00, 0x8B, 0xFF, 0x00, 0x8B, 0x01, 0x01];
        assert_eq!(p.find(&code, 10), [0, 3]);
        assert_eq!(p.find(&code, 1), [0]);
        assert!(p.matches(&code[3..]) && !p.matches(&code[6..]) && !p.matches(&code[7..]));
        // A leading wildcard: the first fixed byte leads the search.
        assert_eq!(Pattern::parse("?? 00 8B").unwrap().find(&code, 10), [1, 4]);
    }
}
