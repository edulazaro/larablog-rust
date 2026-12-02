#![allow(dead_code)]

use std::path::{Path, PathBuf};
use std::sync::atomic::{AtomicUsize, Ordering};

use larablog::{LarablogConfig, LarablogServiceProvider};
use laralocale::{LaralocaleServiceProvider, LocaleConfig};
use laravel::foundation::ApplicationBuilder;
use laravel::testing::prelude::*;

static WORKSPACES: AtomicUsize = AtomicUsize::new(0);

/// `tests/fixtures`.
pub fn fixtures() -> PathBuf {
    Path::new(env!("CARGO_MANIFEST_DIR")).join("tests/fixtures")
}

fn copy(from: &Path, to: &Path) {
    std::fs::create_dir_all(to).expect("a directory");

    for entry in std::fs::read_dir(from).expect("a fixture directory").flatten() {
        let target = to.join(entry.file_name());

        if entry.path().is_dir() {
            copy(&entry.path(), &target);
        } else {
            std::fs::copy(entry.path(), target).expect("a copied file");
        }
    }
}

/// A directory of its own for one test: the application's views, a public folder and the content
/// it asks for, so a test that writes never touches the fixtures.
pub fn workspace(content: &str, into: &str) -> PathBuf {
    let directory = Path::new(env!("CARGO_TARGET_TMPDIR")).join(format!(
        "larablog-{}-{}",
        std::process::id(),
        WORKSPACES.fetch_add(1, Ordering::SeqCst)
    ));

    copy(&fixtures().join("app"), &directory);
    copy(&fixtures().join(content), &directory.join(into));
    std::fs::create_dir_all(directory.join("public")).expect("a public directory");

    directory
}

/// The base path of the running test's application.
pub fn base() -> PathBuf {
    laravel::config().app.base_path.clone()
}

/// The folder of the content of the collection, in the running test's workspace.
pub fn content(collection: &str) -> PathBuf {
    let path = laravel::config()
        .section::<LarablogConfig>()
        .collections
        .get(collection)
        .expect("a collection")
        .path
        .clone();

    PathBuf::from(path)
}

/// Write a post file of the collection, creating its folder.
pub fn write_post(collection: &str, id: &str, locale: &str, text: &str) {
    let folder = content(collection).join(id);

    std::fs::create_dir_all(&folder).expect("a post folder");
    std::fs::write(folder.join(format!("{locale}.md")), text).expect("a post file");
}

/// An application with the blog of the PHP package's fixtures: English and Spanish, one URL per
/// language, the way its own test suite sets it up.
pub fn configure() -> ApplicationBuilder {
    let base = workspace("blog", "content/blog");

    builder(&base).with_config(move |config, _| {
        let settings = config.section_mut::<LarablogConfig>();
        let blog = settings.collections.get_mut("blog").expect("the blog");

        blog.path = base.join("content/blog").to_string_lossy().to_string();
        blog.locales = Some(vec!["en".to_owned(), "es".to_owned()]);
        blog.cards.enabled = false;
    })
}

/// The same blog with its cards on, in a workspace the caller made.
pub fn cards_builder(base: &Path) -> ApplicationBuilder {
    let base = base.to_path_buf();

    builder(&base).with_config(move |config, _| {
        let settings = config.section_mut::<LarablogConfig>();
        let blog = settings.collections.get_mut("blog").expect("the blog");

        blog.path = base.join("content/blog").to_string_lossy().to_string();
        blog.locales = Some(vec!["en".to_owned(), "es".to_owned()]);
    })
}

pub fn create() -> Application {
    configure().create()
}

/// An application with the Neoguias setup: one collection called `posts`, in Spanish, at the root.
pub fn neoguias() -> Application {
    neoguias_builder().create()
}

pub fn neoguias_builder() -> ApplicationBuilder {
    let base = workspace("neoguias", "content/posts");

    builder(&base).with_config(move |config, _| {
        let settings = config.section_mut::<LarablogConfig>();

        settings.collections.clear();
        settings
            .collections
            .insert("posts".to_owned(), neoguias_collection(&base));

        let locale = config.section_mut::<LocaleConfig>();

        locale.locale = "es".to_owned();
        locale.supported = vec!["es".to_owned()];
    })
}

fn neoguias_collection(base: &Path) -> larablog::CollectionConfig {
    let mut posts = larablog::CollectionConfig {
        path: base.join("content/posts").to_string_lossy().to_string(),
        locales: Some(vec!["es".to_owned()]),
        per_page: 30,
        ..larablog::CollectionConfig::default()
    };

    posts.paths = [("es".to_owned(), String::new())].into();
    posts.segments.category = [("es".to_owned(), "tutoriales".to_owned())].into();
    posts.segments.tag = [("es".to_owned(), "etiqueta".to_owned())].into();
    posts.cards.enabled = false;
    posts.feed.enabled = false;

    posts
}

/// The application, with the routes of the blog collection registered.
fn builder(base: &Path) -> ApplicationBuilder {
    builder_with(base, LarablogServiceProvider::new().routes("blog").routes("posts"))
}

/// The application, with the provider the test wants.
pub fn builder_with(base: &Path, provider: LarablogServiceProvider) -> ApplicationBuilder {
    Application::configure()
        .for_testing(env!("CARGO_MANIFEST_DIR"))
        .with_envs([
            ("APP_URL", "http://localhost"),
            ("CACHE_STORE", "memory"),
            ("SESSION_DRIVER", "memory"),
            ("QUEUE_CONNECTION", "sync"),
        ])
        .with_env("APP_BASE_PATH", base.to_string_lossy().to_string())
        .with_providers(move |providers| {
            providers.add(LaralocaleServiceProvider::new());
            providers.add(provider.clone());
        })
        .with_config(|config, _| {
            let locale = config.section_mut::<LocaleConfig>();

            locale.locale = "en".to_owned();
            locale.supported = vec!["en".to_owned(), "es".to_owned()];
        })
}

/// The same blog, previewing scheduled posts and drafts.
pub fn previewing() -> Application {
    configure()
        .with_config(|config, _| {
            let settings = config.section_mut::<LarablogConfig>();

            settings.show_scheduled = true;
            settings.show_drafts = true;
        })
        .create()
}

/// A moment, as the test clock takes it.
pub fn at(moment: &str) -> laravel::time::Timestamp {
    moment.parse().expect("a moment")
}

/// The slugs of some posts.
pub fn slugs(posts: &[larablog::Post]) -> Vec<&str> {
    posts.iter().map(|post| post.slug.as_str()).collect()
}

/// The blog with the provider the test wants, in a workspace of its own.
pub fn with_provider(provider: LarablogServiceProvider) -> ApplicationBuilder {
    let base = workspace("blog", "content/blog");

    builder_with(&base, provider).with_config(move |config, _| {
        let blog = config
            .section_mut::<LarablogConfig>()
            .collections
            .get_mut("blog")
            .expect("the blog");

        blog.path = base.join("content/blog").to_string_lossy().to_string();
        blog.locales = Some(vec!["en".to_owned(), "es".to_owned()]);
        blog.cards.enabled = false;
    })
}
