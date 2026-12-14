//! The normalized document model every parser produces, and the heading classifier that maps a
//! heading to one of the section kinds. English and Spanish headings are recognized (adr-006).

use std::borrow::Cow;

/// The kind of file a document was read from.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum FileKind {
    Pdf,
    Docx,
}

/// The section kinds the evaluation recognizes. Anything else is `Other`.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, serde::Serialize, serde::Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum SectionKind {
    Problem,
    Objectives,
    LiteratureReview,
    Methodology,
    Results,
    Conclusions,
    Other,
}

/// One detected section: its kind, its heading as written and its text.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Section {
    pub kind: SectionKind,
    pub title: String,
    pub text: String,
}

/// The result of parsing a file.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Document {
    pub sections: Vec<Section>,
    pub paragraphs: Vec<String>,
    /// Body paragraphs before the first section heading, or all of them when there is none.
    /// They belong to no section, but the revision index keeps them (adr-017).
    pub preamble: Vec<String>,
    /// Every heading of the body, including those deeper than a section.
    pub headings: usize,
    pub tables: usize,
    pub figures: usize,
    pub citations: usize,
    pub references: usize,
    pub pages: Option<usize>,
    pub source: FileKind,
    /// The file name (never the folder), for the report cover.
    pub name: Option<String>,
}

/// Whether a section kind was found in the document. A section that is not found is excluded
/// from the score and the weights are renormalized (adr-007); it is never a zero.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum SectionPresence<'a> {
    /// Borrowed when the document has one section of the kind, owned when several were joined.
    Found(Cow<'a, Section>),
    NotFound,
}

impl Document {
    /// The section of `kind`: every section of that kind in document order, their texts joined
    /// with a blank line and the title of the first (a thesis can state its problem in the
    /// introduction and again under its own heading, and both are read). A part with no text adds
    /// nothing. `SectionKind::Other` is never found, because it is not a section to evaluate.
    pub fn section(&self, kind: SectionKind) -> SectionPresence<'_> {
        if kind == SectionKind::Other {
            return SectionPresence::NotFound;
        }
        let mut parts = self.sections.iter().filter(|section| section.kind == kind);
        let Some(first) = parts.next() else {
            return SectionPresence::NotFound;
        };
        let rest: Vec<&Section> = parts.collect();
        if rest.is_empty() {
            return SectionPresence::Found(Cow::Borrowed(first));
        }
        let text = std::iter::once(first)
            .chain(rest)
            .map(|section| section.text.as_str())
            .filter(|text| !text.trim().is_empty())
            .collect::<Vec<_>>()
            .join(
                "

",
            );
        SectionPresence::Found(Cow::Owned(Section {
            kind,
            title: first.title.clone(),
            text,
        }))
    }

    /// An empty document read from a file of kind `source`.
    pub fn new(source: FileKind) -> Self {
        Self {
            sections: Vec::new(),
            paragraphs: Vec::new(),
            preamble: Vec::new(),
            headings: 0,
            tables: 0,
            figures: 0,
            citations: 0,
            references: 0,
            pages: None,
            source,
            name: None,
        }
    }
}

/// The recognized headings, normalized (lowercase, no accents, words separated by one space).
/// A heading matches when it equals one of these phrases, or starts with one followed by a
/// connector word and more words, so "Methodology and Study Design" is Methodology but
/// "Problem Solving Strategies" and "Resulting Effects" are not. Precision matters more than
/// recall: a missed heading is reported as Not found, a wrong match scores the wrong text.
const HEADINGS: &[(SectionKind, &[&str])] = &[
    (
        SectionKind::Problem,
        &[
            // English
            "problem statement",
            "statement of the problem",
            "problem definition",
            "problem",
            "introduction",
            // Spanish
            "planteamiento del problema",
            "definicion del problema",
            "descripcion del problema",
            "formulacion del problema",
            "problema",
            "introduccion",
        ],
    ),
    (
        SectionKind::Objectives,
        &[
            "objectives",
            "research objectives",
            "aims and objectives",
            "aims",
            "goals",
            "objetivos",
            "objetivo general",
            "objetivos especificos",
            "objetivo",
        ],
    ),
    (
        SectionKind::LiteratureReview,
        &[
            "literature review",
            "review of the literature",
            "related work",
            "background",
            "theoretical framework",
            "state of the art",
            "marco teorico",
            "marco conceptual",
            "revision de la literatura",
            "revision bibliografica",
            "estado del arte",
            "antecedentes",
        ],
    ),
    (
        SectionKind::Methodology,
        &[
            "methodology",
            "research methodology",
            "research design",
            "materials and methods",
            "methods",
            "method",
            "metodologia",
            "diseno metodologico",
            "diseno de la investigacion",
            "materiales y metodos",
            "metodos",
            "metodo",
        ],
    ),
    (
        SectionKind::Results,
        &[
            "results and discussion",
            "results",
            "findings",
            "data analysis",
            "resultados y discusion",
            "resultados",
            "hallazgos",
            "analisis de resultados",
        ],
    ),
    (
        SectionKind::Conclusions,
        &[
            "conclusions and future work",
            "conclusions",
            "conclusion",
            "concluding remarks",
            "final remarks",
            "conclusiones y recomendaciones",
            "conclusiones",
            "consideraciones finales",
        ],
    ),
];

/// Headings that start the reference list, normalized like `HEADINGS`.
const REFERENCE_HEADINGS: &[&str] = &[
    "references",
    "bibliography",
    "works cited",
    "referencias",
    "referencias bibliograficas",
    "bibliografia",
];

/// True when `title` is the heading of the reference list ("References", "Bibliografía").
pub fn is_references_heading(title: &str) -> bool {
    let words = words_of(title);
    let words = strip_numbering(&words);
    REFERENCE_HEADINGS.contains(&words.join(" ").as_str())
}

/// Words that introduce a number and are dropped with it: "Chapter 3", "Capítulo II".
const NUMBER_PREFIXES: &[&str] = &["chapter", "capitulo", "section", "seccion", "part", "parte"];

/// Words that may join a known phrase to a longer heading: "objectives of the study".
const CONNECTORS: &[&str] = &["and", "y", "e", "of", "de", "del", "for"];

const ROMAN: &[&str] = &["i", "ii", "iii", "iv", "v", "vi", "vii", "viii", "ix", "x"];

/// Maps a heading to its section kind, or `Other` when it is not recognized.
pub fn classify_heading(title: &str) -> SectionKind {
    let words = words_of(title);
    let words = strip_numbering(&words);
    if words.is_empty() {
        return SectionKind::Other;
    }
    let exact = |phrase: &[&str]| {
        let n = phrase.len();
        words.len() >= n
            && words
                .iter()
                .zip(phrase)
                .all(|(word, expected)| word == expected)
            && (words.len() == n
                || (words.len() > n + 1 && CONNECTORS.contains(&words[n].as_str())))
    };
    // An exact name always wins; a misspelled one is only looked for when there is none.
    kind_of(exact)
        .or_else(|| kind_of(|phrase| is_misspelling(&words, phrase)))
        .unwrap_or(SectionKind::Other)
}

/// The kind of the first known phrase that `matches`.
fn kind_of(matches: impl Fn(&[&str]) -> bool) -> Option<SectionKind> {
    HEADINGS
        .iter()
        .find(|(_, phrases)| {
            phrases
                .iter()
                .any(|phrase| matches(&phrase.split(' ').collect::<Vec<_>>()))
        })
        .map(|(kind, _)| *kind)
}

/// Whether the title is the phrase with one word misspelled, such as "Metolodologia". The whole
/// title must be the phrase, so a typo inside a longer line is not guessed at.
fn is_misspelling(words: &[String], phrase: &[&str]) -> bool {
    if words.len() != phrase.len() {
        return false;
    }
    let mut different = words
        .iter()
        .zip(phrase)
        .filter(|(word, expected)| word != *expected);
    match (different.next(), different.next()) {
        (Some((word, expected)), None) => is_typo(word, expected),
        _ => false,
    }
}

/// Whether `word` is a slip of the pen for `expected`. Only long words that keep their first
/// letter are forgiven (one edit from 9 letters, two from 11 when none is missing), and a singular or plural is a different word, not a typo: a
/// table header "Resultado" must not open the Results.
fn is_typo(word: &str, expected: &str) -> bool {
    let plural_of = |long: &str, short: &str| {
        long.strip_prefix(short)
            .is_some_and(|rest| rest == "s" || rest == "es")
    };
    if plural_of(word, expected) || plural_of(expected, word) {
        return false;
    }
    // A slip rarely hits the first letter: "Inclusiones" is not "conclusiones".
    if word.chars().next() != expected.chars().next() {
        return false;
    }
    let length = expected.chars().count();
    let allowed = match length {
        0..=8 => return false,
        9..=10 => 1,
        // Two slips only when no letter is missing: "Metrología" is not "metodologia".
        _ if word.chars().count() < length => 1,
        _ => 2,
    };
    edit_distance(word, expected) <= allowed
}

/// The number of letters to insert, delete or change to turn one word into the other.
fn edit_distance(a: &str, b: &str) -> usize {
    let b: Vec<char> = b.chars().collect();
    let mut row: Vec<usize> = (0..=b.len()).collect();
    for (i, x) in a.chars().enumerate() {
        let mut diagonal = row[0];
        row[0] = i + 1;
        for (j, y) in b.iter().enumerate() {
            let changed = diagonal + usize::from(x != *y);
            diagonal = row[j + 1];
            row[j + 1] = changed.min(row[j] + 1).min(diagonal + 1);
        }
    }
    row[b.len()]
}

/// Lowercases the title, removes accents (precomposed or combining) and splits it into
/// alphanumeric words. `&` and `/` count as "and".
fn words_of(title: &str) -> Vec<String> {
    let mut folded = String::with_capacity(title.len());
    for c in title.chars().flat_map(char::to_lowercase) {
        match c {
            // Combining marks, such as the accent in a decomposed "e" + U+0301, are dropped so
            // they do not split the word.
            '\u{300}'..='\u{36f}' => {}
            '&' | '/' => folded.push_str(" and "),
            'á' | 'à' | 'ä' | 'â' => folded.push('a'),
            'é' | 'è' | 'ë' | 'ê' => folded.push('e'),
            'í' | 'ì' | 'ï' | 'î' => folded.push('i'),
            'ó' | 'ò' | 'ö' | 'ô' => folded.push('o'),
            'ú' | 'ù' | 'ü' | 'û' => folded.push('u'),
            'ñ' => folded.push('n'),
            other if other.is_alphanumeric() => folded.push(other),
            _ => folded.push(' '),
        }
    }
    folded.split_whitespace().map(str::to_owned).collect()
}

/// Drops leading numbering such as "1", "2 1", "III" and "chapter 3", keeping at least one word.
fn strip_numbering(words: &[String]) -> Vec<String> {
    let is_number = |word: &str| word.chars().all(|c| c.is_ascii_digit()) || ROMAN.contains(&word);
    let mut start = 0;
    while start + 1 < words.len() {
        let word = words[start].as_str();
        if is_number(word) || NUMBER_PREFIXES.contains(&word) {
            start += 1;
        } else {
            break;
        }
    }
    words[start..].to_vec()
}
