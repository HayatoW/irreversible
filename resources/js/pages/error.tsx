interface Props {
    error: {
        status: number;
        message: string;
    };
}

export default function Error({ error }: Props) {
    return (
        <>
            <h1>{error.status}</h1>
            <p>{error.message}</p>
        </>
    );
}
