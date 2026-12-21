import { Form } from '@inertiajs/react';

import { Button, Card, CardHeader, EmptyState, Field, formatDate, formatRupiah, inputClass } from '@/components/ui';
import AppLayout from '@/layouts/AppLayout';
import type { CashClosing, Expense } from '@/types';

type Props = {
    expenses: Expense[];
    closings: CashClosing[];
    expected_cash: number;
    cash_in: number;
    cash_out: number;
    today: string;
};

export default function FinanceIndex({ expenses, closings, expected_cash, cash_in, cash_out, today }: Props) {
    return (
        <AppLayout title="Keuangan" description="Pengeluaran, tutup kasir, dan rekap">
            <div className="mb-3 grid grid-cols-3 gap-2">
                <div className="rounded-lg border border-border bg-surface px-3 py-2">
                    <p className="text-[10px] text-muted">Kas masuk tunai ({today})</p>
                    <p className="text-[15px] font-semibold tabular-nums text-success">{formatRupiah(cash_in)}</p>
                </div>
                <div className="rounded-lg border border-border bg-surface px-3 py-2">
                    <p className="text-[10px] text-muted">Kas keluar tunai</p>
                    <p className="text-[15px] font-semibold tabular-nums text-danger">{formatRupiah(cash_out)}</p>
                </div>
                <div className="rounded-lg border border-border bg-surface px-3 py-2">
                    <p className="text-[10px] text-muted">Perkiraan kas</p>
                    <p className="text-[15px] font-semibold tabular-nums">{formatRupiah(expected_cash)}</p>
                </div>
            </div>
            <div className="grid gap-3 md:grid-cols-3">
                <Card className="md:col-span-2">
                    <CardHeader title="Pengeluaran terbaru" />
                    {expenses.length === 0 ? (
                        <EmptyState title="Belum ada pengeluaran" />
                    ) : (
                        <div className="overflow-x-auto">
                            <table className="w-full text-[12px]">
                                <thead className="bg-surface-raised text-left text-[11px] text-muted">
                                    <tr>
                                        <th className="px-2.5 py-1 font-medium">Deskripsi</th>
                                        <th className="px-2.5 py-1 font-medium">Kategori</th>
                                        <th className="px-2.5 py-1 text-right font-medium">Nominal</th>
                                        <th className="px-2.5 py-1 font-medium">Metode</th>
                                        <th className="px-2.5 py-1 font-medium">Tanggal</th>
                                    </tr>
                                </thead>
                                <tbody>
                                    {expenses.map((expense) => (
                                        <tr key={expense.id} className="border-t border-border hover:bg-surface-hover">
                                            <td className="px-2.5 py-1">{expense.description}</td>
                                            <td className="px-2.5 py-1 text-muted">{expense.category}</td>
                                            <td className="px-2.5 py-1 text-right tabular-nums">
                                                {formatRupiah(expense.amount)}
                                            </td>
                                            <td className="px-2.5 py-1">{expense.method}</td>
                                            <td className="px-2.5 py-1 text-muted">{formatDate(expense.incurred_at)}</td>
                                        </tr>
                                    ))}
                                </tbody>
                            </table>
                        </div>
                    )}
                </Card>

                <Card>
                    <CardHeader title="Catat pengeluaran" />
                    <Form action="/finance/expenses" method="post" resetOnSuccess className="flex flex-col gap-3 p-3">
                        {({ errors, processing }) => (
                            <>
                                <Field label="Deskripsi" name="description" error={errors.description}>
                                    <input id="description" name="description" required className={inputClass} />
                                </Field>
                                <div className="grid grid-cols-2 gap-2">
                                    <Field label="Kategori" name="category" error={errors.category}>
                                        <input id="category" name="category" required className={inputClass} />
                                    </Field>
                                    <Field label="Nominal" name="amount" error={errors.amount}>
                                        <input id="amount" name="amount" type="number" min="1" required className={inputClass} />
                                    </Field>
                                </div>
                                <div className="grid grid-cols-2 gap-2">
                                    <Field label="Metode" name="method" error={errors.method}>
                                        <select id="method" name="method" className={inputClass}>
                                            <option value="cash">Tunai</option>
                                            <option value="transfer">Transfer</option>
                                            <option value="qris">QRIS</option>
                                            <option value="other">Lainnya</option>
                                        </select>
                                    </Field>
                                    <Field label="Tanggal" name="incurred_at" error={errors.incurred_at}>
                                        <input id="incurred_at" name="incurred_at" type="date" required className={inputClass} />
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
                <CardHeader title="Tutup kasir" description="Riwayat tutup kasir harian" />
                {closings.length === 0 ? (
                    <EmptyState title="Belum ada tutup kasir" />
                ) : (
                    <div className="overflow-x-auto">
                        <table className="w-full text-[12px]">
                            <thead className="bg-surface-raised text-left text-[11px] text-muted">
                                <tr>
                                    <th className="px-2.5 py-1 font-medium">Tanggal</th>
                                    <th className="px-2.5 py-1 text-right font-medium">Perkiraan</th>
                                    <th className="px-2.5 py-1 text-right font-medium">Terhitung</th>
                                    <th className="px-2.5 py-1 text-right font-medium">Selisih</th>
                                    <th className="px-2.5 py-1 font-medium">Catatan</th>
                                </tr>
                            </thead>
                            <tbody>
                                {closings.map((closing) => (
                                    <tr key={closing.id} className="border-t border-border">
                                        <td className="px-2.5 py-1">{formatDate(closing.closing_date)}</td>
                                        <td className="px-2.5 py-1 text-right tabular-nums">
                                            {formatRupiah(closing.expected_amount)}
                                        </td>
                                        <td className="px-2.5 py-1 text-right tabular-nums">
                                            {formatRupiah(closing.counted_amount)}
                                        </td>
                                        <td className="px-2.5 py-1 text-right tabular-nums">
                                            {formatRupiah(closing.counted_amount - closing.expected_amount)}
                                        </td>
                                        <td className="px-2.5 py-1 text-muted">{closing.note ?? '—'}</td>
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
