import { Form } from '@inertiajs/react';

import { Button, Card, CardHeader, EmptyState, Field, OrderStatusBadge, formatDate, inputClass } from '@/components/ui';
import AuthLayout from '@/layouts/AuthLayout';
import type { Order } from '@/types';

type Props = {
    order: Order | null;
    searched?: string;
};

export default function Lacak({ order, searched }: Props) {
    return (
        <AuthLayout title="Lacak pesanan" heading="Lacak pesanan" description="Masukkan nomor pesanan Anda">
            <Form action="/lacak" method="post" className="flex flex-col gap-3">
                {({ errors, processing }) => (
                    <>
                        <Field label="Nomor pesanan" name="order_id" error={errors.order_id}>
                            <input
                                id="order_id"
                                name="order_id"
                                defaultValue={searched ?? ''}
                                placeholder="ORD-…"
                                required
                                className={inputClass}
                            />
                        </Field>
                        <Button type="submit" loading={processing}>
                            Lacak
                        </Button>
                    </>
                )}
            </Form>

            {searched && (
                <div className="mt-3">
                    {order ? (
                        <Card>
                            <CardHeader title={order.id} />
                            <dl className="grid grid-cols-2 gap-x-4 gap-y-2 p-3 text-[12px]">
                                <div>
                                    <dt className="text-[11px] text-muted">Status</dt>
                                    <dd className="mt-0.5">
                                        <OrderStatusBadge status={order.status} />
                                    </dd>
                                </div>
                                <div>
                                    <dt className="text-[11px] text-muted">Estimasi selesai</dt>
                                    <dd>{formatDate(order.due_at)}</dd>
                                </div>
                                <div>
                                    <dt className="text-[11px] text-muted">Layanan</dt>
                                    <dd>{order.service_name_snapshot}</dd>
                                </div>
                            </dl>
                        </Card>
                    ) : (
                        <EmptyState title="Pesanan tidak ditemukan" description="Periksa kembali nomor pesanan." />
                    )}
                </div>
            )}
        </AuthLayout>
    );
}
