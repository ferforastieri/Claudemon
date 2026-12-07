export default function StatusBanner({ message }: { message: string | null }) {
    if (!message) {
        return null;
    }

    return (
        <p
            role="status"
            className="mb-5 rounded-2xl border border-emerald-300/20 bg-emerald-400/10 px-4 py-3 text-sm text-emerald-100"
        >
            {message}
        </p>
    );
}
