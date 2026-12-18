use std::{fs, path::PathBuf};

use rushdown::{new_markdown_to_html, parser, renderer::html, test::MarkdownTestSuite};
use rushdown_definition_list::{
    definition_list_html_renderer_extension, definition_list_parser_extension,
    DefinitionListParserOptions,
};

fn data_path(name: &str) -> PathBuf {
    PathBuf::from(env!("CARGO_MANIFEST_DIR"))
        .join("tests")
        .join("fixtures")
        .join(name)
}

#[test]
fn test_definition_list() {
    let path = data_path("definition_list.txt");
    let s = fs::read_to_string(&path).expect("failed to read definition_list.txt");
    let suite = MarkdownTestSuite::with_str(s.as_str()).unwrap();
    let markdown_to_html = new_markdown_to_html(
        parser::Options::default(),
        html::Options {
            allows_unsafe: true,
            xhtml: false,
            ..Default::default()
        },
        definition_list_parser_extension(DefinitionListParserOptions::default()),
        definition_list_html_renderer_extension(),
    );
    suite.execute(&markdown_to_html)
}

fn render_term_attributes(
    source: &str,
    attributes: bool,
    term_options: DefinitionListParserOptions,
) -> String {
    let markdown_to_html = new_markdown_to_html(
        parser::Options {
            attributes,
            ..Default::default()
        },
        html::Options {
            allows_unsafe: true,
            xhtml: false,
            ..Default::default()
        },
        definition_list_parser_extension(term_options),
        definition_list_html_renderer_extension(),
    );
    let mut output = String::new();
    markdown_to_html(&mut output, source).unwrap();
    output
}

#[test]
fn test_definition_list_term_attribute() {
    let cases = [
        (
            "disabled by default",
            false,
            DefinitionListParserOptions::default(),
            "Term {#term-foo .glossary}\n: Desc\n",
            "<dl>\n<dt>Term {#term-foo .glossary}</dt>\n<dd>Desc</dd>\n</dl>\n",
        ),
        (
            "enabled by parser attributes option",
            true,
            DefinitionListParserOptions::default(),
            "Term {#term-foo .glossary}\n: Desc\n",
            "<dl>\n<dt id=\"term-foo\" class=\"glossary\">Term</dt>\n<dd>Desc</dd>\n</dl>\n",
        ),
        (
            "enabled by extension option",
            false,
            DefinitionListParserOptions { attribute: true },
            "Term {#term-foo .glossary}\n: Desc\n",
            "<dl>\n<dt id=\"term-foo\" class=\"glossary\">Term</dt>\n<dd>Desc</dd>\n</dl>\n",
        ),
        (
            "multiple terms for a description and following items",
            true,
            DefinitionListParserOptions::default(),
            r#"Term 1 {#t1}
Term 2 {.c2}
:   Definition a

Term 3 {#t3 .c3}
:   Definition b
"#,
            r#"<dl>
<dt id="t1">Term 1</dt>
<dt class="c2">Term 2</dt>
<dd>Definition a</dd>
<dt id="t3" class="c3">Term 3</dt>
<dd>Definition b</dd>
</dl>
"#,
        ),
        (
            "each term is parsed separately",
            true,
            DefinitionListParserOptions::default(),
            r#"A {#a}
B
C {.c}
: Desc
"#,
            r#"<dl>
<dt id="a">A</dt>
<dt>B</dt>
<dt class="c">C</dt>
<dd>Desc</dd>
</dl>
"#,
        ),
        (
            "invalid, escaped and non-trailing blocks stay literal",
            true,
            DefinitionListParserOptions::default(),
            r#"A {#a
B \{#b}
C {#c} d
: Desc
"#,
            r#"<dl>
<dt>A {#a</dt>
<dt>B {#b}</dt>
<dt>C {#c} d</dt>
<dd>Desc</dd>
</dl>
"#,
        ),
    ];

    for (name, attributes, term_options, source, expected) in cases {
        let got = render_term_attributes(source, attributes, term_options);
        assert_eq!(got, expected, "{name}");
    }
}
