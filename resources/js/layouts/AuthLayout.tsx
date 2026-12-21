import { Head, Link } from '@inertiajs/react';
import type { ReactNode } from 'react';

export default function AuthLayout({
    title,
    heading,
    description,
    children,
}: {
    title: string;
    heading: string;
    description?: string;
    children: ReactNode;
}) {
    return (
        <>
            <Head title={`${title} — LaundryOS`} />
            <div className="flex min-h-screen items-center justify-center p-4">
                <div className="w-full max-w-sm">
                    <div className="mb-4 text-center">
                        <Link href="/" className="text-sm font-semibold tracking-tight">
                            Laundry<span className="text-accent">OS</span>
                        </Link>
                        <h1 className="mt-2 text-base font-semibold">{heading}</h1>
                        {description && <p className="text-[12px] text-muted">{description}</p>}
                    </div>
                    <div className="rounded-lg border border-border bg-surface p-4">{children}</div>
                </div>
            </div>
        </>
    );
}
