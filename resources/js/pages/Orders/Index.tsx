import { Link, router } from '@inertiajs/react';
import { useState } from 'react';

import { Icon } from '@/components/icons';
import {
    Button,
    Card,
    CardHeader,
    EmptyState,
    OrderStatusBadge,
    Pagination,
    formatDate,
    formatRupiah,
    inputClass,
} from '@/components/ui';
import AppLayout from '@/layouts/AppLayout';
import type { Order, Paginated } from '@/types';

type Props = {
    orders: Paginated<Order>;
    filters: { search?: string; status?: string; due?: string; payment?: string };
};

const statuses = [
    ['', 'Semua status'],
    ['received', 'Diterima'],
    ['washing', 'Dicuci'],
    ['drying', 'Dikeringkan'],
    ['ironing', 'Disetrika'],
    ['ready', 'Siap diambil'],
    ['completed', 'Selesai'],
    ['cancelled', 'Dibatalkan'],
];

export default function OrdersIndex({ orders, filters }: Props) {
    const [search, setSearch] = useState(filters.search ?? '');
    const [status, setStatus] = useState(filters.status ?? '');
    const [due, setDue] = useState(filters.due ?? '');
    const [payment, setPayment] = useState(filters.payment ?? '');

    const apply = (event: React.FormEvent) => {
        event.preventDefault();
        router.get('/orders', { search, status, due, payment }, { preserveState: true, replace: true });
    };

    return (
        <AppLayout title="Pesanan" description="Kelola pesanan cucian cabang">
            <Card>
                <CardHeader
                    title="Daftar pesanan"
                    actions={
                        <Link
                            href="/orders/new"
                            className="inline-flex h-7 items-center gap-1 rounded-md bg-accent px-2 text-[12px] font-medium text-accent-foreground"
                        >
                            <Icon name="plus" className="size-3.5" />
                            Pesanan baru
                        </Link>
                    }
                />

                <form onSubmit={apply} className="flex flex-wrap gap-2 border-b border-border p-2">
                    <input
                        type="search"
                        value={search}
                        onChange={(event) => setSearch(event.target.value)}
                        placeholder="Cari nomor pesanan"
                        aria-label="Cari pesanan"
                        className={`${inputClass} max-w-xs`}
                    />
                    <select
                        value={status}
                        onChange={(event) => setStatus(event.target.value)}
                        aria-label="Filter status"
                        className={`${inputClass} max-w-[180px]`}
                    >
                        {statuses.map(([value, label]) => (
                            <option key={value} value={value}>
                                {label}
                            </option>
                        ))}
                    </select>
                    <select
                        value={due}
                        onChange={(event) => setDue(event.target.value)}
                        aria-label="Filter jatuh tempo"
                        className={`${inputClass} max-w-[170px]`}
                    >
                        <option value="">Semua jatuh tempo</option>
                        <option value="today">Jatuh tempo hari ini</option>
                        <option value="overdue">Terlambat</option>
                    </select>
                    <select
                        value={payment}
                        onChange={(event) => setPayment(event.target.value)}
                        aria-label="Filter pembayaran"
                        className={`${inputClass} max-w-[170px]`}
                    >
                        <option value="">Semua pembayaran</option>
                        <option value="unpaid">Belum lunas</option>
                        <option value="paid">Lunas</option>
                    </select>
                    <Button type="submit" variant="secondary">
                        Terapkan
                    </Button>
                </form>

                {orders.data.length === 0 ? (
                    <EmptyState title="Tidak ada pesanan" description="Ubah filter atau buat pesanan baru." />
                ) : (
                    <div className="overflow-x-auto">
                        <table className="w-full text-[12px]">
                            <thead className="bg-surface-raised text-left text-[11px] text-muted">
                                <tr>
                                    <th className="px-2.5 py-1 font-medium">Nomor</th>
                                    <th className="px-2.5 py-1 font-medium">Layanan</th>
                                    <th className="px-2.5 py-1 text-right font-medium">Jumlah</th>
                                    <th className="px-2.5 py-1 text-right font-medium">Total</th>
                                    <th className="px-2.5 py-1 text-right font-medium">Dibayar</th>
                                    <th className="px-2.5 py-1 font-medium">Status</th>
                                    <th className="px-2.5 py-1 font-medium">Jatuh tempo</th>
                                </tr>
                            </thead>
                            <tbody>
                                {orders.data.map((order) => (
                                    <tr key={order.id} className="border-t border-border hover:bg-surface-hover">
                                        <td className="px-2.5 py-1">
                                            <Link href={`/orders/${order.id}`} className="text-accent hover:underline">
                                                {order.id}
                                            </Link>
                                        </td>
                                        <td className="px-2.5 py-1">{order.service_name_snapshot}</td>
                                        <td className="px-2.5 py-1 text-right tabular-nums">
                                            {order.quantity} {order.unit}
                                        </td>
                                        <td className="px-2.5 py-1 text-right tabular-nums">{formatRupiah(order.amount)}</td>
                                        <td className="px-2.5 py-1 text-right tabular-nums">
                                            {formatRupiah(order.paid_amount)}
                                        </td>
                                        <td className="px-2.5 py-1">
                                            <OrderStatusBadge status={order.status} />
                                        </td>
                                        <td className="px-2.5 py-1 text-muted">{formatDate(order.due_at)}</td>
                                    </tr>
                                ))}
                            </tbody>
                        </table>
                    </div>
                )}

                <Pagination links={orders.links} />
            </Card>
        </AppLayout>
    );
}
