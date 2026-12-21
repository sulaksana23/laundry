import { Form, Link } from '@inertiajs/react';

import {
    Button,
    Card,
    CardHeader,
    OrderStatusBadge,
    formatDate,
    formatDateTime,
    formatRupiah,
    inputClass,
    orderStatusLabels,
} from '@/components/ui';
import AppLayout from '@/layouts/AppLayout';
import type { Order, OrderStatusHistoryEntry, Payment } from '@/types';

type Props = {
    order: Order;
    history: OrderStatusHistoryEntry[];
    payments: Payment[];
};

export default function OrderShow({ order, history, payments }: Props) {
    const remaining = order.amount - order.paid_amount;

    return (
        <AppLayout
            title={`Pesanan ${order.id}`}
            description={order.service_name_snapshot}
            actions={
                <Link href="/orders" className="text-[12px] text-muted hover:text-foreground">
                    ← Kembali
                </Link>
            }
        >
            <div className="grid gap-3 md:grid-cols-3">
                <div className="md:col-span-2 flex flex-col gap-3">
                    <Card>
                        <CardHeader title="Ringkasan pesanan" />
                        <dl className="grid grid-cols-2 gap-x-4 gap-y-2 p-3 text-[12px]">
                            <div>
                                <dt className="text-[11px] text-muted">Status</dt>
                                <dd className="mt-0.5">
                                    <OrderStatusBadge status={order.status} />
                                </dd>
                            </div>
                            <div>
                                <dt className="text-[11px] text-muted">Jatuh tempo</dt>
                                <dd>{formatDate(order.due_at)}</dd>
                            </div>
                            <div>
                                <dt className="text-[11px] text-muted">Jumlah</dt>
                                <dd className="tabular-nums">
                                    {order.quantity} {order.unit}
                                </dd>
                            </div>
                            <div>
                                <dt className="text-[11px] text-muted">Harga satuan</dt>
                                <dd className="tabular-nums">{formatRupiah(order.unit_price_snapshot)}</dd>
                            </div>
                            <div>
                                <dt className="text-[11px] text-muted">Biaya express</dt>
                                <dd className="tabular-nums">{formatRupiah(order.express_fee)}</dd>
                            </div>
                            <div>
                                <dt className="text-[11px] text-muted">Biaya antar</dt>
                                <dd className="tabular-nums">{formatRupiah(order.delivery_fee)}</dd>
                            </div>
                            <div>
                                <dt className="text-[11px] text-muted">Diskon</dt>
                                <dd className="tabular-nums">{formatRupiah(order.discount_amount)}</dd>
                            </div>
                            <div>
                                <dt className="text-[11px] text-muted">Total</dt>
                                <dd className="font-semibold tabular-nums">{formatRupiah(order.amount)}</dd>
                            </div>
                            <div>
                                <dt className="text-[11px] text-muted">Dibayar</dt>
                                <dd className="tabular-nums">{formatRupiah(order.paid_amount)}</dd>
                            </div>
                            <div>
                                <dt className="text-[11px] text-muted">Sisa</dt>
                                <dd className="tabular-nums">{formatRupiah(remaining)}</dd>
                            </div>
                        </dl>
                        {order.internal_note && (
                            <div className="border-t border-border px-3 py-2 text-[12px]">
                                <p className="text-[11px] text-muted">Catatan internal</p>
                                <p>{order.internal_note}</p>
                            </div>
                        )}
                    </Card>

                    <Card>
                        <CardHeader title="Riwayat status" />
                        {history.length === 0 ? (
                            <p className="p-3 text-[12px] text-muted">Belum ada riwayat.</p>
                        ) : (
                            <ul className="divide-y divide-border text-[12px]">
                                {history.map((entry) => (
                                    <li key={entry.id} className="flex items-center justify-between gap-2 px-2.5 py-1">
                                        <span>
                                            {entry.previous_status
                                                ? `${orderStatusLabels[entry.previous_status]} → `
                                                : ''}
                                            {orderStatusLabels[entry.next_status]}
                                        </span>
                                        <span className="text-muted">{formatDateTime(entry.changed_at)}</span>
                                    </li>
                                ))}
                            </ul>
                        )}
                    </Card>
                </div>

                <div className="flex flex-col gap-3">
                    <Card>
                        <CardHeader title="Aksi" />
                        <div className="flex flex-col gap-2 p-3">
                            {order.status !== 'completed' && order.status !== 'cancelled' && (
                                <Form action={`/orders/${order.id}/status`} method="post">
                                    {({ processing }) => (
                                        <Button type="submit" loading={processing} className="w-full">
                                            Lanjut proses
                                        </Button>
                                    )}
                                </Form>
                            )}

                            {order.status !== 'cancelled' && remaining > 0 && (
                                <Form action={`/orders/${order.id}/payments`} method="post" resetOnSuccess>
                                    {({ errors, processing }) => (
                                        <div className="flex flex-col gap-2">
                                            <label htmlFor="amount" className="text-[11px] text-muted">
                                                Catat pembayaran
                                            </label>
                                            <input
                                                id="amount"
                                                name="amount"
                                                type="number"
                                                min={1}
                                                max={remaining}
                                                defaultValue={remaining}
                                                className={inputClass}
                                                required
                                            />
                                            {errors.amount && (
                                                <p className="text-[11px] text-danger">{errors.amount}</p>
                                            )}
                                            <select name="method" aria-label="Metode pembayaran" className={inputClass}>
                                                <option value="cash">Tunai</option>
                                                <option value="transfer">Transfer</option>
                                                <option value="qris">QRIS</option>
                                                <option value="other">Lainnya</option>
                                            </select>
                                            <Button type="submit" variant="secondary" loading={processing}>
                                                Simpan pembayaran
                                            </Button>
                                        </div>
                                    )}
                                </Form>
                            )}
                        </div>
                    </Card>

                    <Card>
                        <CardHeader title="Pembayaran" />
                        {payments.length === 0 ? (
                            <p className="p-3 text-[12px] text-muted">Belum ada pembayaran.</p>
                        ) : (
                            <ul className="divide-y divide-border text-[12px]">
                                {payments.map((payment) => (
                                    <li key={payment.id} className="flex items-center justify-between gap-2 px-2.5 py-1">
                                        <span className="tabular-nums">{formatRupiah(payment.amount)}</span>
                                        <span className="text-muted">
                                            {payment.method} · {formatDateTime(payment.received_at)}
                                        </span>
                                    </li>
                                ))}
                            </ul>
                        )}
                    </Card>
                </div>
            </div>
        </AppLayout>
    );
}
