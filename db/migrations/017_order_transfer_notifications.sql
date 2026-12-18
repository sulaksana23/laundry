-- Pemindahan pesanan antar cabang dan catatan notifikasi pelanggan.
-- Keduanya hanya menambah tabel baru; data pesanan, pembayaran, dan audit lama tidak diubah.
-- statement
CREATE TABLE IF NOT EXISTS laundry_order_transfers (
  id uuid PRIMARY KEY,
  order_id text NOT NULL,
  from_branch_id text NOT NULL REFERENCES laundry_branches(id) ON DELETE CASCADE,
  to_branch_id text NOT NULL REFERENCES laundry_branches(id) ON DELETE CASCADE,
  actor_id text NOT NULL,
  note text NOT NULL DEFAULT '',
  created_at timestamptz NOT NULL DEFAULT now()
)
-- statement
CREATE INDEX IF NOT EXISTS laundry_order_transfers_to_idx ON laundry_order_transfers (to_branch_id, created_at DESC)
-- statement
CREATE INDEX IF NOT EXISTS laundry_order_transfers_order_idx ON laundry_order_transfers (order_id, created_at DESC)
-- statement
CREATE TABLE IF NOT EXISTS laundry_order_notifications (
  id uuid PRIMARY KEY,
  branch_id text NOT NULL REFERENCES laundry_branches(id) ON DELETE CASCADE,
  order_id text NOT NULL,
  channel text NOT NULL DEFAULT 'whatsapp',
  kind text NOT NULL,
  status text NOT NULL DEFAULT 'queued',
  recipient_phone text NOT NULL,
  message text NOT NULL,
  actor_id text,
  sent_at timestamptz,
  created_at timestamptz NOT NULL DEFAULT now(),
  CONSTRAINT laundry_order_notifications_channel_check CHECK (channel = 'whatsapp'),
  CONSTRAINT laundry_order_notifications_status_check CHECK (status = ANY (ARRAY['queued'::text, 'sent'::text, 'failed'::text])),
  CONSTRAINT laundry_order_notifications_kind_check CHECK (kind = ANY (ARRAY['ready_for_pickup'::text, 'status_update'::text, 'custom'::text]))
)
-- statement
CREATE INDEX IF NOT EXISTS laundry_order_notifications_branch_created_idx ON laundry_order_notifications (branch_id, created_at DESC)
-- statement
CREATE INDEX IF NOT EXISTS laundry_order_notifications_order_idx ON laundry_order_notifications (order_id, created_at DESC)
