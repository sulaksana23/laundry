import { Card, CardHeader, EmptyState, formatDateTime } from '@/components/ui';
import AppLayout from '@/layouts/AppLayout';

type Branch = { id: string; name: string };
type Transfer = {
    id: string;
    order_id: string;
    from_branch_id: string;
    to_branch_id: string;
    note: string;
    created_at: string;
};

type Props = {
    branches: Branch[];
    transfers: Transfer[];
    current_branch: string;
};

export default function TransfersIndex({ branches, transfers, current_branch }: Props) {
    const branchName = (id: string) => branches.find((branch) => branch.id === id)?.name ?? id;

    return (
        <AppLayout title="Transfer cabang" description="Riwayat pemindahan pesanan antar cabang">
            <Card>
                <CardHeader title="Riwayat transfer" description={`Cabang aktif: ${branchName(current_branch)}`} />
                {transfers.length === 0 ? (
                    <EmptyState
                        title="Belum ada transfer"
                        description="Pindahkan pesanan dari halaman detail pesanan."
                    />
                ) : (
                    <div className="overflow-x-auto">
                        <table className="w-full text-[12px]">
                            <thead className="bg-surface-raised text-left text-[11px] text-muted">
                                <tr>
                                    <th className="px-3 py-1.5 font-medium">Pesanan</th>
                                    <th className="px-3 py-1.5 font-medium">Dari</th>
                                    <th className="px-3 py-1.5 font-medium">Ke</th>
                                    <th className="px-3 py-1.5 font-medium">Catatan</th>
                                    <th className="px-3 py-1.5 font-medium">Waktu</th>
                                </tr>
                            </thead>
                            <tbody>
                                {transfers.map((transfer) => (
                                    <tr key={transfer.id} className="border-t border-border hover:bg-surface-hover">
                                        <td className="px-3 py-1.5">{transfer.order_id}</td>
                                        <td className="px-3 py-1.5 text-muted">{branchName(transfer.from_branch_id)}</td>
                                        <td className="px-3 py-1.5">{branchName(transfer.to_branch_id)}</td>
                                        <td className="px-3 py-1.5 text-muted">{transfer.note || '—'}</td>
                                        <td className="px-3 py-1.5 whitespace-nowrap text-muted">
                                            {formatDateTime(transfer.created_at)}
                                        </td>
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
