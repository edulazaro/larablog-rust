//! The pages, in each language, with their own words: the PHP package's `RoutesTest`.

mod common;

use laravel::http::{MiddlewareGroup, Next, Request, Response, middleware};
use laravel::testing::prelude::*;

#[middleware]
async fn mark(request: Request, next: Next) -> Response {
    next.run(request).await.with_header("x-blog", "yes")
}

fn marked() -> Application {
    common::with_provider(
        larablog::LarablogServiceProvider::new().routes_with("blog", MiddlewareGroup::new().with(mark)),
    )
    .create()
}

fn no_routes() -> Application {
    common::with_provider(larablog::LarablogServiceProvider::new()).create()
}

#[laravel::test(app = marked)]
async fn routes_with_adds_middleware_to_every_page(app: Application) {
    app.get("/blog").await.assert_ok().assert_header("x-blog", "yes");
    app.get("/es/blog/moderacion-chat-videojuegos")
        .await
        .assert_ok()
        .assert_header("x-blog", "yes");
    app.get("/blog/feed").await.assert_ok().assert_header("x-blog", "yes");
}

#[laravel::test(app = no_routes)]
async fn a_provider_with_no_routes_registers_no_pages(app: Application) {
    app.get("/blog").await.assert_not_found();

    assert_eq!(
        larablog::collection("blog")
            .expect("the blog")
            .find("chat-moderation-games", Some("en"))
            .expect("a post")
            .url(),
        "http://localhost/blog/chat-moderation-games",
        "the URLs are the configuration's even when the pages are not registered"
    );
}

#[laravel::test(app = common::create)]
async fn the_listing_in_each_language(app: Application) {
    app.get("/blog")
        .await
        .assert_ok()
        .assert_see("INDEX en")
        .assert_see("POST chat-moderation-games")
        .assert_see("ALT es http://localhost/es/blog");

    app.get("/es/blog")
        .await
        .assert_ok()
        .assert_see("INDEX es")
        .assert_see("POST moderacion-chat-videojuegos")
        .assert_dont_see("chat-moderation-games");
}

#[laravel::test(app = common::create)]
async fn a_post_in_each_language(app: Application) {
    app.get("/blog/chat-moderation-games")
        .await
        .assert_ok()
        .assert_see("SHOW Chat moderation for games")
        .assert_see("ALT es http://localhost/es/blog/moderacion-chat-videojuegos")
        .assert_see("RELATED glossaries-that-are-obeyed");

    app.get("/es/blog/moderacion-chat-videojuegos")
        .await
        .assert_ok()
        .assert_see("SHOW Moderación de chat en videojuegos");
}

/// A link shared from one language and opened in another lands on the right address.
#[laravel::test(app = common::create)]
async fn a_slug_from_another_language_redirects_to_this_languages_post(app: Application) {
    app.get("/es/blog/chat-moderation-games")
        .await
        .assert_status(301)
        .assert_redirect_to("http://localhost/es/blog/moderacion-chat-videojuegos");

    app.get("/blog/moderacion-chat-videojuegos")
        .await
        .assert_status(301)
        .assert_redirect_to("http://localhost/blog/chat-moderation-games");
}

#[laravel::test(app = common::create)]
async fn a_post_with_no_translation_redirects_to_the_language_it_exists_in(app: Application) {
    app.get("/es/blog/glossaries-that-are-obeyed")
        .await
        .assert_status(301)
        .assert_redirect_to("http://localhost/blog/glossaries-that-are-obeyed");
}

#[laravel::test(app = common::create)]
async fn unknown_scheduled_and_draft_posts_are_404(app: Application) {
    app.get("/blog/nothing-here").await.assert_not_found();
    app.get("/blog/from-the-future").await.assert_not_found();
    app.get("/blog/half-written").await.assert_not_found();
}

#[laravel::test(app = common::create)]
async fn categories_have_translated_words_and_slugs(app: Application) {
    app.get("/blog/category/engineering")
        .await
        .assert_ok()
        .assert_see("INDEX en Engineering")
        .assert_see("ALT es http://localhost/es/blog/categoria/ingenieria");

    app.get("/es/blog/categoria/ingenieria")
        .await
        .assert_ok()
        .assert_see("INDEX es Ingeniería");

    app.get("/es/blog/categoria/producto").await.assert_not_found();
}

#[laravel::test(app = common::create)]
async fn tags(app: Application) {
    app.get("/blog/tag/moderation")
        .await
        .assert_ok()
        .assert_see("POST glossaries-that-are-obeyed")
        .assert_see("POST chat-moderation-games");
    app.get("/es/blog/etiqueta/videojuegos")
        .await
        .assert_ok()
        .assert_see("POST moderacion-chat-videojuegos");
    app.get("/blog/tag/nothing").await.assert_not_found();
}

#[laravel::test(app = common::create)]
async fn each_language_has_its_feed(app: Application) {
    let response = app.get("/blog/feed").await;

    response
        .assert_ok()
        .assert_header("content-type", "application/rss+xml; charset=UTF-8");

    let english = response.text();

    assert!(
        english.contains("<link>http://localhost/blog/chat-moderation-games</link>"),
        "{english}"
    );
    assert!(english.contains("<language>en</language>"));
    assert!(
        english.contains(r#"<atom:link href="http://localhost/blog/feed" rel="self" type="application/rss+xml"/>"#)
    );
    assert!(english.contains("<description>Catching toxicity without killing the banter.</description>"));
    assert!(english.contains("<category>Engineering</category>"));
    assert!(english.contains("<pubDate>Tue, 01 Sep 2026 00:00:00 +0000</pubDate>"));
    assert!(!english.contains("From the future"));

    let response = app.get("/es/blog/feed").await;
    let spanish = response.assert_ok().text();

    assert!(spanish.contains("moderacion-chat-videojuegos"));
    assert!(spanish.contains("<category>Ingeniería</category>"));
}

#[laravel::test(app = common::create)]
async fn the_page_is_rendered_in_its_language(app: Application) {
    app.get("/es/blog").await.assert_see("INDEX es");
    app.get("/blog").await.assert_see("INDEX en");
}

fn packaged() {
    std::fs::remove_dir_all(common::base().join("resources/views/blog")).expect("removed views");
}

#[laravel::test(app = common::create)]
async fn a_page_carries_its_hreflang_alternates_in_the_head(app: Application) {
    packaged();

    app.get("/blog/chat-moderation-games")
        .await
        .assert_head()
        .title("Chat moderation for games · Laravel")
        .link("alternate", "http://localhost/es/blog/moderacion-chat-videojuegos")
        .link("alternate", "http://localhost/blog/chat-moderation-games");

    app.get("/es/blog")
        .await
        .assert_head()
        .link("alternate", "http://localhost/blog");
}

#[laravel::test(app = common::create)]
async fn a_noindex_post_is_hidden_from_robots(app: Application) {
    packaged();
    common::write_post(
        "blog",
        "private",
        "en",
        "---\ntitle: Private\ndate: 2026-01-01\nnoindex: true\n---\nBody.\n",
    );

    app.get("/blog/private").await.assert_ok().assert_head().has("robots");
    app.get("/blog/chat-moderation-games")
        .await
        .assert_head()
        .missing("robots");
}

#[laravel::test(app = common::create)]
async fn the_packaged_views_draw_a_blog_when_the_application_has_none(app: Application) {
    packaged();

    app.get("/blog")
        .await
        .assert_ok()
        .assert_see("Chat moderation for games")
        .assert_see(r#"<html lang="en">"#);
    app.get("/blog/chat-moderation-games")
        .await
        .assert_ok()
        .assert_see("<h2 id=\"why-it-matters\">")
        .assert_see("hreflang=\"es\"");
}

#[laravel::test(app = common::create)]
async fn pagination_links_follow_the_page_parameter(app: Application) {
    for number in 0..14 {
        common::write_post(
            "blog",
            &format!("filler-{number}"),
            "en",
            &format!(
                "---\ntitle: Filler {number}\ndate: 2026-02-{:02}\n---\nBody.\n",
                number + 1
            ),
        );
    }

    app.get("/blog")
        .await
        .assert_ok()
        .assert_see("POST filler-13")
        .assert_dont_see("POST filler-0 ");
    app.get("/blog?page=2").await.assert_ok().assert_see("POST filler-0 ");
}
