import { router } from '@inertiajs/react';
import { useState } from 'react';

import { Icon } from '@/components/icons';
import { Button, Card, CardHeader, formatRupiah, inputClass } from '@/components/ui';
import AppLayout from '@/layouts/AppLayout';

type Props = {
    order_count: number;
    gross: number;
    received: number;
    expense_total: number;
    net: number;
    previous_received: number;
    by_method: Array<{ method: string; total: number }>;
    branch_rows: Array<{ id: string; name: string; income: number }>;
    from: string;
    to: string;
};

function Row({ label, value, tone }: { label: string; value: string | number; tone?: string }) {
    return (
        <div className="flex items-center justify-between border-b border-border px-3 py-2 text-[13px] last:border-b-0">
            <span className="text-muted">{label}</span>
            <span className={`font-medium tabular-nums ${tone ?? ''}`}>{value}</span>
        </div>
    );
}

export default function ReportsIndex({
    order_count,
    gross,
    received,
    expense_total,
    net,
    previous_received,
    by_method,
    branch_rows,
    from,
    to,
}: Props) {
    const [fromDate, setFromDate] = useState(from);
    const [toDate, setToDate] = useState(to);

    const delta = previous_received > 0 ? ((received - previous_received) / previous_received) * 100 : null;

    return (
        <AppLayout title="Laporan" description="Ringkasan usaha per rentang tanggal">
            <Card className="mb-3 max-w-xl">
                <CardHeader title="Rentang tanggal" description="Maksimal 366 hari" />
                <form
                    onSubmit={(event) => {
                        event.preventDefault();
                        router.get('/reports', { from: fromDate, to: toDate }, { preserveState: true, replace: true });
                    }}
                    className="flex flex-wrap items-end gap-2 p-3"
                >
                    <div>
                        <label htmlFor="from" className="mb-1 block text-[11px] text-muted">
                            Dari
                        </label>
                        <input
                            id="from"
                            type="date"
                            value={fromDate}
                            onChange={(event) => setFromDate(event.target.value)}
                            className={inputClass}
                        />
                    </div>
                    <div>
                        <label htmlFor="to" className="mb-1 block text-[11px] text-muted">
                            Sampai
                        </label>
                        <input
                            id="to"
                            type="date"
                            value={toDate}
                            onChange={(event) => setToDate(event.target.value)}
                            className={inputClass}
                        />
                    </div>
                    <Button type="submit" variant="secondary">
                        Terapkan
                    </Button>
                    <a
                        href={`/reports/export?from=${fromDate}&to=${toDate}`}
                        className="inline-flex h-7 items-center gap-1 rounded-md border border-border bg-surface-raised px-2 text-[12px] font-medium hover:bg-surface-hover"
                    >
                        <Icon name="download" className="size-3.5" />
                        Ekspor CSV
                    </a>
                </form>
            </Card>

            <div className="grid gap-3 md:grid-cols-2">
                <Card>
                    <CardHeader title="Ringkasan keuangan" description={`${from} — ${to}`} />
                    <Row label="Jumlah pesanan" value={order_count} />
                    <Row label="Total tagihan" value={formatRupiah(gross)} />
                    <Row label="Penerimaan tercatat" value={formatRupiah(received)} />
                    <Row
                        label="Periode sebelumnya"
                        value={formatRupiah(previous_received)}
                        tone={delta !== null && delta < 0 ? 'text-danger' : ''}
                    />
                    {delta !== null && (
                        <Row
                            label="Perubahan"
                            value={`${delta >= 0 ? '+' : ''}${delta.toFixed(1)}%`}
                            tone={delta >= 0 ? 'text-success' : 'text-danger'}
                        />
                    )}
                    <Row label="Total pengeluaran" value={formatRupiah(expense_total)} />
                    <Row label="Bersih" value={formatRupiah(net)} tone={net >= 0 ? 'text-success' : 'text-danger'} />
                </Card>

                <div className="flex flex-col gap-3">
                    <Card>
                        <CardHeader title="Penerimaan per metode" />
                        {by_method.map((item) => (
                            <Row key={item.method} label={item.method} value={formatRupiah(item.total)} />
                        ))}
                    </Card>

                    {branch_rows.length > 0 && (
                        <Card>
                            <CardHeader title="Rekap lintas cabang" />
                            {branch_rows.map((branch) => (
                                <Row key={branch.id} label={branch.name} value={formatRupiah(branch.income)} />
                            ))}
                        </Card>
                    )}
                </div>
            </div>
        </AppLayout>
    );
}
