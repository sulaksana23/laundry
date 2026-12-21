import { Link } from '@inertiajs/react';

import { Card, CardHeader, EmptyState, OrderStatusBadge, formatDate, formatRupiah } from '@/components/ui';
import AppLayout from '@/layouts/AppLayout';
import type { Customer, Order } from '@/types';

type Props = {
    customer: Customer;
    orders: Order[];
    total_orders: number;
    total_spent: number;
    last_order_at: string | null;
};

export default function CustomersShow({ customer, orders, total_orders, total_spent, last_order_at }: Props) {
    return (
        <AppLayout
            title={customer.name}
            description={customer.phone}
            actions={
                <Link href="/customers" className="text-[12px] text-muted hover:text-foreground">
                    ← Kembali
                </Link>
            }
        >
            <div className="mb-3 grid grid-cols-2 gap-2 md:grid-cols-4">
                <div className="rounded-lg border border-border bg-surface px-3 py-2">
                    <p className="text-[11px] text-muted">Total pesanan</p>
                    <p className="text-lg font-semibold tabular-nums">{total_orders}</p>
                </div>
                <div className="rounded-lg border border-border bg-surface px-3 py-2">
                    <p className="text-[11px] text-muted">Nilai transaksi</p>
                    <p className="text-lg font-semibold tabular-nums">{formatRupiah(total_spent)}</p>
                </div>
                <div className="rounded-lg border border-border bg-surface px-3 py-2">
                    <p className="text-[11px] text-muted">Pelanggan sejak</p>
                    <p className="text-[13px] font-medium">{formatDate(customer.created_at)}</p>
                </div>
                <div className="rounded-lg border border-border bg-surface px-3 py-2">
                    <p className="text-[11px] text-muted">Pesanan terakhir</p>
                    <p className="text-[13px] font-medium">{last_order_at ? formatDate(last_order_at) : '—'}</p>
                </div>
            </div>

            <Card>
                <CardHeader title="Riwayat pesanan" description={`${orders.length} pesanan`} />
                {orders.length === 0 ? (
                    <EmptyState title="Belum ada pesanan" description="Pesanan pelanggan ini akan muncul di sini." />
                ) : (
                    <div className="overflow-x-auto">
                        <table className="w-full text-[12px]">
                            <thead className="bg-surface-raised text-left text-[11px] text-muted">
                                <tr>
                                    <th className="px-2.5 py-1 font-medium">Nomor</th>
                                    <th className="px-2.5 py-1 font-medium">Layanan</th>
                                    <th className="px-2.5 py-1 text-right font-medium">Total</th>
                                    <th className="px-2.5 py-1 text-right font-medium">Dibayar</th>
                                    <th className="px-2.5 py-1 font-medium">Status</th>
                                    <th className="px-2.5 py-1 font-medium">Tanggal</th>
                                </tr>
                            </thead>
                            <tbody>
                                {orders.map((order) => (
                                    <tr key={order.id} className="border-t border-border hover:bg-surface-hover">
                                        <td className="px-2.5 py-1">
                                            <Link href={`/orders/${order.id}`} className="text-accent hover:underline">
                                                {order.id}
                                            </Link>
                                        </td>
                                        <td className="px-2.5 py-1">{order.service_name_snapshot}</td>
                                        <td className="px-2.5 py-1 text-right tabular-nums">{formatRupiah(order.amount)}</td>
                                        <td className="px-2.5 py-1 text-right tabular-nums">
                                            {formatRupiah(order.paid_amount)}
                                        </td>
                                        <td className="px-2.5 py-1">
                                            <OrderStatusBadge status={order.status} />
                                        </td>
                                        <td className="px-2.5 py-1 text-muted">{formatDate(order.received_at)}</td>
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
