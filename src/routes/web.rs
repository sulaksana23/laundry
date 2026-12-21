use laravel::auth::{Authenticate, RedirectIfAuthenticated};
use laravel::prelude::*;

use crate::http::handlers::{
    audit, backup, customer_import, customers, dashboard, diag, finance, inventory, lacak, license, notifications,
    order_import, orders, recipes, reconciliation, reports, services, sessions, settings, transfers,
};

pub fn routes(route: &mut Router) {
    route.middleware(RedirectIfAuthenticated).group(|route| {
        route.get("/login", sessions::create);
        route.post("/login", sessions::store);
        route.get("/register", sessions::register_create);
        route.post("/register", sessions::register_store);
    });

    route.get("/diag", diag::show);

    route.get("/lacak", lacak::show);
    route.post("/lacak", lacak::track);

    route.middleware(Authenticate).group(|route| {
        route.post("/logout", sessions::destroy);

        route.get("/", dashboard::show);

        // Pencarian global (JSON): maksimal 5 pesanan dan 5 pelanggan per cabang.
        route.get("/api/search", orders::search);

        route.get("/orders/import", order_import::index);
        route.post("/orders/import", order_import::store);
        route.get("/orders/export", order_import::export);

        route.get("/customers/import", customer_import::index);
        route.post("/customers/import", customer_import::store);
        route.get("/customers/export", customer_import::export);

        route.get("/orders", orders::index);
        route.get("/orders/new", orders::create);
        route.post("/orders", orders::store);
        route.get("/orders/{order}", orders::show);
        route.post("/orders/{order}/status", orders::advance);
        route.post("/orders/{order}/payments", orders::record_payment);
        route.post("/orders/{order}/cancel", orders::cancel);
        route.post("/orders/{order}/refunds", orders::refund);

        route.get("/customers", customers::index);
        route.post("/customers", customers::store);
        route.get("/customers/{customer}", customers::show);

        route.get("/services", services::index);
        route.post("/services", services::store);
        route.post("/services/{service}", services::update);

        route.get("/inventory", inventory::index);
        route.post("/inventory", inventory::store);
        route.post("/inventory/{item}/movements", inventory::record_movement);

        route.get("/finance", finance::index);
        route.get("/finance/reconciliation", reconciliation::index);
        route.post("/finance/reconciliation", reconciliation::store);
        route.post("/finance/reconciliation/{row}/match", reconciliation::match_row);
        route.post("/finance/reconciliation/{row}/ignore", reconciliation::ignore_row);
        route.post("/finance/expenses", finance::store_expense);
        route.post("/finance/cash-closing", finance::close_cash);

        route.get("/reports", reports::index);
        route.get("/reports/export", reports::export);

        route.get("/orders/{order}/notifications", notifications::index);
        route.post("/orders/{order}/notifications", notifications::store);
        route.post("/orders/{order}/notifications/{notification}", notifications::update);

        route.get("/transfers", transfers::index);
        route.post("/orders/{order}/transfer", transfers::store);

        route.get("/recipes", recipes::index);
        route.post("/recipes", recipes::store);

        route.get("/audit", audit::index);

        route.get("/license", license::index);
        route.post("/license", license::store);

        route.get("/settings/backup", backup::index);
        route.get("/settings/backup/export", backup::export);
        route.post("/settings/backup/restore", backup::restore);

        route.get("/settings", settings::index);
        route.post("/settings/profile", settings::update_profile);
        route.post("/settings/staff", settings::store_staff);
        route.post("/settings/staff/{staff}", settings::update_staff);
        route.post("/settings/branch", settings::switch_branch);
        route.post("/settings/branch-access", settings::grant_branch_access);
    });
}
