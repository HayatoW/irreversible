use pulldown_cmark::{Parser, html};

/// Markdown を HTML に描画する
pub fn render(markdown: &str) -> String {
    let parser = Parser::new(markdown);

    let mut html = String::new();
    html::push_html(&mut html, parser);

    html
}
