//! Posts, languages and the questions a site asks of them: the PHP package's `BlogTest`.

mod common;

use common::{at, slugs};
use laravel::testing::prelude::*;
use serde_json::json;

fn blog() -> larablog::Blog {
    larablog::collection("blog").expect("the blog")
}

#[laravel::test(app = common::create)]
async fn each_language_lists_its_own_published_posts_newest_first() {
    assert_eq!(
        slugs(&blog().posts(Some("en"))),
        ["glossaries-that-are-obeyed", "chat-moderation-games"]
    );
    assert_eq!(slugs(&blog().posts(Some("es"))), ["moderacion-chat-videojuegos"]);
}

#[laravel::test(app = common::create)]
async fn the_current_locale_is_the_default_language() {
    assert_eq!(blog().posts(None).len(), 2);

    laralocale::with_locale("es", async {
        assert_eq!(slugs(&blog().posts(None)), ["moderacion-chat-videojuegos"]);
    })
    .await;
}

#[laravel::test(app = common::create)]
async fn drafts_and_future_posts_stay_hidden() {
    assert!(blog().find("half-written", Some("en")).is_none());
    assert!(blog().find("from-the-future", Some("en")).is_none());
}

#[laravel::test(app = common::previewing)]
async fn drafts_and_future_posts_show_when_previewing() {
    assert!(blog().find("half-written", Some("en")).is_some());
    assert!(blog().find("from-the-future", Some("en")).is_some());
}

#[laravel::test(app = common::create)]
async fn a_scheduled_post_goes_out_on_its_day_with_a_controlled_clock(app: Application) {
    assert!(blog().find("from-the-future", Some("en")).is_none());

    app.travel_to(at("2099-01-02T00:00:00Z"));

    let post = blog().find("from-the-future", Some("en")).expect("the post is out");

    assert!(post.is_published());
    assert!(
        blog().find("half-written", Some("en")).is_none(),
        "a draft never goes out"
    );
}

/// The flaw this package exists to remove: one post, a different URL per language, linked to each
/// other.
#[laravel::test(app = common::create)]
async fn every_language_has_its_own_url_and_they_point_at_each_other() {
    let post = blog().find("chat-moderation-games", Some("en")).expect("the post");

    assert_eq!(post.url(), "http://localhost/blog/chat-moderation-games");
    assert_eq!(post.url_with(false), "/blog/chat-moderation-games");
    assert_eq!(
        post.alternates(),
        [
            (
                "en".to_owned(),
                "http://localhost/blog/chat-moderation-games".to_owned()
            ),
            (
                "es".to_owned(),
                "http://localhost/es/blog/moderacion-chat-videojuegos".to_owned()
            ),
        ]
    );

    let glossaries = blog().find("glossaries-that-are-obeyed", Some("en")).expect("the post");

    assert!(glossaries.translations(false).is_empty());
}

#[laravel::test(app = common::create)]
async fn a_post_carries_its_author_category_and_reading_time_in_its_language() {
    let es = blog()
        .find("moderacion-chat-videojuegos", Some("es"))
        .expect("the post");
    let author = es.author().expect("an author");
    let category = es.category().expect("a category");

    assert_eq!(author.name, "Eduardo Lázaro");
    assert_eq!(author.role.as_deref(), Some("Fundador"));
    assert_eq!(author.links["github"], "https://github.com/edulazaro");
    assert_eq!(category.name, "Ingeniería");
    assert_eq!(category.slug, "ingenieria");
    assert_eq!(category.color.as_deref(), Some("#009e4d"));
    assert_eq!(es.reading_time, 1);
    assert_eq!(es.tags, ["videojuegos", "moderación"]);
    assert_eq!(
        es.description.as_deref(),
        Some("Cazar la toxicidad sin matar las bromas.")
    );
}

#[laravel::test(app = common::create)]
async fn headings_get_unique_anchors_and_external_links_open_safely() {
    let post = blog().find("chat-moderation-games", Some("en")).expect("the post");
    let ids: Vec<String> = post.headings().into_iter().map(|heading| heading.id).collect();

    assert_eq!(
        ids,
        ["why-it-matters", "why-it-matters-2", "written-by-hand", "a-detail"]
    );

    let html = post.html();

    assert!(html.contains(r#"<h2 id="why-it-matters-2">"#), "{html}");
    assert!(
        html.contains(r#"<a rel="noopener noreferrer" target="_blank" href="https://example.org">"#),
        "{html}"
    );
    assert!(html.contains(r#"<a href="http://localhost/pricing">"#), "{html}");
}

#[laravel::test(app = common::create)]
async fn related_posts_share_a_category_or_tags_in_the_same_language() {
    let post = blog().find("chat-moderation-games", Some("en")).expect("the post");

    assert_eq!(slugs(&post.related(3)), ["glossaries-that-are-obeyed"]);
    assert!(
        blog()
            .find("moderacion-chat-videojuegos", Some("es"))
            .expect("the post")
            .related(3)
            .is_empty()
    );
}

#[laravel::test(app = common::create)]
async fn tags_and_categories_are_listed_from_the_published_posts() {
    let tags = blog().tags(Some("en"));

    assert_eq!(
        tags.iter().map(|tag| tag.slug.as_str()).collect::<Vec<_>>(),
        ["moderation", "gaming"]
    );
    assert_eq!(tags[0].count, 2);

    let categories = blog().categories(Some("es"));

    assert_eq!(
        categories
            .iter()
            .map(|category| category.key.as_str())
            .collect::<Vec<_>>(),
        ["engineering"]
    );
    assert_eq!(
        slugs(&blog().with_tag("moderation", Some("en"))),
        ["glossaries-that-are-obeyed", "chat-moderation-games"]
    );
}

#[laravel::test(app = common::create)]
async fn the_sitemap_lists_every_page_with_its_alternates() {
    let entries = blog().sitemap();
    let locs: Vec<&str> = entries.iter().map(|entry| entry.loc.as_str()).collect();

    assert!(locs.contains(&"http://localhost/blog"));
    assert!(locs.contains(&"http://localhost/es/blog"));
    assert!(locs.contains(&"http://localhost/es/blog/moderacion-chat-videojuegos"));
    assert!(!locs.contains(&"http://localhost/blog/from-the-future"));

    let spanish = entries
        .iter()
        .find(|entry| entry.loc == "http://localhost/es/blog/moderacion-chat-videojuegos")
        .expect("the Spanish post");

    assert_eq!(
        spanish.alternates[0],
        (
            "en".to_owned(),
            "http://localhost/blog/chat-moderation-games".to_owned()
        )
    );
    assert_eq!(spanish.lastmod.as_deref(), Some("2026-09-01T00:00:00+00:00"));

    let listing = entries
        .iter()
        .find(|entry| entry.loc == "http://localhost/blog")
        .expect("the listing");

    assert!(listing.lastmod.is_none());
}

#[laravel::test(app = common::create)]
async fn problems_are_collected_without_taking_the_blog_down() {
    let errors = blog().errors();
    let message = |file: &str| {
        errors
            .iter()
            .find(|error| error.file == file)
            .map(|error| error.message.clone())
    };

    assert_eq!(message("broken/en.md").as_deref(), Some("It has no title."));
    assert!(
        message("duplicate/es.md")
            .expect("an error")
            .contains("already used in es")
    );
}

#[laravel::test(app = common::create)]
async fn an_edited_file_is_seen_without_clearing_anything() {
    assert!(blog().find("glossaries-that-are-obeyed", Some("en")).is_some());

    let file = common::content("blog").join("glossaries/en.md");
    let original = std::fs::read_to_string(&file).expect("the post");

    std::fs::write(
        &file,
        original.replace(
            "title: \"Glossaries that are obeyed\"",
            "title: \"Glossaries that are obeyed\"\nslug: obeyed-glossaries",
        ),
    )
    .expect("an edit");

    assert!(blog().find("obeyed-glossaries", Some("en")).is_some());
    assert!(blog().find("glossaries-that-are-obeyed", Some("en")).is_none());
}

/// A link written by folder follows the reader's language, and falls back to the language the post
/// exists in rather than to a 404.
#[laravel::test(app = common::create)]
async fn a_post_link_by_folder_resolves_in_the_readers_language() {
    let glossaries = blog().find("glossaries-that-are-obeyed", Some("en")).expect("the post");
    let html = glossaries.html();

    assert!(
        html.contains(r#"<a href="http://localhost/blog/chat-moderation-games?ref=glossaries">"#),
        "{html}"
    );
    assert!(html.contains(r##"<a href="#">a post that is gone</a>"##), "{html}");

    let spanish = blog()
        .find("moderacion-chat-videojuegos", Some("es"))
        .expect("the post");

    assert!(
        spanish
            .html()
            .contains(r##"<a href="http://localhost/blog/glossaries-that-are-obeyed#detail">"##),
        "Not translated: the English one, not nothing."
    );
    assert_eq!(
        blog().link_to("chat-moderation", "es").as_deref(),
        Some("http://localhost/es/blog/moderacion-chat-videojuegos")
    );
    assert_eq!(blog().broken_links(&glossaries), ["nowhere"]);
}

/// A link to a post that exists and is not out yet is its words alone until the day it is, so a
/// published post can point at a scheduled one with no dead link in between.
#[laravel::test(app = common::create)]
async fn a_link_to_a_scheduled_post_is_plain_text_until_it_is_out(app: Application) {
    let post = blog().find("glossaries-that-are-obeyed", Some("en")).expect("the post");

    assert!(post.html().contains("Next year, the future one."), "{}", post.html());
    assert!(!blog().broken_links(&post).contains(&"future".to_owned()));

    let pending = blog().pending_links(&post);

    assert_eq!(pending[0].0, "future");
    assert_eq!(
        larablog::support::date_string(pending[0].1.expect("a date")),
        "2099-01-01"
    );

    app.travel_to(at("2099-01-02T00:00:00Z"));

    assert!(post.html().contains("the future one</a>"), "{}", post.html());
}

#[laravel::test(app = common::create)]
async fn a_category_keeps_the_fields_it_has_no_property_for() {
    let engineering_en = blog().category("engineering", Some("en")).expect("a category");
    let engineering_es = blog().category("engineering", Some("es")).expect("a category");

    assert_eq!(engineering_en.meta("accent"), Some(json!("#00c060")));
    assert_eq!(engineering_es.meta("tone"), Some(json!("verde")));
    assert_eq!(engineering_en.meta("tone"), Some(json!("green")));
    assert_eq!(
        blog()
            .category("product", Some("en"))
            .expect("a category")
            .meta("accent"),
        None
    );
    assert!(blog().category("nobody", Some("en")).is_none());
}

#[laravel::test(app = common::create)]
async fn frontmatter_with_no_property_stays_in_meta() {
    common::write_post(
        "blog",
        "extras",
        "en",
        "---\ntitle: Extras\ndate: 2026-01-01\nnoindex: true\nseo:\n  title: A custom one\ncolor: 7\n---\nBody.\n",
    );

    let post = blog().find("extras", Some("en")).expect("the post");

    assert_eq!(post.meta("noindex"), Some(json!(true)));
    assert_eq!(post.meta("seo.title"), Some(json!("A custom one")));
    assert_eq!(post.meta("color"), Some(json!(7)));
    assert_eq!(post.meta("nothing"), None);
}

#[laravel::test(app = common::create)]
async fn urls_follow_the_configuration_and_the_route_names_are_php_s() {
    assert_eq!(larablog::Blog::route_name("blog", "show", "es"), "es.blog.show");
    assert_eq!(blog().url("index", Some("es"), &[], true), "http://localhost/es/blog");
    assert_eq!(blog().url("index", Some("en"), &[], false), "/blog");
    assert_eq!(
        blog().url("category", Some("es"), &[("category", "ingenieria")], true),
        "http://localhost/es/blog/categoria/ingenieria"
    );
    assert_eq!(
        blog().url("tag", Some("en"), &[("tag", "gaming")], true),
        "http://localhost/blog/tag/gaming"
    );
    assert_eq!(
        blog().url("feed", Some("es"), &[], true),
        "http://localhost/es/blog/feed"
    );
    assert_eq!(
        blog().url("show", Some("en"), &[("slug", "x"), ("utm", "a b")], true),
        "http://localhost/blog/x?utm=a%20b"
    );
}

#[laravel::test(app = common::create)]
async fn an_unknown_collection_is_an_error() {
    assert!(matches!(
        larablog::collection("nothing"),
        Err(larablog::Error::UnknownCollection(name)) if name == "nothing"
    ));
}

#[laravel::test(app = common::create)]
async fn pagination_cuts_a_listing_into_pages() {
    let pages = blog().paginate(blog().posts(Some("en")), Some(1));

    assert_eq!(pages.total, 2);
    assert_eq!(pages.last_page, 1);
    assert!(!pages.has_pages());
    assert!(pages.next_page_url.is_none());
}
