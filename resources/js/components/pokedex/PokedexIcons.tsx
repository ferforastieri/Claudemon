import type { SVGProps } from 'react';

type IconProps = SVGProps<SVGSVGElement>;

function PixelIcon({ children, ...props }: IconProps) {
    return (
        <svg
            viewBox="0 0 16 16"
            width="16"
            height="16"
            fill="none"
            shapeRendering="crispEdges"
            aria-hidden
            focusable="false"
            {...props}
        >
            {children}
        </svg>
    );
}

export function MenuIcon(props: IconProps) {
    return (
        <PixelIcon {...props}>
            <path d="M2 3h12v2H2zM2 7h12v2H2zM2 11h12v2H2z" fill="currentColor" />
        </PixelIcon>
    );
}

export function ArrowLeftIcon(props: IconProps) {
    return (
        <PixelIcon {...props}>
            <path d="M7 2H5v2H3v2H1v4h2v2h2v2h2v-2H5v-2H3V8h2V6h2z" fill="currentColor" />
            <path d="M6 7h9v2H6z" fill="currentColor" />
        </PixelIcon>
    );
}

export function ArrowRightIcon(props: IconProps) {
    return (
        <PixelIcon {...props}>
            <path d="M9 2h2v2h2v2h2v4h-2v2h-2v2H9v-2h2v-2h2V8h-2V6H9z" fill="currentColor" />
            <path d="M1 7h9v2H1z" fill="currentColor" />
        </PixelIcon>
    );
}

export function ChevronIcon(props: IconProps) {
    return (
        <PixelIcon {...props}>
            <path d="M5 3h2v2H5zM7 5h2v2H7zM9 7h2v2H9zM7 9h2v2H7zM5 11h2v2H5z" fill="currentColor" />
        </PixelIcon>
    );
}

export function CloseIcon(props: IconProps) {
    return (
        <PixelIcon {...props}>
            <path
                d="M3 2h2v2H3zM5 4h2v2H5zM7 6h2v2H7zM9 8h2v2H9zM11 10h2v2h-2zM3 12h2v2H3zM5 10h2v2H5zM9 4h2v2H9zM11 2h2v2h-2z"
                fill="currentColor"
            />
        </PixelIcon>
    );
}

export function PlusIcon(props: IconProps) {
    return (
        <PixelIcon {...props}>
            <path d="M7 2h2v5h5v2H9v5H7V9H2V7h5z" fill="currentColor" />
        </PixelIcon>
    );
}

export function SearchIcon(props: IconProps) {
    return (
        <PixelIcon {...props}>
            <path d="M4 2h6v2H4zM2 4h2v6H2zM4 10h6v2H4zM10 4h2v6h-2zM11 11h2v4h-2z" fill="currentColor" />
        </PixelIcon>
    );
}

export function ChatIcon(props: IconProps) {
    return (
        <PixelIcon {...props}>
            <path d="M2 2h12v2H2zM2 4h2v7H2zM12 4h2v7h-2zM2 11h4v2H2zM6 13h2v2H6zM4 11h2v2H4z" fill="currentColor" />
            <path d="M5 5h2v2H5zM9 5h2v2H9zM5 8h6v2H5z" fill="currentColor" />
        </PixelIcon>
    );
}

export function DexIcon(props: IconProps) {
    return (
        <PixelIcon {...props}>
            <path d="M3 1h8v2H3zM2 3h2v10H2zM12 3h2v10h-2zM3 13h8v2H3z" fill="currentColor" />
            <path d="M5 5h2v2H5zM9 5h2v2H9zM5 9h2v2H5zM9 9h2v2H9z" fill="currentColor" />
        </PixelIcon>
    );
}

export function CardsIcon(props: IconProps) {
    return (
        <PixelIcon {...props}>
            <path d="M4 2h7v2H4zM3 4h2v9H3zM11 4h2v9h-2zM4 13h7v2H4z" fill="currentColor" />
            <path d="M6 6h4v2H6zM6 9h4v2H6z" fill="currentColor" />
            <path d="M12 2h2v4h-2z" fill="currentColor" />
        </PixelIcon>
    );
}

export function NewsIcon(props: IconProps) {
    return (
        <PixelIcon {...props}>
            <path d="M2 3h12v10H2z" fill="none" stroke="currentColor" strokeWidth="2" />
            <path d="M4 5h4v2H4zM4 8h8v1H4zM4 10h8v1H4zM10 5h2v2h-2z" fill="currentColor" />
        </PixelIcon>
    );
}

export function ChartIcon(props: IconProps) {
    return (
        <PixelIcon {...props}>
            <path d="M2 12h2v2H2zM5 9h2v5H5zM8 6h2v8H8zM11 3h2v11h-2z" fill="currentColor" />
            <path d="M1 14h14v1H1z" fill="currentColor" />
        </PixelIcon>
    );
}

export function TeamIcon(props: IconProps) {
    return (
        <PixelIcon {...props}>
            <path
                d="M6 2h4v2H6zM4 4h2v2H4zM10 4h2v2h-2zM3 6h2v4H3zM11 6h2v4h-2zM4 10h2v2H4zM10 10h2v2h-2zM6 12h4v2H6z"
                fill="currentColor"
            />
            <path d="M6 6h4v4H6z" fill="currentColor" />
        </PixelIcon>
    );
}

export function AccountIcon(props: IconProps) {
    return (
        <PixelIcon {...props}>
            <path d="M6 2h4v2H6zM5 4h2v2H5zM9 4h2v2H9zM5 6h6v2H5zM5 8h2v3H5zM9 8h2v3H9z" fill="currentColor" />
            <path d="M3 11h3v3H3zM10 11h3v3h-3zM6 12h4v2H6z" fill="currentColor" />
        </PixelIcon>
    );
}

export function MailIcon(props: IconProps) {
    return (
        <PixelIcon {...props}>
            <path
                d="M2 3h12v2H2zM2 5h2v2H2zM12 5h2v2h-2zM4 7h2v2H4zM10 7h2v2h-2zM6 9h4v2H6zM2 9h2v4H2zM12 9h2v4h-2zM4 11h8v2H4z"
                fill="currentColor"
            />
        </PixelIcon>
    );
}

export function AButton({ label = 'A' }: { label?: string }) {
    return <span className="dex-a-button">{label}</span>;
}

export function BButton({ label = 'B' }: { label?: string }) {
    return <span className="dex-b-button">{label}</span>;
}
