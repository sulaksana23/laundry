import { Link } from '@inertiajs/react';
import type { ComponentProps, ReactNode } from 'react';

import type { OrderStatus, PaymentStatus } from '@/types';

export function cn(...classes: Array<string | false | null | undefined>) {
    return classes.filter(Boolean).join(' ');
}

export const orderStatusLabels: Record<OrderStatus, string> = {
    received: 'Diterima',
    washing: 'Dicuci',
    drying: 'Dikeringkan',
    ironing: 'Disetrika',
    ready: 'Siap diambil',
    completed: 'Selesai',
    cancelled: 'Dibatalkan',
};

const orderStatusTone: Record<OrderStatus, string> = {
    received: 'text-muted',
    washing: 'text-warning',
    drying: 'text-warning',
    ironing: 'text-warning',
    ready: 'text-accent',
    completed: 'text-success',
    cancelled: 'text-danger',
};

export function OrderStatusBadge({ status }: { status: OrderStatus }) {
    return (
        <span
            className={cn(
                'inline-flex items-center rounded-md border border-border bg-surface-raised px-1.5 py-0.5 text-[11px] font-medium',
                orderStatusTone[status],
            )}
        >
            {orderStatusLabels[status]}
        </span>
    );
}

const paymentStatusLabels: Record<PaymentStatus, string> = {
    unpaid: 'Belum bayar',
    partial: 'Sebagian',
    paid: 'Lunas',
};

export function PaymentStatusBadge({ status }: { status: PaymentStatus }) {
    return (
        <span
            className={cn(
                'inline-flex items-center rounded-md border border-border px-1.5 py-0.5 text-[11px]',
                status === 'paid' && 'text-success',
                status === 'partial' && 'text-warning',
                status === 'unpaid' && 'text-danger',
            )}
        >
            {paymentStatusLabels[status]}
        </span>
    );
}

export function formatRupiah(value: string | number | null | undefined) {
    return new Intl.NumberFormat('id-ID', {
        style: 'currency',
        currency: 'IDR',
        maximumFractionDigits: 0,
    }).format(Number(value ?? 0));
}

export function formatDate(value: string | null | undefined) {
    if (!value) return '—';
    return new Intl.DateTimeFormat('id-ID', { day: 'numeric', month: 'short', year: 'numeric' }).format(
        new Date(value),
    );
}

export function formatDateTime(value: string | null | undefined) {
    if (!value) return '—';
    return new Intl.DateTimeFormat('id-ID', {
        day: 'numeric',
        month: 'short',
        year: 'numeric',
        hour: '2-digit',
        minute: '2-digit',
    }).format(new Date(value));
}

export function Spinner({ className }: { className?: string }) {
    return (
        <svg viewBox="0 0 24 24" fill="none" className={cn('size-3.5 animate-spin', className)} aria-hidden="true">
            <circle cx="12" cy="12" r="9" stroke="currentColor" strokeWidth="3" className="opacity-20" />
            <path d="M21 12a9 9 0 00-9-9" stroke="currentColor" strokeWidth="3" strokeLinecap="round" />
        </svg>
    );
}

type Variant = 'primary' | 'secondary' | 'ghost' | 'danger';

const buttonBase =
    'inline-flex h-7 items-center justify-center gap-1.5 rounded-md px-2 text-[12px] font-medium transition-colors disabled:cursor-not-allowed disabled:opacity-50';

const buttonStyles: Record<Variant, string> = {
    primary: 'bg-accent text-accent-foreground hover:brightness-95',
    secondary: 'border border-border bg-surface-raised text-foreground hover:bg-surface-hover',
    ghost: 'text-muted hover:bg-surface-hover hover:text-foreground',
    danger: 'border border-border bg-surface-raised text-danger hover:bg-surface-hover',
};

export function Button({
    variant = 'primary',
    loading = false,
    className,
    children,
    disabled,
    ...props
}: ComponentProps<'button'> & { variant?: Variant; loading?: boolean }) {
    return (
        <button
            className={cn(buttonBase, buttonStyles[variant], className)}
            disabled={disabled || loading}
            aria-busy={loading}
            {...props}
        >
            {loading && <Spinner />}
            {children}
        </button>
    );
}

export function ButtonLink({
    variant = 'primary',
    className,
    ...props
}: ComponentProps<typeof Link> & { variant?: Variant }) {
    return <Link className={cn(buttonBase, buttonStyles[variant], className)} {...props} />;
}

export const inputClass =
    'block h-7 w-full rounded-md border border-border bg-surface px-2 text-[12px] text-foreground placeholder:text-muted focus:border-accent focus:ring-2 focus:ring-accent/20 focus:outline-none';

export function Field({
    label,
    name,
    error,
    hint,
    children,
    className,
}: {
    label: string;
    name: string;
    error?: string;
    hint?: string;
    children: ReactNode;
    className?: string;
}) {
    return (
        <div className={className}>
            <label htmlFor={name} className="mb-0.5 block text-[10px] font-medium text-muted">
                {label}
            </label>
            {children}
            {hint && !error && <p className="mt-0.5 text-[10px] text-muted">{hint}</p>}
            {error && (
                <p className="mt-0.5 text-[10px] text-danger" role="alert">
                    {error}
                </p>
            )}
        </div>
    );
}

export function Card({ className, children }: { className?: string; children: ReactNode }) {
    return <div className={cn('rounded-lg border border-border bg-surface', className)}>{children}</div>;
}

export function CardHeader({
    title,
    description,
    actions,
}: {
    title: string;
    description?: string;
    actions?: ReactNode;
}) {
    return (
        <div className="flex items-center justify-between gap-2 border-b border-border px-2.5 py-1.5">
            <div>
                <h2 className="text-[12px] font-semibold">{title}</h2>
                {description && <p className="text-[10px] text-muted">{description}</p>}
            </div>
            {actions}
        </div>
    );
}

export function PageHeader({
    title,
    description,
    actions,
}: {
    title: string;
    description?: string;
    actions?: ReactNode;
}) {
    return (
        <div className="mb-3 flex flex-wrap items-center justify-between gap-2">
            <div>
                <h1 className="text-base font-semibold tracking-tight">{title}</h1>
                {description && <p className="text-[11px] text-muted">{description}</p>}
            </div>
            {actions}
        </div>
    );
}

export function EmptyState({ title, description }: { title: string; description?: string }) {
    return (
        <div className="flex flex-col items-center gap-1 px-3 py-6 text-center">
            <p className="text-[12px] font-medium">{title}</p>
            {description && <p className="text-[11px] text-muted">{description}</p>}
        </div>
    );
}

export function Pagination({ links }: { links?: Array<{ url: string | null; label: string; active: boolean }> }) {
    if (!links || links.length <= 3) return null;

    return (
        <nav className="flex flex-wrap items-center gap-1 border-t border-border px-2.5 py-1.5" aria-label="Navigasi halaman">
            {links.map((link, index) =>
                link.url ? (
                    <Link
                        key={index}
                        href={link.url}
                        className={cn(
                            'inline-flex h-6 min-w-6 items-center justify-center rounded-md border border-border px-1.5 text-[11px]',
                            link.active ? 'bg-accent text-accent-foreground' : 'text-muted hover:bg-surface-hover',
                        )}
                        dangerouslySetInnerHTML={{ __html: link.label }}
                    />
                ) : (
                    <span
                        key={index}
                        className="inline-flex h-6 min-w-6 items-center justify-center px-1.5 text-[11px] text-muted opacity-50"
                        dangerouslySetInnerHTML={{ __html: link.label }}
                    />
                ),
            )}
        </nav>
    );
}
