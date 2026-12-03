//! Citation counting: numeric brackets and author-year parentheses, counted conservatively.

use research_evaluator_lib::parser::metrics::count_citations;
use research_evaluator_lib::parser::model::is_references_heading;

#[test]
fn numeric_citations_are_counted() {
    assert_eq!(
        count_citations("as shown in [1] and [2, 3] and [4-6] and [7–9]"),
        4
    );
    assert_eq!(count_citations("see [12]"), 1);
}

#[test]
fn author_year_citations_are_counted() {
    assert_eq!(
        count_citations("this (Smith, 2020) and (Jones et al., 2019)"),
        2
    );
    assert_eq!(count_citations("this (Smith & Lee 2018)"), 1);
    assert_eq!(count_citations("esto (García, 2021)"), 1);
}

#[test]
fn several_author_years_in_one_parenthesis_count_separately() {
    assert_eq!(count_citations("(Smith, 2020; Lee, 2019; Wu, 2018)"), 3);
}

#[test]
fn ordinary_brackets_and_parentheses_are_not_citations() {
    for text in [
        "a list [a, b] and [x]",
        "see figure (a) and (b)",
        "in the year (2020)",
        "[ ]",
        "[]",
        "(see below)",
        "an array [0] is not a citation? [i]",
        "version (v2, build 1234)",
        "",
    ] {
        // "[0]" is numeric and counts; every other example here must be zero.
        let expected = usize::from(text.contains("[0]"));
        assert_eq!(count_citations(text), expected, "{text:?}");
    }
}

#[test]
fn unbalanced_brackets_do_not_panic_or_count() {
    assert_eq!(count_citations("broken [1 and (Smith, 2020"), 0);
    assert_eq!(count_citations("] ) ["), 0);
}

#[test]
fn reference_list_headings_are_recognized_in_both_languages() {
    for title in [
        "References",
        "REFERENCES",
        "Bibliography",
        "Works Cited",
        "Referencias",
        "Referencias bibliográficas",
        "Bibliografía",
        "7. References",
        "Capítulo 8 Referencias",
    ] {
        assert!(is_references_heading(title), "{title}");
    }
    for title in ["Reference Architecture", "Results", "Introduction", ""] {
        assert!(!is_references_heading(title), "{title}");
    }
}
