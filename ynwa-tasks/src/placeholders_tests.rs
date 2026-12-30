use crate::placeholders::{extract_params, parse_description, DescriptionPart, TemplateParam};

fn text(value: &str) -> DescriptionPart {
    DescriptionPart::Text(value.to_string())
}

fn param(name: &str, default_value: &str) -> DescriptionPart {
    DescriptionPart::Param {
        name: name.to_string(),
        default_value: default_value.to_string(),
    }
}

fn reference(name: &str) -> DescriptionPart {
    DescriptionPart::Ref {
        name: name.to_string(),
    }
}

#[test]
fn parses_empty_and_plain_text_descriptions() {
    assert_eq!(parse_description(""), Vec::<DescriptionPart>::new());
    assert_eq!(
        parse_description("Press the nearest opponent."),
        vec![text("Press the nearest opponent.")]
    );
}

#[test]
fn preserves_cyrillic_text_around_placeholders() {
    assert_eq!(
        parse_description("Если ты среди {let press_count = 3} ближайших - {press_count}\nОтбор."),
        vec![
            text("Если ты среди "),
            param("press_count", "3"),
            text(" ближайших - "),
            reference("press_count"),
            text("\nОтбор."),
        ]
    );
}

#[test]
fn parses_parameter_declaration_values() {
    let cases = [
        ("{let press_count = 3}", ("press_count", "3")),
        ("{let zone = region A1:B2}", ("zone", "region A1:B2")),
        (
            "{let targets = teammates[...]}",
            ("targets", "teammates[...]"),
        ),
        (
            "{let targets = teammates[9, 10]}",
            ("targets", "teammates[9, 10]"),
        ),
        ("{let\tcount\t=\t7}", ("count", "7")),
        ("{  let padded =  value  }", ("padded", "value")),
        ("{let predicate = a == b}", ("predicate", "a == b")),
    ];

    for (source, (name, default_value)) in cases {
        assert_eq!(
            parse_description(source),
            vec![param(name, default_value)],
            "description {source:?}"
        );
    }
}

#[test]
fn parses_adjacent_and_boundary_placeholders_without_empty_text() {
    assert_eq!(
        parse_description("{let a = 1}{let b = 2}"),
        vec![param("a", "1"), param("b", "2")]
    );
    assert_eq!(
        parse_description("{let a = 1}tail"),
        vec![param("a", "1"), text("tail")]
    );
    assert_eq!(
        parse_description("head{let a = 1}"),
        vec![text("head"), param("a", "1")]
    );
}

#[test]
fn parses_references_and_unknown_placeholders() {
    assert_eq!(
        parse_description("{press_count} then {other} and {press_count}"),
        vec![
            reference("press_count"),
            text(" then "),
            reference("other"),
            text(" and "),
            reference("press_count"),
        ]
    );
}

#[test]
fn treats_near_miss_let_forms_as_references() {
    let cases = [
        ("{letter}", "letter"),
        ("{let_x = 1}", "let_x = 1"),
        ("{let 123 = 5}", "let 123 = 5"),
        ("{let x}", "let x"),
        ("{let = 5}", "let = 5"),
    ];

    for (source, expected_name) in cases {
        assert_eq!(
            parse_description(source),
            vec![reference(expected_name)],
            "description {source:?}"
        );
    }
}

#[test]
fn parses_empty_default_parameter() {
    assert_eq!(parse_description("{let x = }"), vec![param("x", "")]);
}

#[test]
fn preserves_duplicate_parameter_declarations() {
    assert_eq!(
        parse_description("{let x = 1} and {let x = 2}"),
        vec![param("x", "1"), text(" and "), param("x", "2")]
    );
}

#[test]
fn keeps_empty_and_whitespace_braces_as_text() {
    assert_eq!(parse_description("{}"), vec![text("{}")]);
    assert_eq!(parse_description("{   }"), vec![text("{   }")]);
    assert_eq!(parse_description("a{}b{ \t }c"), vec![text("a{}b{ \t }c")]);
}

#[test]
fn keeps_stray_and_unclosed_braces_as_text() {
    assert_eq!(
        parse_description("stray } brace"),
        vec![text("stray } brace")]
    );
    assert_eq!(
        parse_description("unclosed { brace"),
        vec![text("unclosed { brace")]
    );
    assert_eq!(parse_description("}"), vec![text("}")]);
    assert_eq!(parse_description("{"), vec![text("{")]);
}

#[test]
fn restarts_at_newer_brace_before_closing_brace() {
    assert_eq!(
        parse_description("start { broken {let x = 1} end"),
        vec![text("start { broken "), param("x", "1"), text(" end")]
    );
}

#[test]
fn extracts_parameters_in_declaration_order() {
    let description =
        "Use {let press_count = 3}, {other}, and {let targets = teammates[9, 10]} again {press_count}.";
    assert_eq!(
        extract_params(description),
        vec![
            TemplateParam {
                name: "press_count".to_string(),
                default_value: "3".to_string(),
            },
            TemplateParam {
                name: "targets".to_string(),
                default_value: "teammates[9, 10]".to_string(),
            },
        ]
    );
}

#[test]
fn extracts_duplicate_parameters_in_order() {
    assert_eq!(
        extract_params("{let x = 1} {let x = 2}"),
        vec![
            TemplateParam {
                name: "x".to_string(),
                default_value: "1".to_string(),
            },
            TemplateParam {
                name: "x".to_string(),
                default_value: "2".to_string(),
            },
        ]
    );
}

#[test]
fn extracts_no_parameters_from_plain_description() {
    assert_eq!(extract_params("No placeholders here."), Vec::new());
}
