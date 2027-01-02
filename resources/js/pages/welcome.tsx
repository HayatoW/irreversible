import { Head } from '@inertiajs/react';

interface Props {
    laravelVersion: string;
}

export default function Welcome({ laravelVersion }: Props) {
    return (
        <>
            <Head title="Laravel" />

            <p>Laravel Rust v{laravelVersion}</p>
        </>
    );
}
