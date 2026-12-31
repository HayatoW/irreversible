use laravel::inertia::{self, Page, props};

use crate::models::Post;

pub async fn index() -> laravel::Result<Page> {
    // OPTIMIZE: blog の一覧 (タイトル、投稿日、概要、slug) のみ取得したい
    // db:table で対応できるが ORM っぽさのうまみがなくなるのでいったんすべてのフィールドを Prop として渡す
    let posts = Post::all().await?;

    Ok(inertia::render("Blog/Index", props! { posts }))
}

pub async fn show() -> Page {
    todo!()
}
