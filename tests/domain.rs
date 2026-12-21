use app::models::{Order, OrderStatus, OrderUnit, PaymentStatus, can_transition, payment_status_for};
use laravel::numeric::Decimal;

#[test]
fn status_maju_satu_tahap_saja() {
    assert!(can_transition(OrderStatus::Received, OrderStatus::Washing));
    assert!(can_transition(OrderStatus::Washing, OrderStatus::Drying));
    assert!(can_transition(OrderStatus::Drying, OrderStatus::Ironing));
    assert!(can_transition(OrderStatus::Ironing, OrderStatus::Ready));
    assert!(can_transition(OrderStatus::Ready, OrderStatus::Completed));

    assert!(!can_transition(OrderStatus::Received, OrderStatus::Drying));
    assert!(!can_transition(OrderStatus::Completed, OrderStatus::Ready));
    assert!(!can_transition(OrderStatus::Cancelled, OrderStatus::Received));
}

#[test]
fn status_selesai_dan_dibatalkan_tidak_bisa_lanjut() {
    assert_eq!(OrderStatus::Completed.next(), None);
    assert_eq!(OrderStatus::Cancelled.next(), None);
    assert!(OrderStatus::Completed.is_terminal());
    assert!(OrderStatus::Cancelled.is_terminal());
    assert!(!OrderStatus::Ready.is_terminal());
}

#[test]
fn total_pesanan_kg_dibulatkan_ke_rupiah() {
    // 4.5 kg × 8.000 = 36.000
    let total = Order::total(Decimal::from(45) / Decimal::from(10), 8_000, 0, 0, 0);
    assert_eq!(total, 36_000);

    // 2.5 kg × 8.000 + 5.000 express + 3.000 antar − 2.000 diskon = 26.000
    let total = Order::total(Decimal::from(25) / Decimal::from(10), 8_000, 5_000, 3_000, 2_000);
    assert_eq!(total, 26_000);
}

#[test]
fn diskon_tidak_boleh_melebihi_subtotal_dan_biaya() {
    let quantity = Decimal::from(2);

    assert!(Order::discount_allowed(quantity.clone(), 10_000, 0, 0, 20_000));
    assert!(!Order::discount_allowed(quantity.clone(), 10_000, 0, 0, 20_001));
    assert!(Order::discount_allowed(quantity, 10_000, 5_000, 2_000, 27_000));
    assert!(!Order::discount_allowed(Decimal::from(2), 10_000, 5_000, 2_000, 27_001));
}

#[test]
fn status_pembayaran_mengikuti_selisih_bayar() {
    assert_eq!(payment_status_for(0, 16_000), PaymentStatus::Unpaid);
    assert_eq!(payment_status_for(10_000, 16_000), PaymentStatus::Partial);
    assert_eq!(payment_status_for(16_000, 16_000), PaymentStatus::Paid);
    assert_eq!(payment_status_for(20_000, 16_000), PaymentStatus::Paid);
}

#[test]
fn label_status_dan_satuan_berbahasa_indonesia() {
    assert_eq!(OrderStatus::Received.label(), "Diterima");
    assert_eq!(OrderStatus::Ready.label(), "Siap diambil");
    assert_eq!(OrderStatus::Cancelled.label(), "Dibatalkan");
    assert_eq!(OrderUnit::Kg.label(), "kg");
    assert_eq!(OrderUnit::Pasang.label(), "pasang");
}
