export const API_BASE =
  process.env.NEXT_PUBLIC_API_BASE || "http://127.0.0.1:8080";

export interface SupervisorInfo {
  id: string;
  email: string;
  name: string;
  role: string;
}

export interface Customer {
  id: string;
  name: string;
  company_name: string;
  phone: string;
  preferred_language: string;
  site_address: string;
  credit_limit: number;
  outstanding_balance: number;
  created_at: string;
  updated_at: string;
}

export interface Asset {
  id: string;
  customer_id: string;
  serial_no: string;
  model_code: string;
  equipment_type: string;
  install_date: string;
  amc_contract_id: string | null;
}

export interface ServiceTicket {
  id: string;
  customer_id: string;
  asset_id: string | null;
  status: string;
  severity: string;
  warranty_decision: string | null;
  fault_summary: string | null;
  approved_parts_json: string;
  cost_split_json: string;
  assigned_tech_id: string | null;
  human_approval_id: string | null;
  created_at: string;
  updated_at: string;
}

export interface QcReconciliation {
  id: string;
  ticket_id: string;
  po_id: string | null;
  tech_consumed_parts_json: string;
  old_part_photo_path: string | null;
  vendor_invoice_no: string | null;
  vendor_billed_parts_json: string;
  qc_status: string;
  discrepancy_amount: number;
  payment_hold_reason: string | null;
  updated_at: string;
}

export interface WhatsAppMessage {
  id: string;
  wamid: string;
  ticket_id: string | null;
  sender_role: string;
  sender_phone: string;
  direction: string;
  media_type: string | null;
  media_path: string | null;
  raw_text: string | null;
  translated_text: string | null;
  guard_status: string | null;
  timestamp: string;
}

export interface AuditLog {
  id: string;
  ticket_id: string | null;
  actor_id: string | null;
  timestamp: string;
  stage: string;
  sie_model_used: string | null;
  confidence_score: number | null;
  rule_evaluated: string | null;
  decision_summary: string;
  guard_passed: number | null;
  raw_json_payload: string;
}

export interface Technician {
  id: string;
  name: string;
  phone: string;
  preferred_language: string;
  skills_json: string;
  zone: string;
}

export interface PartCatalogItem {
  sku: string;
  part_name: string;
  aliases_text: string;
  category: string;
  stock_qty: number;
  customer_mrp: number;
}

export interface AmcContract {
  id: string;
  contract_no: string;
  customer_id: string;
  start_date: string;
  end_date: string;
  sla_response_hours: number;
  sla_penalty_per_hr: number;
  pm_interval_days: number;
  raw_pdf_path?: string | null;
}

export interface AmcClause {
  id: string;
  amc_contract_id: string;
  clause_type: string;
  description: string;
}

export interface ContractWithClauses {
  contract: AmcContract;
  clauses: AmcClause[];
}

export interface PurchaseOrder {
  id: string;
  ticket_id: string;
  vendor_id: string;
  items_json: string;
  total_amount: number;
  status: string;
  created_at: string;
}

export interface PhoneHistory {
  id: string;
  entity_type: string;
  entity_id: string;
  old_phone: string;
  new_phone: string;
  changed_by: string | null;
  changed_at: string;
}

export interface VendorProfile {
  vendor_id: string;
  vendor_name: string;
  vendor_phone: string;
  vendor_language: string;
  sku_count: number;
}

export interface SettingsStatus {
  bridge_configured: boolean;
  bridge_reachable: boolean;
  bridge_connected: boolean;
  bridge_has_qr: boolean;
  bridge_user_id: string | null;
  bridge_user_name: string | null;
  whatsapp_allowed_count: number;
  whatsapp_allowed_numbers: string[];
  whatsapp_whitelist_mode: string;
  sie_configured: boolean;
  llm_configured: boolean;
  llm_model: string;
  fail_safe_prefix: string;
}

export interface AiSettings {
  llm_base_url: string;
  llm_model: string;
  llm_api_key_configured: boolean;
  llm_api_key_masked: string | null;
  sie_api_key_configured: boolean;
  sie_api_key_masked: string | null;
}

export interface PmWatchlistItem {
  asset_id: string;
  serial_no: string;
  model_code: string;
  equipment_type: string;
  customer_id: string;
  company_name: string;
  contract_no: string | null;
  pm_interval_days: number;
  last_pm_at: string | null;
  days_since_pm: number;
  pm_overdue_days: number;
  days_until_due: number;
  pm_status: "OVERDUE" | "DUE_SOON" | "COMPLIANT" | string;
}

export interface TicketDetail {
  ticket: ServiceTicket;
  qc: QcReconciliation | null;
  messages: WhatsAppMessage[];
  audit_logs: AuditLog[];
}

async function apiFetch<T>(
  path: string,
  token: string | null,
  init: RequestInit = {}
): Promise<T> {
  const headers: Record<string, string> = {
    "Content-Type": "application/json",
    ...(init.headers as Record<string, string> | undefined),
  };
  if (token) {
    headers["Authorization"] = `Bearer ${token}`;
  }

  let res: Response;
  try {
    res = await fetch(`${API_BASE}${path}`, { ...init, headers });
  } catch (err) {
    const msg = err instanceof Error ? err.message : "Network error";
    throw new Error(
      `Cannot reach YantraDesk backend at ${API_BASE} (${msg}). Make sure 'cargo run' is running.`
    );
  }
  if (res.status === 401 && token) {
    localStorage.removeItem("yd_token");
    localStorage.removeItem("yd_sup");
    window.location.reload();
    throw new Error("Session expired, please sign in again");
  }
  if (!res.ok) {
    const body = await res.text();
    let message = body || `HTTP ${res.status}`;
    try {
      const parsed = JSON.parse(body);
      if (typeof parsed?.error === "string" && parsed.error) {
        message = parsed.error;
      }
    } catch {
      // Plain-text responses already have a message.
    }
    throw new Error(message);
  }
  return res.json() as Promise<T>;
}

export const api = {
  login: (email: string, password: string) =>
    apiFetch<{ token: string; supervisor: SupervisorInfo }>("/auth/login", null, {
      method: "POST",
      body: JSON.stringify({ email, password }),
    }),
  health: () => apiFetch<{ status: string; database: boolean }>("/health", null),
  listTickets: (token: string) => apiFetch<ServiceTicket[]>("/tickets", token),
  getTicketDetail: (token: string, id: string) =>
    apiFetch<TicketDetail>(`/tickets/${id}`, token),
  approveTicket: (token: string, id: string, approved: boolean, note?: string) =>
    apiFetch<ServiceTicket>(`/tickets/${id}/approve`, token, {
      method: "POST",
      body: JSON.stringify({ approved, note }),
    }),
  listQcDisputes: (token: string) =>
    apiFetch<QcReconciliation[]>("/qc/disputes", token),
  fetchQcPhotoUrl: async (token: string, ticketId: string): Promise<string> => {
    const res = await fetch(`${API_BASE}/qc/${ticketId}/photo`, {
      headers: { Authorization: `Bearer ${token}` },
    });
    if (!res.ok) {
      const msg = await res.text();
      throw new Error(msg || `HTTP ${res.status}`);
    }
    const blob = await res.blob();
    return URL.createObjectURL(blob);
  },
  fetchTicketMessagePhoto: async (token: string, ticketId: string, messageId: string) => {
    const response = await fetch(`${API_BASE}/tickets/${ticketId}/messages/${messageId}/photo`, {
      headers: { Authorization: `Bearer ${token}` },
    });
    if (!response.ok) throw new Error("Could not load this equipment photo.");
    return response.blob();
  },
  resolveQcDispute: (
    token: string,
    ticketId: string,
    data: { resolution: "PASSED" | "WAIVED"; reason: string; clear_discrepancy?: boolean }
  ) =>
    apiFetch<{ ok: boolean; ticket_status: string; qc: QcReconciliation }>(
      `/qc/${ticketId}/resolve`,
      token,
      { method: "POST", body: JSON.stringify(data) }
    ),
  listAuditFeed: (token: string) => apiFetch<AuditLog[]>("/audit/feed", token),
  listCustomers: (token: string) => apiFetch<Customer[]>("/customers", token),
  getCustomer: (token: string, id: string) =>
    apiFetch<{ customer: Customer; assets: Asset[]; phone_history: PhoneHistory[] }>(
      `/customers/${id}`,
      token
    ),
  createCustomer: (token: string, data: Partial<Customer>) =>
    apiFetch<Customer>("/customers", token, {
      method: "POST",
      body: JSON.stringify(data),
    }),
  updateCustomer: (token: string, id: string, data: Partial<Customer>) =>
    apiFetch<Customer>(`/customers/${id}`, token, {
      method: "PATCH",
      body: JSON.stringify(data),
    }),
  createAsset: (token: string, customerId: string, data: Partial<Asset>) =>
    apiFetch<Asset>(`/customers/${customerId}/assets`, token, {
      method: "POST",
      body: JSON.stringify(data),
    }),
  listTechnicians: (token: string) =>
    apiFetch<Technician[]>("/technicians", token),
  getTechnician: (token: string, id: string) =>
    apiFetch<{ technician: Technician; phone_history: PhoneHistory[] }>(
      `/technicians/${id}`,
      token
    ),
  updateTechnician: (
    token: string,
    id: string,
    data: {
      name?: string;
      phone?: string;
      preferred_language?: string;
      zone?: string;
      skills?: string[];
    }
  ) =>
    apiFetch<Technician>(`/technicians/${id}`, token, {
      method: "PATCH",
      body: JSON.stringify(data),
    }),
  listVendors: (token: string) => apiFetch<VendorProfile[]>("/vendors", token),
  createVendor: (
    token: string,
    data: {
      vendor_name: string;
      vendor_phone: string;
      vendor_language: string;
      sku: string;
      contracted_rate: number;
      lead_time_hours: number;
    }
  ) =>
    apiFetch<VendorProfile>("/vendors", token, {
      method: "POST",
      body: JSON.stringify(data),
    }),
  getVendor: (token: string, id: string) =>
    apiFetch<{ vendor: VendorProfile; phone_history: PhoneHistory[] }>(
      `/vendors/${id}`,
      token
    ),
  updateVendor: (
    token: string,
    id: string,
    data: { vendor_name?: string; vendor_phone?: string; vendor_language?: string }
  ) =>
    apiFetch<VendorProfile>(`/vendors/${id}`, token, {
      method: "PATCH",
      body: JSON.stringify(data),
    }),
  createTechnician: (
    token: string,
    data: {
      name: string;
      phone: string;
      preferred_language: string;
      skills: string[];
      zone: string;
    }
  ) =>
    apiFetch<Technician>("/technicians", token, {
      method: "POST",
      body: JSON.stringify(data),
    }),
  listParts: (token: string) => apiFetch<PartCatalogItem[]>("/parts", token),
  createPart: (
    token: string,
    data: {
      sku: string;
      part_name: string;
      aliases_text: string;
      category: string;
      stock_qty: number;
      customer_mrp: number;
      contracted_rate?: number;
    }
  ) =>
    apiFetch<PartCatalogItem>("/parts", token, {
      method: "POST",
      body: JSON.stringify(data),
    }),
  listContracts: (token: string) =>
    apiFetch<ContractWithClauses[]>("/contracts", token),
  openContractPdf: async (token: string, id: string) => {
    const res = await fetch(`${API_BASE}/contracts/${id}/pdf`, {
      headers: { Authorization: `Bearer ${token}` },
    });
    if (!res.ok) {
      const msg = await res.text();
      throw new Error(msg || `HTTP ${res.status}`);
    }
    const blob = await res.blob();
    const url = URL.createObjectURL(blob);
    window.open(url, "_blank", "noopener,noreferrer");
  },
  createDigitalAmc: (
    token: string,
    data: {
      contract_no: string;
      customer_id: string;
      start_date: string;
      end_date: string;
      sla_response_hours: number;
      sla_penalty_per_hr: number;
      pm_interval_days: number;
      pdf_base64: string;
    }
  ) =>
    apiFetch<{
      contract: AmcContract;
      clauses_indexed: number;
      used_sie_docling: boolean;
      used_sie_embeddings: boolean;
    }>("/contracts", token, {
      method: "POST",
      body: JSON.stringify(data),
    }),
  ingestContract: (
    token: string,
    amc_contract_id: string,
    raw_text: string
  ) =>
    apiFetch<{ items_indexed: number; clauses_or_sections: string[] }>(
      "/contracts/ingest",
      token,
      {
        method: "POST",
        body: JSON.stringify({
          kind: "amc_contract",
          amc_contract_id,
          raw_text,
        }),
      }
    ),
  listPurchaseOrders: (token: string) =>
    apiFetch<PurchaseOrder[]>("/purchase-orders", token),
  listPmWatchlist: (token: string) =>
    apiFetch<PmWatchlistItem[]>("/assets/pm-watchlist", token),
  logAssetPm: (token: string, assetId: string, summary?: string) =>
    apiFetch<{ ok: boolean; asset_id: string }>(`/assets/${assetId}/log-pm`, token, {
      method: "POST",
      body: JSON.stringify({ summary }),
    }),
  getAiSettings: (token: string) =>
    apiFetch<AiSettings>("/settings/ai", token),
  updateAiSettings: (
    token: string,
    data: {
      llm_base_url?: string;
      llm_model?: string;
      llm_api_key?: string;
      sie_api_key?: string;
    }
  ) =>
    apiFetch<AiSettings>("/settings/ai", token, {
      method: "PATCH",
      body: JSON.stringify(data),
    }),
  getSettingsStatus: (token: string) =>
    apiFetch<SettingsStatus>("/settings/status", token),
  updateWhatsappPolicy: (
    token: string,
    data: { mode: "open_except_failsafe" | "whitelist_locked"; allowed_numbers: string[] }
  ) =>
    apiFetch<SettingsStatus>("/settings/whatsapp-policy", token, {
      method: "PATCH",
      body: JSON.stringify(data),
    }),
  changePassword: (
    token: string,
    current_password: string,
    new_password: string
  ) =>
    apiFetch<{ ok: boolean }>("/auth/change-password", token, {
      method: "POST",
      body: JSON.stringify({ current_password, new_password }),
    }),
};
