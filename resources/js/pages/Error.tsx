import { Link } from '@inertiajs/react';

export default function Error({ status }: { status?: number }) {
    return (
        <div className="flex min-h-screen flex-col items-center justify-center gap-2 p-4 text-center">
            <p className="text-2xl font-semibold tabular-nums">{status ?? 500}</p>
            <p className="text-[13px] text-muted">
                {status === 404 ? 'Halaman tidak ditemukan.' : 'Terjadi kesalahan pada aplikasi.'}
            </p>
            <Link href="/" className="text-[12px] text-accent hover:underline">
                Kembali ke ringkasan
            </Link>
        </div>
    );
}
