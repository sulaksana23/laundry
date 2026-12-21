import { Form, Link, router } from '@inertiajs/react';
import { useState } from 'react';

import { Button, Card, CardHeader, EmptyState, Field, Pagination, formatDate, inputClass } from '@/components/ui';
import AppLayout from '@/layouts/AppLayout';
import type { Customer, Paginated } from '@/types';

type Props = {
    customers: Paginated<Customer>;
    filters: { search?: string };
};

export default function CustomersIndex({ customers, filters }: Props) {
    const [search, setSearch] = useState(filters.search ?? '');

    return (
        <AppLayout title="Pelanggan" description="Data pelanggan cabang">
            <div className="grid gap-3 md:grid-cols-3">
                <Card className="md:col-span-2">
                    <CardHeader title="Daftar pelanggan" />
                    <form
                        onSubmit={(event) => {
                            event.preventDefault();
                            router.get('/customers', { search }, { preserveState: true, replace: true });
                        }}
                        className="border-b border-border p-2"
                    >
                        <input
                            type="search"
                            value={search}
                            onChange={(event) => setSearch(event.target.value)}
                            placeholder="Cari nama atau nomor telepon"
                            aria-label="Cari pelanggan"
                            className={`${inputClass} max-w-sm`}
                        />
                    </form>

                    {customers.data.length === 0 ? (
                        <EmptyState title="Belum ada pelanggan" description="Tambahkan pelanggan lewat formulir di samping." />
                    ) : (
                        <div className="overflow-x-auto">
                            <table className="w-full text-[12px]">
                                <thead className="bg-surface-raised text-left text-[11px] text-muted">
                                    <tr>
                                        <th className="px-2.5 py-1 font-medium">Nama</th>
                                        <th className="px-2.5 py-1 font-medium">Telepon</th>
                                        <th className="px-2.5 py-1 font-medium">Terdaftar</th>
                                    </tr>
                                </thead>
                                <tbody>
                                    {customers.data.map((customer) => (
                                        <tr key={customer.id} className="border-t border-border hover:bg-surface-hover">
                                            <td className="px-2.5 py-1">
                                                <Link
                                                    href={`/customers/${customer.id}`}
                                                    className="text-accent hover:underline"
                                                >
                                                    {customer.name}
                                                </Link>
                                            </td>
                                            <td className="px-2.5 py-1 tabular-nums">{customer.phone}</td>
                                            <td className="px-2.5 py-1 text-muted">{formatDate(customer.created_at)}</td>
                                        </tr>
                                    ))}
                                </tbody>
                            </table>
                        </div>
                    )}

                    <Pagination links={customers.links} />
                </Card>

                <Card>
                    <CardHeader title="Tambah pelanggan" />
                    <Form action="/customers" method="post" resetOnSuccess className="flex flex-col gap-3 p-3">
                        {({ errors, processing }) => (
                            <>
                                <Field label="Nama" name="name" error={errors.name}>
                                    <input id="name" name="name" required className={inputClass} />
                                </Field>
                                <Field label="Nomor telepon" name="phone" error={errors.phone}>
                                    <input id="phone" name="phone" required className={inputClass} />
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
