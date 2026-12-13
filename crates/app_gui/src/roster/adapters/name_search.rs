use unicode_normalization::UnicodeNormalization;
use unicode_normalization::char::is_combining_mark;

/// The words of a student's name, ready to be searched.
pub struct SearchableName {
    words: Vec<String>,
}

impl SearchableName {
    pub fn of(name: &str) -> Self {
        Self {
            words: words_of(name),
        }
    }
}

pub struct NameSearch {
    words: Vec<String>,
}

impl NameSearch {
    pub fn for_query(query: &str) -> Self {
        Self {
            words: words_of(query),
        }
    }

    pub fn is_part_of(&self, name: &SearchableName) -> bool {
        self.all_found_in(name, |word, searched| word.contains(searched))
    }

    pub fn is_nearly_part_of(&self, name: &SearchableName) -> bool {
        self.all_found_in(name, |word, searched| {
            word.contains(searched) || is_typo_of(word, searched)
        })
    }

    fn all_found_in(&self, name: &SearchableName, found: impl Fn(&str, &str) -> bool) -> bool {
        self.words
            .iter()
            .all(|searched| name.words.iter().any(|word| found(word, searched)))
    }
}

fn is_typo_of(word: &str, searched: &str) -> bool {
    strsim::osa_distance(word, searched) <= typos_tolerated_in(searched)
}

fn typos_tolerated_in(searched: &str) -> usize {
    match searched.chars().count() {
        ..4 => 0,
        4..8 => 1,
        _ => 2,
    }
}

fn words_of(text: &str) -> Vec<String> {
    let plain: String = text
        .nfd()
        .filter(|character| !is_combining_mark(*character))
        .flat_map(char::to_lowercase)
        .collect();

    plain.split_whitespace().map(str::to_owned).collect()
}
