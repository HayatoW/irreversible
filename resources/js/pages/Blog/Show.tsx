import { Link } from '@inertiajs/react';

type Post = {
    slug: string;
    title: string;
    description: string;
    publishedAt: string;
    html: string;
};

export default function Show({ post }: { post: Post }) {
    return (
        <main>
            <p>{Temporal.Instant.from(post.publishedAt).toLocaleString('ja-JP')}</p>

            <h1>{post.title}</h1>

            <p>{post.description}</p>

            <article dangerouslySetInnerHTML={{ __html: post.html }} />

            <Link href="/blog">記事一覧に戻る</Link>
        </main>
    );
}
