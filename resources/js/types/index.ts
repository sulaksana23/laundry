export type OrderStatus =
    | 'received'
    | 'washing'
    | 'drying'
    | 'ironing'
    | 'ready'
    | 'completed'
    | 'cancelled';

export type PaymentStatus = 'paid' | 'partial' | 'unpaid';
export type OrderUnit = 'kg' | 'pcs' | 'pasang';
export type UserRole = 'owner' | 'cashier' | 'operator';
export type PaymentMethod = 'cash' | 'transfer' | 'qris' | 'other';

export interface User {
    id: string;
    branch_id: string;
    full_name: string;
    email: string;
    role: UserRole;
    is_active: boolean;
}

export interface Order {
    id: string;
    branch_id: string;
    customer_id: string;
    service_id: string;
    service_name_snapshot: string;
    quantity: string | number;
    unit: OrderUnit;
    unit_price_snapshot: number;
    amount: number;
    paid_amount: number;
    express_fee: number;
    delivery_fee: number;
    discount_amount: number;
    internal_note: string;
    status: OrderStatus;
    due_at: string;
    received_at: string;
}

export interface Customer {
    id: string;
    name: string;
    phone: string;
    created_at: string;
}

export interface Service {
    id: string;
    name: string;
    description: string;
    unit: OrderUnit;
    price_per_unit: number;
    duration_minutes: number;
    is_active: boolean;
}

export interface InventoryItem {
    id: string;
    name: string;
    category: string;
    unit: string;
    quantity: string | number;
    min_quantity: string | number;
    unit_price: number;
}

export interface InventoryMovement {
    id: string;
    item_id: string;
    movement_type: 'opening' | 'purchase' | 'adjustment' | 'usage';
    quantity_delta: string | number;
    note: string;
    created_at: string;
}

export interface Expense {
    id: string;
    description: string;
    category: string;
    amount: number;
    method: PaymentMethod;
    incurred_at: string;
}

export interface CashClosing {
    id: string;
    closing_date: string;
    expected_amount: number;
    counted_amount: number;
    note: string | null;
}

export interface Payment {
    id: string;
    amount: number;
    method: PaymentMethod;
    received_at: string;
}

export interface OrderStatusHistoryEntry {
    id: string;
    previous_status: OrderStatus | null;
    next_status: OrderStatus;
    changed_at: string;
}

export interface PaginationLink {
    url: string | null;
    label: string;
    active: boolean;
}

export interface Paginated<T> {
    data: T[];
    links?: PaginationLink[];
    current_page?: number;
    last_page?: number;
    total?: number;
}

export interface SharedProps {
    name: string;
    auth: { user: User | null };
    status?: string | null;
    [key: string]: unknown;
}
