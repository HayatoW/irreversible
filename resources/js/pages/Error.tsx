interface Props {
    error: {
        status: number;
        message: string;
    };
}

export default function Error({ error }: Props) {
    return (
        <main>
            <h1>{error.status}</h1>
            <p>{error.message}</p>
        </main>
    );
}
