import { Link } from '@inertiajs/react';

import { Card, CardHeader, EmptyState, OrderStatusBadge, formatDate, formatRupiah } from '@/components/ui';
import AppLayout from '@/layouts/AppLayout';
import type { Order } from '@/types';

type Props = {
    active_orders: number;
    ready_orders: number;
    customers: number;
    low_stock: number;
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

export default function Dashboard({ active_orders, ready_orders, customers, low_stock, recent }: Props) {
    return (
        <AppLayout title="Ringkasan" description="Kondisi operasional cabang hari ini">
            <div className="mb-3 grid grid-cols-2 gap-2 md:grid-cols-4">
                <Stat label="Pesanan aktif" value={active_orders} />
                <Stat label="Siap diambil" value={ready_orders} tone="text-accent" />
                <Stat label="Pelanggan" value={customers} />
                <Stat label="Stok menipis" value={low_stock} tone={low_stock > 0 ? 'text-warning' : ''} />
            </div>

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
                                    <th className="px-3 py-1.5 font-medium">Nomor</th>
                                    <th className="px-3 py-1.5 font-medium">Layanan</th>
                                    <th className="px-3 py-1.5 font-medium">Status</th>
                                    <th className="px-3 py-1.5 text-right font-medium">Total</th>
                                    <th className="px-3 py-1.5 font-medium">Jatuh tempo</th>
                                </tr>
                            </thead>
                            <tbody>
                                {recent.map((order) => (
                                    <tr key={order.id} className="border-t border-border hover:bg-surface-hover">
                                        <td className="px-3 py-1.5">
                                            <Link href={`/orders/${order.id}`} className="text-accent hover:underline">
                                                {order.id}
                                            </Link>
                                        </td>
                                        <td className="px-3 py-1.5">{order.service_name_snapshot}</td>
                                        <td className="px-3 py-1.5">
                                            <OrderStatusBadge status={order.status} />
                                        </td>
                                        <td className="px-3 py-1.5 text-right tabular-nums">
                                            {formatRupiah(order.amount)}
                                        </td>
                                        <td className="px-3 py-1.5 text-muted">{formatDate(order.due_at)}</td>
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
