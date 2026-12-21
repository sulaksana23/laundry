import { Link } from '@inertiajs/react';

import { Card, CardHeader, EmptyState, OrderStatusBadge, formatDate, formatRupiah } from '@/components/ui';
import AppLayout from '@/layouts/AppLayout';
import type { Order } from '@/types';

type AlertOrder = {
    id: string;
    service_name: string;
    status: string;
    due_at: string;
};

type LowStock = {
    id: string;
    name: string;
    quantity: number | null;
    min_quantity: number | null;
    unit: string;
};

type Props = {
    active_orders: number;
    ready_orders: number;
    today_orders: number;
    unpaid_orders: number;
    customers: number;
    low_stock: number;
    low_stock_items: LowStock[];
    overdue_orders: AlertOrder[];
    due_today_orders: AlertOrder[];
    recent: Order[];
};

function Stat({ label, value, tone }: { label: string; value: string | number; tone?: string }) {
    return (
        <div className="rounded-lg border border-border bg-surface px-3 py-2">
            <p className="text-[11px] text-muted">{label}</p>
            <p className={`text-lg font-semibold tabular-nums ${tone ?? ''}`}>{value}</p>
        </div>
    );
}

function AlertList({ title, items, tone }: { title: string; items: AlertOrder[]; tone: string }) {
    if (items.length === 0) return null;

    return (
        <div className="border-b border-border px-3 py-2 last:border-b-0">
            <p className={`text-[12px] font-medium ${tone}`}>
                {title} ({items.length})
            </p>
            <ul className="mt-1 flex flex-col gap-0.5">
                {items.map((item) => (
                    <li key={item.id} className="flex items-center justify-between gap-2 text-[12px]">
                        <Link href={`/orders/${item.id}`} className="text-accent hover:underline">
                            {item.id}
                        </Link>
                        <span className="text-muted">{item.service_name}</span>
                        <span className="text-muted">{formatDate(item.due_at)}</span>
                    </li>
                ))}
            </ul>
        </div>
    );
}

export default function Dashboard({
    active_orders,
    ready_orders,
    today_orders,
    unpaid_orders,
    customers,
    low_stock,
    low_stock_items,
    overdue_orders,
    due_today_orders,
    recent,
}: Props) {
    const hasAlerts = overdue_orders.length > 0 || due_today_orders.length > 0 || low_stock_items.length > 0;

    return (
        <AppLayout title="Ringkasan" description="Kondisi operasional cabang hari ini">
            <div className="mb-3 grid grid-cols-2 gap-2 md:grid-cols-5">
                <Stat label="Pesanan aktif" value={active_orders} />
                <Stat label="Masuk hari ini" value={today_orders} />
                <Stat label="Siap diambil" value={ready_orders} tone="text-accent" />
                <Stat label="Belum lunas" value={unpaid_orders} tone={unpaid_orders > 0 ? 'text-warning' : ''} />
                <Stat label="Pelanggan" value={customers} />
            </div>

            {hasAlerts && (
                <Card className="mb-3">
                    <CardHeader title="Peringatan operasional" description="Perlu ditindaklanjuti" />
                    <AlertList title="Terlambat" items={overdue_orders} tone="text-danger" />
                    <AlertList title="Jatuh tempo hari ini" items={due_today_orders} tone="text-warning" />
                    {low_stock_items.length > 0 && (
                        <div className="px-3 py-2">
                            <p className="text-[12px] font-medium text-warning">Stok menipis ({low_stock})</p>
                            <ul className="mt-1 flex flex-col gap-0.5">
                                {low_stock_items.map((item) => (
                                    <li key={item.id} className="flex items-center justify-between gap-2 text-[12px]">
                                        <Link href="/inventory" className="text-accent hover:underline">
                                            {item.name}
                                        </Link>
                                        <span className="text-muted tabular-nums">
                                            {item.quantity} / min {item.min_quantity} {item.unit}
                                        </span>
                                    </li>
                                ))}
                            </ul>
                        </div>
                    )}
                </Card>
            )}

            <Card>
                <CardHeader
                    title="Pesanan terbaru"
                    actions={
                        <Link href="/orders" className="text-[12px] text-accent hover:underline">
                            Lihat semua
                        </Link>
                    }
                />
                {recent.length === 0 ? (
                    <EmptyState title="Belum ada pesanan" description="Pesanan baru akan muncul di sini." />
                ) : (
                    <div className="overflow-x-auto">
                        <table className="w-full text-[12px]">
                            <thead className="bg-surface-raised text-left text-[11px] text-muted">
                                <tr>
                                    <th className="px-2.5 py-1 font-medium">Nomor</th>
                                    <th className="px-2.5 py-1 font-medium">Layanan</th>
                                    <th className="px-2.5 py-1 font-medium">Status</th>
                                    <th className="px-2.5 py-1 text-right font-medium">Total</th>
                                    <th className="px-2.5 py-1 font-medium">Jatuh tempo</th>
                                </tr>
                            </thead>
                            <tbody>
                                {recent.map((order) => (
                                    <tr key={order.id} className="border-t border-border hover:bg-surface-hover">
                                        <td className="px-2.5 py-1">
                                            <Link href={`/orders/${order.id}`} className="text-accent hover:underline">
                                                {order.id}
                                            </Link>
                                        </td>
                                        <td className="px-2.5 py-1">{order.service_name_snapshot}</td>
                                        <td className="px-2.5 py-1">
                                            <OrderStatusBadge status={order.status} />
                                        </td>
                                        <td className="px-2.5 py-1 text-right tabular-nums">
                                            {formatRupiah(order.amount)}
                                        </td>
                                        <td className="px-2.5 py-1 text-muted">{formatDate(order.due_at)}</td>
                                    </tr>
                                ))}
                            </tbody>
                        </table>
                    </div>
                )}
            </Card>
        </AppLayout>
    );
}
