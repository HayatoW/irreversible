use laravel::{
    Result,
    inertia::{Page, props, render},
    routing::Params,
};
use serde::Serialize;
use time::OffsetDateTime;

use crate::blog::{
    self,
    post::{self, PostError},
};

/// 記事一覧の表示に必要な情報
#[derive(Serialize)]
#[serde(rename_all = "camelCase")]
struct PostListItem {
    slug: String,
    title: String,
    description: String,

    #[serde(with = "time::serde::rfc3339")]
    published_at: OffsetDateTime,
}

/// 記事詳細の表示に必要な情報
#[derive(Serialize)]
#[serde(rename_all = "camelCase")]
struct PostDetail {
    slug: String,
    title: String,
    description: String,

    #[serde(with = "time::serde::rfc3339")]
    published_at: OffsetDateTime,

    html: String,
}

pub async fn index() -> Result<Page> {
    let posts = post::all().await?;

    let posts: Vec<PostListItem> = posts
        .into_iter()
        .map(|post| PostListItem {
            slug: post.slug,
            title: post.title,
            description: post.description,
            published_at: post.published_at,
        })
        .collect();

    Ok(render("Blog/Index", props! {posts}))
}

pub async fn show(Params(slug): Params<String>) -> Result<Page> {
    let post = match post::find(&slug).await {
        Ok(post) => post,
        Err(PostError::NotFound { .. }) => {
            return Err(laravel::abort(404));
        }
        Err(error) => return Err(error.into()),
    };

    let html = blog::markdown::render(&post.body);

    let post = PostDetail {
        slug: post.slug,
        title: post.title,
        description: post.description,
        published_at: post.published_at,
        html,
    };

    Ok(render("Blog/Show", props! {post}))
}
