use std::path::PathBuf;

use serde::{Deserialize, Serialize};
use thiserror::Error;
use time::OffsetDateTime;
use tokio::fs;

const CONTENT_DIRECOTRY: &str = "content";
const FRONT_MATTER_CLOSING_DELIMITER: &str = "\n---\n";

#[derive(Debug, Serialize)]
pub struct Post {
    pub slug: String,
    pub title: String,
    pub description: String,

    #[serde(with = "time::serde::rfc3339")]
    pub published_at: OffsetDateTime,

    pub body: String,
}

#[derive(Debug, Error)]
pub enum PostError {
    #[error("Post not found: {slug}")]
    NotFound { slug: String },

    #[error("Failed to read post file")]
    Io(#[from] std::io::Error),

    #[error("Invalid front matter")]
    InvalidFrontMatter(#[from] yaml_serde::Error),

    #[error("Invalid filename {path:?}")]
    InvalidFilename { path: PathBuf },

    #[error("Front Matter is missing")]
    MissingFrontMatter,

    #[error("Front Matter closing delimiter is missing")]
    MissingFrontMatterClosingDelimiter,
}

#[derive(Debug, Deserialize)]
struct PostFrontMatter {
    title: String,
    description: String,

    #[serde(with = "time::serde::rfc3339")]
    published_at: OffsetDateTime,
}

impl TryFrom<(String, &str)> for Post {
    type Error = PostError;

    fn try_from((slug, content): (String, &str)) -> Result<Self, Self::Error> {
        let (front_matter, body) = split_front_matter(content)?;

        let front_matter: PostFrontMatter = yaml_serde::from_str(front_matter)?;

        Ok(Self {
            slug,
            title: front_matter.title,
            description: front_matter.description,
            published_at: front_matter.published_at,
            body: body.trim().to_string(),
        })
    }
}

/// すべての記事を公開日時の降順で返す
pub async fn all() -> Result<Vec<Post>, PostError> {
    let content_dir = laravel::config().app.base_path.join(CONTENT_DIRECOTRY);
    let mut entries = fs::read_dir(content_dir).await?;

    let mut posts = Vec::new();

    while let Some(entry) = entries.next_entry().await? {
        if !entry.file_type().await?.is_file() {
            continue;
        }

        let path = entry.path();

        if path.extension().is_none_or(|ext| ext != "md") {
            continue;
        }

        let slug = path
            .file_stem()
            .and_then(|file_stem| file_stem.to_str())
            .ok_or_else(|| PostError::InvalidFilename { path: path.clone() })?
            .to_owned();

        let content = fs::read_to_string(&path).await?;
        let post = Post::try_from((slug, content.as_str()))?;

        posts.push(post);
    }

    posts.sort_by_key(|post| std::cmp::Reverse(post.published_at));

    Ok(posts)
}

/// slug を指定して記事を取得する
pub async fn find(slug: &str) -> Result<Post, PostError> {
    // NOTE: パストラバーサルを防ぐ
    if slug.contains('/') {
        return Err(PostError::NotFound { slug: slug.to_owned() });
    }

    let path = laravel::config()
        .app
        .base_path
        .join(CONTENT_DIRECOTRY)
        .join(format!("{slug}.md"));

    let content = fs::read_to_string(&path).await.map_err(|error| match error.kind() {
        std::io::ErrorKind::NotFound => PostError::NotFound { slug: slug.to_owned() },
        _ => PostError::Io(error),
    })?;

    Post::try_from((slug.to_owned(), content.as_str()))
}

/// Front Matter と Markdown 本文を split する
fn split_front_matter(content: &str) -> Result<(&str, &str), PostError> {
    let content = content.strip_prefix("---\n").ok_or(PostError::MissingFrontMatter)?;

    let front_matter_end = content
        .find(FRONT_MATTER_CLOSING_DELIMITER)
        .ok_or(PostError::MissingFrontMatterClosingDelimiter)?;

    let front_matter = &content[..front_matter_end];

    let body_start = front_matter_end + FRONT_MATTER_CLOSING_DELIMITER.len();
    let body = &content[body_start..];

    Ok((front_matter, body))
}
