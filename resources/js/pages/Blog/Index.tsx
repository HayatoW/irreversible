import { Link } from '@inertiajs/react';

type Post = {
    slug: string;
    title: string;
    description: string;
    publishedAt: string;
};

export default function Index({ posts }: { posts: Post[] }) {
    return (
        <main>
            <h1>Blog</h1>

            <ul>
                {posts.map((post) => (
                    <li key={post.slug}>
                        <p>{Temporal.Instant.from(post.publishedAt).toLocaleString('ja-JP')}</p>

                        <h2>
                            <Link href={`/blog/${post.slug}`}>{post.title}</Link>
                        </h2>

                        <p>{post.description}</p>
                    </li>
                ))}
            </ul>
        </main>
    );
}
