import assert from "node:assert/strict";
import { registerHooks } from "node:module";
import test from "node:test";

registerHooks({
  resolve(specifier, context, nextResolve) {
    if (specifier === "server-only") return { url: "data:text/javascript,export%20%7B%7D", shortCircuit: true };
    if (specifier === "@/server/db/neon") return { url: new URL("./fakes/neon.mjs", import.meta.url).href, shortCircuit: true };
    if (specifier.startsWith("@/")) return { url: new URL("../src/" + specifier.slice(2) + ".ts", import.meta.url).href, shortCircuit: true };
    return nextResolve(specifier, context);
  },
});

const { buildNotificationMessage, whatsappLink, NOTIFICATION_KIND_LABELS } = await import("../src/lib/order-notifications.ts");
const { hasPermission } = await import("../src/server/modules/auth/permissions.ts");
const { transferOrder, OrderTransferError } = await import("../src/server/modules/orders/order-transfer.ts");
const {
  listOrderNotifications,
  recordOrderNotification,
  markNotificationStatus,
} = await import("../src/server/modules/notifications/order-notifications.ts");

const orderContext = {
  id: "LND-0001",
  customerName: "Made Arya",
  serviceName: "Cuci Reguler",
  status: "ready",
  amount: 20000,
  paidAmount: 10000,
  dueAt: "2026-11-08",
};

test("template pesan siap diambil dan perubahan status memuat sisa pembayaran", () => {
  const ready = buildNotificationMessage("ready_for_pickup", orderContext, "Cabang A");
  assert.match(ready, /Made Arya/);
  assert.match(ready, /LND-0001/);
  assert.match(ready, /siap diambil/);
  assert.match(ready, /Sisa pembayaran Rp/);
  assert.match(ready, /Cabang A/);

  const update = buildNotificationMessage("status_update", { ...orderContext, status: "washing", paidAmount: 20000 });
  assert.match(update, /Pembayaran sudah lunas/);
  assert.match(update, /Target selesai/);

  assert.equal(buildNotificationMessage("custom", orderContext), "");
  assert.deepEqual(Object.keys(NOTIFICATION_KIND_LABELS).sort(), ["custom", "ready_for_pickup", "status_update"]);
});

test("tautan WhatsApp menormalkan nomor Indonesia dan menolak nomor tidak wajar", () => {
  assert.equal(
    whatsappLink("0812-3456-7890", "Halo"),
    "https://wa.me/6281234567890?text=Halo",
  );
  assert.equal(
    whatsappLink("6281234567890", "Halo dunia"),
    "https://wa.me/6281234567890?text=Halo%20dunia",
  );
  assert.equal(whatsappLink("12345", "Halo"), null);
  assert.equal(whatsappLink("+62 812 3456 7890 1234 567", "Halo"), null);
});

test("hanya pemilik yang boleh memindahkan pesanan; kasir dan pemilik boleh mengabari pelanggan", () => {
  assert.equal(hasPermission("owner", "orders:transfer"), true);
  assert.equal(hasPermission("cashier", "orders:transfer"), false);
  assert.equal(hasPermission("operator", "orders:transfer"), false);
  assert.equal(hasPermission("owner", "orders:notify"), true);
  assert.equal(hasPermission("cashier", "orders:notify"), true);
  assert.equal(hasPermission("operator", "orders:notify"), false);
});

test("transfer menolak cabang yang sama tanpa menyentuh database", async () => {
  globalThis.__fakeSql = () => { throw new Error("tidak boleh query"); };
  await assert.rejects(
    transferOrder({ orderId: "LND-1", fromBranchId: "branch-a", toBranchId: "branch-a", actorId: "u-1", note: "" }),
    (error) => error instanceof OrderTransferError && /sudah berada di cabang tujuan/.test(error.message),
  );
});

test("transfer menolak pesanan yang tidak ada, sudah selesai, atau layanannya belum ada di cabang tujuan", async () => {
  const base = { orderId: "LND-1", fromBranchId: "branch-a", toBranchId: "branch-b", actorId: "u-1", note: "" };

  globalThis.__fakeSql = () => [];
  await assert.rejects(transferOrder(base), (error) => error instanceof OrderTransferError && error.code === "not_found");

  const target = (overrides) => [{
    id: "LND-1",
    status: "washing",
    service_name_snapshot: "Cuci Reguler",
    unit: "kg",
    destination_service_id: "svc-2",
    destination_branch_name: "Cabang B",
    ...overrides,
  }];

  globalThis.__fakeSql = () => target({ status: "completed" });
  await assert.rejects(transferOrder(base), (error) => error instanceof OrderTransferError && /tidak dapat dipindahkan/.test(error.message));

  globalThis.__fakeSql = () => target({ destination_service_id: null });
  await assert.rejects(transferOrder(base), (error) => error instanceof OrderTransferError && /belum ada di cabang tujuan/.test(error.message));
});

test("transfer memindahkan pesanan, pembayaran, refund, dan riwayat dalam satu query", async () => {
  const calls = [];
  globalThis.__fakeSql = (text, params) => {
    calls.push({ text, params });
    if (text.includes("WITH target AS MATERIALIZED")) {
      return [{ moved: 1, payments: 3, refunds: 1, history: 5 }];
    }
    return [{
      id: "LND-1",
      status: "washing",
      service_name_snapshot: "Cuci Reguler",
      unit: "kg",
      destination_service_id: "svc-2",
      destination_branch_name: "Cabang B",
    }];
  };

  const result = await transferOrder({
    orderId: "LND-1",
    fromBranchId: "branch-a",
    toBranchId: "branch-b",
    actorId: "user-1",
    note: "  pindah domisili  ",
  });

  assert.equal(result.destinationBranchName, "Cabang B");
  assert.equal(result.movedPayments, 3);
  assert.equal(result.movedRefunds, 1);
  assert.equal(result.movedHistory, 5);

  const transferQuery = calls.find((call) => call.text.includes("WITH target AS MATERIALIZED"));
  assert.match(transferQuery.text, /UPDATE laundry_orders/);
  assert.match(transferQuery.text, /UPDATE laundry_payments/);
  assert.match(transferQuery.text, /UPDATE laundry_order_refunds/);
  assert.match(transferQuery.text, /UPDATE laundry_order_status_history/);
  assert.match(transferQuery.text, /INSERT INTO laundry_order_transfers/);
  assert.ok(transferQuery.text.includes("'order.transferred_out'"));
  assert.ok(transferQuery.text.includes("'order.transferred_in'"));
  assert.ok(transferQuery.params.includes("pindah domisili"));
});

test("notifikasi tersimpan sebagai riwayat dan status terkirim memakai waktu server", async () => {
  const calls = [];
  const row = {
    id: "notif-1",
    kind: "ready_for_pickup",
    status: "sent",
    recipient_phone: "081234567890",
    message: "Halo",
    created_at: "2026-11-05T10:00:00.000Z",
    sent_at: "2026-11-05T10:00:00.000Z",
  };
  globalThis.__fakeSql = (text, params) => {
    calls.push({ text, params });
    if (text.includes("INSERT INTO laundry_order_notifications")) return [row];
    if (text.includes("UPDATE laundry_order_notifications")) return [row];
    return [row];
  };

  const recorded = await recordOrderNotification({
    orderId: "LND-1",
    branchId: "branch-a",
    actorId: "user-1",
    kind: "ready_for_pickup",
    message: "Halo",
    recipientPhone: "081234567890",
    markSent: true,
  });

  assert.equal(recorded.status, "sent");
  assert.equal(recorded.channel, "whatsapp");
  assert.equal(recorded.sentAt, "2026-11-05T10:00:00.000Z");
  const insert = calls.find((call) => call.text.includes("INSERT INTO laundry_order_notifications"));
  assert.ok(insert.params.includes("sent"));
  assert.match(insert.text, /'order\.notified'/);

  const marked = await markNotificationStatus({
    id: "notif-1",
    orderId: "LND-1",
    branchId: "branch-a",
    status: "failed",
  });
  assert.equal(marked?.status, "sent");

  const listed = await listOrderNotifications("LND-1", "branch-a");
  assert.equal(listed.length, 1);
  assert.equal(listed[0].id, "notif-1");
});

test("menandai notifikasi yang tidak ada mengembalikan null", async () => {
  globalThis.__fakeSql = () => [];
  assert.equal(await markNotificationStatus({
    id: "notif-hilang",
    orderId: "LND-1",
    branchId: "branch-a",
    status: "sent",
  }), null);
});
