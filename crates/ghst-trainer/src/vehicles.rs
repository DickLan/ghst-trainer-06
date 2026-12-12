//! The "By model name" page's models: `ghst-trainer-vehicles.txt` beside the DLL, one model name a line
//! (`#` starts a comment), else the menu's defaults.

use std::path::Path;

/// The list's name, beside the DLL.
pub const FILE_NAME: &str = "ghst-trainer-vehicles.txt";

/// The model names in a list's text, in order: words of letters, digits and `_` only (a model's name), each
/// with what was wrong with the others.
pub fn parse(text: &str) -> (Vec<String>, Vec<String>) {
    let mut names = Vec::new();
    let mut wrong = Vec::new();
    for (n, line) in text.lines().enumerate() {
        let line = line.split('#').next().unwrap_or("").trim();
        if line.is_empty() {
            continue;
        }
        if line.len() <= 64 && line.bytes().all(|b| b.is_ascii_alphanumeric() || b == b'_') {
            names.push(line.to_ascii_lowercase());
        } else {
            wrong.push(format!("line {}: {line:?} is not a model name", n + 1));
        }
    }
    (names, wrong)
}

/// The models for the menu, from the list in `dir` when there is one; what happened, for the log.
pub fn load(dir: &Path) -> (Option<Vec<String>>, Vec<String>) {
    let file = dir.join(FILE_NAME);
    match std::fs::read_to_string(&file) {
        Ok(text) => {
            let (names, mut notes) = parse(&text);
            notes.insert(0, format!("{FILE_NAME}: {} model names", names.len()));
            ((!names.is_empty()).then_some(names), notes)
        }
        Err(_) => (
            None,
            vec![format!(
                "{FILE_NAME} not found beside the DLL: the default models are listed"
            )],
        ),
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_list_is_names_a_line_with_comments() {
        let (names, wrong) =
            parse("# my vehicles\nSanchez\n  airbus  # the plane\n\nnot a name\nfaggio2\n");
        assert_eq!(names, ["sanchez", "airbus", "faggio2"]);
        assert_eq!(wrong, ["line 5: \"not a name\" is not a model name"]);
        assert_eq!(parse(""), (vec![], vec![]));
    }

    #[test]
    fn no_list_means_the_defaults() {
        let dir =
            std::env::temp_dir().join(format!("ghst-trainer-vehicles-test-{}", std::process::id()));
        std::fs::create_dir_all(&dir).unwrap();
        assert!(load(&dir).0.is_none());
        std::fs::write(dir.join(FILE_NAME), "bati\n").unwrap();
        assert_eq!(load(&dir).0, Some(vec!["bati".to_owned()]));
        std::fs::write(dir.join(FILE_NAME), "# nothing\n").unwrap();
        assert!(load(&dir).0.is_none(), "an empty list keeps the defaults");
        let _ = std::fs::remove_dir_all(&dir);
    }
}
