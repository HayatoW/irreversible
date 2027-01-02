import { Link } from '@inertiajs/react';
import { SiteTitle } from '@/components/site-title';

export default function SiteLayout({ children }: { children: React.ReactNode }) {
    return (
        <div className="mx-auto flex min-h-screen max-w-3xl flex-col gap-12 p-6">
            <header>
                <Link href="/">
                    <SiteTitle />
                </Link>
            </header>

            <main className="flex-1">{children}</main>

            <footer className="flex gap-6 text-sm text-muted-foreground">
                <a href="https://github.com/HayatoW">GitHub</a>
                <a href="https://x.com/nabecmdctrl">X</a>
            </footer>
        </div>
    );
}
