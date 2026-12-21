import { Head, Link, usePage } from '@inertiajs/react';
import { useEffect, useRef, useState, type ReactNode } from 'react';

import { Icon, type IconName } from '@/components/icons';
import { cn } from '@/components/ui';
import type { SharedProps } from '@/types';

type NavItem = { name: string; href: string; icon: IconName };

const navigation: NavItem[] = [
    { name: 'Ringkasan', href: '/', icon: 'home' },
    { name: 'Pesanan', href: '/orders', icon: 'receipt' },
    { name: 'Pelanggan', href: '/customers', icon: 'users' },
    { name: 'Layanan', href: '/services', icon: 'tag' },
    { name: 'Persediaan', href: '/inventory', icon: 'box' },
    { name: 'Resep', href: '/recipes', icon: 'flask' },
    { name: 'Keuangan', href: '/finance', icon: 'wallet' },
    { name: 'Rekonsiliasi', href: '/finance/reconciliation', icon: 'scale' },
    { name: 'Transfer', href: '/transfers', icon: 'transfer' },
    { name: 'Laporan', href: '/reports', icon: 'chart' },
    { name: 'Audit log', href: '/audit', icon: 'history' },
    { name: 'Pengaturan', href: '/settings', icon: 'settings' },
];

type SearchResult = {
    orders: Array<{ id: string; service_name_snapshot: string; status: string }>;
    customers: Array<{ id: string; name: string; phone: string }>;
};

function GlobalSearch() {
    const [term, setTerm] = useState('');
    const [results, setResults] = useState<SearchResult | null>(null);
    const [open, setOpen] = useState(false);
    const timer = useRef<ReturnType<typeof setTimeout> | null>(null);

    useEffect(() => {
        if (timer.current) clearTimeout(timer.current);

        if (term.trim().length < 2) {
            setResults(null);
            return;
        }

        timer.current = setTimeout(() => {
            fetch(`/api/search?search=${encodeURIComponent(term.trim())}`, {
                headers: { Accept: 'application/json' },
            })
                .then((response) => (response.ok ? response.json() : null))
                .then((data) => {
                    setResults(data);
                    setOpen(true);
                })
                .catch(() => setResults(null));
        }, 250);

        return () => {
            if (timer.current) clearTimeout(timer.current);
        };
    }, [term]);

    const hasResults = results && (results.orders.length > 0 || results.customers.length > 0);

    return (
        <div className="relative">
            <div className="flex h-8 items-center gap-1.5 rounded-md border border-border bg-surface px-2">
                <Icon name="search" className="size-3.5 text-muted" />
                <input
                    type="search"
                    value={term}
                    onChange={(event) => setTerm(event.target.value)}
                    onFocus={() => setOpen(true)}
                    onBlur={() => setTimeout(() => setOpen(false), 150)}
                    placeholder="Cari pesanan atau pelanggan"
                    aria-label="Pencarian global"
                    className="w-44 bg-transparent text-[12px] text-foreground placeholder:text-muted focus:outline-none"
                />
            </div>

            {open && term.trim().length >= 2 && (
                <div className="absolute top-9 right-0 z-40 w-72 rounded-lg border border-border bg-surface p-1 shadow-lg">
                    {!hasResults && <p className="px-2 py-1.5 text-[12px] text-muted">Tidak ada hasil.</p>}

                    {results && results.orders.length > 0 && (
                        <div className="mb-1">
                            <p className="px-2 py-1 text-[10px] uppercase tracking-wide text-muted">Pesanan</p>
                            {results.orders.map((order) => (
                                <Link
                                    key={order.id}
                                    href={`/orders/${order.id}`}
                                    className="flex items-center justify-between gap-2 rounded-md px-2 py-1 text-[12px] hover:bg-surface-hover"
                                >
                                    <span className="text-accent">{order.id}</span>
                                    <span className="truncate text-muted">{order.service_name_snapshot}</span>
                                </Link>
                            ))}
                        </div>
                    )}

                    {results && results.customers.length > 0 && (
                        <div>
                            <p className="px-2 py-1 text-[10px] uppercase tracking-wide text-muted">Pelanggan</p>
                            {results.customers.map((customer) => (
                                <Link
                                    key={customer.id}
                                    href={`/customers/${customer.id}`}
                                    className="flex items-center justify-between gap-2 rounded-md px-2 py-1 text-[12px] hover:bg-surface-hover"
                                >
                                    <span>{customer.name}</span>
                                    <span className="text-muted tabular-nums">{customer.phone}</span>
                                </Link>
                            ))}
                        </div>
                    )}
                </div>
            )}
        </div>
    );
}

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
                        'fixed inset-y-0 left-0 z-30 flex w-48 flex-col border-r border-border bg-surface transition-transform md:static md:translate-x-0',
                        open ? 'translate-x-0' : '-translate-x-full',
                    )}
                >
                    <div className="flex h-10 items-center justify-between border-b border-border px-2.5">
                        <Link href="/" className="flex items-center gap-1.5 text-[13px] font-semibold tracking-tight">
                            <span className="flex size-5 items-center justify-center rounded bg-accent text-[11px] font-bold text-accent-foreground">
                                L
                            </span>
                            Laundry<span className="text-accent">OS</span>
                        </Link>
                        <button
                            type="button"
                            onClick={() => setOpen(false)}
                            className="text-muted md:hidden"
                            aria-label="Tutup navigasi"
                        >
                            <Icon name="close" className="size-4" />
                        </button>
                    </div>

                    <nav className="flex-1 overflow-y-auto p-1.5" aria-label="Navigasi utama">
                        <ul className="flex flex-col gap-px">
                            {navigation.map((item) => (
                                <li key={item.href}>
                                    <Link
                                        href={item.href}
                                        onClick={() => setOpen(false)}
                                        aria-current={isActive(item.href) ? 'page' : undefined}
                                        className={cn(
                                            'flex h-7 items-center gap-2 rounded-md px-2 text-[12px]',
                                            isActive(item.href)
                                                ? 'bg-surface-hover font-medium text-foreground'
                                                : 'text-muted hover:bg-surface-hover hover:text-foreground',
                                        )}
                                    >
                                        <Icon name={item.icon} className="size-3.5" />
                                        {item.name}
                                    </Link>
                                </li>
                            ))}
                        </ul>
                    </nav>

                    <div className="border-t border-border p-1.5">
                        <p className="truncate px-2 text-[11px] font-medium">{auth.user?.full_name}</p>
                        <p className="truncate px-2 text-[10px] text-muted">{auth.user?.email}</p>
                        <Link
                            href="/logout"
                            method="post"
                            as="button"
                            className="mt-1 flex h-7 w-full items-center gap-2 rounded-md px-2 text-[11px] text-muted hover:bg-surface-hover hover:text-foreground"
                        >
                            <Icon name="logout" className="size-3.5" />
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
                    <header className="flex h-10 items-center gap-2 border-b border-border px-2.5">
                        <button
                            type="button"
                            onClick={() => setOpen(true)}
                            className="text-muted md:hidden"
                            aria-label="Buka navigasi"
                        >
                            <Icon name="menu" className="size-4" />
                        </button>
                        <span className="text-[12px] font-semibold md:hidden">LaundryOS</span>
                        <div className="ml-auto">
                            <GlobalSearch />
                        </div>
                    </header>

                    <main className="min-w-0 flex-1 p-2.5 md:p-3">
                        <div className="mb-2.5 flex flex-wrap items-center justify-between gap-2">
                            <div>
                                <h1 className="text-[15px] font-semibold tracking-tight">{heading ?? title}</h1>
                                {description && <p className="text-[11px] text-muted">{description}</p>}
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
