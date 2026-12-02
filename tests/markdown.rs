//! Frontmatter, CommonMark and the helpers they lean on.

mod common;

use larablog::{HtmlInput, Markdown, MarkdownSettings, support, yaml};
use serde_json::json;

fn html(markdown: &str) -> String {
    Markdown::convert(markdown, &MarkdownSettings::default(), "http://localhost").html
}

#[test]
fn frontmatter_is_split_from_the_body() {
    let (meta, body) =
        Markdown::split("---\ntitle: \"A title\"\ntags: [a, b]\ndraft: true\n---\n\nBody.\n").expect("valid");

    assert_eq!(meta["title"], json!("A title"));
    assert_eq!(meta["tags"], json!(["a", "b"]));
    assert_eq!(meta["draft"], json!(true));
    assert_eq!(body, "\nBody.\n");
}

#[test]
fn a_file_with_no_frontmatter_is_all_body() {
    let (meta, body) = Markdown::split("Just text.\n").expect("valid");

    assert!(meta.is_empty());
    assert_eq!(body, "Just text.\n");
}

#[test]
fn a_byte_order_mark_and_windows_line_endings_are_read() {
    let (meta, body) = Markdown::split("\u{feff}---\r\ntitle: Win\r\n---\r\nBody.\r\n").expect("valid");

    assert_eq!(meta["title"], json!("Win"));
    assert_eq!(body, "Body.\r\n");
}

#[test]
fn broken_yaml_is_an_invalid_post() {
    let error = Markdown::split("---\ntitle: [unclosed\n---\nBody.").expect_err("broken");

    assert!(
        error.to_string().starts_with("The frontmatter is not valid YAML"),
        "{error}"
    );
}

#[test]
fn yaml_keeps_the_order_of_a_top_level_mapping_and_types_its_scalars() {
    let entries =
        yaml::parse_entries("zeta:\n  name: Z\nalpha:\n  name: A\n  n: 3\n  ok: yes\n  when: 2026-09-01\n  none: ~\n")
            .expect("valid");

    assert_eq!(
        entries.iter().map(|(key, _)| key.as_str()).collect::<Vec<_>>(),
        ["zeta", "alpha"]
    );
    assert_eq!(entries[1].1["n"], json!(3));
    assert_eq!(entries[1].1["ok"], json!("yes"), "YAML 1.2 has no yes/no booleans");
    assert_eq!(
        entries[1].1["when"],
        json!("2026-09-01"),
        "a date stays text until a post reads it"
    );
    assert!(entries[1].1["none"].is_null());
}

#[test]
fn dates_are_read_in_the_formats_a_frontmatter_uses() {
    let day = |text: &str| support::parse_date(text).map(support::atom);

    assert_eq!(day("2026-09-01").as_deref(), Some("2026-09-01T00:00:00+00:00"));
    assert_eq!(day("2026-09-01 10:30").as_deref(), Some("2026-09-01T10:30:00+00:00"));
    assert_eq!(day("2026-09-01T10:30:00").as_deref(), Some("2026-09-01T10:30:00+00:00"));
    assert_eq!(
        day("2026-09-01T00:00:00+01:00").as_deref(),
        Some("2026-08-31T23:00:00+00:00")
    );
    assert_eq!(
        day("2026-09-01T10:30:00Z").as_deref(),
        Some("2026-09-01T10:30:00+00:00")
    );
    assert_eq!(day("not a date"), None);
    assert_eq!(day(""), None);
}

#[test]
fn long_dates_follow_the_language_of_the_page() {
    let date = support::parse_date("2026-09-01").expect("a date");

    assert_eq!(support::long_date(date, "en"), "September 1, 2026");
    assert_eq!(support::long_date(date, "es"), "1 de septiembre de 2026");
    assert_eq!(support::long_date(date, "ca"), "1 de setembre de 2026");
    assert_eq!(
        support::long_date(support::parse_date("2026-04-02").expect("a date"), "ca"),
        "2 d'abril de 2026"
    );
    assert_eq!(support::long_date(date, "de"), "1. September 2026");
    assert_eq!(support::long_date(date, "xx"), "2026-09-01");
}

#[test]
fn the_word_count_is_php_s() {
    assert_eq!(support::word_count("<p>Two words</p>"), 2);
    assert_eq!(support::word_count("it's well-known"), 2);
    assert_eq!(
        support::word_count("información"),
        2,
        "PHP counts words in the C locale"
    );
}

#[test]
fn slugs_are_transliterated_as_laravel_php_does() {
    assert_eq!(support::slug("Ingeniería"), "ingenieria");
    assert_eq!(support::slug("¿Cómo va esto?"), "como-va-esto");
    assert_eq!(support::slug("PHP 8.5 & Laravel"), "php-85-laravel");
}

#[test]
fn github_flavoured_markdown_is_on() {
    let output = html("| a | b |\n|---|---|\n| 1 | 2 |\n\n~~gone~~ and https://example.org/page\n\n- [x] done\n");

    assert!(output.contains("<table>"), "{output}");
    assert!(output.contains("<del>gone</del>"));
    assert!(
        output.contains(r#"href="https://example.org/page">https://example.org/page</a>"#),
        "{output}"
    );
    assert!(output.contains(r#"type="checkbox""#));
}

#[test]
fn headings_other_than_h2_and_h3_get_no_anchor_and_existing_ids_are_kept() {
    let rendered = Markdown::convert(
        "# Title\n\n## One\n\n<h3 id=\"mine\">Hand</h3>\n\n#### Deep\n",
        &MarkdownSettings::default(),
        "http://localhost",
    );

    assert!(rendered.html.contains("<h1>Title</h1>"), "{}", rendered.html);
    assert!(rendered.html.contains("<h4>Deep</h4>"));
    assert_eq!(
        rendered
            .headings
            .iter()
            .map(|heading| heading.id.as_str())
            .collect::<Vec<_>>(),
        ["one", "mine"]
    );
    assert_eq!(rendered.headings[1].level, 3);
}

#[test]
fn links_to_the_applications_own_host_are_not_external() {
    let output = html("[in](http://localhost/a) [out](https://example.org/) [mail](mailto:a@b.c) [rel](/x)");

    assert!(output.contains(r#"<a href="http://localhost/a">"#), "{output}");
    assert!(output.contains(r#"<a rel="noopener noreferrer" target="_blank" href="https://example.org/">"#));
    assert!(output.contains(r#"<a href="mailto:a@b.c">"#));
    assert!(output.contains(r#"<a href="/x">"#));
}

#[test]
fn external_links_can_be_turned_off() {
    let settings = MarkdownSettings {
        external_links: false,
        ..MarkdownSettings::default()
    };

    assert!(
        !Markdown::convert("[out](https://example.org/)", &settings, "http://localhost")
            .html
            .contains("target=")
    );
}

#[test]
fn unsafe_links_are_dropped_unless_allowed() {
    assert!(html("[x](javascript:alert(1))").contains(r#"<a href="">x</a>"#));

    let settings = MarkdownSettings {
        allow_unsafe_links: true,
        ..MarkdownSettings::default()
    };

    assert!(
        Markdown::convert("[x](javascript:alert(1))", &settings, "http://localhost")
            .html
            .contains("javascript:")
    );
}

#[test]
fn raw_html_is_allowed_stripped_or_escaped_and_scripts_are_always_filtered() {
    assert!(html("<b>raw</b>").contains("<b>raw</b>"));
    assert!(
        html("<script>alert(1)</script>").contains("&lt;script>"),
        "the GFM tag filter"
    );

    let strip = MarkdownSettings {
        html_input: HtmlInput::Strip,
        ..MarkdownSettings::default()
    };
    let escape = MarkdownSettings {
        html_input: HtmlInput::Escape,
        ..MarkdownSettings::default()
    };

    assert!(
        !Markdown::convert("<b>raw</b>", &strip, "http://localhost")
            .html
            .contains("<b>")
    );
    assert!(
        Markdown::convert("<b>raw</b>", &escape, "http://localhost")
            .html
            .contains("&lt;b&gt;raw")
    );
}

#[laravel::test(app = common::create)]
async fn a_post_in_a_language_with_no_file_for_it_is_skipped_by_the_index() {
    common::write_post(
        "blog",
        "only-english",
        "en",
        "---\ntitle: Only English\ndate: 2026-01-01\n---\nBody.\n",
    );

    let blog = larablog::collection("blog").expect("the blog");

    assert!(blog.find("only-english", Some("es")).is_none());
    assert!(blog.find("only-english", Some("en")).is_some());
}

#[laravel::test(app = common::create)]
async fn folders_starting_with_an_underscore_are_not_posts() {
    common::write_post(
        "blog",
        "_drafts",
        "en",
        "---\ntitle: Hidden folder\ndate: 2026-01-01\n---\nBody.\n",
    );

    assert!(
        larablog::collection("blog")
            .expect("the blog")
            .find("hidden-folder", Some("en"))
            .is_none()
    );
}

#[laravel::test(app = common::create)]
async fn a_post_without_a_date_takes_the_modification_time_of_its_file() {
    common::write_post("blog", "undated", "en", "---\ntitle: Undated\n---\nBody.\n");

    let post = larablog::collection("blog")
        .expect("the blog")
        .find("undated", Some("en"))
        .expect("a post");

    assert!(!post.date.to_string().starts_with("1970"));
}

#[laravel::test(app = common::create)]
async fn reading_time_comes_from_the_frontmatter_or_the_words() {
    let words = "word ".repeat(450);

    common::write_post(
        "blog",
        "long",
        "en",
        &format!("---\ntitle: Long\ndate: 2026-01-01\n---\n{words}\n"),
    );
    common::write_post(
        "blog",
        "set",
        "en",
        "---\ntitle: Set\ndate: 2026-01-01\nreading_time: 9\n---\nShort.\n",
    );

    let blog = larablog::collection("blog").expect("the blog");

    assert_eq!(blog.find("long", Some("en")).expect("a post").reading_time, 3);
    assert_eq!(blog.find("set", Some("en")).expect("a post").reading_time, 9);
}

#[laravel::test(app = common::create)]
async fn an_unknown_author_is_named_by_its_key_and_aliases_of_the_frontmatter_are_read() {
    common::write_post(
        "blog",
        "aliases",
        "en",
        "---\ntitle: Aliases\ndate: 2026-01-01\nexcerpt: An excerpt\ncover: /cover.jpg\ncover_alt: Alt\nupdated_at: 2026-02-01\nauthor: ghost\nfeatured: true\n---\nBody.\n",
    );

    let blog = larablog::collection("blog").expect("the blog");
    let post = blog.find("aliases", Some("en")).expect("a post");

    assert_eq!(post.description.as_deref(), Some("An excerpt"));
    assert_eq!(post.image.as_deref(), Some("/cover.jpg"));
    assert_eq!(post.image_alt.as_deref(), Some("Alt"));
    assert_eq!(support::date_string(post.updated.expect("updated")), "2026-02-01");
    assert_eq!(post.author().expect("an author").name, "ghost");
    assert!(post.featured);
    assert_eq!(post.image_url().as_deref(), Some("http://localhost/cover.jpg"));
}
