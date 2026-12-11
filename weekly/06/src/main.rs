pub struct ImportantExcerpt<'a> {
    pub part: &'a str,
}

impl<'a> ImportantExcerpt<'a> {
    pub fn level(&self) -> i32 {
        3
    }

    pub fn announce_and_return_part(&self, announcement: &str) -> &str {
        println!("{announcement}");
        self.part
    }
}

pub fn first_or_default<'a>(text1: &'a str, text2: &'a str, threshold: usize) -> &'a str {
    if text1.len() >= threshold {
        text1
    } else {
        text2
    }
}

pub fn first_word<'a>(s: &'a str) -> &'a str {
    s.split_whitespace().next().unwrap_or(s)
}

pub fn find_longest_excerpt<'a>(excerpts: &'a [ImportantExcerpt]) -> Option<&'a str> {
    excerpts
        .iter()
        .map(|excerpt| excerpt.part)
        .max_by_key(|&part| part.len())
}

fn main() {}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_first_or_default() {
        assert_eq!(first_or_default("", "text2", 0), "");
        assert_eq!(first_or_default("text1", "", 0), "text1");

        assert_eq!(first_or_default("l_o_n_g", "default_text", 0), "l_o_n_g");
        assert_eq!(first_or_default("l_o_n_g", "default_text", 6), "l_o_n_g");
        assert_eq!(first_or_default("l_o_n_g", "default_text", 7), "l_o_n_g");
        assert_eq!(
            first_or_default("l_o_n_g", "default_text", 8),
            "default_text"
        );
        assert_eq!(
            first_or_default("l_o_n_g", "default_text", 99),
            "default_text"
        );
    }

    #[test]
    fn test_first_word() {
        assert_eq!(first_word(""), "");
        assert_eq!(first_word("word"), "word");
        assert_eq!(first_word("word"), "word");

        assert_eq!(first_word("first word second word"), "first");
        assert_eq!(first_word("first-word, second-word"), "first-word,");
        assert_eq!(first_word("първа дума втора дума"), "първа");
    }

    #[test]
    fn test_find_longest() {
        assert_eq!(find_longest_excerpt(&[]), None);

        assert_eq!(
            find_longest_excerpt(&[ImportantExcerpt { part: "text1" },]),
            Some("text1")
        );

        assert_eq!(
            find_longest_excerpt(&[
                ImportantExcerpt { part: "foobar" },
                ImportantExcerpt { part: "guf" },
            ]),
            Some("foobar")
        );

        assert_eq!(
            find_longest_excerpt(&[
                ImportantExcerpt { part: "guf" },
                ImportantExcerpt { part: "foobar" },
            ]),
            Some("foobar")
        );
    }

    #[test]
    fn test_find_longest_2() {
        let text1 = String::from("l_o_n_g_e_r-text");
        let text2 = String::from("short-text");

        let excerpts = vec![
            ImportantExcerpt {
                part: text1.as_str(),
            },
            ImportantExcerpt {
                part: text2.as_str(),
            },
        ];

        assert_eq!(find_longest_excerpt(&excerpts), Some(text1.as_str()));
    }
}
