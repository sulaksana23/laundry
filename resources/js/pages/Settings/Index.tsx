import { Form, router } from '@inertiajs/react';

import { Icon } from '@/components/icons';
import { Button, Card, CardHeader, Field, inputClass } from '@/components/ui';
import AppLayout from '@/layouts/AppLayout';
import type { User } from '@/types';

type Branch = {
    id: string;
    name: string;
    timezone: string;
    phone: string | null;
    email: string | null;
    address: string | null;
};

type BranchOption = { id: string; name: string; active: boolean };

type Props = {
    branch: Branch | null;
    staff: User[];
    branches: BranchOption[];
};

const roleLabels: Record<string, string> = {
    owner: 'Pemilik',
    cashier: 'Kasir',
    operator: 'Operator',
};

export default function SettingsIndex({ branch, staff, branches }: Props) {
    return (
        <AppLayout title="Pengaturan" description="Profil usaha, cabang, dan staf">
            {branches.length > 1 && (
                <Card className="mb-3">
                    <CardHeader title="Cabang aktif" description="Pindah cabang yang boleh diakses akun ini" />
                    <div className="flex flex-wrap gap-1.5 p-2.5">
                        {branches.map((option) => (
                            <button
                                key={option.id}
                                type="button"
                                onClick={() => router.post('/settings/branch', { branch_id: option.id })}
                                className={
                                    option.active
                                        ? 'inline-flex h-7 items-center gap-1 rounded-md bg-accent px-2 text-[12px] font-medium text-accent-foreground'
                                        : 'inline-flex h-7 items-center gap-1 rounded-md border border-border bg-surface-raised px-2 text-[12px] hover:bg-surface-hover'
                                }
                            >
                                <Icon name="transfer" className="size-3.5" />
                                {option.name}
                            </button>
                        ))}
                    </div>
                </Card>
            )}

            <div className="grid gap-3 md:grid-cols-2">
                <Card>
                    <CardHeader title="Profil usaha" />
                    <Form action="/settings/profile" method="post" className="flex flex-col gap-3 p-3">
                        {({ errors, processing }) => (
                            <>
                                <Field label="Nama usaha" name="name" error={errors.name}>
                                    <input
                                        id="name"
                                        name="name"
                                        defaultValue={branch?.name ?? ''}
                                        required
                                        className={inputClass}
                                    />
                                </Field>
                                <div className="grid grid-cols-2 gap-2">
                                    <Field label="Telepon" name="phone" error={errors.phone}>
                                        <input
                                            id="phone"
                                            name="phone"
                                            defaultValue={branch?.phone ?? ''}
                                            className={inputClass}
                                        />
                                    </Field>
                                    <Field label="Email" name="email" error={errors.email}>
                                        <input
                                            id="email"
                                            name="email"
                                            type="email"
                                            defaultValue={branch?.email ?? ''}
                                            className={inputClass}
                                        />
                                    </Field>
                                </div>
                                <Field label="Alamat" name="address" error={errors.address}>
                                    <textarea
                                        id="address"
                                        name="address"
                                        rows={2}
                                        defaultValue={branch?.address ?? ''}
                                        className={`${inputClass} h-auto py-1.5`}
                                    />
                                </Field>
                                <Button type="submit" loading={processing} className="self-start">
                                    Simpan profil
                                </Button>
                            </>
                        )}
                    </Form>
                </Card>

                <Card>
                    <CardHeader title="Staf" description="Akun yang dapat mengakses cabang" />
                    <div className="overflow-x-auto">
                        <table className="w-full text-[12px]">
                            <thead className="bg-surface-raised text-left text-[11px] text-muted">
                                <tr>
                                    <th className="px-2.5 py-1 font-medium">Nama</th>
                                    <th className="px-2.5 py-1 font-medium">Email</th>
                                    <th className="px-2.5 py-1 font-medium">Peran</th>
                                    <th className="px-2.5 py-1 font-medium">Status</th>
                                    <th className="px-2.5 py-1 font-medium">Aksi</th>
                                </tr>
                            </thead>
                            <tbody>
                                {staff.map((member) => (
                                    <tr key={member.id} className="border-t border-border">
                                        <td className="px-2.5 py-1">{member.full_name}</td>
                                        <td className="px-2.5 py-1 text-muted">{member.email}</td>
                                        <td className="px-2.5 py-1">{roleLabels[member.role] ?? member.role}</td>
                                        <td className="px-2.5 py-1">
                                            <span className={member.is_active ? 'text-success' : 'text-muted'}>
                                                {member.is_active ? 'Aktif' : 'Nonaktif'}
                                            </span>
                                        </td>
                                        <td className="px-2.5 py-1">
                                            <div className="flex gap-1">
                                                <button
                                                    type="button"
                                                    onClick={() =>
                                                        router.post(`/settings/staff/${member.id}`, {
                                                            role: member.role,
                                                            is_active: !member.is_active,
                                                        })
                                                    }
                                                    className="inline-flex h-6 items-center rounded-md border border-border px-1.5 text-[11px] hover:bg-surface-hover"
                                                >
                                                    {member.is_active ? 'Nonaktifkan' : 'Aktifkan'}
                                                </button>
                                            </div>
                                        </td>
                                    </tr>
                                ))}
                            </tbody>
                        </table>
                    </div>
                </Card>
            </div>

            <Card className="mt-3 max-w-xl">
                <CardHeader title="Tambah staf" description="Kasir atau operator cabang" />
                <Form action="/settings/staff" method="post" resetOnSuccess className="flex flex-col gap-3 p-3">
                    {({ errors, processing }) => (
                        <>
                            <Field label="Nama lengkap" name="full_name" error={errors.full_name}>
                                <input id="full_name" name="full_name" required className={inputClass} />
                            </Field>
                            <div className="grid grid-cols-2 gap-2">
                                <Field label="Email" name="email" error={errors.email}>
                                    <input id="email" name="email" type="email" required className={inputClass} />
                                </Field>
                                <Field label="Peran" name="role" error={errors.role}>
                                    <select id="role" name="role" className={inputClass}>
                                        <option value="cashier">Kasir</option>
                                        <option value="operator">Operator</option>
                                    </select>
                                </Field>
                            </div>
                            <Field label="Kata sandi" name="password" error={errors.password}>
                                <input
                                    id="password"
                                    name="password"
                                    type="password"
                                    autoComplete="new-password"
                                    required
                                    className={inputClass}
                                />
                            </Field>
                            <Button type="submit" loading={processing} className="self-start">
                                Tambah staf
                            </Button>
                        </>
                    )}
                </Form>
            </Card>
        </AppLayout>
    );
}
