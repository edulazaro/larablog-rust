//! The commands: the PHP package's `ToolsTest`, and `larablog:publish`.

mod common;

use laravel::testing::prelude::*;

#[laravel::test(app = common::create)]
async fn check_reports_errors_and_missing_translations_and_fails(app: Application) {
    app.command("larablog:check")
        .await
        .assert_exit_code(1)
        .assert_output_contains("broken/en.md: It has no title.")
        .assert_output_contains("glossaries: no es version.")
        .assert_output_contains("glossaries/en: links to post:nowhere, which does not exist.")
        .assert_output_missing("post:future, which");
}

/// A link to a scheduled post is not an error, and `--pending` says when it becomes one.
#[laravel::test(app = common::create)]
async fn check_lists_links_waiting_for_their_post(app: Application) {
    app.command("larablog:check --pending")
        .await
        .assert_output_contains("glossaries/en: post:future becomes a link on 2099-01-01.");

    app.command("larablog:check")
        .await
        .assert_output_missing("becomes a link");
}

#[laravel::test(app = common::create)]
async fn check_passes_a_clean_collection_and_summarises_it(app: Application) {
    std::fs::remove_dir_all(common::content("blog").join("broken")).expect("removed");
    std::fs::remove_dir_all(common::content("blog").join("duplicate")).expect("removed");
    common::write_post(
        "blog",
        "glossaries",
        "en",
        "---\ntitle: \"Glossaries that are obeyed\"\ndate: 2026-09-10\ncategory: product\ntags: [moderation]\n---\n\nOnly in English.\n",
    );

    app.command("larablog:check blog")
        .await
        .assert_successful()
        .assert_output_contains("blog")
        .assert_output_contains("5 files, 4 posts, en/es.")
        .assert_output_contains("draft: no es version.");
}

#[laravel::test(app = common::create)]
async fn check_reports_unknown_categories_and_authors(app: Application) {
    common::write_post(
        "blog",
        "stray",
        "en",
        "---\ntitle: Stray\ndate: 2026-01-01\ncategory: nowhere\nauthor: nobody\n---\nBody.\n",
    );

    app.command("larablog:check")
        .await
        .assert_exit_code(1)
        .assert_output_contains("stray/en.md: The category `nowhere` is not in _categories.yml.")
        .assert_output_contains("stray/en.md: The author `nobody` is not in _authors.yml.");
}

#[laravel::test(app = common::create)]
async fn check_reports_broken_yaml_in_a_post_and_in_the_shared_files(app: Application) {
    common::write_post("blog", "yaml", "en", "---\ntitle: [unclosed\n---\nBody.\n");
    std::fs::write(common::content("blog").join("_authors.yml"), "edu: [oops\n").expect("an edit");

    app.command("larablog:check")
        .await
        .assert_exit_code(1)
        .assert_output_contains("yaml/en.md: The frontmatter is not valid YAML")
        .assert_output_contains("_authors.yml: Not valid YAML");
}

#[laravel::test(app = common::create)]
async fn publish_writes_the_views_and_will_not_overwrite_them(app: Application) {
    let directory = common::base().join("resources/views/vendor/larablog");

    app.command("larablog:publish")
        .await
        .assert_successful()
        .assert_error_output_contains("Wrote");

    assert!(directory.join("index.html").is_file());
    assert!(directory.join("show.html").is_file());

    app.command("larablog:publish")
        .await
        .assert_exit_code(1)
        .assert_error_output_contains("already exists");

    std::fs::write(directory.join("index.html"), "mine").expect("an edit");
    app.command("larablog:publish --force").await.assert_successful();

    assert!(
        std::fs::read_to_string(directory.join("index.html"))
            .expect("a view")
            .contains("<html")
    );
}

#[laravel::test(app = common::create)]
async fn a_published_view_overrides_the_packaged_one(app: Application) {
    std::fs::remove_dir_all(common::base().join("resources/views/blog")).expect("removed views");
    app.command("larablog:publish").await.assert_successful();

    let index = common::base().join("resources/views/vendor/larablog/index.html");

    std::fs::write(index, "MY LISTING {{ locale }}").expect("an edit");

    app.get("/blog").await.assert_ok().assert_see("MY LISTING en");
}
