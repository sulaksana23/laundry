import { NextResponse } from "next/server";
import { z } from "zod";
import { isOrdersDatabaseEnabled } from "@/server/db/mode";
import { getAuthSession } from "@/server/modules/auth/auth.session";
import { hasPermission } from "@/server/modules/auth/permissions";
import { getOrdersService } from "@/server/modules/orders/orders.runtime";
import { OrderNotFoundError } from "@/server/modules/orders/orders.service";
import {
  listOrderNotifications,
  markNotificationStatus,
  recordOrderNotification,
} from "@/server/modules/notifications/order-notifications";
import { buildNotificationMessage, whatsappLink } from "@/lib/order-notifications";
import { isUuid } from "@/lib/uuid";

export const runtime = "nodejs";
export const dynamic = "force-dynamic";

const createSchema = z.object({
  kind: z.enum(["ready_for_pickup", "status_update", "custom"]),
  message: z.string().trim().max(1000).optional(),
  markSent: z.boolean().optional(),
});

const updateSchema = z.object({
  id: z.string().trim().min(1),
  status: z.enum(["sent", "failed"]),
});

function unavailable() {
  return NextResponse.json({ error: "Notifikasi pelanggan memerlukan mode database." }, { status: 503 });
}

// GET /api/orders/[id]/notifications — riwayat kabar ke pelanggan untuk satu pesanan.
export async function GET(_request: Request, context: { params: Promise<{ id: string }> }) {
  const session = await getAuthSession();
  if (!session) return NextResponse.json({ error: "Silakan masuk untuk melanjutkan." }, { status: 401 });
  if (!hasPermission(session.role, "orders:read")) {
    return NextResponse.json({ error: "Akses pesanan tidak diizinkan." }, { status: 403 });
  }
  if (!isOrdersDatabaseEnabled()) return unavailable();
  const { id } = await context.params;
  const notifications = await listOrderNotifications(id, session.branchId).catch(() => null);
  if (!notifications) return NextResponse.json({ error: "Riwayat notifikasi gagal dimuat." }, { status: 500 });
  return NextResponse.json({ notifications });
}

// POST /api/orders/[id]/notifications — susun pesan dan catat pengiriman.
export async function POST(request: Request, context: { params: Promise<{ id: string }> }) {
  const session = await getAuthSession();
  if (!session) return NextResponse.json({ error: "Silakan masuk untuk melanjutkan." }, { status: 401 });
  if (!hasPermission(session.role, "orders:notify")) {
    return NextResponse.json({ error: "Akses mengabari pelanggan tidak diizinkan." }, { status: 403 });
  }
  if (!isOrdersDatabaseEnabled()) return unavailable();

  let body: unknown;
  try {
    body = await request.json();
  } catch {
    return NextResponse.json({ error: "Body JSON tidak valid." }, { status: 400 });
  }
  const parsed = createSchema.safeParse(body);
  if (!parsed.success) {
    return NextResponse.json({ error: parsed.error.issues[0]?.message ?? "Data notifikasi tidak valid." }, { status: 400 });
  }

  const { id } = await context.params;
  let order;
  try {
    order = await getOrdersService().find(id, session.branchId);
  } catch (error) {
    if (error instanceof OrderNotFoundError) return NextResponse.json({ error: error.message }, { status: 404 });
    return NextResponse.json({ error: "Pesanan gagal dimuat." }, { status: 500 });
  }

  const message = parsed.data.kind === "custom"
    ? (parsed.data.message ?? "").trim()
    : buildNotificationMessage(parsed.data.kind, {
        id: order.id,
        customerName: order.customerName,
        serviceName: order.serviceName,
        status: order.status,
        amount: order.amount,
        paidAmount: order.paidAmount,
        dueAt: order.dueAt,
      }, session.branchName);

  if (message.length < 3) {
    return NextResponse.json({ error: "Pesan notifikasi terlalu pendek. Tulis minimal 3 karakter." }, { status: 400 });
  }

  const link = whatsappLink(order.customerPhone, message);
  if (!link) {
    return NextResponse.json({ error: "Nomor HP pelanggan tidak valid untuk tautan WhatsApp." }, { status: 400 });
  }

  try {
    const notification = await recordOrderNotification({
      orderId: order.id,
      branchId: session.branchId,
      actorId: session.userId,
      kind: parsed.data.kind,
      message,
      recipientPhone: order.customerPhone,
      markSent: parsed.data.markSent === true,
    });
    return NextResponse.json({ notification, waUrl: link }, { status: 201 });
  } catch {
    return NextResponse.json({ error: "Notifikasi gagal dicatat." }, { status: 500 });
  }
}

// PATCH /api/orders/[id]/notifications — tandai notifikasi terkirim atau gagal.
export async function PATCH(request: Request, context: { params: Promise<{ id: string }> }) {
  const session = await getAuthSession();
  if (!session) return NextResponse.json({ error: "Silakan masuk untuk melanjutkan." }, { status: 401 });
  if (!hasPermission(session.role, "orders:notify")) {
    return NextResponse.json({ error: "Akses mengabari pelanggan tidak diizinkan." }, { status: 403 });
  }
  if (!isOrdersDatabaseEnabled()) return unavailable();

  let body: unknown;
  try {
    body = await request.json();
  } catch {
    return NextResponse.json({ error: "Body JSON tidak valid." }, { status: 400 });
  }
  const parsed = updateSchema.safeParse(body);
  if (!parsed.success || !isUuid(parsed.data.id)) {
    return NextResponse.json({ error: "Data notifikasi tidak valid." }, { status: 400 });
  }

  const { id } = await context.params;
  const notification = await markNotificationStatus({
    id: parsed.data.id,
    orderId: id,
    branchId: session.branchId,
    status: parsed.data.status,
  }).catch(() => null);
  if (!notification) return NextResponse.json({ error: "Notifikasi tidak ditemukan." }, { status: 404 });
  return NextResponse.json({ notification });
}
