//! The collection's pages. Larablog finds and paginates; the site's views draw.
//!
//! Every view gets `blog`, `locale` and `alternates` (a list of `[language, URL]` pairs for this
//! same page), which is what a language switcher needs. The same alternates are put in the `<head>`
//! as hreflang links through [`Head::alternate`](laravel::head::Head::alternate), so a layout that
//! prints `{{ head() }}` has them without any work.

use laravel::head::{self, Head};
use laravel::http::{IntoResponse, Middleware, MiddlewareGroup, Next, Redirect, Request, Response};
use laravel::prelude::Params;
use laravel::routing::Router;
use laravel::view::{View, view};
use serde::Serialize;

use crate::config::CollectionConfig;
use crate::views::{BlogView, CategoryView, PostView, TagView};
use crate::{Blog, Feed, Pagination, Post, collection, routes::Kind};

/// Puts the request in the language of the blog page it hit, before anything renders.
///
/// It runs after `laralocale`'s `DetectLocale`, if the application has it, and wins over it: the
/// language of a blog page is the one in its URL.
#[derive(Debug, Clone)]
pub struct UseLocale {
    locale: String,
}

impl UseLocale {
    /// The middleware of a route that serves this language.
    pub fn new(locale: impl Into<String>) -> Self {
        Self { locale: locale.into() }
    }
}

impl Middleware for UseLocale {
    async fn handle(&self, request: Request, next: Next) -> laravel::Result<Response> {
        let url = request.url();

        Ok(crate::blog::scoped(
            Some(url),
            laralocale::with_locale(self.locale.clone(), next.run(request)),
        )
        .await)
    }
}

/// Which collection and language a route serves: PHP keeps them in the route's defaults.
#[derive(Debug, Clone)]
struct Target {
    collection: String,
}

impl Target {
    fn blog(&self) -> laravel::Result<Blog> {
        Ok(collection(&self.collection)?)
    }
}

/// The router's closures, one per page, registered once for each language of a collection.
pub(crate) fn register(
    router: &mut Router,
    name: &str,
    settings: &CollectionConfig,
    locales: &[String],
    app_locale: &str,
    extra: Option<&MiddlewareGroup>,
) {
    for route in crate::routes::definitions(name, settings, locales, app_locale) {
        let target = Target {
            collection: name.to_owned(),
        };
        let middleware = MiddlewareGroup::new()
            .with(UseLocale::new(route.locale.clone()))
            .with(extra.cloned().unwrap_or_default());

        match route.kind {
            Kind::Index => {
                router
                    .get(&route.uri, move |request: Request| {
                        let target = target.clone();

                        async move { index(target, request).await }
                    })
                    .middleware(middleware);
            }
            Kind::Feed => {
                router
                    .get(&route.uri, move || {
                        let target = target.clone();

                        async move { feed(target).await }
                    })
                    .middleware(middleware);
            }
            Kind::Category => {
                router
                    .get(&route.uri, move |Params(slug): Params<String>, request: Request| {
                        let target = target.clone();

                        async move { category(target, slug, request).await }
                    })
                    .middleware(middleware);
            }
            Kind::Tag => {
                router
                    .get(&route.uri, move |Params(slug): Params<String>, request: Request| {
                        let target = target.clone();

                        async move { tag(target, slug, request).await }
                    })
                    .middleware(middleware);
            }
            Kind::Show => {
                router
                    .get(&route.uri, move |Params(slug): Params<String>| {
                        let target = target.clone();

                        async move { show(target, slug).await }
                    })
                    .middleware(middleware);
            }
        }
    }
}

#[derive(Serialize)]
struct ListingData {
    blog: BlogView,
    locale: String,
    posts: Pagination<PostView>,
    categories: Vec<CategoryView>,
    tags: Vec<TagView>,
    category: Option<CategoryView>,
    tag: Option<String>,
    alternates: Vec<(String, String)>,
}

#[derive(Serialize)]
struct ShowData {
    blog: BlogView,
    locale: String,
    post: PostView,
    related: Vec<PostView>,
    alternates: Vec<(String, String)>,
}

/// The configured view, or the one the crate ships when the application has none by that name.
fn view_named(configured: &str, packaged: &str) -> String {
    if laravel::view::exists(configured) {
        configured.to_owned()
    } else {
        format!("larablog::{packaged}")
    }
}

fn alternates_head(alternates: &[(String, String)]) -> Head {
    alternates
        .iter()
        .fold(Head::new(), |head, (locale, url)| head.alternate(locale, url))
}

fn listing(
    blog: &Blog,
    locale: &str,
    posts: Vec<Post>,
    category: Option<&crate::Category>,
    tag: Option<String>,
    alternates: Vec<(String, String)>,
    configured: &str,
) -> View {
    let paginated = blog.paginate(posts, None);
    let pagination = Pagination {
        items: paginated.items.iter().map(PostView::summary).collect(),
        current_page: paginated.current_page,
        last_page: paginated.last_page,
        per_page: paginated.per_page,
        total: paginated.total,
        prev_page_url: paginated.prev_page_url.clone(),
        next_page_url: paginated.next_page_url.clone(),
    };

    head::merge(alternates_head(&alternates));

    view(
        view_named(configured, "index"),
        ListingData {
            blog: BlogView::of(blog, locale),
            locale: locale.to_owned(),
            posts: pagination,
            categories: blog.categories(Some(locale)).iter().map(CategoryView::from).collect(),
            tags: blog
                .tags(Some(locale))
                .iter()
                .map(|tag| TagView::of(blog, tag, locale))
                .collect(),
            category: category.map(CategoryView::from),
            tag,
            alternates,
        },
    )
}

async fn index(target: Target, _request: Request) -> laravel::Result<View> {
    let blog = target.blog()?;
    let locale = laralocale::get_locale();
    let settings = blog.settings();

    Ok(listing(
        &blog,
        &locale,
        blog.posts(Some(&locale)),
        None,
        None,
        blog.index_alternates(),
        &settings.views.index,
    ))
}

/// A post in this language. A slug that belongs to the post in ANOTHER language (a link shared from
/// the Spanish site opened on the English one) is a permanent redirect to the right address rather
/// than a 404: one post, one URL per language, and every other spelling of it leading there.
async fn show(target: Target, slug: String) -> laravel::Result<Response> {
    let blog = target.blog()?;
    let locale = laralocale::get_locale();
    laravel::abort_unless(valid_segment(&slug), 404)?;

    let Some(post) = blog.find(&slug, Some(&locale)) else {
        let elsewhere = blog.find_in_any_locale(&slug).ok_or_else(|| laravel::abort(404))?;
        let destination = blog
            .translations_of(&elsewhere, true)
            .into_iter()
            .find(|(translated, _)| *translated == locale)
            .map_or(elsewhere, |(_, post)| post);

        return Ok(Redirect::to(destination.url()).permanent().into_response());
    };

    let alternates = post.alternates();
    let mut meta = alternates_head(&alternates).title(&post.title);

    if let Some(description) = &post.description {
        meta = meta.description(description);
    }

    if crate::support::truthy(post.meta.get("noindex")) {
        meta = meta.hidden_from_robots();
    }

    head::merge(meta);

    let settings = blog.settings();

    Ok(view(
        view_named(&settings.views.show, "show"),
        ShowData {
            blog: BlogView::of(&blog, &locale),
            locale: locale.clone(),
            post: PostView::full(&post),
            related: post.related(3).iter().map(PostView::summary).collect(),
            alternates,
        },
    )
    .into_response())
}

async fn category(target: Target, slug: String, _request: Request) -> laravel::Result<View> {
    let blog = target.blog()?;
    let locale = laralocale::get_locale();
    laravel::abort_unless(valid_segment(&slug), 404)?;

    let found = blog
        .category_by_slug(&slug, Some(&locale))
        .ok_or_else(|| laravel::abort(404))?;
    let posts = blog.in_category(&found);
    laravel::abort_if(posts.is_empty(), 404)?;

    head::merge(Head::new().title(&found.name));

    let settings = blog.settings();

    Ok(listing(
        &blog,
        &locale,
        posts,
        Some(&found),
        None,
        blog.category_alternates(&found),
        &settings.views.category,
    ))
}

async fn tag(target: Target, slug: String, request: Request) -> laravel::Result<View> {
    let blog = target.blog()?;
    let locale = laralocale::get_locale();
    laravel::abort_unless(valid_segment(&slug), 404)?;

    let posts = blog.with_tag(&slug, Some(&locale));
    laravel::abort_if(posts.is_empty(), 404)?;

    let name = blog
        .tags(Some(&locale))
        .into_iter()
        .find(|tag| tag.slug == slug)
        .map_or_else(|| crate::support::headline(&slug), |tag| tag.name);

    head::merge(Head::new().title(&name));

    let settings = blog.settings();

    Ok(listing(
        &blog,
        &locale,
        posts,
        None,
        Some(name),
        vec![(locale.clone(), request.url())],
        &settings.views.tag,
    ))
}

async fn feed(target: Target) -> laravel::Result<Response> {
    let blog = target.blog()?;
    laravel::abort_unless(blog.settings().feed.enabled, 404)?;

    let xml = Feed::for_blog(&blog, &laralocale::get_locale());

    Ok(Response::new(xml).with_header("content-type", "application/rss+xml; charset=UTF-8"))
}

/// The `where('slug', '[a-z0-9-]+')` of the PHP routes.
fn valid_segment(segment: &str) -> bool {
    !segment.is_empty()
        && segment
            .bytes()
            .all(|byte| byte.is_ascii_lowercase() || byte.is_ascii_digit() || byte == b'-')
}
