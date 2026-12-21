import { Form, Link } from '@inertiajs/react';

import { Button, Field, inputClass } from '@/components/ui';
import AuthLayout from '@/layouts/AuthLayout';

export default function Login() {
    return (
        <AuthLayout title="Masuk" heading="Masuk ke LaundryOS" description="Gunakan akun yang terdaftar">
            <Form action="/login" method="post" resetOnError={['password']} className="flex flex-col gap-3">
                {({ errors, processing }) => (
                    <>
                        <Field label="Email" name="email" error={errors.email}>
                            <input
                                id="email"
                                name="email"
                                type="email"
                                autoComplete="email"
                                autoFocus
                                required
                                className={inputClass}
                                placeholder="pemilik@laundry.test"
                            />
                        </Field>

                        <Field label="Kata sandi" name="password" error={errors.password}>
                            <input
                                id="password"
                                name="password"
                                type="password"
                                autoComplete="current-password"
                                required
                                className={inputClass}
                            />
                        </Field>

                        <div className="flex items-center justify-between">
                            <label className="flex items-center gap-2 text-[12px] text-muted">
                                <input type="checkbox" name="remember" value="1" className="size-3.5 rounded" />
                                Ingat saya
                            </label>
                        </div>

                        <Button type="submit" loading={processing} className="mt-1 w-full">
                            {processing ? 'Memproses…' : 'Masuk'}
                        </Button>

                        <p className="text-center text-[12px] text-muted">
                            Belum punya akun?{' '}
                            <Link href="/register" className="text-accent hover:underline">
                                Daftar usaha baru
                            </Link>
                        </p>
                    </>
                )}
            </Form>
        </AuthLayout>
    );
}
