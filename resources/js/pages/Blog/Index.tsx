import { Head } from '@inertiajs/react';

type Post = {
    id: string;
    title: string;
    summary: string;
    slug: string;
    publishDate: string;
};

export default function Blog({ posts }: { posts: Post[] }) {
    const postList = posts
        .sort((a, b) => (a.publishDate > b.publishDate ? -1 : 0))
        .map((post) => (
            <li key={post.id}>
                <time>{post.publishDate}</time>
                <h2>{post.title}</h2>
                <p>{post.summary}</p>
                <a href={post.slug}>{post.slug}</a>
            </li>
        ));

    return (
        <>
            <Head title="Blog | Irreversible" />

            <div className="flex min-h-screen flex-col items-center bg-[#FDFDFC] p-6 text-[#1b1b18] lg:justify-center lg:p-8 dark:bg-[#0a0a0a]">
                <div className="flex w-full items-center justify-center opacity-100 transition-opacity duration-750 lg:grow starting:opacity-0">
                    <main className="group flex w-full max-w-[335px] flex-col-reverse rounded-lg shadow-[0px_1px_2px_rgba(0,0,0,0.04),0px_12px_32px_-12px_rgba(0,0,0,0.1)] lg:max-w-4xl lg:flex-row dark:shadow-none">
                        <ul>{postList}</ul>

                        <div className="relative -mb-px aspect-[335/364] w-full shrink-0 overflow-hidden rounded-t-lg lg:mb-0 lg:-ml-px lg:aspect-auto lg:w-[438px] lg:rounded-t-none lg:rounded-r-lg">
                            <div className="pointer-events-none absolute inset-x-0 bottom-0 z-20 h-14 bg-gradient-to-t from-black/35 via-black/10 to-transparent lg:inset-x-auto lg:inset-y-0 lg:left-0 lg:h-auto lg:w-16 lg:bg-gradient-to-r" />
                            <div className="pointer-events-none absolute inset-0 z-20 rounded-t-lg shadow-[inset_0px_0px_0px_1px_rgba(26,26,0,0.16),inset_0px_0px_32px_rgba(0,0,0,0.28)] lg:rounded-t-none lg:rounded-r-lg dark:shadow-[inset_0px_0px_0px_1px_#fffaed2d,inset_0px_0px_32px_rgba(0,0,0,0.35)]" />
                        </div>
                    </main>
                </div>
            </div>
        </>
    );
}
