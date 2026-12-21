import { Form, router } from '@inertiajs/react';

import { Button, Card, CardHeader, EmptyState, Field, formatDateTime, formatRupiah, inputClass } from '@/components/ui';
import AppLayout from '@/layouts/AppLayout';

type Row = {
    id: string;
    line_number: number;
    transaction_at: string;
    amount: number;
    method: string;
    reference: string;
    description: string;
    status: 'pending' | 'matched' | 'ignored';
    matched_payment_id: string | null;
};

type Import = {
    id: string;
    file_name: string;
    row_count: number;
    created_at: string;
};

type Props = {
    rows: Row[];
    imports: Import[];
};

const statusLabels: Record<string, string> = {
    pending: 'Menunggu',
    matched: 'Cocok',
    ignored: 'Diabaikan',
};

export default function ReconciliationIndex({ rows, imports }: Props) {
    return (
        <AppLayout title="Rekonsiliasi mutasi" description="Cocokkan mutasi transfer/QRIS dengan pembayaran tercatat">
            <div className="grid gap-3 md:grid-cols-3">
                <Card className="md:col-span-2">
                    <CardHeader title="Baris mutasi" description="100 baris terbaru" />
                    {rows.length === 0 ? (
                        <EmptyState title="Belum ada mutasi" description="Impor CSV mutasi bank atau QRIS." />
                    ) : (
                        <div className="overflow-x-auto">
                            <table className="w-full text-[12px]">
                                <thead className="bg-surface-raised text-left text-[11px] text-muted">
                                    <tr>
                                        <th className="px-3 py-1.5 font-medium">Tanggal</th>
                                        <th className="px-3 py-1.5 text-right font-medium">Nominal</th>
                                        <th className="px-3 py-1.5 font-medium">Metode</th>
                                        <th className="px-3 py-1.5 font-medium">Referensi</th>
                                        <th className="px-3 py-1.5 font-medium">Status</th>
                                        <th className="px-3 py-1.5 font-medium">Aksi</th>
                                    </tr>
                                </thead>
                                <tbody>
                                    {rows.map((row) => (
                                        <tr key={row.id} className="border-t border-border hover:bg-surface-hover">
                                            <td className="px-3 py-1.5 whitespace-nowrap text-muted">
                                                {formatDateTime(row.transaction_at)}
                                            </td>
                                            <td className="px-3 py-1.5 text-right tabular-nums">
                                                {formatRupiah(row.amount)}
                                            </td>
                                            <td className="px-3 py-1.5">{row.method}</td>
                                            <td className="px-3 py-1.5 text-muted">{row.reference || '—'}</td>
                                            <td className="px-3 py-1.5">
                                                <span
                                                    className={
                                                        row.status === 'matched'
                                                            ? 'text-success'
                                                            : row.status === 'ignored'
                                                              ? 'text-muted'
                                                              : 'text-warning'
                                                    }
                                                >
                                                    {statusLabels[row.status] ?? row.status}
                                                </span>
                                            </td>
                                            <td className="px-3 py-1.5">
                                                {row.status === 'pending' && (
                                                    <div className="flex gap-1">
                                                        <Button
                                                            variant="secondary"
                                                            onClick={() =>
                                                                router.post(`/finance/reconciliation/${row.id}/ignore`)
                                                            }
                                                        >
                                                            Abaikan
                                                        </Button>
                                                    </div>
                                                )}
                                            </td>
                                        </tr>
                                    ))}
                                </tbody>
                            </table>
                        </div>
                    )}
                </Card>

                <div className="flex flex-col gap-3">
                    <Card>
                        <CardHeader title="Impor mutasi" description="CSV: tanggal, nominal, metode" />
                        <Form action="/finance/reconciliation" method="post" resetOnSuccess className="flex flex-col gap-3 p-3">
                            {({ errors, processing }) => (
                                <>
                                    <Field label="Nama berkas" name="file_name" error={errors.file_name}>
                                        <input id="file_name" name="file_name" placeholder="mutasi-desember.csv" className={inputClass} />
                                    </Field>
                                    <Field label="Isi CSV" name="csv" error={errors.csv}>
                                        <textarea
                                            id="csv"
                                            name="csv"
                                            rows={8}
                                            required
                                            placeholder={'tanggal,nominal,metode,referensi\n2026-12-20,26000,transfer,TRX-001'}
                                            className={`${inputClass} h-auto py-1.5 font-mono text-[12px]`}
                                        />
                                    </Field>
                                    <Button type="submit" loading={processing}>
                                        Impor
                                    </Button>
                                </>
                            )}
                        </Form>
                    </Card>

                    <Card>
                        <CardHeader title="Riwayat impor" />
                        {imports.length === 0 ? (
                            <p className="p-3 text-[12px] text-muted">Belum ada impor.</p>
                        ) : (
                            <ul className="divide-y divide-border text-[12px]">
                                {imports.map((item) => (
                                    <li key={item.id} className="flex items-center justify-between gap-2 px-3 py-1.5">
                                        <span className="truncate">{item.file_name}</span>
                                        <span className="whitespace-nowrap text-muted">{item.row_count} baris</span>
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
