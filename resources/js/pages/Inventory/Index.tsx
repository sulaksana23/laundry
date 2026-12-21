import { Form } from '@inertiajs/react';

import { Button, Card, CardHeader, EmptyState, Field, formatDateTime, formatRupiah, inputClass } from '@/components/ui';
import AppLayout from '@/layouts/AppLayout';
import type { InventoryItem, InventoryMovement } from '@/types';

type Props = {
    items: InventoryItem[];
    movements: InventoryMovement[];
};

const movementLabels: Record<string, string> = {
    opening: 'Saldo awal',
    purchase: 'Pembelian',
    adjustment: 'Penyesuaian',
    usage: 'Pemakaian',
};

export default function InventoryIndex({ items, movements }: Props) {
    return (
        <AppLayout title="Persediaan" description="Bahan operasional dan mutasi stok">
            <div className="grid gap-3 md:grid-cols-3">
                <Card className="md:col-span-2">
                    <CardHeader title="Daftar bahan" />
                    {items.length === 0 ? (
                        <EmptyState title="Belum ada bahan" description="Tambahkan bahan di formulir samping." />
                    ) : (
                        <div className="overflow-x-auto">
                            <table className="w-full text-[12px]">
                                <thead className="bg-surface-raised text-left text-[11px] text-muted">
                                    <tr>
                                        <th className="px-2.5 py-1 font-medium">Nama</th>
                                        <th className="px-2.5 py-1 font-medium">Kategori</th>
                                        <th className="px-2.5 py-1 text-right font-medium">Stok</th>
                                        <th className="px-2.5 py-1 text-right font-medium">Minimum</th>
                                        <th className="px-2.5 py-1 text-right font-medium">Harga satuan</th>
                                    </tr>
                                </thead>
                                <tbody>
                                    {items.map((item) => {
                                        const low = Number(item.quantity) <= Number(item.min_quantity);
                                        return (
                                            <tr key={item.id} className="border-t border-border hover:bg-surface-hover">
                                                <td className="px-2.5 py-1 font-medium">{item.name}</td>
                                                <td className="px-2.5 py-1 text-muted">{item.category}</td>
                                                <td
                                                    className={`px-2.5 py-1 text-right tabular-nums ${low ? 'text-warning' : ''}`}
                                                >
                                                    {item.quantity} {item.unit}
                                                </td>
                                                <td className="px-2.5 py-1 text-right tabular-nums">
                                                    {item.min_quantity} {item.unit}
                                                </td>
                                                <td className="px-2.5 py-1 text-right tabular-nums">
                                                    {formatRupiah(item.unit_price)}
                                                </td>
                                            </tr>
                                        );
                                    })}
                                </tbody>
                            </table>
                        </div>
                    )}
                </Card>

                <Card>
                    <CardHeader title="Tambah bahan" />
                    <Form action="/inventory" method="post" resetOnSuccess className="flex flex-col gap-3 p-3">
                        {({ errors, processing }) => (
                            <>
                                <Field label="Nama bahan" name="name" error={errors.name}>
                                    <input id="name" name="name" required className={inputClass} />
                                </Field>
                                <div className="grid grid-cols-2 gap-2">
                                    <Field label="Kategori" name="category" error={errors.category}>
                                        <input id="category" name="category" required className={inputClass} />
                                    </Field>
                                    <Field label="Satuan" name="unit" error={errors.unit}>
                                        <input id="unit" name="unit" required className={inputClass} placeholder="liter" />
                                    </Field>
                                </div>
                                <div className="grid grid-cols-3 gap-2">
                                    <Field label="Stok" name="quantity" error={errors.quantity}>
                                        <input
                                            id="quantity"
                                            name="quantity"
                                            type="number"
                                            step="0.001"
                                            defaultValue={0}
                                            className={inputClass}
                                        />
                                    </Field>
                                    <Field label="Minimum" name="min_quantity" error={errors.min_quantity}>
                                        <input
                                            id="min_quantity"
                                            name="min_quantity"
                                            type="number"
                                            step="0.001"
                                            defaultValue={0}
                                            className={inputClass}
                                        />
                                    </Field>
                                    <Field label="Harga satuan" name="unit_price" error={errors.unit_price}>
                                        <input
                                            id="unit_price"
                                            name="unit_price"
                                            type="number"
                                            min="0"
                                            defaultValue={0}
                                            className={inputClass}
                                        />
                                    </Field>
                                </div>
                                <Button type="submit" loading={processing}>
                                    Simpan
                                </Button>
                            </>
                        )}
                    </Form>
                </Card>
            </div>

            <Card className="mt-3">
                <CardHeader title="Mutasi stok terbaru" description="50 pergerakan terakhir" />
                {movements.length === 0 ? (
                    <EmptyState title="Belum ada mutasi" />
                ) : (
                    <div className="overflow-x-auto">
                        <table className="w-full text-[12px]">
                            <thead className="bg-surface-raised text-left text-[11px] text-muted">
                                <tr>
                                    <th className="px-2.5 py-1 font-medium">Jenis</th>
                                    <th className="px-2.5 py-1 text-right font-medium">Selisih</th>
                                    <th className="px-2.5 py-1 font-medium">Catatan</th>
                                    <th className="px-2.5 py-1 font-medium">Waktu</th>
                                </tr>
                            </thead>
                            <tbody>
                                {movements.map((movement) => (
                                    <tr key={movement.id} className="border-t border-border">
                                        <td className="px-2.5 py-1">
                                            {movementLabels[movement.movement_type] ?? movement.movement_type}
                                        </td>
                                        <td className="px-2.5 py-1 text-right tabular-nums">{movement.quantity_delta}</td>
                                        <td className="px-2.5 py-1 text-muted">{movement.note}</td>
                                        <td className="px-2.5 py-1 text-muted">{formatDateTime(movement.created_at)}</td>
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
