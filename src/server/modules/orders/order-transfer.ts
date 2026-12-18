import "server-only";
import { randomUUID } from "node:crypto";
import { getNeonSql } from "@/server/db/neon";
import type { OrderStatus } from "@/features/orders/domain/order";

// Pemindahan pesanan antar cabang: pesanan, pelanggan tujuan, pembayaran,
// refund, dan riwayat status ikut berpindah agar laporan tiap cabang tetap
// konsisten. Pemakaian bahan yang sudah tercatat tetap di cabang asal karena
// stok fisik memang sudah keluar dari sana.

const TRANSFERABLE_STATUSES: ReadonlySet<OrderStatus> = new Set<OrderStatus>([
  "received", "washing", "drying", "ironing", "ready",
]);

export type OrderTransferErrorCode = "not_found" | "conflict";

export class OrderTransferError extends Error {
  readonly code: OrderTransferErrorCode;

  constructor(message: string, code: OrderTransferErrorCode = "conflict") {
    super(message);
    this.name = "OrderTransferError";
    this.code = code;
  }
}

export interface TransferOrderInput {
  orderId: string;
  fromBranchId: string;
  toBranchId: string;
  actorId: string;
  note: string;
}

export interface TransferOrderResult {
  orderId: string;
  fromBranchId: string;
  toBranchId: string;
  destinationBranchName: string;
  movedPayments: number;
  movedRefunds: number;
  movedHistory: number;
}

function rowsOf(result: unknown): Array<Record<string, unknown>> {
  if (Array.isArray(result)) return result as Array<Record<string, unknown>>;
  if (result && typeof result === "object" && "rows" in result) {
    const rows = (result as { rows?: unknown }).rows;
    if (Array.isArray(rows)) return rows as Array<Record<string, unknown>>;
  }
  return [];
}

export async function transferOrder(input: TransferOrderInput): Promise<TransferOrderResult> {
  if (input.fromBranchId === input.toBranchId) {
    throw new OrderTransferError("Pesanan sudah berada di cabang tujuan.");
  }
  const note = input.note.trim().slice(0, 200);
  const sql = getNeonSql();

  const targetRows = rowsOf(await sql.query(
    "SELECT o.id, o.status, o.service_name_snapshot, o.unit, " +
      "(SELECT s.id FROM laundry_services s WHERE s.branch_id = $3 AND s.name = o.service_name_snapshot " +
      "AND s.unit = o.unit AND s.is_active = true LIMIT 1) AS destination_service_id, " +
      "(SELECT b.name FROM laundry_branches b WHERE b.id = $3) AS destination_branch_name " +
      "FROM laundry_orders o WHERE o.id = $1 AND o.branch_id = $2 LIMIT 1",
    [input.orderId, input.fromBranchId, input.toBranchId],
  ));
  const target = targetRows[0];
  if (!target) throw new OrderTransferError("Pesanan tidak ditemukan pada cabang ini.", "not_found");
  if (!TRANSFERABLE_STATUSES.has(target.status as OrderStatus)) {
    throw new OrderTransferError("Pesanan yang sudah selesai atau dibatalkan tidak dapat dipindahkan.");
  }
  if (!target.destination_branch_name) throw new OrderTransferError("Cabang tujuan tidak ditemukan.");
  if (!target.destination_service_id) {
    throw new OrderTransferError(
      `Layanan "${String(target.service_name_snapshot)}" (${String(target.unit)}) belum ada di cabang tujuan. ` +
        "Tambahkan layanan itu di cabang tersebut lebih dulu, lalu ulangi pemindahan.",
    );
  }

  const result = rowsOf(await sql.query(
    "WITH target AS MATERIALIZED (" +
      "SELECT o.id, o.customer_id FROM laundry_orders o WHERE o.id = $1 AND o.branch_id = $2 FOR UPDATE" +
      "), destination_customer AS (" +
      "INSERT INTO laundry_customers (id, branch_id, name, phone) " +
      "SELECT $3::uuid, $4, c.name, c.phone FROM target t JOIN laundry_customers c ON c.id = t.customer_id " +
      "ON CONFLICT (branch_id, phone) DO UPDATE SET name = EXCLUDED.name, updated_at = now() " +
      "RETURNING id, branch_id, name, phone" +
      "), moved_order AS (" +
      "UPDATE laundry_orders o SET branch_id = $4, customer_id = (SELECT id FROM destination_customer), " +
      "service_id = $5, updated_at = $6::timestamptz FROM target t WHERE o.id = t.id RETURNING o.id" +
      "), moved_payments AS (" +
      "UPDATE laundry_payments p SET branch_id = $4 WHERE p.order_id = $1 AND p.branch_id = $2 RETURNING p.id" +
      "), moved_refunds AS (" +
      "UPDATE laundry_order_refunds r SET branch_id = $4 WHERE r.order_id = $1 AND r.branch_id = $2 RETURNING r.id" +
      "), moved_history AS (" +
      "UPDATE laundry_order_status_history h SET branch_id = $4 WHERE h.order_id = $1 AND h.branch_id = $2 RETURNING h.id" +
      "), transfer AS (" +
      "INSERT INTO laundry_order_transfers (id, order_id, from_branch_id, to_branch_id, actor_id, note) " +
      "SELECT $7::uuid, $1, $2, $4, $8, $9 FROM moved_order RETURNING id" +
      "), audit_out AS (" +
      "INSERT INTO laundry_audit_events (id, branch_id, actor_id, action, entity_type, entity_id, metadata) " +
      "SELECT $10::uuid, $2, $8, 'order.transferred_out', 'order', $1, " +
      "jsonb_build_object('to_branch', $11::text, 'note', $9::text) FROM transfer RETURNING id" +
      "), audit_in AS (" +
      "INSERT INTO laundry_audit_events (id, branch_id, actor_id, action, entity_type, entity_id, metadata) " +
      "SELECT $12::uuid, $4, $8, 'order.transferred_in', 'order', $1, " +
      "jsonb_build_object('from_branch', $13::text, 'note', $9::text) FROM audit_out RETURNING id" +
      ") SELECT (SELECT count(*)::int FROM moved_order) AS moved, " +
      "(SELECT count(*)::int FROM moved_payments) AS payments, " +
      "(SELECT count(*)::int FROM moved_refunds) AS refunds, " +
      "(SELECT count(*)::int FROM moved_history) AS history",
    [
      input.orderId, input.fromBranchId, randomUUID(), input.toBranchId, target.destination_service_id,
      new Date().toISOString(), randomUUID(), input.actorId, note, randomUUID(),
      String(target.destination_branch_name), randomUUID(), input.fromBranchId,
    ],
  ));

  const summary = result[0];
  if (!summary || Number(summary.moved) !== 1) {
    throw new OrderTransferError("Pesanan berubah saat dipindahkan. Muat ulang data lalu coba lagi.");
  }

  return {
    orderId: input.orderId,
    fromBranchId: input.fromBranchId,
    toBranchId: input.toBranchId,
    destinationBranchName: String(target.destination_branch_name),
    movedPayments: Number(summary.payments ?? 0),
    movedRefunds: Number(summary.refunds ?? 0),
    movedHistory: Number(summary.history ?? 0),
  };
}
