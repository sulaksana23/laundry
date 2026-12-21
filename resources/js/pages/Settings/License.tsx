import { Form, Link } from '@inertiajs/react';

import { Button, Card, CardHeader, Field, inputClass } from '@/components/ui';
import AppLayout from '@/layouts/AppLayout';

type License = {
    id: string;
    license_key: string;
    holder_name: string;
    holder_email: string | null;
    plan: string;
    expires_at: string | null;
};

type Status = {
    active: boolean;
    holderName?: string;
    holderEmail?: string | null;
    expiresAt?: string | null;
    reason?: string;
};

type Props = {
    license: License | null;
    status: Status;
};

export default function SettingsLicense({ license, status }: Props) {
    return (
        <AppLayout
            title="Lisensi Pro"
            description="Aktivasi fitur Pro untuk cabang ini"
            actions={
                <Link href="/settings" className="text-[12px] text-muted hover:text-foreground">
                    ← Kembali
                </Link>
            }
        >
            <div className="grid gap-3 md:grid-cols-2">
                <Card>
                    <CardHeader title="Status lisensi" />
                    <div className="flex flex-col gap-2 p-3 text-[12px]">
                        <p className={status.active ? 'text-success' : 'text-warning'}>
                            {status.active ? 'Pro aktif' : 'Belum aktif'}
                        </p>
                        {status.active && (
                            <>
                                <p>
                                    <span className="text-muted">Pemegang:</span> {status.holderName}
                                </p>
                                {status.holderEmail && (
                                    <p>
                                        <span className="text-muted">Email:</span> {status.holderEmail}
                                    </p>
                                )}
                                <p>
                                    <span className="text-muted">Berlaku sampai:</span>{' '}
                                    {status.expiresAt ?? 'tanpa batas'}
                                </p>
                            </>
                        )}
                        {!status.active && status.reason && <p className="text-muted">{status.reason}</p>}
                        {license && (
                            <p className="break-all text-[11px] text-muted">Kunci tersimpan: {license.license_key}</p>
                        )}
                    </div>
                </Card>

                <Card>
                    <CardHeader title="Aktivasi" description="Tempel kode aktivasi LOS1.…" />
                    <Form action="/license" method="post" className="flex flex-col gap-3 p-3">
                        {({ errors, processing }) => (
                            <>
                                <Field label="Kode aktivasi" name="license_key" error={errors.license_key}>
                                    <textarea
                                        id="license_key"
                                        name="license_key"
                                        rows={3}
                                        required
                                        className={`${inputClass} h-auto py-1.5 font-mono text-[12px]`}
                                    />
                                </Field>
                                <Button type="submit" loading={processing} className="self-start">
                                    Aktifkan
                                </Button>
                            </>
                        )}
                    </Form>
                </Card>
            </div>
        </AppLayout>
    );
}
