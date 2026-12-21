import { Form, Link } from '@inertiajs/react';

import { Button, Card, CardHeader, Field, inputClass } from '@/components/ui';
import AppLayout from '@/layouts/AppLayout';

export default function SettingsBackup() {
    return (
        <AppLayout
            title="Backup & pemulihan"
            description="Unduh atau pulihkan data operasional cabang"
            actions={
                <Link href="/settings" className="text-[12px] text-muted hover:text-foreground">
                    ← Kembali
                </Link>
            }
        >
            <div className="grid gap-3 md:grid-cols-2">
                <Card>
                    <CardHeader title="Unduh backup" description="JSON berisi pelanggan, layanan, pesanan, pembayaran, dan persediaan" />
                    <div className="flex flex-col gap-2 p-3 text-[12px] text-muted">
                        <p>Simpan salinan di tempat aman. Lisensi Pro tidak ikut dalam backup.</p>
                        <a
                            href="/settings/backup/export"
                            className="inline-flex h-8 w-fit items-center rounded-md bg-accent px-2.5 text-[13px] font-medium text-accent-foreground"
                        >
                            Unduh backup JSON
                        </a>
                    </div>
                </Card>

                <Card>
                    <CardHeader title="Pulihkan backup" description="Data operasional cabang akan diganti isi backup" />
                    <Form action="/settings/backup/restore" method="post" className="flex flex-col gap-3 p-3">
                        {({ errors, processing }) => (
                            <>
                                <Field label="Isi berkas backup (JSON)" name="backup" error={errors.backup}>
                                    <textarea
                                        id="backup"
                                        name="backup"
                                        rows={10}
                                        required
                                        className={`${inputClass} h-auto py-1.5 font-mono text-[12px]`}
                                    />
                                </Field>
                                <Button type="submit" variant="danger" loading={processing} className="self-start">
                                    Pulihkan
                                </Button>
                            </>
                        )}
                    </Form>
                </Card>
            </div>
        </AppLayout>
    );
}
