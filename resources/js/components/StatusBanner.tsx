export default function StatusBanner({ message }: { message: string | null }) {
    if (!message) {
        return null;
    }

    return (
        <p role="status" className="note mb-5 border-ink/30 bg-torchic-soft/40 text-ink">
            {message}
        </p>
    );
}
