//! The document model and the heading classifier (adr-006: English and Spanish headings).

use research_evaluator_lib::parser::model::{classify_heading, Document, FileKind, SectionKind};

#[test]
fn classify_heading_maps_known_english_titles() {
    let cases = [
        ("Problem Statement", SectionKind::Problem),
        ("Statement of the Problem", SectionKind::Problem),
        ("Introduction", SectionKind::Problem),
        ("Objectives", SectionKind::Objectives),
        ("Research Objectives", SectionKind::Objectives),
        ("Aims and Objectives", SectionKind::Objectives),
        ("Literature Review", SectionKind::LiteratureReview),
        ("Related Work", SectionKind::LiteratureReview),
        ("Theoretical Framework", SectionKind::LiteratureReview),
        ("Methodology", SectionKind::Methodology),
        ("Methods", SectionKind::Methodology),
        ("Materials and Methods", SectionKind::Methodology),
        ("Results", SectionKind::Results),
        ("Findings", SectionKind::Results),
        ("Results and Discussion", SectionKind::Results),
        ("Conclusions", SectionKind::Conclusions),
        ("Conclusion", SectionKind::Conclusions),
        ("Conclusions and Future Work", SectionKind::Conclusions),
    ];
    for (title, expected) in cases {
        assert_eq!(classify_heading(title), expected, "{title}");
    }
}

#[test]
fn classify_heading_maps_known_spanish_titles() {
    let cases = [
        ("Planteamiento del problema", SectionKind::Problem),
        ("Introducción", SectionKind::Problem),
        ("Objetivos", SectionKind::Objectives),
        ("Objetivo general", SectionKind::Objectives),
        ("Objetivos específicos", SectionKind::Objectives),
        ("Marco teórico", SectionKind::LiteratureReview),
        ("Revisión de la literatura", SectionKind::LiteratureReview),
        ("Estado del arte", SectionKind::LiteratureReview),
        ("Metodología", SectionKind::Methodology),
        ("Diseño metodológico", SectionKind::Methodology),
        ("Materiales y métodos", SectionKind::Methodology),
        ("Resultados", SectionKind::Results),
        ("Resultados y discusión", SectionKind::Results),
        ("Conclusiones", SectionKind::Conclusions),
        ("Conclusiones y recomendaciones", SectionKind::Conclusions),
    ];
    for (title, expected) in cases {
        assert_eq!(classify_heading(title), expected, "{title}");
    }
}

#[test]
fn classify_heading_returns_other_for_unknown_titles() {
    for title in [
        "Abstract",
        "Acknowledgements",
        "Appendix A",
        "References",
        "Referencias",
        "Agradecimientos",
        "Resumen",
        "Table of Contents",
        "",
        "   ",
    ] {
        assert_eq!(classify_heading(title), SectionKind::Other, "{title:?}");
    }
}

#[test]
fn classify_heading_ignores_numbering_and_chapter_prefixes() {
    let cases = [
        ("1. Introduction", SectionKind::Problem),
        ("2.1 Methodology", SectionKind::Methodology),
        ("III. Results", SectionKind::Results),
        ("IV) Conclusions", SectionKind::Conclusions),
        ("(3) Objectives", SectionKind::Objectives),
        ("Chapter 3: Methodology", SectionKind::Methodology),
        ("Capítulo II - Marco teórico", SectionKind::LiteratureReview),
        ("Sección 4. Resultados", SectionKind::Results),
    ];
    for (title, expected) in cases {
        assert_eq!(classify_heading(title), expected, "{title}");
    }
}

#[test]
fn classify_heading_ignores_case_accents_and_extra_spacing() {
    let cases = [
        ("RESULTS", SectionKind::Results),
        ("  literature   review  ", SectionKind::LiteratureReview),
        ("METODOLOGIA", SectionKind::Methodology),
        ("metodología:", SectionKind::Methodology),
        ("Marco   Teorico", SectionKind::LiteratureReview),
    ];
    for (title, expected) in cases {
        assert_eq!(classify_heading(title), expected, "{title}");
    }
}

#[test]
fn classify_heading_matches_whole_words_only() {
    for title in [
        "Resulting Effects",
        "Methodologically Speaking",
        "Objectivity in Science",
        "Problems of Scale",
        "Conclusive Remarks Elsewhere",
    ] {
        assert_eq!(classify_heading(title), SectionKind::Other, "{title}");
    }
}

#[test]
fn classify_heading_accepts_a_known_title_followed_by_more_words() {
    assert_eq!(
        classify_heading("Methodology and Study Design"),
        SectionKind::Methodology
    );
    assert_eq!(
        classify_heading("Objectives of the Study"),
        SectionKind::Objectives
    );
}

#[test]
fn a_new_document_starts_empty_with_its_source() {
    let document = Document::new(FileKind::Docx);
    assert_eq!(document.source, FileKind::Docx);
    assert!(document.sections.is_empty());
    assert!(document.paragraphs.is_empty());
    assert_eq!(
        (
            document.tables,
            document.figures,
            document.citations,
            document.references
        ),
        (0, 0, 0, 0)
    );
    assert_eq!(document.pages, None);
}

#[test]
fn classify_heading_rejects_generic_words_followed_by_a_topic() {
    for title in [
        "Problem Solving Strategies",
        "Introduction to Neural Networks",
        "Background Noise Removal",
        "Method Validation Checklist",
        "Goals Gradient Hypothesis",
    ] {
        assert_eq!(classify_heading(title), SectionKind::Other, "{title}");
    }
}

#[test]
fn classify_heading_allows_a_longer_heading_after_a_connector() {
    let cases = [
        ("Methodology and Study Design", SectionKind::Methodology),
        ("Objectives of the Study", SectionKind::Objectives),
        ("Resultados y discusión", SectionKind::Results),
        (
            "Planteamiento del Problema de Investigación",
            SectionKind::Problem,
        ),
        ("Objetivos de la investigación", SectionKind::Objectives),
    ];
    for (title, expected) in cases {
        assert_eq!(classify_heading(title), expected, "{title}");
    }
}

#[test]
fn classify_heading_treats_ampersand_and_slash_as_and() {
    let cases = [
        ("Materials & Methods", SectionKind::Methodology),
        ("Results/Discussion", SectionKind::Results),
        ("Results & Discussion", SectionKind::Results),
        ("Objectives / Objetivos", SectionKind::Objectives),
    ];
    for (title, expected) in cases {
        assert_eq!(classify_heading(title), expected, "{title}");
    }
}

#[test]
fn classify_heading_handles_decomposed_accents() {
    // Word, macOS and many PDF extractors write an accent as a letter plus a combining mark.
    let cases = [
        ("Marco teo\u{301}rico", SectionKind::LiteratureReview),
        ("Metodologi\u{301}a", SectionKind::Methodology),
        ("Introduccio\u{301}n", SectionKind::Problem),
        (
            "Disen\u{303}o metodolo\u{301}gico",
            SectionKind::Methodology,
        ),
        ("Conclusio\u{301}nes", SectionKind::Conclusions),
    ];
    for (title, expected) in cases {
        assert_eq!(classify_heading(title), expected, "{title:?}");
    }
}

#[test]
fn a_lone_numeral_is_not_stripped_to_nothing() {
    assert_eq!(classify_heading("X"), SectionKind::Other);
    assert_eq!(classify_heading("I"), SectionKind::Other);
    assert_eq!(classify_heading("2"), SectionKind::Other);
}

mod presence {
    use research_evaluator_lib::parser::model::{
        Document, FileKind, Section, SectionKind, SectionPresence,
    };

    fn section(kind: SectionKind, title: &str, text: &str) -> Section {
        Section {
            kind,
            title: title.to_owned(),
            text: text.to_owned(),
        }
    }

    #[test]
    fn missing_objectives_is_not_found() {
        let mut document = Document::new(FileKind::Docx);
        document
            .sections
            .push(section(SectionKind::Problem, "Introduction", "text"));
        assert_eq!(
            document.section(SectionKind::Objectives),
            SectionPresence::NotFound
        );
        assert!(matches!(
            document.section(SectionKind::Problem),
            SectionPresence::Found(_)
        ));
    }

    #[test]
    fn two_sections_of_one_kind_are_joined_in_order() {
        let mut document = Document::new(FileKind::Docx);
        document
            .sections
            .push(section(SectionKind::Results, "Results", "first"));
        document
            .sections
            .push(section(SectionKind::Problem, "Introduction", "other kind"));
        document.sections.push(section(
            SectionKind::Results,
            "Results and Discussion",
            "second",
        ));
        match document.section(SectionKind::Results) {
            SectionPresence::Found(found) => {
                assert_eq!(
                    found.text,
                    "first

second"
                );
                assert_eq!(found.title, "Results", "the title is the first one");
            }
            SectionPresence::NotFound => panic!("expected a section"),
        }
    }

    #[test]
    fn an_other_section_is_still_never_found() {
        let mut document = Document::new(FileKind::Docx);
        document
            .sections
            .push(section(SectionKind::Other, "Abstract", "text"));
        assert_eq!(
            document.section(SectionKind::Other),
            SectionPresence::NotFound
        );
    }
}

#[test]
fn a_misspelled_known_heading_is_still_recognised() {
    for (title, expected) in [
        ("Metolodologia", SectionKind::Methodology),
        ("3. Metodolgía", SectionKind::Methodology),
        ("Introducion", SectionKind::Problem),
        ("Planteamineto del problema", SectionKind::Problem),
        ("Objetivos especifcos", SectionKind::Objectives),
        ("Conclusines", SectionKind::Conclusions),
        ("Litrature Review", SectionKind::LiteratureReview),
    ] {
        assert_eq!(classify_heading(title), expected, "{title}");
    }
}

#[test]
fn a_near_word_that_is_not_a_typo_of_a_heading_stays_unknown() {
    for title in [
        // a singular or plural is a different word, often a table header
        "Resultado",
        "Objective",
        "Mitología",
        // other words two edits away from a heading
        "Inclusiones",
        "Metrología",
        "Producción",
        "Metas",
        // short words are never guessed
        "Metod",
        "Goles",
        // two misspelled words are too far from the phrase
        "Planteamineto del probelma",
        // a typo is not forgiven inside a longer title
        "Metolodologia de la enseñanza",
    ] {
        assert_eq!(classify_heading(title), SectionKind::Other, "{title}");
    }
}
