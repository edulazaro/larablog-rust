//! The content format of Neoguias, read with no changes.
//!
//! `tests/fixtures/neoguias` holds real posts of the site, copied as they are, with its
//! `_categories.yml` and `_authors.yml`: the Turnstile and reCAPTCHA series (conditional blocks in
//! paragraphs and in list items, posts that come out on different days, tags), a post dated with an
//! offset (`2026-11-29T00:00:00+01:00`), one with a quoted ISO date and the legal-software and
//! contracts guides, which point at each other through `::: if-published`.

mod common;

use common::{at, slugs};
use laravel::testing::prelude::*;

fn posts() -> larablog::Blog {
    larablog::collection("posts").expect("the posts")
}

/// Five days before the Spanish half of the series goes out.
const CLOCK: &str = "2026-11-25T12:00:00Z";

#[laravel::test(app = common::neoguias)]
async fn every_post_parses(app: Application) {
    app.travel_to(at(CLOCK));

    assert_eq!(posts().all().len(), 15);
    assert!(posts().errors().is_empty(), "{:?}", posts().errors());

    let post = posts().find("integrar-turnstile-laravel", Some("es")).expect("a post");

    assert_eq!(post.title, "Cómo integrar Turnstile en Laravel");
    assert_eq!(post.category.as_deref(), Some("laravel"));
    assert_eq!(post.tags, ["php"]);
    assert_eq!(post.author.as_deref(), Some("neeonez"));
    assert_eq!(post.author().expect("an author").name, "Edu Lázaro");
    assert_eq!(post.category().expect("a category").name, "Laravel");
    assert!(!post.draft);
    assert!(post.reading_time > 1);
}

#[laravel::test(app = common::neoguias)]
async fn the_check_command_accepts_them(app: Application) {
    app.travel_to(at(CLOCK));

    app.command("larablog:check")
        .await
        .assert_successful()
        .assert_output_contains("15 files, 15 posts, es.");

    app.command("larablog:check --pending")
        .await
        .assert_successful()
        .assert_output_contains(
            "integrar-turnstile-laravel/es: post:integrar-turnstile-laravel-react becomes a link on 2026-12-03.",
        );
}

#[laravel::test(app = common::neoguias)]
async fn a_future_date_schedules_a_post_and_an_offset_is_honoured(app: Application) {
    app.travel_to(at(CLOCK));

    assert_eq!(
        slugs(&posts().posts(Some("es"))),
        [
            "integrar-turnstile-laravel-vue",
            "integrar-recaptcha-laravel-livewire",
            "integrar-turnstile-laravel-livewire",
            "integrar-recaptcha-laravel",
            "integrar-turnstile-laravel",
            "mejores-editores-audio-online",
        ]
    );

    let scheduled = posts()
        .all()
        .into_iter()
        .find(|post| post.id == "crear-software-despachos-abogados-laravel")
        .expect("the post");

    assert_eq!(larablog::support::atom(scheduled.date), "2026-11-28T23:00:00+00:00");
    assert!(!scheduled.is_published());

    let quoted = posts()
        .all()
        .into_iter()
        .find(|post| post.id == "mejores-editores-audio-online")
        .expect("the post");

    assert_eq!(larablog::support::atom(quoted.date), "2026-11-02T23:11:52+00:00");

    app.travel_to(at("2026-11-29T00:00:00Z"));

    assert!(
        posts()
            .find("crear-software-despachos-abogados-laravel", Some("es"))
            .is_some()
    );
}

#[laravel::test(app = common::neoguias)]
async fn conditional_list_items_appear_with_the_posts_they_wait_for(app: Application) {
    app.travel_to(at(CLOCK));

    let post = posts().find("integrar-turnstile-laravel", Some("es")).expect("a post");
    let html = post.html();
    let items = |html: &str| html.matches("<li>").count();

    for visible in ["Turnstile con Livewire", "Turnstile con Vue", "reCAPTCHA con Blade"] {
        assert!(html.contains(visible), "{visible} is out: {html}");
    }

    for hidden in ["Turnstile con React", "Turnstile con Svelte"] {
        assert!(!html.contains(hidden), "{hidden} is not out yet");
    }

    assert!(!html.contains("larablog:"));
    assert!(!html.contains(":::"));

    let before = items(&html);

    app.travel_to(at("2026-12-14T00:00:00Z"));

    let html = post.html();

    for now_visible in ["Turnstile con React", "Turnstile con Svelte"] {
        assert!(html.contains(now_visible), "{now_visible} is out");
    }

    assert_eq!(items(&html), before + 2);
}

#[laravel::test(app = common::neoguias)]
async fn conditional_paragraphs_follow_their_post(app: Application) {
    app.travel_to(at("2026-12-02T12:00:00Z"));

    let guide = posts()
        .find("crear-software-despachos-abogados-laravel", Some("es"))
        .expect("a post");
    let source = std::fs::read_to_string(&guide.file).expect("the file");

    assert!(source.contains("::: if-published post=\"crear-software-despachos-abogados-nextjs\""));
    assert!(
        guide.html().contains("Next.js"),
        "the Next.js version is out on 2026-12-01"
    );

    app.travel_to(at("2026-11-30T00:00:00Z"));

    assert!(!guide.html().contains("/crear-software-despachos-abogados-nextjs/"));
}

#[laravel::test(app = common::neoguias)]
async fn the_urls_are_the_sites(app: Application) {
    app.travel_to(at(CLOCK));

    let post = posts().find("integrar-turnstile-laravel", Some("es")).expect("a post");

    assert_eq!(post.url(), "http://localhost/integrar-turnstile-laravel");
    assert_eq!(posts().url("index", None, &[], true), "http://localhost");
    assert_eq!(
        posts().category("laravel", Some("es")).expect("a category").url(),
        "http://localhost/tutoriales/laravel"
    );
    assert_eq!(
        posts().url("tag", None, &[("tag", "php")], true),
        "http://localhost/etiqueta/php"
    );
}

#[laravel::test(app = common::neoguias)]
async fn pages_render(app: Application) {
    app.travel_to(at(CLOCK));

    app.get("/")
        .await
        .assert_ok()
        .assert_see("INDEX es")
        .assert_see("POST integrar-turnstile-laravel http://localhost/integrar-turnstile-laravel")
        .assert_dont_see("POST integrar-turnstile-laravel-react");

    app.get("/integrar-turnstile-laravel")
        .await
        .assert_ok()
        .assert_see("SHOW Cómo integrar Turnstile en Laravel")
        .assert_see("Turnstile con Livewire")
        .assert_dont_see("Turnstile con React");

    app.get("/tutoriales/laravel")
        .await
        .assert_ok()
        .assert_see("INDEX es Laravel");
    app.get("/etiqueta/php")
        .await
        .assert_ok()
        .assert_see("POST integrar-turnstile-laravel");
    app.get("/integrar-turnstile-laravel-react").await.assert_not_found();
    app.get("/feed").await.assert_not_found();

    app.travel_to(at("2026-12-04T00:00:00Z"));

    app.get("/integrar-turnstile-laravel-react").await.assert_ok();
}

#[laravel::test(app = common::neoguias)]
async fn the_categories_and_tags_come_from_the_published_posts(app: Application) {
    app.travel_to(at(CLOCK));

    let keys: Vec<String> = posts()
        .categories(Some("es"))
        .into_iter()
        .map(|category| category.key)
        .collect();

    assert_eq!(keys, ["laravel", "livewire", "vue", "aplicaciones"]);

    let tags = posts().tags(Some("es"));

    assert_eq!(tags[0].slug, "laravel");
    assert_eq!(tags[0].count, 3);
}
