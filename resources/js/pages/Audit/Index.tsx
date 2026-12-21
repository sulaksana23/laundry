import { router } from '@inertiajs/react';
import { useState } from 'react';

import { Card, CardHeader, EmptyState, Pagination, formatDateTime, inputClass } from '@/components/ui';
import AppLayout from '@/layouts/AppLayout';
import type { Paginated } from '@/types';

type AuditEvent = {
    id: string;
    actor_id: string;
    action: string;
    entity_type: string;
    entity_id: string;
    metadata: Record<string, unknown>;
    created_at: string;
};

type Props = {
    events: Paginated<AuditEvent>;
    filters: { search?: string };
};

export default function AuditIndex({ events, filters }: Props) {
    const [search, setSearch] = useState(filters.search ?? '');

    return (
        <AppLayout title="Audit log" description="Jejak aktivitas penting pada cabang">
            <Card>
                <CardHeader title="Peristiwa audit" />
                <form
                    onSubmit={(event) => {
                        event.preventDefault();
                        router.get('/audit', { search }, { preserveState: true, replace: true });
                    }}
                    className="border-b border-border p-2"
                >
                    <input
                        type="search"
                        value={search}
                        onChange={(event) => setSearch(event.target.value)}
                        placeholder="Cari aksi, tipe, atau id entitas"
                        aria-label="Cari audit"
                        className={`${inputClass} max-w-sm`}
                    />
                </form>

                {events.data.length === 0 ? (
                    <EmptyState title="Belum ada peristiwa" />
                ) : (
                    <div className="overflow-x-auto">
                        <table className="w-full text-[12px]">
                            <thead className="bg-surface-raised text-left text-[11px] text-muted">
                                <tr>
                                    <th className="px-2.5 py-1 font-medium">Waktu</th>
                                    <th className="px-2.5 py-1 font-medium">Aksi</th>
                                    <th className="px-2.5 py-1 font-medium">Entitas</th>
                                    <th className="px-2.5 py-1 font-medium">ID</th>
                                    <th className="px-2.5 py-1 font-medium">Detail</th>
                                </tr>
                            </thead>
                            <tbody>
                                {events.data.map((event) => (
                                    <tr key={event.id} className="border-t border-border hover:bg-surface-hover">
                                        <td className="px-2.5 py-1 whitespace-nowrap text-muted">
                                            {formatDateTime(event.created_at)}
                                        </td>
                                        <td className="px-2.5 py-1 font-medium">{event.action}</td>
                                        <td className="px-2.5 py-1">{event.entity_type}</td>
                                        <td className="px-2.5 py-1 text-muted">{event.entity_id}</td>
                                        <td className="px-2.5 py-1 text-muted">
                                            {Object.keys(event.metadata ?? {}).length > 0
                                                ? JSON.stringify(event.metadata)
                                                : '—'}
                                        </td>
                                    </tr>
                                ))}
                            </tbody>
                        </table>
                    </div>
                )}

                <Pagination links={events.links} />
            </Card>
        </AppLayout>
    );
}
