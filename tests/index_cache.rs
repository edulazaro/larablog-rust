//! The index cache and the commands that read it: the PHP package's `IndexCacheTest`.

mod common;

use std::fs::File;

use common::{content, write_post};
use larablog::LarablogConfig;
use laravel::testing::prelude::*;
use laravel::time::ToSpan;

fn blog() -> larablog::Blog {
    larablog::collection("blog").expect("the blog")
}

fn warm() -> Application {
    common::configure()
        .with_config(|config, _| config.section_mut::<LarablogConfig>().cache.check_interval = Some(60))
        .create()
}

fn production() -> Application {
    common::configure().with_env("APP_ENV", "production").create()
}

fn disabled() -> Application {
    common::configure()
        .with_config(|config, _| config.section_mut::<LarablogConfig>().cache.enabled = false)
        .create()
}

fn never_checking() -> Application {
    common::configure()
        .with_config(|config, _| config.section_mut::<LarablogConfig>().cache.check_interval = Some(u64::MAX / 2))
        .create()
}

fn rename_article(from: &str, to: &str) {
    let path = content("blog").join("chat-moderation/en.md");
    let body = std::fs::read_to_string(&path).expect("the post");
    let body = if body.contains(&format!("slug: {from}")) {
        body.replace(&format!("slug: {from}"), &format!("slug: {to}"))
    } else {
        body.replace(
            "title: \"Chat moderation for games\"",
            &format!("title: \"Chat moderation for games\"\nslug: {to}"),
        )
    };

    std::fs::write(path, body).expect("an edit");
}

#[laravel::test(app = warm)]
async fn a_warm_index_is_reused_until_the_next_check_and_then_detects_renamed_added_and_deleted_files(
    app: Application,
) {
    app.freeze_time();

    assert!(blog().find("chat-moderation-games", Some("en")).is_some());

    rename_article("chat-moderation-games", "renamed-chat");
    write_post(
        "blog",
        "new-post",
        "en",
        "---\ntitle: New article\nslug: new-article\ndate: 2025-01-01\n---\nNew text.",
    );
    std::fs::remove_file(content("blog").join("glossaries/en.md")).expect("a removed file");

    assert!(blog().find("chat-moderation-games", Some("en")).is_some());
    assert!(blog().find("renamed-chat", Some("en")).is_none());
    assert!(blog().find("new-article", Some("en")).is_none());
    assert!(
        blog().find("glossaries-that-are-obeyed", Some("en")).is_none(),
        "a deleted file is never served"
    );

    app.travel(61.seconds());

    assert!(blog().find("chat-moderation-games", Some("en")).is_none());
    assert!(blog().find("renamed-chat", Some("en")).is_some());
    assert!(blog().find("new-article", Some("en")).is_some());
    assert!(blog().find("glossaries-that-are-obeyed", Some("en")).is_none());
    assert_eq!(blog().posts(Some("en")).len(), 2);
}

#[laravel::test(app = production)]
async fn a_production_index_checks_the_files_every_minute_by_default(app: Application) {
    app.freeze_time();

    assert!(blog().find("chat-moderation-games", Some("en")).is_some());

    rename_article("chat-moderation-games", "renamed-chat");

    assert!(blog().find("chat-moderation-games", Some("en")).is_some());

    app.travel(61.seconds());

    assert!(blog().find("renamed-chat", Some("en")).is_some());
}

#[laravel::test(app = common::create)]
async fn outside_production_the_files_are_checked_on_every_use() {
    assert!(blog().find("chat-moderation-games", Some("en")).is_some());

    rename_article("chat-moderation-games", "renamed-chat");

    assert!(blog().find("renamed-chat", Some("en")).is_some());

    rename_article("renamed-chat", "renamed-again");

    assert!(blog().find("renamed-again", Some("en")).is_some());
}

#[laravel::test(app = disabled)]
async fn a_disabled_cache_keeps_immediate_file_detection() {
    assert!(blog().find("chat-moderation-games", Some("en")).is_some());

    rename_article("chat-moderation-games", "renamed-chat");

    assert!(blog().find("renamed-chat", Some("en")).is_some());
}

#[laravel::test(app = never_checking)]
async fn scheduled_posts_become_visible_without_rebuilding_the_index(app: Application) {
    assert!(blog().find("from-the-future", Some("en")).is_none());

    app.travel_to(common::at("2099-01-02T00:00:00Z"));

    assert!(blog().find("from-the-future", Some("en")).is_some());
    assert!(blog().find("half-written", Some("en")).is_none());
}

#[laravel::test(app = common::create)]
async fn lookup_keeps_the_latest_published_match_across_languages() {
    write_post(
        "blog",
        "chat-moderation",
        "en",
        "---\ntitle: Shared\nslug: shared\ndate: 2024-01-01\n---\nEnglish.",
    );
    write_post(
        "blog",
        "chat-moderation",
        "es",
        "---\ntitle: Compartido\nslug: shared\ndate: 2025-01-01\n---\nEspañol.",
    );

    let english = blog().find("shared", Some("en")).expect("English");
    let spanish = blog().find("shared", Some("es")).expect("Spanish");

    assert_eq!(english.locale, "en");
    assert_eq!(spanish.locale, "es");
    assert_eq!(blog().find_in_any_locale("shared").expect("a post").locale, "es");
}

#[laravel::test(app = warm)]
async fn same_second_file_edits_with_a_different_size_refresh_the_rendered_article(app: Application) {
    let file = content("blog").join("chat-moderation/en.md");

    assert!(
        !blog()
            .find("chat-moderation-games", Some("en"))
            .expect("a post")
            .html()
            .contains("Fresh paragraph.")
    );

    let modified = std::fs::metadata(&file)
        .and_then(|metadata| metadata.modified())
        .expect("a time");
    let mut text = std::fs::read_to_string(&file).expect("the post");

    text.push_str("\n\nFresh paragraph.\n");
    std::fs::write(&file, text).expect("an edit");
    File::options()
        .write(true)
        .open(&file)
        .and_then(|file| file.set_modified(modified))
        .expect("the old time");

    app.travel(61.seconds());

    assert!(
        blog()
            .find("chat-moderation-games", Some("en"))
            .expect("a post")
            .html()
            .contains("Fresh paragraph.")
    );
}

#[laravel::test(app = production)]
async fn check_always_validates_current_files_even_with_a_warm_production_index(app: Application) {
    assert!(blog().find("chat-moderation-games", Some("en")).is_some());

    std::fs::write(
        content("blog").join("chat-moderation/en.md"),
        "---\ntitle: \"\"\n---\nBroken.",
    )
    .expect("an edit");

    app.command("larablog:check")
        .await
        .assert_exit_code(1)
        .assert_output_contains("chat-moderation/en.md: It has no title.");
}

#[laravel::test(app = common::create)]
async fn the_cache_command_refreshes_the_index_immediately(app: Application) {
    assert!(blog().find("chat-moderation-games", Some("en")).is_some());

    rename_article("chat-moderation-games", "renamed-chat");

    app.command("larablog:cache blog")
        .await
        .assert_successful()
        .assert_output_contains("blog: 5 files indexed.");

    assert!(blog().find("renamed-chat", Some("en")).is_some());
}

#[laravel::test(app = common::create)]
async fn the_cache_command_rejects_an_unknown_collection(app: Application) {
    app.command("larablog:cache missing")
        .await
        .assert_exit_code(1)
        .assert_error_output_contains("Unknown collection: missing.");
}

#[laravel::test(app = disabled)]
async fn the_cache_command_respects_a_disabled_cache(app: Application) {
    app.command("larablog:cache")
        .await
        .assert_successful()
        .assert_output_contains("Caching is disabled.");
}
