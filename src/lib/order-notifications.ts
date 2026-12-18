import { formatCurrency, formatShortDate } from "@/lib/format";
import { orderStatusLabels, type OrderStatus } from "@/features/orders/domain/order";

export type NotificationKind = "ready_for_pickup" | "status_update" | "custom";

export const NOTIFICATION_KIND_LABELS: Record<NotificationKind, string> = {
  ready_for_pickup: "Siap diambil",
  status_update: "Perubahan status",
  custom: "Pesan bebas",
};

export interface NotificationOrderContext {
  id: string;
  customerName: string;
  serviceName: string;
  status: OrderStatus;
  amount: number;
  paidAmount: number;
  dueAt: string;
}

/**
 * Template pesan pelanggan. Disimpan di satu tempat agar pesan yang tercatat
 * di database sama persis dengan yang dibuka di WhatsApp.
 */
export function buildNotificationMessage(
  kind: NotificationKind,
  order: NotificationOrderContext,
  branchName?: string | null,
): string {
  const remaining = Math.max(0, order.amount - order.paidAmount);
  const paymentLine = remaining > 0 ? `Sisa pembayaran ${formatCurrency(remaining)}.` : "Pembayaran sudah lunas.";
  const business = branchName ? `${branchName}. ` : "";

  if (kind === "status_update") {
    return (
      `Halo ${order.customerName}, status cucian Anda (pesanan ${order.id} · ${order.serviceName}) kini: ` +
      `${orderStatusLabels[order.status]}. Target selesai ${formatShortDate(order.dueAt)}. ${paymentLine} ${business}Terima kasih.`
    ).trim();
  }

  if (kind === "custom") return "";

  return (
    `Halo ${order.customerName}, cucian Anda (pesanan ${order.id} · ${order.serviceName}) sudah selesai dan siap diambil. ` +
    `${paymentLine} ${business}Terima kasih sudah menggunakan layanan kami.`
  ).trim();
}

/** Tautan wa.me; null bila nomor tidak masuk rentang nomor seluler yang wajar. */
export function whatsappLink(phone: string, message: string): string | null {
  const digits = phone.replace(/\D/g, "");
  if (digits.length < 9 || digits.length > 15) return null;
  const international = digits.startsWith("62") ? digits : digits.startsWith("0") ? "62" + digits.slice(1) : digits;
  return `https://wa.me/${international}?text=${encodeURIComponent(message)}`;
}
