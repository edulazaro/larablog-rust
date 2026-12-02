//! The social cards, through Laracards.

#![cfg(feature = "cards")]

mod common;

use larablog::cards::PostCards;
use laracards::{CardSource, LaracardsConfig, LaracardsServiceProvider};
use laravel::testing::prelude::*;

fn with_cards() -> Application {
    let base = common::workspace("blog", "content/blog");
    let fonts = common::fixtures().join("fonts/DejaVuSans-Bold.ttf");

    std::fs::create_dir_all(base.join("resources/cards")).expect("a templates folder");
    std::fs::write(base.join("resources/cards/post.svg"), laracards::templates::POST).expect("the template");

    common::cards_builder(&base)
        .with_providers(|providers| {
            providers.add(LaracardsServiceProvider::new());
        })
        .with_config(move |config, _| {
            let cards = config.section_mut::<LaracardsConfig>();

            cards
                .fonts
                .insert("default".to_owned(), fonts.to_string_lossy().to_string());
            cards.renderers.resvg.system_fonts = false;
        })
        .create()
}

#[laravel::test(app = with_cards)]
async fn one_card_per_post_and_language_named_after_its_slug() {
    let cards = PostCards.cards().await.expect("the cards");
    let outputs: Vec<String> = cards
        .iter()
        .map(|card| card.output_path().to_string_lossy().to_string())
        .collect();
    let has = |suffix: &str| outputs.iter().any(|output| output.ends_with(suffix));

    assert!(has("public/img/blog/en/chat-moderation-games.png"), "{outputs:?}");
    assert!(has("public/img/blog/es/moderacion-chat-videojuegos.png"));
    assert!(
        has("public/img/blog/en/from-the-future.png"),
        "scheduled posts get their card ahead of time"
    );
    assert!(!has("public/img/blog/en/half-written.png"), "a draft gets none");

    let spanish = cards
        .iter()
        .find(|card| card.output_path().ends_with("moderacion-chat-videojuegos.png"))
        .expect("the Spanish card");
    let payload = spanish.payload();

    assert_eq!(payload["category_label"], "INGENIERÍA");
    assert_eq!(payload["date_formatted"], "1 de septiembre de 2026");
    assert_eq!(
        payload["accent"], "#00c060",
        "the category's accent wins over its colour on a card"
    );
    assert_eq!(payload["author_name"], "Eduardo Lázaro");
    assert_eq!(payload["brand_label"], "localhost");
    assert_eq!(payload["locale"], "es");
    assert_eq!(payload["reading_time"], "1");
}

#[laravel::test(app = with_cards)]
async fn the_cards_are_registered_with_laracards() {
    let sources = laracards::sources().await.expect("the sources");

    assert!(sources.iter().any(|(name, _)| name == "larablog"));
}

#[laravel::test(app = with_cards)]
async fn cards_generate_draws_them_for_real(app: Application) {
    app.command("cards:generate --source=larablog --only=larablog:blog:en:chat-moderation")
        .await
        .assert_successful()
        .assert_output_contains("[OK]");

    let card = common::base().join("public/img/blog/en/chat-moderation-games.png");
    let image = image_size(&card);

    assert_eq!(image, (1200, 630));

    let post = larablog::collection("blog")
        .expect("the blog")
        .find("chat-moderation-games", Some("en"))
        .expect("a post");

    assert!(
        post.image_url()
            .expect("the card")
            .ends_with("/img/blog/en/chat-moderation-games.png")
    );
}

fn image_size(path: &std::path::Path) -> (u32, u32) {
    let bytes = std::fs::read(path).expect("a PNG");

    (
        u32::from_be_bytes(bytes[16..20].try_into().expect("a width")),
        u32::from_be_bytes(bytes[20..24].try_into().expect("a height")),
    )
}

#[laravel::test(app = common::create)]
async fn no_cards_when_a_collection_turns_them_off() {
    let cards = PostCards.cards().await.expect("the cards");

    assert!(cards.is_empty());
}
