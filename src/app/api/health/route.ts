import { NextResponse } from "next/server";
import { APP_VERSION } from "@/lib/app-info";
import { FULL_FEATURES_ENABLED } from "@/lib/pro-features";
import { isOrdersDatabaseEnabled } from "@/server/db/mode";

export const runtime = "nodejs";
export const dynamic = "force-dynamic";

export async function GET() {
  return NextResponse.json({
    status: "ok",
    app: "LaundryOS",
    version: APP_VERSION,
    edition: FULL_FEATURES_ENABLED ? "full" : "standard",
    database: isOrdersDatabaseEnabled() ? "enabled" : "demo",
    timestamp: new Date().toISOString(),
  });
}
