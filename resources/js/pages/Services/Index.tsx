import { Form } from '@inertiajs/react';

import { Button, Card, CardHeader, EmptyState, Field, formatRupiah, inputClass } from '@/components/ui';
import AppLayout from '@/layouts/AppLayout';
import type { Service } from '@/types';

type Props = {
    services: Service[];
};

export default function ServicesIndex({ services }: Props) {
    return (
        <AppLayout title="Layanan" description="Katalog harga layanan">
            <div className="grid gap-3 md:grid-cols-3">
                <Card className="md:col-span-2">
                    <CardHeader title="Katalog layanan" />
                    {services.length === 0 ? (
                        <EmptyState title="Belum ada layanan" description="Tambahkan layanan pertama di formulir samping." />
                    ) : (
                        <div className="overflow-x-auto">
                            <table className="w-full text-[12px]">
                                <thead className="bg-surface-raised text-left text-[11px] text-muted">
                                    <tr>
                                        <th className="px-3 py-1.5 font-medium">Nama</th>
                                        <th className="px-3 py-1.5 font-medium">Satuan</th>
                                        <th className="px-3 py-1.5 text-right font-medium">Harga</th>
                                        <th className="px-3 py-1.5 text-right font-medium">Durasi</th>
                                        <th className="px-3 py-1.5 font-medium">Status</th>
                                    </tr>
                                </thead>
                                <tbody>
                                    {services.map((service) => (
                                        <tr key={service.id} className="border-t border-border hover:bg-surface-hover">
                                            <td className="px-3 py-1.5">
                                                <p className="font-medium">{service.name}</p>
                                                {service.description && (
                                                    <p className="text-[11px] text-muted">{service.description}</p>
                                                )}
                                            </td>
                                            <td className="px-3 py-1.5">{service.unit}</td>
                                            <td className="px-3 py-1.5 text-right tabular-nums">
                                                {formatRupiah(service.price_per_unit)}
                                            </td>
                                            <td className="px-3 py-1.5 text-right tabular-nums">
                                                {Math.round(service.duration_minutes / 60)} jam
                                            </td>
                                            <td className="px-3 py-1.5">
                                                <span className={service.is_active ? 'text-success' : 'text-muted'}>
                                                    {service.is_active ? 'Aktif' : 'Nonaktif'}
                                                </span>
                                            </td>
                                        </tr>
                                    ))}
                                </tbody>
                            </table>
                        </div>
                    )}
                </Card>

                <Card>
                    <CardHeader title="Tambah layanan" />
                    <Form action="/services" method="post" resetOnSuccess className="flex flex-col gap-3 p-3">
                        {({ errors, processing }) => (
                            <>
                                <Field label="Nama layanan" name="name" error={errors.name}>
                                    <input id="name" name="name" required className={inputClass} />
                                </Field>
                                <Field label="Deskripsi" name="description" error={errors.description}>
                                    <input id="description" name="description" className={inputClass} />
                                </Field>
                                <div className="grid grid-cols-2 gap-2">
                                    <Field label="Satuan" name="unit" error={errors.unit}>
                                        <select id="unit" name="unit" className={inputClass}>
                                            <option value="kg">kg</option>
                                            <option value="pcs">pcs</option>
                                            <option value="pasang">pasang</option>
                                        </select>
                                    </Field>
                                    <Field label="Harga per satuan" name="price_per_unit" error={errors.price_per_unit}>
                                        <input
                                            id="price_per_unit"
                                            name="price_per_unit"
                                            type="number"
                                            min="0"
                                            required
                                            className={inputClass}
                                        />
                                    </Field>
                                </div>
                                <Field label="Durasi (menit)" name="duration_minutes" error={errors.duration_minutes}>
                                    <input
                                        id="duration_minutes"
                                        name="duration_minutes"
                                        type="number"
                                        min="1"
                                        max="43200"
                                        defaultValue={2880}
                                        className={inputClass}
                                    />
                                </Field>
                                <Button type="submit" loading={processing}>
                                    Simpan
                                </Button>
                            </>
                        )}
                    </Form>
                </Card>
            </div>
        </AppLayout>
    );
}
