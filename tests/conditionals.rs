//! `::: if-published post="folder"` blocks: the PHP package's `ConditionalContentTest`.

mod common;

use common::at;
use larablog::{Condition, Post};
use laravel::testing::prelude::*;

fn article(body: &str, locale: &str) -> Post {
    common::write_post(
        "blog",
        "conditional-demo",
        locale,
        &format!("---\ntitle: Conditional demo\nslug: conditional-demo\ndate: 2025-01-01\n---\n\n{body}"),
    );

    larablog::collection("blog")
        .expect("the blog")
        .find("conditional-demo", Some(locale))
        .expect("the demo post")
}

fn en(body: &str) -> Post {
    article(body, "en")
}

fn count(html: &str, needle: &str) -> usize {
    html.matches(needle).count()
}

#[laravel::test(app = common::create)]
async fn a_list_shows_one_published_item_and_removes_two_pending_items_completely() {
    let post = en(r#"- ::: if-published post="chat-moderation"
  Turnstile with Laravel: [Published article](/blog/chat-moderation-games)
  :::

- ::: if-published post="future"
  Hidden React label: [React article](/react)
  :::

- ::: if-published post="draft"
  Hidden Vue label: [Vue article](/vue)
  :::"#);
    let html = post.html();

    assert_eq!(count(&html, "<ul>"), 1, "{html}");
    assert_eq!(count(&html, "<li>"), 1, "{html}");
    assert!(html.contains("Turnstile with Laravel:"));
    assert!(html.contains(r#"<a href="/blog/chat-moderation-games">Published article</a>"#));
    assert!(!html.contains("Hidden React"));
    assert!(!html.contains("Hidden Vue"));
    assert!(!html.contains("larablog:"));
    assert!(!html.contains(":::"));
}

#[laravel::test(app = common::create)]
async fn a_list_with_no_published_items_disappears_without_empty_bullets() {
    let post = en(r#"Before.

- ::: if-published post="future"
  Hidden React paragraph.
  :::
- ::: if-published post="draft"
  Hidden Vue paragraph.
  :::

After."#);
    let html = post.html();

    assert!(html.contains("<p>Before.</p>"));
    assert!(html.contains("<p>After.</p>"));
    assert!(!html.contains("<ul"), "{html}");
    assert!(!html.contains("<li"), "{html}");
    assert!(!html.contains("Hidden"));
}

#[laravel::test(app = common::create)]
async fn conditionals_support_paragraphs_headings_images_and_multiple_elements() {
    let post = en(r#"## Always visible

::: if-published post="future"
### Hidden heading

Hidden paragraph with **emphasis**.

![Hidden image](/hidden.png)
:::

::: if-published post="chat-moderation"
### Available heading

Available paragraph with **emphasis**.

![Available image](/available.png)
:::"#);
    let html = post.html();

    assert!(!html.contains("Hidden"), "{html}");
    assert!(!html.contains("/hidden.png"));
    assert!(
        html.contains(r#"<h3 id="available-heading">Available heading</h3>"#),
        "{html}"
    );
    assert!(html.contains("<strong>emphasis</strong>"));
    assert!(html.contains("/available.png"));

    let texts: Vec<String> = post.headings().into_iter().map(|heading| heading.text).collect();

    assert_eq!(texts, ["Always visible", "Available heading"]);
}

#[laravel::test(app = common::create)]
async fn publication_reveals_cached_content_and_its_headings_without_editing_or_rebuilding(app: Application) {
    let post = en(r#"## Permanent heading

::: if-published post="future"
## Scheduled heading

Scheduled paragraph.
:::"#);

    assert!(!post.html().contains("Scheduled paragraph"));

    let headings = |post: &Post| {
        post.headings()
            .into_iter()
            .map(|heading| heading.text)
            .collect::<Vec<_>>()
    };

    assert_eq!(headings(&post), ["Permanent heading"]);

    let size = |post: &Post| {
        std::fs::metadata(&post.file)
            .map(|metadata| metadata.len())
            .unwrap_or(0)
    };
    let before = size(&post);

    app.travel_to(at("2099-01-02T00:00:00Z"));

    assert!(post.html().contains("Scheduled paragraph"));
    assert_eq!(headings(&post), ["Permanent heading", "Scheduled heading"]);
    assert_eq!(before, size(&post), "the file did not change");
}

#[laravel::test(app = common::create)]
async fn nested_conditions_close_the_innermost_block_and_respect_outer_visibility() {
    let post = en(r#"::: if-published post="chat-moderation"
Outer start.

::: if-published post="future"
Hidden inner.
:::

Outer end.
:::

::: if-published post="future"
::: if-published post="chat-moderation"
Hidden by outer condition.
:::
:::

Visible afterwards."#);
    let html = post.html();

    assert!(html.contains("Outer start."), "{html}");
    assert!(html.contains("Outer end."));
    assert!(html.contains("Visible afterwards."));
    assert!(!html.contains("Hidden"));
    assert!(post.conditions().iter().all(|condition| condition.closed));
    assert_eq!(post.conditions().len(), 4);
}

#[laravel::test(app = common::create)]
async fn a_conditional_fragment_inside_an_existing_item_keeps_its_other_content() {
    let post = en(r#"- Visible item text.

  ::: if-published post="future"
  Hidden extra paragraph.
  :::

- Another visible item."#);
    let html = post.html();

    assert_eq!(count(&html, "<li>"), 2, "{html}");
    assert!(html.contains("Visible item text."));
    assert!(html.contains("Another visible item."));
    assert!(!html.contains("Hidden extra"));
}

#[laravel::test(app = common::create)]
async fn numbered_lists_and_nested_lists_remove_only_the_conditional_items() {
    let post = en(r#"1. Visible first item.
2. ::: if-published post="future"
   Hidden second item.
   :::
3. Visible third item.

- Parent item.
  - ::: if-published post="future"
    Hidden nested item.
    :::
  - Visible nested item."#);
    let html = post.html();

    assert!(html.contains("<ol>"), "{html}");
    assert_eq!(count(&html, "<li>"), 4, "{html}");
    assert!(!html.contains("Hidden"));
    assert!(html.contains("Visible nested item."));
}

#[laravel::test(app = common::create)]
async fn fenced_examples_are_literal_and_do_not_create_dependencies() {
    let post = en("```markdown\n::: if-published post=\"missing-example\"\nLiteral example.\n:::\n```");

    assert!(post.html().contains("Literal example."));
    assert!(post.html().contains("if-published"));
    assert!(post.conditions().is_empty());
    assert!(
        larablog::collection("blog")
            .expect("the blog")
            .broken_links(&post)
            .is_empty()
    );
}

#[laravel::test(app = common::create)]
async fn a_closing_marker_inside_a_code_fence_does_not_close_the_condition() {
    let post =
        en("::: if-published post=\"chat-moderation\"\n```text\n:::\n```\n\nVisible after the code sample.\n:::");

    assert!(
        post.html().contains("Visible after the code sample."),
        "{}",
        post.html()
    );
    assert!(
        post.html().contains(r#"<code class="language-text">:::"#),
        "{}",
        post.html()
    );
    assert_eq!(
        post.conditions(),
        [Condition {
            post: "chat-moderation".to_owned(),
            closed: true
        }]
    );
}

#[laravel::test(app = common::create)]
async fn an_unclosed_condition_stays_hidden_and_is_reported() {
    let post = en("::: if-published post=\"chat-moderation\"\nHidden unclosed content.");

    assert!(!post.html().contains("Hidden unclosed"), "{}", post.html());
    assert_eq!(
        post.conditions(),
        [Condition {
            post: "chat-moderation".to_owned(),
            closed: false
        }]
    );
}

#[laravel::test(app = common::create)]
async fn unknown_references_are_hidden_and_reported_by_the_check_command(app: Application) {
    let post = en("::: if-published post=\"missing-target\"\nHidden unknown target.\n:::");

    assert!(!post.html().contains("Hidden unknown"));
    assert_eq!(
        larablog::collection("blog").expect("the blog").broken_links(&post),
        ["missing-target"]
    );

    app.command("larablog:check")
        .await
        .assert_exit_code(1)
        .assert_output_contains("conditional-demo/en: links to post:missing-target, which does not exist.");
}

#[laravel::test(app = common::create)]
async fn an_unclosed_condition_is_reported_by_the_check_command(app: Application) {
    en("::: if-published post=\"chat-moderation\"\nHidden unclosed content.");

    app.command("larablog:check")
        .await
        .assert_exit_code(1)
        .assert_output_contains("if-published post:chat-moderation is missing its closing :::.");
}

#[laravel::test(app = common::create)]
async fn pending_dependencies_appear_in_the_pending_report(app: Application) {
    en("::: if-published post=\"future\"\nScheduled content.\n:::");

    app.command("larablog:check --pending")
        .await
        .assert_output_contains("conditional-demo/en: post:future becomes a link on 2099-01-01.");
}

fn stripping() -> Application {
    common::configure()
        .with_config(|config, _| {
            config.section_mut::<larablog::LarablogConfig>().markdown.html_input = larablog::HtmlInput::Strip;
        })
        .create()
}

#[laravel::test(app = stripping)]
async fn generated_conditionals_work_when_raw_html_is_stripped() {
    let post = en(
        "::: if-published post=\"chat-moderation\"\nAvailable content.\n:::\n\n::: if-published post=\"future\"\nHidden content.\n:::\n\n<b>raw</b> html",
    );

    assert!(post.html().contains("Available content."), "{}", post.html());
    assert!(!post.html().contains("Hidden content."));
    assert!(
        !post.html().contains("<b>raw</b>"),
        "the author's own HTML is still stripped"
    );
}

#[laravel::test(app = common::create)]
async fn each_numbered_item_can_have_its_own_condition_and_an_empty_numbered_list_disappears() {
    let post = en("1. ::: if-published post=\"future\"\n   Hidden number.\n   :::\n");

    assert!(!post.html().contains("<ol"), "{}", post.html());
    assert!(!post.html().contains("<li"));
}

#[laravel::test(app = common::create)]
async fn conditions_in_other_languages_use_the_existing_translation_fallback() {
    let post = article(
        "::: if-published post=\"glossaries\"\nAvailable through the English translation.\n:::",
        "es",
    );

    assert!(
        post.html().contains("Available through the English translation."),
        "{}",
        post.html()
    );
    assert_eq!(post.locale, "es");
}

#[laravel::test(app = common::previewing)]
async fn preview_settings_also_control_the_visibility_of_conditional_content() {
    let post = en(
        "::: if-published post=\"draft\"\nDraft fragment.\n:::\n\n::: if-published post=\"future\"\nFuture fragment.\n:::",
    );

    assert!(post.html().contains("Draft fragment."), "{}", post.html());
    assert!(post.html().contains("Future fragment."));
}

#[laravel::test(app = common::create)]
async fn drafts_and_future_posts_hide_their_dependent_fragments() {
    let post = en(
        "::: if-published post=\"draft\"\nDraft fragment.\n:::\n\n::: if-published post=\"future\"\nFuture fragment.\n:::",
    );

    assert!(!post.html().contains("Draft fragment."));
    assert!(!post.html().contains("Future fragment."));
}

#[laravel::test(app = common::create)]
async fn existing_heading_anchors_stay_stable_when_a_hidden_heading_is_published(app: Application) {
    let post = en("::: if-published post=\"future\"\n## Same heading\n:::\n\n## Same heading");
    let ids = |post: &Post| {
        post.headings()
            .into_iter()
            .map(|heading| heading.id)
            .collect::<Vec<_>>()
    };

    assert_eq!(ids(&post), ["same-heading-2"]);

    app.travel_to(at("2099-01-02T00:00:00Z"));

    assert_eq!(ids(&post), ["same-heading", "same-heading-2"]);
}

#[laravel::test(app = common::create)]
async fn a_removed_target_hides_its_fragment_even_when_its_metadata_is_cached() {
    let post = en("::: if-published post=\"glossaries\"\nDependent fragment.\n:::");

    assert!(post.html().contains("Dependent fragment."));

    std::fs::remove_file(common::content("blog").join("glossaries/en.md")).expect("a removed file");

    assert!(!post.html().contains("Dependent fragment."));
}

#[laravel::test(app = common::create)]
async fn indentation_single_quotes_and_blockquotes_support_the_same_syntax() {
    let post = en(
        "  ::: if-published post='chat-moderation'\nIndented fragment.\n  :::\n\n> ::: if-published post='future'\n> Hidden quote.\n> :::",
    );

    assert!(post.html().contains("Indented fragment."), "{}", post.html());
    assert!(!post.html().contains("Hidden quote."), "{}", post.html());
}

#[laravel::test(app = common::create)]
async fn a_fragment_in_a_paragraph_flow_keeps_the_text_around_it() {
    let post = en("Before the fragment.\n::: if-published post=\"future\"\nHidden.\n:::\nAfter the fragment.");
    let html = post.html();

    assert!(html.contains("Before the fragment."), "{html}");
    assert!(html.contains("After the fragment."), "{html}");
    assert!(!html.contains("Hidden."));
}

#[laravel::test(app = common::create)]
async fn an_unclosed_condition_ends_with_the_list_item_it_was_opened_in() {
    let post = en("- ::: if-published post=\"chat-moderation\"\n  Hidden text.\n- Next item stays.\n\nAfter the list.");
    let html = post.html();

    assert!(!html.contains("Hidden text."), "{html}");
    assert!(html.contains("Next item stays."), "{html}");
    assert!(html.contains("After the list."), "{html}");
    assert_eq!(
        post.conditions(),
        [Condition {
            post: "chat-moderation".to_owned(),
            closed: false
        }]
    );
}

#[test]
fn the_rewrite_turns_marker_lines_into_comments_and_leaves_everything_else() {
    let rewritten = larablog::conditionals::rewrite(
        "Before.\n::: if-published post=\"a\"\nInside.\n:::\n    ::: if-published post=\"b\"\n:::",
    );

    assert_eq!(
        rewritten,
        "Before.\n<!--larablog:if-published:a:1-->\nInside.\n<!--larablog:endif-->\n    ::: if-published post=\"b\"\n:::"
    );
    assert_eq!(larablog::conditionals::rewrite("No markers."), "No markers.");
}

#[test]
fn resolving_keeps_the_fragments_whose_post_is_published() {
    let html = "<p>a</p><!--larablog:if-published:yes:1--><p>shown</p><!--larablog:endif--><!--larablog:if-published:no:1--><p>hidden</p><!--larablog:endif--><!--larablog:if-published:yes:0--><p>unclosed</p><!--larablog:endif-->";

    assert_eq!(
        larablog::conditionals::resolve(html, |post| post == "yes"),
        "<p>a</p><p>shown</p>"
    );
}
