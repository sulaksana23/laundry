import { Form, Link } from '@inertiajs/react';

import { Button, Field, inputClass } from '@/components/ui';
import AuthLayout from '@/layouts/AuthLayout';

export default function Register() {
    return (
        <AuthLayout title="Daftar" heading="Daftarkan usaha laundry" description="Akun pemilik dan cabang pertama">
            <Form action="/register" method="post" resetOnError={['password', 'password_confirmation']} className="flex flex-col gap-3">
                {({ errors, processing }) => (
                    <>
                        <Field label="Nama lengkap" name="full_name" error={errors.full_name}>
                            <input id="full_name" name="full_name" required className={inputClass} autoFocus />
                        </Field>

                        <Field label="Nama usaha" name="branch_name" error={errors.branch_name}>
                            <input id="branch_name" name="branch_name" required className={inputClass} />
                        </Field>

                        <Field label="Email" name="email" error={errors.email}>
                            <input id="email" name="email" type="email" autoComplete="email" required className={inputClass} />
                        </Field>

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

                        <Field label="Ulangi kata sandi" name="password_confirmation" error={errors.password_confirmation}>
                            <input
                                id="password_confirmation"
                                name="password_confirmation"
                                type="password"
                                autoComplete="new-password"
                                required
                                className={inputClass}
                            />
                        </Field>

                        <Button type="submit" loading={processing} className="mt-1 w-full">
                            {processing ? 'Memproses…' : 'Daftar'}
                        </Button>

                        <p className="text-center text-[12px] text-muted">
                            Sudah punya akun?{' '}
                            <Link href="/login" className="text-accent hover:underline">
                                Masuk
                            </Link>
                        </p>
                    </>
                )}
            </Form>
        </AuthLayout>
    );
}
