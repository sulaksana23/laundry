import "server-only";
import { randomUUID } from "node:crypto";
import { getNeonSql } from "@/server/db/neon";
import type { NotificationKind } from "@/lib/order-notifications";

// Catatan notifikasi pelanggan. Tidak ada provider berbayar: pesan disusun di
// server, staf membukanya lewat tautan wa.me, lalu menandai sudah terkirim.
// Tujuannya supaya riwayat "pelanggan sudah dikabari" tidak hilang.

export type NotificationStatus = "queued" | "sent" | "failed";

export interface OrderNotificationView {
  id: string;
  kind: NotificationKind;
  status: NotificationStatus;
  channel: "whatsapp";
  recipientPhone: string;
  message: string;
  createdAt: string;
  sentAt: string | null;
}

function rowsOf(result: unknown): Array<Record<string, unknown>> {
  if (Array.isArray(result)) return result as Array<Record<string, unknown>>;
  if (result && typeof result === "object" && "rows" in result) {
    const rows = (result as { rows?: unknown }).rows;
    if (Array.isArray(rows)) return rows as Array<Record<string, unknown>>;
  }
  return [];
}

function toView(row: Record<string, unknown>): OrderNotificationView {
  return {
    id: String(row.id),
    kind: row.kind as NotificationKind,
    status: row.status as NotificationStatus,
    channel: "whatsapp",
    recipientPhone: String(row.recipient_phone),
    message: String(row.message),
    createdAt: new Date(String(row.created_at)).toISOString(),
    sentAt: row.sent_at ? new Date(String(row.sent_at)).toISOString() : null,
  };
}

export async function listOrderNotifications(orderId: string, branchId: string): Promise<OrderNotificationView[]> {
  const rows = rowsOf(await getNeonSql().query(
    "SELECT id, kind, status, recipient_phone, message, created_at, sent_at " +
      "FROM laundry_order_notifications WHERE order_id = $1 AND branch_id = $2 ORDER BY created_at DESC LIMIT 20",
    [orderId, branchId],
  ));
  return rows.map(toView);
}

export interface RecordNotificationInput {
  orderId: string;
  branchId: string;
  actorId: string;
  kind: NotificationKind;
  message: string;
  recipientPhone: string;
  markSent: boolean;
}

export async function recordOrderNotification(input: RecordNotificationInput): Promise<OrderNotificationView> {
  const rows = rowsOf(await getNeonSql().query(
    "WITH inserted AS (" +
      "INSERT INTO laundry_order_notifications (id, branch_id, order_id, channel, kind, status, recipient_phone, message, actor_id, sent_at) " +
      "VALUES ($1::uuid, $2, $3, 'whatsapp', $4, $5, $6, $7, $8, CASE WHEN $5 = 'sent' THEN now() ELSE NULL END) " +
      "RETURNING id, kind, status, recipient_phone, message, created_at, sent_at" +
      "), audit AS (" +
      "INSERT INTO laundry_audit_events (id, branch_id, actor_id, action, entity_type, entity_id, metadata) " +
      "SELECT $9::uuid, $2, $8, 'order.notified', 'order', $3, " +
      "jsonb_build_object('kind', $4::text, 'status', $5::text) FROM inserted RETURNING id" +
      ") SELECT id, kind, status, recipient_phone, message, created_at, sent_at FROM inserted",
    [
      randomUUID(), input.branchId, input.orderId, input.kind,
      input.markSent ? "sent" : "queued", input.recipientPhone, input.message.slice(0, 1000),
      input.actorId, randomUUID(),
    ],
  ));
  const row = rows[0];
  if (!row) throw new Error("Notifikasi gagal disimpan.");
  return toView(row);
}

export async function markNotificationStatus(input: {
  id: string;
  orderId: string;
  branchId: string;
  status: Exclude<NotificationStatus, "queued">;
}): Promise<OrderNotificationView | null> {
  const rows = rowsOf(await getNeonSql().query(
    "UPDATE laundry_order_notifications SET status = $3, sent_at = CASE WHEN $3 = 'sent' THEN now() ELSE sent_at END " +
      "WHERE id = $1::uuid AND order_id = $2 AND branch_id = $4 " +
      "RETURNING id, kind, status, recipient_phone, message, created_at, sent_at",
    [input.id, input.orderId, input.status, input.branchId],
  ));
  const row = rows[0];
  return row ? toView(row) : null;
}
