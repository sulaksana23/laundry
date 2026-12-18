import { NextResponse } from "next/server";
import { z } from "zod";
import { isOrdersDatabaseEnabled } from "@/server/db/mode";
import { getAuthSession } from "@/server/modules/auth/auth.session";
import { hasPermission } from "@/server/modules/auth/permissions";
import { AuthRepository } from "@/server/modules/auth/auth.repository";
import { OrderTransferError, transferOrder } from "@/server/modules/orders/order-transfer";

export const runtime = "nodejs";
export const dynamic = "force-dynamic";

const transferSchema = z.object({
  toBranchId: z.string().trim().min(1, "Pilih cabang tujuan.").max(100),
  note: z.string().trim().max(200, "Catatan maksimal 200 karakter.").default(""),
});

// POST /api/orders/[id]/transfer — pindahkan pesanan ke cabang lain (khusus pemilik).
export async function POST(request: Request, context: { params: Promise<{ id: string }> }) {
  const session = await getAuthSession();
  if (!session) return NextResponse.json({ error: "Silakan masuk untuk melanjutkan." }, { status: 401 });
  if (!hasPermission(session.role, "orders:transfer")) {
    return NextResponse.json({ error: "Hanya pemilik yang dapat memindahkan pesanan antar cabang." }, { status: 403 });
  }
  if (!isOrdersDatabaseEnabled()) {
    return NextResponse.json({ error: "Pemindahan pesanan memerlukan mode database." }, { status: 503 });
  }

  let body: unknown;
  try {
    body = await request.json();
  } catch {
    return NextResponse.json({ error: "Body JSON tidak valid." }, { status: 400 });
  }
  const parsed = transferSchema.safeParse(body);
  if (!parsed.success) {
    return NextResponse.json({ error: parsed.error.issues[0]?.message ?? "Data pemindahan tidak valid." }, { status: 400 });
  }
  if (parsed.data.toBranchId === session.branchId) {
    return NextResponse.json({ error: "Pilih cabang tujuan yang berbeda dari cabang aktif." }, { status: 400 });
  }

  const accessible = await new AuthRepository().listAccessibleBranches(session.userId).catch(() => []);
  if (!accessible.some((branch) => branch.id === parsed.data.toBranchId)) {
    return NextResponse.json({ error: "Anda tidak memiliki akses ke cabang tujuan." }, { status: 403 });
  }

  const { id } = await context.params;
  try {
    const transfer = await transferOrder({
      orderId: id,
      fromBranchId: session.branchId,
      toBranchId: parsed.data.toBranchId,
      actorId: session.userId,
      note: parsed.data.note,
    });
    return NextResponse.json({ transfer });
  } catch (error) {
    if (error instanceof OrderTransferError) {
      return NextResponse.json({ error: error.message }, { status: error.code === "not_found" ? 404 : 409 });
    }
    return NextResponse.json({ error: "Pesanan gagal dipindahkan. Coba lagi." }, { status: 500 });
  }
}
