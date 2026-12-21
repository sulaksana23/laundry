import { Head, Link, usePage } from '@inertiajs/react';
import { useState, type ReactNode } from 'react';

import { cn } from '@/components/ui';
import type { SharedProps } from '@/types';

type NavItem = { name: string; href: string };

const navigation: NavItem[] = [
    { name: 'Ringkasan', href: '/' },
    { name: 'Pesanan', href: '/orders' },
    { name: 'Pelanggan', href: '/customers' },
    { name: 'Layanan', href: '/services' },
    { name: 'Persediaan', href: '/inventory' },
    { name: 'Resep', href: '/recipes' },
    { name: 'Keuangan', href: '/finance' },
    { name: 'Rekonsiliasi', href: '/finance/reconciliation' },
    { name: 'Transfer', href: '/transfers' },
    { name: 'Laporan', href: '/reports' },
    { name: 'Audit log', href: '/audit' },
    { name: 'Pengaturan', href: '/settings' },
];

export default function AppLayout({
    title,
    heading,
    description,
    actions,
    children,
}: {
    title: string;
    heading?: string;
    description?: string;
    actions?: ReactNode;
    children: ReactNode;
}) {
    const { auth } = usePage<SharedProps>().props;
    const [open, setOpen] = useState(false);
    const path = typeof window !== 'undefined' ? window.location.pathname : '/';

    const isActive = (href: string) => (href === '/' ? path === '/' : path.startsWith(href));

    return (
        <>
            <Head title={`${title} — LaundryOS`} />

            <div className="flex min-h-screen">
                <aside
                    className={cn(
                        'fixed inset-y-0 left-0 z-30 flex w-52 flex-col border-r border-border bg-surface transition-transform md:static md:translate-x-0',
                        open ? 'translate-x-0' : '-translate-x-full',
                    )}
                >
                    <div className="flex h-11 items-center justify-between border-b border-border px-3">
                        <Link href="/" className="text-[13px] font-semibold tracking-tight">
                            Laundry<span className="text-accent">OS</span>
                        </Link>
                        <button
                            type="button"
                            onClick={() => setOpen(false)}
                            className="text-muted md:hidden"
                            aria-label="Tutup navigasi"
                        >
                            ✕
                        </button>
                    </div>

                    <nav className="flex-1 overflow-y-auto p-2" aria-label="Navigasi utama">
                        <ul className="flex flex-col gap-0.5">
                            {navigation.map((item) => (
                                <li key={item.href}>
                                    <Link
                                        href={item.href}
                                        onClick={() => setOpen(false)}
                                        aria-current={isActive(item.href) ? 'page' : undefined}
                                        className={cn(
                                            'flex h-8 items-center rounded-md px-2 text-[13px]',
                                            isActive(item.href)
                                                ? 'bg-surface-hover font-medium text-foreground'
                                                : 'text-muted hover:bg-surface-hover hover:text-foreground',
                                        )}
                                    >
                                        {item.name}
                                    </Link>
                                </li>
                            ))}
                        </ul>
                    </nav>

                    <div className="border-t border-border p-2">
                        <p className="truncate px-2 text-[12px] font-medium">{auth.user?.full_name}</p>
                        <p className="truncate px-2 text-[11px] text-muted">{auth.user?.email}</p>
                        <Link
                            href="/logout"
                            method="post"
                            as="button"
                            className="mt-1 flex h-7 w-full items-center rounded-md px-2 text-[12px] text-muted hover:bg-surface-hover hover:text-foreground"
                        >
                            Keluar
                        </Link>
                    </div>
                </aside>

                {open && (
                    <button
                        type="button"
                        className="fixed inset-0 z-20 bg-black/50 md:hidden"
                        onClick={() => setOpen(false)}
                        aria-label="Tutup navigasi"
                    />
                )}

                <div className="flex min-w-0 flex-1 flex-col">
                    <header className="flex h-11 items-center gap-2 border-b border-border px-3 md:hidden">
                        <button
                            type="button"
                            onClick={() => setOpen(true)}
                            className="text-muted"
                            aria-label="Buka navigasi"
                        >
                            ☰
                        </button>
                        <span className="text-[13px] font-semibold">LaundryOS</span>
                    </header>

                    <main className="min-w-0 flex-1 p-3 md:p-4">
                        <div className="mb-3 flex flex-wrap items-center justify-between gap-2">
                            <div>
                                <h1 className="text-base font-semibold tracking-tight">{heading ?? title}</h1>
                                {description && <p className="text-[12px] text-muted">{description}</p>}
                            </div>
                            {actions}
                        </div>

                        {children}
                    </main>
                </div>
            </div>
        </>
    );
}
