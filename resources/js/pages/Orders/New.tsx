import { Form, Link } from '@inertiajs/react';

import { Button, Card, CardHeader, Field, inputClass } from '@/components/ui';
import AppLayout from '@/layouts/AppLayout';
import type { Customer, Service } from '@/types';

type Props = {
    customers: Customer[];
    services: Service[];
};

export default function OrderNew({ customers, services }: Props) {
    return (
        <AppLayout
            title="Pesanan baru"
            description="Terima cucian baru"
            actions={
                <Link href="/orders" className="text-[12px] text-muted hover:text-foreground">
                    ← Kembali
                </Link>
            }
        >
            <Card className="max-w-xl">
                <CardHeader title="Data pesanan" />
                <Form action="/orders" method="post" className="flex flex-col gap-3 p-3">
                    {({ errors, processing }) => (
                        <>
                            <Field label="Pelanggan" name="customer_id" error={errors.customer_id}>
                                <select id="customer_id" name="customer_id" required className={inputClass}>
                                    <option value="">Pilih pelanggan</option>
                                    {customers.map((customer) => (
                                        <option key={customer.id} value={customer.id}>
                                            {customer.name} — {customer.phone}
                                        </option>
                                    ))}
                                </select>
                            </Field>

                            <Field label="Layanan" name="service_id" error={errors.service_id}>
                                <select id="service_id" name="service_id" required className={inputClass}>
                                    <option value="">Pilih layanan</option>
                                    {services.map((service) => (
                                        <option key={service.id} value={service.id}>
                                            {service.name} ({service.unit})
                                        </option>
                                    ))}
                                </select>
                            </Field>

                            <div className="grid grid-cols-2 gap-2">
                                <Field label="Jumlah" name="quantity" error={errors.quantity}>
                                    <input
                                        id="quantity"
                                        name="quantity"
                                        type="number"
                                        step="0.001"
                                        min="0.001"
                                        required
                                        className={inputClass}
                                    />
                                </Field>

                                <Field label="Jatuh tempo" name="due_at" error={errors.due_at}>
                                    <input id="due_at" name="due_at" type="date" required className={inputClass} />
                                </Field>
                            </div>

                            <div className="grid grid-cols-3 gap-2">
                                <Field label="Biaya express" name="express_fee" error={errors.express_fee}>
                                    <input
                                        id="express_fee"
                                        name="express_fee"
                                        type="number"
                                        min="0"
                                        defaultValue={0}
                                        className={inputClass}
                                    />
                                </Field>
                                <Field label="Biaya antar" name="delivery_fee" error={errors.delivery_fee}>
                                    <input
                                        id="delivery_fee"
                                        name="delivery_fee"
                                        type="number"
                                        min="0"
                                        defaultValue={0}
                                        className={inputClass}
                                    />
                                </Field>
                                <Field label="Diskon" name="discount_amount" error={errors.discount_amount}>
                                    <input
                                        id="discount_amount"
                                        name="discount_amount"
                                        type="number"
                                        min="0"
                                        defaultValue={0}
                                        className={inputClass}
                                    />
                                </Field>
                            </div>

                            <Field label="Catatan internal" name="internal_note" error={errors.internal_note}>
                                <textarea
                                    id="internal_note"
                                    name="internal_note"
                                    rows={2}
                                    maxLength={500}
                                    className={`${inputClass} h-auto py-1.5`}
                                />
                            </Field>

                            <Button type="submit" loading={processing} className="self-start">
                                Simpan pesanan
                            </Button>
                        </>
                    )}
                </Form>
            </Card>
        </AppLayout>
    );
}
