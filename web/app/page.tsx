"use client";

import React, { useCallback, useEffect, useState } from "react";
import {
  Activity,
  AlertTriangle,
  CheckCircle2,
  ClipboardCheck,
  Cog,
  FileText,
  HelpCircle,
  LayoutDashboard,
  LogOut,
  Moon,
  RefreshCw,
  Settings,
  ShieldAlert,
  ShieldCheck,
  Sun,
  Users,
  Wrench,
  XCircle,
} from "lucide-react";
import { toast } from "sonner";
import { Button } from "@/components/ui/button";
import { Card, CardContent, CardHeader, CardTitle } from "@/components/ui/card";
import { Badge } from "@/components/ui/badge";
import { Input } from "@/components/ui/input";
import {
  Table,
  TableBody,
  TableCell,
  TableHead,
  TableHeader,
  TableRow,
} from "@/components/ui/table";
import { Dialog, DialogContent, DialogTitle } from "@/components/ui/dialog";
import { ConfidenceBar, CostSplitPills, StatusBadge } from "@/components/badges";
import { TicketDrawer } from "@/components/ticket-drawer";
import { QcMatrix } from "@/components/qc-matrix";
import { ContractsPanel } from "@/components/contracts-panel";
import { DashboardPanel } from "@/components/dashboard-panel";
import {
  api,
  AiSettings,
  Asset,
  AuditLog,
  ContractWithClauses,
  Customer,
  PartCatalogItem,
  PhoneHistory,
  PmWatchlistItem,
  QcReconciliation,
  ServiceTicket,
  SettingsStatus,
  SupervisorInfo,
  Technician,
  TicketDetail,
  VendorProfile,
} from "@/lib/api";
import { GuidedTour, type TourStep } from "@/components/GuidedTour";

type Tab = "dashboard" | "tickets" | "qc" | "customers" | "contracts" | "inventory" | "audit" | "ai_settings";

const TAB_TITLES: Record<Tab, string> = {
  dashboard: "Operations Dashboard",
  tickets: "Service Tickets & HITL Approvals",
  qc: "3-Way QC & Vendor Reconciliation",
  customers: "Customer Profiles & Equipment Assets",
  contracts: "AMC Contracts & Clauses",
  inventory: "Field Technicians & Spare Parts",
  audit: "Live Agent Activity & SIE Telemetry",
  ai_settings: "Settings & AI Configuration",
};

export default function YantraDeskConsole() {
  const [token, setToken] = useState<string | null>(null);
  const [supervisor, setSupervisor] = useState<SupervisorInfo | null>(null);
  const [email, setEmail] = useState("admin@yantradesk.in");
  const [password, setPassword] = useState("admin123");

  const [tab, setTab] = useState<Tab>("dashboard");
  const [inventorySubTab, setInventorySubTab] = useState<"technicians" | "vendors" | "parts">("technicians");
  const [techZoneFilter, setTechZoneFilter] = useState<string>("ALL");
  const [tourOpen, setTourOpen] = useState(false);
  const [darkMode, setDarkMode] = useState(false);
  const [autoRefresh, setAutoRefresh] = useState(true);
  const [loading, setLoading] = useState(false);

  const [tickets, setTickets] = useState<ServiceTicket[]>([]);
  const [disputes, setDisputes] = useState<QcReconciliation[]>([]);
  const [customers, setCustomers] = useState<Customer[]>([]);
  const [contracts, setContracts] = useState<ContractWithClauses[]>([]);
  const [auditFeed, setAuditFeed] = useState<AuditLog[]>([]);
  const [technicians, setTechnicians] = useState<Technician[]>([]);
  const [vendors, setVendors] = useState<VendorProfile[]>([]);
  const [parts, setParts] = useState<PartCatalogItem[]>([]);
  const [pmWatchlist, setPmWatchlist] = useState<PmWatchlistItem[]>([]);
  const [settingsSubTab, setSettingsSubTab] = useState<"ai" | "security">("ai");
  const [settingsStatus, setSettingsStatus] = useState<SettingsStatus | null>(null);
  const [waPolicyForm, setWaPolicyForm] = useState<{
    mode: "open_except_failsafe" | "whitelist_locked";
    numbersText: string;
    dirty: boolean;
  }>({ mode: "open_except_failsafe", numbersText: "", dirty: false });
  const [pwdForm, setPwdForm] = useState({ current: "", next: "", confirm: "" });
  const [aiSettings, setAiSettings] = useState<AiSettings | null>(null);
  const [aiForm, setAiForm] = useState({
    llm_base_url: "https://generativelanguage.googleapis.com/v1beta/openai",
    llm_model: "gemini-2.5-flash",
    llm_api_key: "",
    sie_api_key: "",
  });

  const [selectedTicket, setSelectedTicket] = useState<TicketDetail | null>(null);
  const [selectedCustomer, setSelectedCustomer] = useState<{
    customer: Customer;
    assets: Asset[];
    phone_history: PhoneHistory[];
  } | null>(null);
  const [selectedTech, setSelectedTech] = useState<{
    technician: Technician;
    phone_history: PhoneHistory[];
  } | null>(null);
  const [selectedVendor, setSelectedVendor] = useState<{
    vendor: VendorProfile;
    phone_history: PhoneHistory[];
  } | null>(null);
  const [photoPreview, setPhotoPreview] = useState<{
    ticketId: string;
    url: string;
  } | null>(null);

  const [newCust, setNewCust] = useState({
    name: "",
    company_name: "",
    phone: "",
    preferred_language: "hi",
    site_address: "",
    credit_limit: "100000",
  });
  const [newAsset, setNewAsset] = useState({
    serial_no: "",
    model_code: "",
    equipment_type: "Chiller",
    install_date: "2026-01-01",
  });
  const [newPart, setNewPart] = useState({
    sku: "",
    part_name: "",
    aliases_text: "",
    category: "Mechanical",
    stock_qty: "5",
    customer_mrp: "2500",
    contracted_rate: "1900",
  });
  const [newTech, setNewTech] = useState({
    name: "",
    phone: "",
    preferred_language: "hi",
    zone: "",
    skills: "Chiller, HVAC",
  });
  const [newVendor, setNewVendor] = useState({
    vendor_name: "",
    vendor_phone: "",
    vendor_language: "hi",
    sku: "SKU-RLY-440",
    contracted_rate: "3100",
    lead_time_hours: "4",
  });
  const [editCredit, setEditCredit] = useState("");
  const [editCustPhone, setEditCustPhone] = useState("");
  const [editCustLang, setEditCustLang] = useState("hi");
  const [editTechForm, setEditTechForm] = useState({
    name: "",
    phone: "",
    zone: "",
    preferred_language: "hi",
    skills: "",
  });
  const [editVendorForm, setEditVendorForm] = useState({ vendor_name: "", vendor_phone: "", vendor_language: "hi" });

  useEffect(() => {
    const saved = localStorage.getItem("yd_token");
    const savedSup = localStorage.getItem("yd_sup");
    const savedTheme = localStorage.getItem("yd_theme");
    if (saved) setToken(saved);
    if (savedSup) setSupervisor(JSON.parse(savedSup));
    if (savedTheme === "dark") {
      setDarkMode(true);
      document.documentElement.classList.add("dark");
    }
    if (saved && !localStorage.getItem("yd_tour_done")) {
      setTourOpen(true);
    }
  }, []);

  function closeTour() {
    setTourOpen(false);
    localStorage.setItem("yd_tour_done", "1");
  }

  function toggleTheme() {
    const next = !darkMode;
    setDarkMode(next);
    document.documentElement.classList.toggle("dark", next);
    localStorage.setItem("yd_theme", next ? "dark" : "light");
  }

  const refreshAll = useCallback(async () => {
    if (!token) return;
    setLoading(true);
    try {
      const [t, d, c, ct, a, tech, vend, p, ai, pm, cfg] = await Promise.all([
        api.listTickets(token),
        api.listQcDisputes(token),
        api.listCustomers(token),
        api.listContracts(token),
        api.listAuditFeed(token),
        api.listTechnicians(token),
        api.listVendors(token),
        api.listParts(token),
        api.getAiSettings(token).catch(() => null),
        api.listPmWatchlist(token).catch(() => [] as PmWatchlistItem[]),
        api.getSettingsStatus(token).catch(() => null),
      ]);
      setTickets(t);
      setDisputes(d);
      setCustomers(c);
      setContracts(ct);
      setAuditFeed(a);
      setTechnicians(tech);
      setVendors(vend);
      setParts(p);
      setPmWatchlist(pm);
      if (cfg) {
        setSettingsStatus(cfg);
        setWaPolicyForm((prev) =>
          prev.dirty
            ? prev
            : {
                mode:
                  cfg.whatsapp_whitelist_mode === "whitelist_locked"
                    ? "whitelist_locked"
                    : "open_except_failsafe",
                numbersText: (cfg.whatsapp_allowed_numbers || []).join(", "),
                dirty: false,
              }
        );
      }
      if (ai) {
        setAiSettings(ai);
        setAiForm((prev) => ({
          ...prev,
          llm_base_url: ai.llm_base_url,
          llm_model: ai.llm_model,
        }));
      }
    } catch (err: unknown) {
      toast.error(err instanceof Error ? err.message : "Failed to sync data");
    } finally {
      setLoading(false);
    }
  }, [token]);

  useEffect(() => {
    if (!token) return;
    refreshAll();
    if (!autoRefresh) return;
    const id = setInterval(refreshAll, 5000);
    return () => clearInterval(id);
  }, [token, autoRefresh, refreshAll]);

  async function handleLogPm(assetId: string, serialNo: string) {
    if (!token) return;
    try {
      await api.logAssetPm(token, assetId);
      toast.success(`Preventive Maintenance logged for ${serialNo}`);
      await refreshAll();
    } catch (err: unknown) {
      toast.error(err instanceof Error ? err.message : "Failed to log PM");
    }
  }

  async function handlePreviewQcPhoto(ticketId: string) {
    if (!token) return;
    try {
      const url = await api.fetchQcPhotoUrl(token, ticketId);
      setPhotoPreview((prev) => {
        if (prev?.url) URL.revokeObjectURL(prev.url);
        return { ticketId, url };
      });
    } catch (err: unknown) {
      toast.error(err instanceof Error ? err.message : "Failed to load old-part photo");
    }
  }

  function closePhotoPreview() {
    setPhotoPreview((prev) => {
      if (prev?.url) URL.revokeObjectURL(prev.url);
      return null;
    });
  }

  async function handleResolveQc(
    ticketId: string,
    resolution: "PASSED" | "WAIVED",
    reason: string
  ) {
    if (!token) return;
    try {
      await api.resolveQcDispute(token, ticketId, {
        resolution,
        reason,
        clear_discrepancy: true,
      });
      toast.success(`QC dispute for ${ticketId} marked ${resolution} & ticket closed`);
      await refreshAll();
    } catch (err: unknown) {
      toast.error(err instanceof Error ? err.message : "Failed to resolve QC dispute");
    }
  }

  async function handleChangePassword(e: React.FormEvent) {
    e.preventDefault();
    if (!token) return;
    if (pwdForm.next.length < 6) {
      toast.error("New password must be at least 6 characters");
      return;
    }
    if (pwdForm.next !== pwdForm.confirm) {
      toast.error("New passwords do not match");
      return;
    }
    try {
      await api.changePassword(token, pwdForm.current, pwdForm.next);
      toast.success("Supervisor password updated");
      setPwdForm({ current: "", next: "", confirm: "" });
    } catch (err: unknown) {
      toast.error(err instanceof Error ? err.message : "Password update failed");
    }
  }

  async function handleSaveWhatsappPolicy(e: React.FormEvent) {
    e.preventDefault();
    if (!token) return;
    try {
      const allowed_numbers = waPolicyForm.numbersText
        .split(",")
        .map((s) => s.trim())
        .filter(Boolean);
      const updated = await api.updateWhatsappPolicy(token, {
        mode: waPolicyForm.mode,
        allowed_numbers,
      });
      setSettingsStatus(updated);
      setWaPolicyForm({
        mode:
          updated.whatsapp_whitelist_mode === "whitelist_locked"
            ? "whitelist_locked"
            : "open_except_failsafe",
        numbersText: (updated.whatsapp_allowed_numbers || []).join(", "),
        dirty: false,
      });
      toast.success(
        updated.whatsapp_whitelist_mode === "open_except_failsafe"
          ? "Safe-mode disabled: Prod/Open active (blocks +9100000... demo numbers)"
          : `Strict whitelist active (${updated.whatsapp_allowed_count} numbers)`
      );
    } catch (err: unknown) {
      toast.error(err instanceof Error ? err.message : "Failed to update WhatsApp policy");
    }
  }

  async function handleSaveAiSettings(e: React.FormEvent) {
    e.preventDefault();
    if (!token) return;
    try {
      const updated = await api.updateAiSettings(token, {
        llm_base_url: aiForm.llm_base_url,
        llm_model: aiForm.llm_model,
        llm_api_key: aiForm.llm_api_key || undefined,
        sie_api_key: aiForm.sie_api_key || undefined,
      });
      setAiSettings(updated);
      setAiForm((prev) => ({ ...prev, llm_api_key: "", sie_api_key: "" }));
      toast.success(`AI Model updated to ${updated.llm_model} (live, no restart needed)`);
    } catch (err: unknown) {
      toast.error(err instanceof Error ? err.message : "Failed to save AI settings");
    }
  }

  async function handleLogin(e: React.FormEvent) {
    e.preventDefault();
    try {
      const res = await api.login(email, password);
      localStorage.setItem("yd_token", res.token);
      localStorage.setItem("yd_sup", JSON.stringify(res.supervisor));
      setToken(res.token);
      setSupervisor(res.supervisor);
      toast.success(`Welcome back, ${res.supervisor.name}`);
    } catch (err: unknown) {
      toast.error(err instanceof Error ? err.message : "Invalid credentials");
    }
  }

  function handleLogout() {
    localStorage.removeItem("yd_token");
    localStorage.removeItem("yd_sup");
    setToken(null);
    setSupervisor(null);
  }

  async function handleApprove(ticketId: string, approved: boolean) {
    if (!token) return;
    try {
      await api.approveTicket(
        token,
        ticketId,
        approved,
        approved ? "Approved via Supervisor Console" : "Rejected via Supervisor Console"
      );
      toast.success(
        approved
          ? `Ticket ${ticketId} approved & dispatched`
          : `Ticket ${ticketId} rejected`
      );
      await refreshAll();
      if (selectedTicket?.ticket.id === ticketId) {
        setSelectedTicket(await api.getTicketDetail(token, ticketId));
      }
    } catch (err: unknown) {
      toast.error(err instanceof Error ? err.message : "Approval failed");
    }
  }

  async function openTicket(id: string) {
    if (!token) return;
    try {
      setSelectedTicket(await api.getTicketDetail(token, id));
    } catch (err: unknown) {
      toast.error(err instanceof Error ? err.message : "Failed to load ticket");
    }
  }

  async function openCustomer(id: string) {
    if (!token) return;
    try {
      const detail = await api.getCustomer(token, id);
      setSelectedCustomer(detail);
      setEditCredit(String(detail.customer.credit_limit));
      setEditCustPhone(detail.customer.phone);
      setEditCustLang(detail.customer.preferred_language);
    } catch (err: unknown) {
      toast.error(err instanceof Error ? err.message : "Failed to load customer");
    }
  }

  async function openTech(id: string) {
    if (!token) return;
    try {
      const detail = await api.getTechnician(token, id);
      setSelectedTech(detail);
      let parsedSkills = detail.technician.skills_json || "";
      try {
        const arr = JSON.parse(detail.technician.skills_json);
        if (Array.isArray(arr)) parsedSkills = arr.join(", ");
      } catch {
        // keep raw text fallback if not JSON array
      }
      setEditTechForm({
        name: detail.technician.name,
        phone: detail.technician.phone,
        zone: detail.technician.zone,
        preferred_language: detail.technician.preferred_language,
        skills: parsedSkills,
      });
    } catch (err: unknown) {
      toast.error(err instanceof Error ? err.message : "Failed to load technician");
    }
  }

  async function openVendor(id: string) {
    if (!token) return;
    try {
      const detail = await api.getVendor(token, id);
      setSelectedVendor(detail);
      setEditVendorForm({
        vendor_name: detail.vendor.vendor_name,
        vendor_phone: detail.vendor.vendor_phone,
        vendor_language: detail.vendor.vendor_language,
      });
    } catch (err: unknown) {
      toast.error(err instanceof Error ? err.message : "Failed to load vendor");
    }
  }

  async function handleCreateCustomer(e: React.FormEvent) {
    e.preventDefault();
    if (!token) return;
    try {
      await api.createCustomer(token, {
        ...newCust,
        credit_limit: Number(newCust.credit_limit) || 0,
      });
      toast.success(`Customer ${newCust.company_name} created`);
      setNewCust({
        name: "",
        company_name: "",
        phone: "",
        preferred_language: "hi",
        site_address: "",
        credit_limit: "100000",
      });
      await refreshAll();
    } catch (err: unknown) {
      toast.error(err instanceof Error ? err.message : "Create customer failed");
    }
  }

  async function handleUpdateCustomerProfile(e: React.FormEvent) {
    e.preventDefault();
    if (!token || !selectedCustomer) return;
    try {
      await api.updateCustomer(token, selectedCustomer.customer.id, {
        credit_limit: Number(editCredit) || 0,
        phone: editCustPhone,
        preferred_language: editCustLang,
      });
      toast.success("Customer profile updated & phone history preserved");
      await openCustomer(selectedCustomer.customer.id);
      await refreshAll();
    } catch (err: unknown) {
      toast.error(err instanceof Error ? err.message : "Update failed");
    }
  }

  async function handleUpdateTech(e: React.FormEvent) {
    e.preventDefault();
    if (!token || !selectedTech) return;
    try {
      const skills = editTechForm.skills
        .split(",")
        .map((s) => s.trim())
        .filter(Boolean);
      await api.updateTechnician(token, selectedTech.technician.id, {
        name: editTechForm.name,
        phone: editTechForm.phone,
        zone: editTechForm.zone,
        preferred_language: editTechForm.preferred_language,
        skills,
      });
      toast.success("Technician updated & phone history preserved");
      setSelectedTech(null);
      await refreshAll();
    } catch (err: unknown) {
      toast.error(err instanceof Error ? err.message : "Update technician failed");
    }
  }

  async function handleUpdateVendor(e: React.FormEvent) {
    e.preventDefault();
    if (!token || !selectedVendor) return;
    try {
      await api.updateVendor(token, selectedVendor.vendor.vendor_id, editVendorForm);
      toast.success("Vendor updated & phone history preserved");
      setSelectedVendor(null);
      await refreshAll();
    } catch (err: unknown) {
      toast.error(err instanceof Error ? err.message : "Update vendor failed");
    }
  }

  async function handleAddAsset(e: React.FormEvent) {
    e.preventDefault();
    if (!token || !selectedCustomer) return;
    try {
      await api.createAsset(token, selectedCustomer.customer.id, newAsset);
      toast.success(`Asset ${newAsset.serial_no} attached`);
      setNewAsset({
        serial_no: "",
        model_code: "",
        equipment_type: "Chiller",
        install_date: "2026-01-01",
      });
      await openCustomer(selectedCustomer.customer.id);
    } catch (err: unknown) {
      toast.error(err instanceof Error ? err.message : "Attach asset failed");
    }
  }

  async function handleCreatePart(e: React.FormEvent) {
    e.preventDefault();
    if (!token) return;
    try {
      await api.createPart(token, {
        sku: newPart.sku,
        part_name: newPart.part_name,
        aliases_text: newPart.aliases_text,
        category: newPart.category,
        stock_qty: Number(newPart.stock_qty) || 0,
        customer_mrp: Number(newPart.customer_mrp) || 0,
        contracted_rate: newPart.contracted_rate
          ? Number(newPart.contracted_rate)
          : undefined,
      });
      toast.success(`Spare part ${newPart.sku} added to catalog & rate card`);
      setNewPart({
        sku: "",
        part_name: "",
        aliases_text: "",
        category: "Mechanical",
        stock_qty: "5",
        customer_mrp: "2500",
        contracted_rate: "1900",
      });
      await refreshAll();
    } catch (err: unknown) {
      toast.error(err instanceof Error ? err.message : "Add part failed");
    }
  }

  async function handleCreateTech(e: React.FormEvent) {
    e.preventDefault();
    if (!token) return;
    try {
      const skills = newTech.skills
        .split(",")
        .map((s) => s.trim())
        .filter(Boolean);
      await api.createTechnician(token, {
        name: newTech.name,
        phone: newTech.phone,
        preferred_language: newTech.preferred_language,
        zone: newTech.zone,
        skills,
      });
      toast.success(`Technician ${newTech.name} added`);
      setNewTech({
        name: "",
        phone: "",
        preferred_language: "hi",
        zone: "",
        skills: "Chiller, HVAC",
      });
      await refreshAll();
    } catch (err: unknown) {
      toast.error(err instanceof Error ? err.message : "Add technician failed");
    }
  }

  async function handleCreateVendor(e: React.FormEvent) {
    e.preventDefault();
    if (!token) return;
    try {
      await api.createVendor(token, {
        vendor_name: newVendor.vendor_name,
        vendor_phone: newVendor.vendor_phone,
        vendor_language: newVendor.vendor_language,
        sku: newVendor.sku,
        contracted_rate: Number(newVendor.contracted_rate) || 0,
        lead_time_hours: Number(newVendor.lead_time_hours) || 24,
      });
      toast.success(`Vendor ${newVendor.vendor_name} added`);
      setNewVendor({
        vendor_name: "",
        vendor_phone: "",
        vendor_language: "hi",
        sku: parts[0]?.sku || "SKU-RLY-440",
        contracted_rate: "3100",
        lead_time_hours: "4",
      });
      await refreshAll();
    } catch (err: unknown) {
      toast.error(err instanceof Error ? err.message : "Add vendor failed");
    }
  }

  if (!token) {
    return (
      <div className="min-h-screen flex items-center justify-center p-6 bg-slate-50 dark:bg-[#0b1120]">
        <Card className="w-full max-w-md shadow-xl">
          <CardHeader className="space-y-3">
            <div className="flex items-center justify-between">
              <div className="flex items-center gap-3">
                <div className="p-2.5 rounded-xl bg-amber-500/10 border border-amber-500/30">
                  <Cog className="w-7 h-7 text-amber-500 dark:text-amber-400" />
                </div>
                <div>
                  <CardTitle className="text-xl">YantraDesk Console</CardTitle>
                  <p className="text-sm text-slate-500 dark:text-slate-400 mt-0.5">
                    Supervisor Approvals · 3-Way Vendor QC · Agent Audit
                  </p>
                </div>
              </div>
              <Button variant="ghost" size="sm" onClick={toggleTheme} type="button">
                {darkMode ? <Sun className="w-4 h-4" /> : <Moon className="w-4 h-4" />}
              </Button>
            </div>
          </CardHeader>
          <CardContent>
            <form onSubmit={handleLogin} className="space-y-4">
              <label className="block text-sm font-medium text-slate-700 dark:text-slate-300 space-y-1.5">
                <span>Supervisor Email</span>
                <Input
                  type="email"
                  value={email}
                  onChange={(e) => setEmail(e.target.value)}
                  required
                />
              </label>
              <label className="block text-sm font-medium text-slate-700 dark:text-slate-300 space-y-1.5">
                <span>Password</span>
                <Input
                  type="password"
                  value={password}
                  onChange={(e) => setPassword(e.target.value)}
                  required
                />
              </label>
              <Button type="submit" size="lg" className="w-full">
                Sign In as Supervisor
              </Button>
            </form>
          </CardContent>
        </Card>
      </div>
    );
  }

  const pendingApprovals = tickets.filter((t) => t.status === "AWAITING_APPROVAL");

  const tourSteps: TourStep[] = [
    {
      id: "dashboard",
      selector: '[data-tour="dashboard"]',
      navSelector: '[data-tour="nav-dashboard"]',
      title: "Operations Dashboard",
      badge: "Overview",
      description:
        "Monitor live service tickets, Human-in-the-Loop (HITL) holds, blocked vendor overbilling, and SIE Guard telemetry at a glance.",
      actionTip: "Click Inspect on any pending ticket or switch tabs from the KPI summary.",
      onEnter: () => setTab("dashboard"),
    },
    {
      id: "tickets",
      selector: '[data-tour="tickets"]',
      navSelector: '[data-tour="nav-tickets"]',
      title: "Tickets & HITL Approvals",
      badge: "HITL Gate",
      description:
        "Out-of-warranty or PM-voided jobs pause in AWAITING_APPROVAL. Approve/Reject quotes here or click Inspect to view WhatsApp threads and SIE timelines.",
      actionTip: "Click Inspect on any row to see bilingual WhatsApp bubbles and Guard PASS badges.",
      onEnter: () => setTab("tickets"),
    },
    {
      id: "qc",
      selector: '[data-tour="qc"]',
      navSelector: '[data-tour="nav-qc"]',
      title: "3-Way QC Matrix",
      badge: "Fraud Hold",
      description:
        "Cross-checks Approved Qty vs. Technician Consumed + Photo Proof vs. Vendor Invoice & Contracted Rate Card, freezing mismatched payouts.",
      actionTip: "Compare Approved vs. Tech Consumed vs. Vendor Billed to spot blocked ₹5,300 variance.",
      onEnter: () => setTab("qc"),
    },
    {
      id: "customers",
      selector: '[data-tour="customers"]',
      navSelector: '[data-tour="nav-customers"]',
      title: "Customers, Assets & Fail-Safe Numbers",
      badge: "Audit",
      description:
        "Manage B2B accounts, attach custom equipment types, and edit fail-safe demo phone numbers for live WhatsApp testing while preserving phone_history.",
      actionTip: "Click Manage / Assets on any customer to edit their WhatsApp number or add equipment.",
      onEnter: () => setTab("customers"),
    },
    {
      id: "contracts",
      selector: '[data-tour="contracts"]',
      navSelector: '[data-tour="nav-contracts"]',
      title: "Digital AMC & PDF Gate",
      badge: "docling",
      description:
        "Upload a required signed AMC PDF to index coverage & PM clauses via SIE docling + BAAI/bge-m3. Non-AMC PDFs are automatically rejected.",
      actionTip: "Upload a valid AMC PDF on the right — unrelated PDFs are blocked before indexing.",
      onEnter: () => setTab("contracts"),
    },
    {
      id: "inventory",
      selector: '[data-tour="inventory"]',
      navSelector: '[data-tour="nav-inventory"]',
      title: "Techs, Vendors & Spare Parts",
      badge: "Catalog",
      description:
        "Switch between Field Technicians, Spare-Parts Vendors (with contracted SKU rates), and the Spare Parts Catalog using the sub-tabs.",
      actionTip: "Use the 3 sub-tabs to add custom technicians, vendors, or spare parts.",
      onEnter: () => {
        setTab("inventory");
        setInventorySubTab("technicians");
      },
    },
    {
      id: "audit",
      selector: '[data-tour="audit"]',
      navSelector: '[data-tour="nav-audit"]',
      title: "Live Agent Audit Feed",
      badge: "SIE + Guard",
      description:
        "Inspect every SIE model call (Qwen3.5-4B, Qwen3-Reranker-0.6B, Qwen3Guard-Gen-4B), confidence score, and PASS/BLOCK verdict.",
      actionTip: "Scroll down to trace every model call, rule evaluation, and Guard verdict.",
      onEnter: () => setTab("audit"),
    },
    {
      id: "header",
      selector: '[data-tour="header-controls"]',
      title: "Live Poll, Theme & Replay",
      badge: "Controls",
      description:
        "Toggle 5-second live polling, switch Light/Dark mode, or replay this Guided Tour anytime from the top bar.",
      actionTip: "Use ← / → arrow keys or click Guided Tour anytime to replay.",
      onEnter: () => setTab("dashboard"),
    },
  ];

  return (
    <div className="min-h-screen flex bg-slate-50 dark:bg-[#0b1120]">
      {/* Left Sidebar */}
      <aside className="w-72 shrink-0 border-r border-slate-200 bg-white dark:border-slate-800/90 dark:bg-slate-950/70 flex flex-col justify-between p-5">
        <div>
          <div className="flex items-center gap-3 px-2 pt-2 pb-6 mb-6 border-b border-slate-200 dark:border-slate-800/70">
            <Cog className="w-7 h-7 text-amber-500 dark:text-amber-400" />
            <div>
              <div className="font-bold text-lg text-slate-900 dark:text-white leading-none">
                YantraDesk
              </div>
              <div className="text-xs text-emerald-600 dark:text-emerald-400 mt-1">
                Operations &amp; QC
              </div>
            </div>
          </div>

          <nav className="space-y-1.5">
            <SideBtn
              active={tab === "dashboard"}
              onClick={() => setTab("dashboard")}
              icon={<LayoutDashboard className="w-4 h-4" />}
              dataTour="nav-dashboard"
            >
              Dashboard
            </SideBtn>
            <SideBtn
              active={tab === "tickets"}
              onClick={() => setTab("tickets")}
              icon={<ClipboardCheck className="w-4 h-4" />}
              badge={pendingApprovals.length > 0 ? pendingApprovals.length : undefined}
              dataTour="nav-tickets"
            >
              Tickets &amp; Approvals
            </SideBtn>
            <SideBtn
              active={tab === "qc"}
              onClick={() => setTab("qc")}
              icon={<AlertTriangle className="w-4 h-4" />}
              badge={disputes.length > 0 ? disputes.length : undefined}
              badgeVariant="rose"
              dataTour="nav-qc"
            >
              3-Way QC Matrix
            </SideBtn>
            <SideBtn
              active={tab === "customers"}
              onClick={() => setTab("customers")}
              icon={<Users className="w-4 h-4" />}
              dataTour="nav-customers"
            >
              Customers &amp; Assets
            </SideBtn>
            <SideBtn
              active={tab === "contracts"}
              onClick={() => setTab("contracts")}
              icon={<FileText className="w-4 h-4" />}
              dataTour="nav-contracts"
            >
              AMC Contracts
            </SideBtn>
            <SideBtn
              active={tab === "inventory"}
              onClick={() => setTab("inventory")}
              icon={<Wrench className="w-4 h-4" />}
              dataTour="nav-inventory"
            >
              Techs &amp; Parts
            </SideBtn>
            <SideBtn
              active={tab === "audit"}
              onClick={() => setTab("audit")}
              icon={<Activity className="w-4 h-4" />}
              dataTour="nav-audit"
            >
              Live Agent Feed
            </SideBtn>
            <SideBtn
              active={tab === "ai_settings"}
              onClick={() => setTab("ai_settings")}
              icon={<Settings className="w-4 h-4" />}
            >
              Settings &amp; AI
            </SideBtn>
          </nav>
        </div>

        <div className="space-y-3 pt-4 border-t border-slate-200 dark:border-slate-800/80 text-xs">
          <div className="px-2 text-slate-600 dark:text-slate-400 truncate">
            {supervisor?.name}
          </div>
          <Button
            variant="secondary"
            size="sm"
            className="w-full justify-start"
            onClick={handleLogout}
          >
            <LogOut className="w-3.5 h-3.5" /> Logout
          </Button>
        </div>
      </aside>

      {/* Main Area */}
      <div className="flex-1 flex flex-col min-w-0">
        {/* Top Bar */}
        <header className="border-b border-slate-200 bg-white/80 dark:border-slate-800/90 dark:bg-slate-900/50 backdrop-blur px-6 py-4 flex items-center justify-between">
          <h1 className="text-lg font-semibold text-slate-900 dark:text-white">
            {TAB_TITLES[tab]}
          </h1>

          <div className="flex items-center gap-4 text-sm" data-tour="header-controls">
            <label className="flex items-center gap-1.5 text-slate-600 dark:text-slate-300 cursor-pointer">
              <input
                type="checkbox"
                checked={autoRefresh}
                onChange={(e) => setAutoRefresh(e.target.checked)}
                className="accent-amber-500"
              />
              Live Poll (5s)
            </label>
            <Button variant="secondary" size="sm" onClick={toggleTheme}>
              {darkMode ? <Sun className="w-3.5 h-3.5" /> : <Moon className="w-3.5 h-3.5" />}
              {darkMode ? "Light" : "Dark"}
            </Button>
            <Button variant="secondary" size="sm" onClick={() => setTourOpen(true)} type="button">
              <HelpCircle className="w-3.5 h-3.5" />
              Guided Tour
            </Button>
            <Button variant="secondary" size="sm" onClick={refreshAll}>
              <RefreshCw
                className={`w-3.5 h-3.5 ${loading ? "animate-spin" : ""}`}
              />
              Refresh
            </Button>
          </div>
        </header>

        <main className="flex-1 p-6 space-y-6 overflow-y-auto">
          {tab === "dashboard" && (
            <div data-tour="dashboard">
              <DashboardPanel
                tickets={tickets}
                disputes={disputes}
                customers={customers}
                auditFeed={auditFeed}
                technicians={technicians}
                contracts={contracts}
                pmWatchlist={pmWatchlist}
                onNavigate={(nextTab) => setTab(nextTab)}
                onInspectTicket={openTicket}
                onInspectCustomer={openCustomer}
              />
            </div>
          )}

          {tab === "tickets" && (
            <Card data-tour="tickets">
              <CardHeader>
                <CardTitle>
                  Service Tickets &amp; Human-in-the-Loop Approvals
                </CardTitle>
              </CardHeader>
              <CardContent className="p-0">
                <Table>
                  <TableHeader>
                    <TableRow>
                      <TableHead>Ticket</TableHead>
                      <TableHead>Status</TableHead>
                      <TableHead>Severity</TableHead>
                      <TableHead>Warranty Rule</TableHead>
                      <TableHead>Cost Split</TableHead>
                      <TableHead>Actions</TableHead>
                    </TableRow>
                  </TableHeader>
                  <TableBody>
                    {tickets.length === 0 && (
                      <TableRow>
                        <TableCell
                          colSpan={6}
                          className="py-10 text-center text-slate-500"
                        >
                          No tickets yet. Send a WhatsApp message via Baileys or run{" "}
                          <code>.\scripts\verify_5_cases.ps1</code>.
                        </TableCell>
                      </TableRow>
                    )}
                    {tickets.map((t) => (
                      <TableRow key={t.id}>
                        <TableCell className="font-mono text-xs font-semibold text-amber-700 dark:text-amber-300">
                          {t.id}
                        </TableCell>
                        <TableCell>
                          <StatusBadge status={t.status} />
                        </TableCell>
                        <TableCell>
                          <Badge
                            variant={
                              t.severity === "P1_SLA_RISK" ? "rose" : "default"
                            }
                          >
                            {t.severity}
                          </Badge>
                        </TableCell>
                        <TableCell className="text-xs font-medium text-slate-700 dark:text-slate-300">
                          {t.warranty_decision || "—"}
                        </TableCell>
                        <TableCell>
                          <CostSplitPills jsonStr={t.cost_split_json} />
                        </TableCell>
                        <TableCell className="flex items-center gap-2">
                          <Button
                            variant="secondary"
                            size="sm"
                            onClick={() => openTicket(t.id)}
                          >
                            Inspect
                          </Button>
                          {t.status === "AWAITING_APPROVAL" && (
                            <>
                              <Button
                                variant="success"
                                size="sm"
                                onClick={() => handleApprove(t.id, true)}
                              >
                                <CheckCircle2 className="w-3.5 h-3.5" /> Approve
                              </Button>
                              <Button
                                variant="destructive"
                                size="sm"
                                onClick={() => handleApprove(t.id, false)}
                              >
                                <XCircle className="w-3.5 h-3.5" /> Reject
                              </Button>
                            </>
                          )}
                        </TableCell>
                      </TableRow>
                    ))}
                  </TableBody>
                </Table>
              </CardContent>
            </Card>
          )}

          {tab === "qc" && (
            <div data-tour="qc">
              <QcMatrix
                disputes={disputes}
                tickets={tickets}
                onResolve={handleResolveQc}
                onInspectTicket={(id) => openTicket(id)}
                onPreviewPhoto={handlePreviewQcPhoto}
              />
            </div>
          )}

          {tab === "customers" && (
            <div className="space-y-6" data-tour="customers">
              <div className="grid lg:grid-cols-3 gap-6">
              <Card className="lg:col-span-2">
                <CardHeader>
                  <CardTitle>Customer Profiles &amp; Equipment Assets</CardTitle>
                </CardHeader>
                <CardContent className="p-0 divide-y divide-slate-200 dark:divide-slate-800/80">
                  {customers.map((c) => (
                    <div
                      key={c.id}
                      className="p-4 flex items-center justify-between hover:bg-slate-50 dark:hover:bg-slate-800/30"
                    >
                      <div>
                        <div className="font-semibold text-sm text-slate-900 dark:text-white">
                          {c.company_name}{" "}
                          <span className="text-xs font-mono text-slate-500 dark:text-slate-400">
                            ({c.id})
                          </span>
                        </div>
                        <div className="text-xs text-slate-600 dark:text-slate-400 mt-0.5">
                          {c.name} · {c.phone} · Lang:{" "}
                          <span className="uppercase font-semibold text-slate-900 dark:text-slate-200">
                            {c.preferred_language}
                          </span>{" "}
                          · Credit: ₹{c.credit_limit.toLocaleString()}
                        </div>
                      </div>
                      <Button
                        variant="secondary"
                        size="sm"
                        onClick={() => openCustomer(c.id)}
                      >
                        Manage / Assets
                      </Button>
                    </div>
                  ))}
                </CardContent>
              </Card>

              <Card className="h-fit">
                <CardHeader>
                  <CardTitle>+ Prepare Customer Profile</CardTitle>
                </CardHeader>
                <CardContent>
                  <form onSubmit={handleCreateCustomer} className="space-y-3">
                    <Input
                      placeholder="Contact Name"
                      value={newCust.name}
                      onChange={(e) =>
                        setNewCust({ ...newCust, name: e.target.value })
                      }
                      required
                    />
                    <Input
                      placeholder="Company Name"
                      value={newCust.company_name}
                      onChange={(e) =>
                        setNewCust({ ...newCust, company_name: e.target.value })
                      }
                      required
                    />
                    <Input
                      placeholder="WhatsApp Phone (+91...)"
                      value={newCust.phone}
                      onChange={(e) =>
                        setNewCust({ ...newCust, phone: e.target.value })
                      }
                      required
                    />
                    <select
                      value={newCust.preferred_language}
                      onChange={(e) =>
                        setNewCust({
                          ...newCust,
                          preferred_language: e.target.value,
                        })
                      }
                      className="w-full h-10 rounded-lg border border-slate-300 bg-white px-3 text-sm text-slate-900 dark:border-slate-700 dark:bg-slate-950 dark:text-white"
                    >
                      <option value="hi">Hindi (hi)</option>
                      <option value="mr">Marathi (mr)</option>
                      <option value="en">English (en)</option>
                    </select>
                    <Input
                      placeholder="Site Address"
                      value={newCust.site_address}
                      onChange={(e) =>
                        setNewCust({ ...newCust, site_address: e.target.value })
                      }
                      required
                    />
                    <Input
                      type="number"
                      placeholder="Credit Limit (INR)"
                      value={newCust.credit_limit}
                      onChange={(e) =>
                        setNewCust({ ...newCust, credit_limit: e.target.value })
                      }
                    />
                    <Button type="submit" className="w-full">
                      Create Customer
                    </Button>
                  </form>
                </CardContent>
              </Card>
              </div>

              <Card>
                <CardHeader className="flex flex-row flex-wrap items-center justify-between gap-2">
                  <div>
                    <CardTitle>Preventive Maintenance (PM) Alert &amp; Overdue Watchlist</CardTitle>
                    <p className="text-xs text-slate-500 dark:text-slate-400 mt-0.5">
                      Assets overdue or due within 15 days risk <code>VOID_PM_SKIPPED</code> on breakdown.
                    </p>
                  </div>
                  <div className="flex items-center gap-2">
                    <Badge variant="rose">
                      {pmWatchlist.filter((i) => i.pm_status === "OVERDUE").length} Overdue
                    </Badge>
                    <Badge variant="amber">
                      {pmWatchlist.filter((i) => i.pm_status === "DUE_SOON").length} Due Soon
                    </Badge>
                    <Badge variant="emerald">
                      {pmWatchlist.filter((i) => i.pm_status === "COMPLIANT").length} Compliant
                    </Badge>
                  </div>
                </CardHeader>
                <CardContent className="p-0">
                  <Table>
                    <TableHeader>
                      <TableRow>
                        <TableHead>Asset</TableHead>
                        <TableHead>Customer</TableHead>
                        <TableHead>AMC / Interval</TableHead>
                        <TableHead>PM Age</TableHead>
                        <TableHead>Status</TableHead>
                        <TableHead>Action</TableHead>
                      </TableRow>
                    </TableHeader>
                    <TableBody>
                      {pmWatchlist.map((item) => (
                        <TableRow key={item.asset_id}>
                          <TableCell className="text-xs">
                            <div className="font-mono font-semibold text-amber-700 dark:text-amber-300">
                              {item.serial_no}
                            </div>
                            <div className="text-slate-500 dark:text-slate-400">
                              {item.equipment_type} · {item.model_code}
                            </div>
                          </TableCell>
                          <TableCell className="text-xs text-slate-800 dark:text-slate-200">
                            {item.company_name}
                          </TableCell>
                          <TableCell className="text-xs text-slate-600 dark:text-slate-400">
                            {item.contract_no || "No AMC"} · {item.pm_interval_days}d
                          </TableCell>
                          <TableCell className="text-xs">
                            <span className="font-semibold text-slate-900 dark:text-white">
                              {item.days_since_pm}d
                            </span>{" "}
                            <span className="text-slate-500 dark:text-slate-400">
                              {item.pm_status === "OVERDUE"
                                ? `(${item.pm_overdue_days}d overdue)`
                                : `(${item.days_until_due}d left)`}
                            </span>
                          </TableCell>
                          <TableCell>
                            <Badge
                              variant={
                                item.pm_status === "OVERDUE"
                                  ? "rose"
                                  : item.pm_status === "DUE_SOON"
                                    ? "amber"
                                    : "emerald"
                              }
                            >
                              {item.pm_status}
                            </Badge>
                          </TableCell>
                          <TableCell>
                            <Button
                              variant="secondary"
                              size="sm"
                              onClick={() => handleLogPm(item.asset_id, item.serial_no)}
                            >
                              Log PM Done
                            </Button>
                          </TableCell>
                        </TableRow>
                      ))}
                    </TableBody>
                  </Table>
                </CardContent>
              </Card>
            </div>
          )}

          {tab === "contracts" && token && (
            <div data-tour="contracts">
              <ContractsPanel
                token={token}
                contracts={contracts}
                customers={customers}
                onIngested={refreshAll}
              />
            </div>
          )}

          {tab === "inventory" && (
            <div className="space-y-5" data-tour="inventory">
              <div className="inline-flex flex-wrap gap-1.5 rounded-xl border border-slate-200 bg-slate-100/80 p-1 dark:border-slate-800 dark:bg-slate-900/70">
                <button
                  type="button"
                  onClick={() => setInventorySubTab("technicians")}
                  className={`rounded-lg px-3.5 py-1.5 text-xs font-medium transition ${
                    inventorySubTab === "technicians"
                      ? "bg-white text-slate-900 shadow-sm dark:bg-slate-800 dark:text-white"
                      : "text-slate-600 hover:text-slate-900 dark:text-slate-400 dark:hover:text-white"
                  }`}
                >
                  Field Technicians ({technicians.length})
                </button>
                <button
                  type="button"
                  onClick={() => setInventorySubTab("vendors")}
                  className={`rounded-lg px-3.5 py-1.5 text-xs font-medium transition ${
                    inventorySubTab === "vendors"
                      ? "bg-white text-slate-900 shadow-sm dark:bg-slate-800 dark:text-white"
                      : "text-slate-600 hover:text-slate-900 dark:text-slate-400 dark:hover:text-white"
                  }`}
                >
                  Spare-Parts Vendors ({vendors.length})
                </button>
                <button
                  type="button"
                  onClick={() => setInventorySubTab("parts")}
                  className={`rounded-lg px-3.5 py-1.5 text-xs font-medium transition ${
                    inventorySubTab === "parts"
                      ? "bg-white text-slate-900 shadow-sm dark:bg-slate-800 dark:text-white"
                      : "text-slate-600 hover:text-slate-900 dark:text-slate-400 dark:hover:text-white"
                  }`}
                >
                  Spare Parts Catalog ({parts.length})
                </button>
              </div>

              {inventorySubTab === "technicians" && (
                <div className="grid lg:grid-cols-2 gap-6 items-start">
                  <Card>
                    <CardHeader className="space-y-3">
                      <div className="flex items-center justify-between gap-2">
                        <CardTitle>Field Technicians ({technicians.length})</CardTitle>
                        <span className="text-[11px] text-slate-500 dark:text-slate-400">
                          Zone &amp; Live Workload
                        </span>
                      </div>
                      <div className="flex flex-wrap gap-1.5">
                        {["ALL", ...Array.from(new Set(technicians.map((t) => t.zone).filter(Boolean)))].map(
                          (zone) => (
                            <button
                              key={zone}
                              type="button"
                              onClick={() => setTechZoneFilter(zone)}
                              className={`rounded-lg px-2.5 py-1 text-[11px] font-medium transition cursor-pointer ${
                                techZoneFilter === zone
                                  ? "bg-amber-500 text-slate-950 shadow-sm"
                                  : "border border-slate-200 bg-slate-50 text-slate-600 hover:bg-slate-100 dark:border-slate-700 dark:bg-slate-900 dark:text-slate-300 dark:hover:bg-slate-800"
                              }`}
                            >
                              {zone === "ALL" ? "All Zones" : zone}
                            </button>
                          )
                        )}
                      </div>
                    </CardHeader>
                    <CardContent className="p-0 divide-y divide-slate-200 dark:divide-slate-800/80">
                      {technicians
                        .filter((t) => techZoneFilter === "ALL" || t.zone === techZoneFilter)
                        .map((t) => {
                          let skills: string[] = [];
                          try {
                            const parsed = JSON.parse(t.skills_json);
                            if (Array.isArray(parsed)) skills = parsed.map(String);
                          } catch {
                            if (t.skills_json) skills = [t.skills_json];
                          }
                          const assignedTickets = tickets.filter(
                            (tk) => tk.assigned_tech_id === t.id
                          );
                          const activeTickets = assignedTickets.filter(
                            (tk) => tk.status !== "CLOSED" && tk.status !== "REJECTED"
                          );
                          return (
                            <div key={t.id} className="p-4 text-xs flex items-start justify-between gap-3">
                              <div className="space-y-1.5 min-w-0">
                                <div className="flex flex-wrap items-center gap-2">
                                  <span className="font-semibold text-sm text-slate-900 dark:text-white">
                                    {t.name}{" "}
                                    <span className="text-slate-400 font-normal">
                                      ({t.zone})
                                    </span>
                                  </span>
                                  <Badge
                                    variant={
                                      activeTickets.length === 0
                                        ? "emerald"
                                        : activeTickets.length === 1
                                          ? "amber"
                                          : "rose"
                                    }
                                  >
                                    {activeTickets.length} active · {assignedTickets.length} total
                                  </Badge>
                                </div>
                                <div className="text-slate-500 dark:text-slate-400">
                                  {t.phone} · Lang: {t.preferred_language.toUpperCase()}
                                </div>
                                {skills.length > 0 && (
                                  <div className="flex flex-wrap gap-1 pt-0.5">
                                    {skills.map((s) => (
                                      <Badge key={s} variant="default">
                                        {s}
                                      </Badge>
                                    ))}
                                  </div>
                                )}
                                {activeTickets.length > 0 && (
                                  <div className="flex flex-wrap gap-1.5 pt-1">
                                    {activeTickets.map((tk) => (
                                      <button
                                        key={tk.id}
                                        type="button"
                                        onClick={() => openTicket(tk.id)}
                                        className="rounded-md border border-amber-300/80 bg-amber-50/70 px-2 py-0.5 font-mono text-[11px] text-amber-800 hover:bg-amber-100 dark:border-amber-500/30 dark:bg-amber-500/10 dark:text-amber-300 dark:hover:bg-amber-500/20 cursor-pointer"
                                        title={`Inspect ${tk.id} (${tk.status})`}
                                      >
                                        {tk.id} · {tk.status}
                                      </button>
                                    ))}
                                  </div>
                                )}
                              </div>
                              <Button variant="secondary" size="sm" onClick={() => openTech(t.id)}>
                                Edit
                              </Button>
                            </div>
                          );
                        })}
                    </CardContent>
                  </Card>

                  <Card className="h-fit">
                    <CardHeader>
                      <CardTitle>+ Add Field Technician</CardTitle>
                    </CardHeader>
                    <CardContent>
                      <form onSubmit={handleCreateTech} className="space-y-3">
                        <div className="space-y-1">
                          <label className="text-[11px] font-medium text-slate-500 dark:text-slate-400">
                            Technician Name
                          </label>
                          <Input
                            placeholder="e.g. Rajesh Verma"
                            value={newTech.name}
                            onChange={(e) =>
                              setNewTech({ ...newTech, name: e.target.value })
                            }
                            required
                          />
                        </div>
                        <div className="space-y-1">
                          <label className="text-[11px] font-medium text-slate-500 dark:text-slate-400">
                            WhatsApp Phone
                          </label>
                          <Input
                            placeholder="+91..."
                            value={newTech.phone}
                            onChange={(e) =>
                              setNewTech({ ...newTech, phone: e.target.value })
                            }
                            required
                          />
                        </div>
                        <div className="grid grid-cols-2 gap-2.5">
                          <div className="space-y-1">
                            <label className="text-[11px] font-medium text-slate-500 dark:text-slate-400">
                              Language
                            </label>
                            <select
                              value={newTech.preferred_language}
                              onChange={(e) =>
                                setNewTech({
                                  ...newTech,
                                  preferred_language: e.target.value,
                                })
                              }
                              className="h-10 w-full rounded-lg border border-slate-300 bg-white px-3 text-sm text-slate-900 dark:border-slate-700 dark:bg-slate-950 dark:text-white"
                            >
                              <option value="hi">Hindi (hi)</option>
                              <option value="mr">Marathi (mr)</option>
                              <option value="en">English (en)</option>
                            </select>
                          </div>
                          <div className="space-y-1">
                            <label className="text-[11px] font-medium text-slate-500 dark:text-slate-400">
                              Service Zone
                            </label>
                            <Input
                              placeholder="e.g. Pune, Bhiwandi"
                              value={newTech.zone}
                              onChange={(e) =>
                                setNewTech({ ...newTech, zone: e.target.value })
                              }
                              required
                            />
                          </div>
                        </div>
                        <div className="space-y-1">
                          <label className="text-[11px] font-medium text-slate-500 dark:text-slate-400">
                            Skills (comma-separated)
                          </label>
                          <Input
                            placeholder="Chiller, Boiler, DG_Set"
                            value={newTech.skills}
                            onChange={(e) =>
                              setNewTech({ ...newTech, skills: e.target.value })
                            }
                          />
                        </div>
                        <Button type="submit" className="w-full">
                          Add Technician
                        </Button>
                      </form>
                    </CardContent>
                  </Card>
                </div>
              )}

              {inventorySubTab === "vendors" && (
                <div className="grid lg:grid-cols-2 gap-6 items-start">
                  <Card>
                    <CardHeader>
                      <CardTitle>Spare-Parts Vendors ({vendors.length})</CardTitle>
                    </CardHeader>
                    <CardContent className="p-0 divide-y divide-slate-200 dark:divide-slate-800/80">
                      {vendors.map((v) => (
                        <div key={v.vendor_id} className="p-4 text-xs flex items-center justify-between gap-3">
                          <div className="space-y-1">
                            <div className="font-semibold text-sm text-slate-900 dark:text-white">
                              {v.vendor_name}{" "}
                              <span className="text-slate-400 font-mono font-normal">
                                ({v.vendor_id})
                              </span>
                            </div>
                            <div className="text-slate-500 dark:text-slate-400">
                              {v.vendor_phone} · Lang: {v.vendor_language.toUpperCase()} ·{" "}
                              {v.sku_count} SKU(s)
                            </div>
                          </div>
                          <Button variant="secondary" size="sm" onClick={() => openVendor(v.vendor_id)}>
                            Edit
                          </Button>
                        </div>
                      ))}
                    </CardContent>
                  </Card>

                  <Card className="h-fit">
                    <CardHeader>
                      <CardTitle>+ Add Spare-Parts Vendor</CardTitle>
                    </CardHeader>
                    <CardContent>
                      <form onSubmit={handleCreateVendor} className="space-y-3">
                        <div className="space-y-1">
                          <label className="text-[11px] font-medium text-slate-500 dark:text-slate-400">
                            Vendor Name
                          </label>
                          <Input
                            placeholder="e.g. Bharat Spares"
                            value={newVendor.vendor_name}
                            onChange={(e) =>
                              setNewVendor({ ...newVendor, vendor_name: e.target.value })
                            }
                            required
                          />
                        </div>
                        <div className="space-y-1">
                          <label className="text-[11px] font-medium text-slate-500 dark:text-slate-400">
                            WhatsApp Phone
                          </label>
                          <Input
                            placeholder="+91..."
                            value={newVendor.vendor_phone}
                            onChange={(e) =>
                              setNewVendor({ ...newVendor, vendor_phone: e.target.value })
                            }
                            required
                          />
                        </div>
                        <div className="grid grid-cols-2 gap-2.5">
                          <div className="space-y-1">
                            <label className="text-[11px] font-medium text-slate-500 dark:text-slate-400">
                              Language
                            </label>
                            <select
                              value={newVendor.vendor_language}
                              onChange={(e) =>
                                setNewVendor({
                                  ...newVendor,
                                  vendor_language: e.target.value,
                                })
                              }
                              className="h-10 w-full rounded-lg border border-slate-300 bg-white px-3 text-sm text-slate-900 dark:border-slate-700 dark:bg-slate-950 dark:text-white"
                            >
                              <option value="hi">Hindi (hi)</option>
                              <option value="mr">Marathi (mr)</option>
                              <option value="en">English (en)</option>
                            </select>
                          </div>
                          <div className="space-y-1">
                            <label className="text-[11px] font-medium text-slate-500 dark:text-slate-400">
                              Initial Rate-Card SKU
                            </label>
                            <select
                              value={newVendor.sku}
                              onChange={(e) =>
                                setNewVendor({ ...newVendor, sku: e.target.value })
                              }
                              className="h-10 w-full rounded-lg border border-slate-300 bg-white px-3 text-sm text-slate-900 dark:border-slate-700 dark:bg-slate-950 dark:text-white"
                            >
                              {parts.map((p) => (
                                <option key={p.sku} value={p.sku}>
                                  {p.sku} · {p.part_name}
                                </option>
                              ))}
                            </select>
                          </div>
                        </div>
                        <div className="grid grid-cols-2 gap-2.5">
                          <div className="space-y-1">
                            <label className="text-[11px] font-medium text-slate-500 dark:text-slate-400">
                              Contracted Rate (₹)
                            </label>
                            <Input
                              type="number"
                              min={1}
                              placeholder="3100"
                              value={newVendor.contracted_rate}
                              onChange={(e) =>
                                setNewVendor({
                                  ...newVendor,
                                  contracted_rate: e.target.value,
                                })
                              }
                              required
                            />
                          </div>
                          <div className="space-y-1">
                            <label className="text-[11px] font-medium text-slate-500 dark:text-slate-400">
                              Lead Time (hrs)
                            </label>
                            <Input
                              type="number"
                              min={1}
                              placeholder="4"
                              value={newVendor.lead_time_hours}
                              onChange={(e) =>
                                setNewVendor({
                                  ...newVendor,
                                  lead_time_hours: e.target.value,
                                })
                              }
                              required
                            />
                          </div>
                        </div>
                        <Button type="submit" className="w-full">
                          Add Vendor
                        </Button>
                      </form>
                    </CardContent>
                  </Card>
                </div>
              )}

              {inventorySubTab === "parts" && (
                <div className="grid lg:grid-cols-2 gap-6 items-start">
                  <Card>
                    <CardHeader>
                      <CardTitle>Spare Parts Catalog ({parts.length})</CardTitle>
                    </CardHeader>
                    <CardContent className="p-0 divide-y divide-slate-200 dark:divide-slate-800/80">
                      {parts.map((p) => (
                        <div key={p.sku} className="p-4 text-xs space-y-1">
                          <div className="flex justify-between font-semibold text-sm text-slate-900 dark:text-white">
                            <span>{p.part_name}</span>
                            <span className="font-mono text-amber-600 dark:text-amber-300">
                              {p.sku}
                            </span>
                          </div>
                          <div className="text-slate-500 dark:text-slate-400">
                            Stock: {p.stock_qty} · MRP: ₹{p.customer_mrp} ·{" "}
                            {p.category}
                          </div>
                          {p.aliases_text && (
                            <div className="text-[11px] text-slate-400 truncate">
                              Aliases: {p.aliases_text}
                            </div>
                          )}
                        </div>
                      ))}
                    </CardContent>
                  </Card>

                  <Card className="h-fit">
                    <CardHeader>
                      <CardTitle>+ Add Custom Spare Part</CardTitle>
                    </CardHeader>
                    <CardContent>
                      <form onSubmit={handleCreatePart} className="space-y-3">
                        <div className="space-y-1">
                          <label className="text-[11px] font-medium text-slate-500 dark:text-slate-400">
                            Part SKU
                          </label>
                          <Input
                            placeholder="e.g. SKU-VLT-900"
                            value={newPart.sku}
                            onChange={(e) =>
                              setNewPart({ ...newPart, sku: e.target.value })
                            }
                            required
                          />
                        </div>
                        <div className="space-y-1">
                          <label className="text-[11px] font-medium text-slate-500 dark:text-slate-400">
                            Part Name
                          </label>
                          <Input
                            placeholder="e.g. V-Belt Heavy Duty"
                            value={newPart.part_name}
                            onChange={(e) =>
                              setNewPart({ ...newPart, part_name: e.target.value })
                            }
                            required
                          />
                        </div>
                        <div className="space-y-1">
                          <label className="text-[11px] font-medium text-slate-500 dark:text-slate-400">
                            Colloquial Aliases
                          </label>
                          <Input
                            placeholder="belt toot gaya, v-belt"
                            value={newPart.aliases_text}
                            onChange={(e) =>
                              setNewPart({ ...newPart, aliases_text: e.target.value })
                            }
                          />
                        </div>
                        <div className="space-y-1">
                          <label className="text-[11px] font-medium text-slate-500 dark:text-slate-400">
                            Category
                          </label>
                          <Input
                            list="part-categories"
                            placeholder="Electrical, Mechanical, Consumable"
                            value={newPart.category}
                            onChange={(e) =>
                              setNewPart({ ...newPart, category: e.target.value })
                            }
                          />
                          <datalist id="part-categories">
                            <option value="Electrical" />
                            <option value="Mechanical" />
                            <option value="Consumable" />
                            <option value="Hydraulic" />
                          </datalist>
                        </div>
                        <div className="grid grid-cols-3 gap-2.5">
                          <div className="space-y-1">
                            <label className="text-[11px] font-medium text-slate-500 dark:text-slate-400">
                              Stock Qty
                            </label>
                            <Input
                              type="number"
                              placeholder="5"
                              value={newPart.stock_qty}
                              onChange={(e) =>
                                setNewPart({ ...newPart, stock_qty: e.target.value })
                              }
                            />
                          </div>
                          <div className="space-y-1">
                            <label className="text-[11px] font-medium text-slate-500 dark:text-slate-400">
                              Customer MRP (₹)
                            </label>
                            <Input
                              type="number"
                              placeholder="2500"
                              value={newPart.customer_mrp}
                              onChange={(e) =>
                                setNewPart({
                                  ...newPart,
                                  customer_mrp: e.target.value,
                                })
                              }
                            />
                          </div>
                          <div className="space-y-1">
                            <label className="text-[11px] font-medium text-slate-500 dark:text-slate-400">
                              Vendor Rate (₹)
                            </label>
                            <Input
                              type="number"
                              placeholder="1900"
                              value={newPart.contracted_rate}
                              onChange={(e) =>
                                setNewPart({
                                  ...newPart,
                                  contracted_rate: e.target.value,
                                })
                              }
                            />
                          </div>
                        </div>
                        <Button type="submit" className="w-full">
                          Save Part &amp; Rate Card
                        </Button>
                      </form>
                    </CardContent>
                  </Card>
                </div>
              )}
            </div>
          )}

          {tab === "audit" && (
            <div className="space-y-2.5" data-tour="audit">
              {auditFeed.map((a) => (
                <Card key={a.id}>
                  <CardContent className="p-4 text-xs space-y-1.5">
                    <div className="flex flex-wrap items-center justify-between gap-2">
                      <div className="flex flex-wrap items-center gap-2">
                        <Badge variant="amber">{a.stage}</Badge>
                        {a.ticket_id && (
                          <span className="font-mono text-slate-400">
                            {a.ticket_id}
                          </span>
                        )}
                        {a.sie_model_used && (
                          <Badge variant="indigo">SIE: {a.sie_model_used}</Badge>
                        )}
                        <ConfidenceBar score={a.confidence_score} />
                        {a.guard_passed !== null && (
                        <Badge
                          variant={
                            a.guard_passed === 1 ? "emerald" : "rose"
                          }
                        >
                          {a.guard_passed === 1 ? (
                            <ShieldCheck className="w-3 h-3" />
                          ) : (
                            <ShieldAlert className="w-3 h-3" />
                          )}
                          {a.guard_passed === 1 ? "GUARD PASS" : "GUARD BLOCK"}
                        </Badge>
                      )}
                    </div>
                    <span className="text-slate-500">{a.timestamp}</span>
                  </div>
                  <p className="text-slate-800 dark:text-slate-200 text-sm">{a.decision_summary}</p>
                </CardContent>
                </Card>
              ))}
            </div>
          )}

          {tab === "ai_settings" && (
            <div className="space-y-5">
              <div className="inline-flex flex-wrap gap-1.5 rounded-xl border border-slate-200 bg-slate-100/80 p-1 dark:border-slate-800 dark:bg-slate-900/70">
                <button
                  type="button"
                  onClick={() => setSettingsSubTab("ai")}
                  className={`rounded-lg px-3.5 py-1.5 text-xs font-medium transition ${
                    settingsSubTab === "ai"
                      ? "bg-white text-slate-900 shadow-sm dark:bg-slate-800 dark:text-white"
                      : "text-slate-600 hover:text-slate-900 dark:text-slate-400 dark:hover:text-white"
                  }`}
                >
                  AI Model &amp; API
                </button>
                <button
                  type="button"
                  onClick={() => setSettingsSubTab("security")}
                  className={`rounded-lg px-3.5 py-1.5 text-xs font-medium transition ${
                    settingsSubTab === "security"
                      ? "bg-white text-slate-900 shadow-sm dark:bg-slate-800 dark:text-white"
                      : "text-slate-600 hover:text-slate-900 dark:text-slate-400 dark:hover:text-white"
                  }`}
                >
                  WhatsApp &amp; Security
                </button>
              </div>

              {settingsSubTab === "ai" && (
                <div className="grid lg:grid-cols-2 gap-6 items-start">
              <Card>
                <CardHeader>
                  <CardTitle>Custom AI Model &amp; API Key (Live Runtime)</CardTitle>
                </CardHeader>
                <CardContent>
                  <form onSubmit={handleSaveAiSettings} className="space-y-4">
                    <div className="space-y-1.5">
                      <label className="text-xs font-medium text-slate-600 dark:text-slate-300">
                        Provider Preset (OpenAI-Compatible Base URL)
                      </label>
                      <div className="flex flex-wrap gap-1.5">
                        {[
                          {
                            label: "Google Gemini",
                            url: "https://generativelanguage.googleapis.com/v1beta/openai",
                            model: "gemini-2.5-flash",
                          },
                          {
                            label: "Gemini 3.5 Flash Lite",
                            url: "https://generativelanguage.googleapis.com/v1beta/openai",
                            model: "gemini-3.5-flash-lite",
                          },
                          {
                            label: "OpenAI",
                            url: "https://api.openai.com/v1",
                            model: "gpt-4o-mini",
                          },
                          {
                            label: "Groq",
                            url: "https://api.groq.com/openai/v1",
                            model: "llama-3.3-70b-versatile",
                          },
                          {
                            label: "OpenRouter",
                            url: "https://openrouter.ai/api/v1",
                            model: "google/gemini-2.5-flash",
                          },
                        ].map((preset) => (
                          <button
                            key={preset.label}
                            type="button"
                            onClick={() =>
                              setAiForm({
                                ...aiForm,
                                llm_base_url: preset.url,
                                llm_model: preset.model,
                              })
                            }
                            className="rounded-lg border border-slate-200 bg-slate-50 px-2.5 py-1 text-[11px] font-medium text-slate-700 hover:bg-slate-100 dark:border-slate-700 dark:bg-slate-900 dark:text-slate-300 dark:hover:bg-slate-800"
                          >
                            {preset.label}
                          </button>
                        ))}
                      </div>
                    </div>

                    <div className="space-y-1">
                      <label className="text-[11px] font-medium text-slate-500 dark:text-slate-400">
                        LLM Base URL
                      </label>
                      <Input
                        placeholder="https://generativelanguage.googleapis.com/v1beta/openai"
                        value={aiForm.llm_base_url}
                        onChange={(e) =>
                          setAiForm({ ...aiForm, llm_base_url: e.target.value })
                        }
                        required
                      />
                    </div>

                    <div className="space-y-1">
                      <label className="text-[11px] font-medium text-slate-500 dark:text-slate-400">
                        LLM Model Name
                      </label>
                      <Input
                        placeholder="e.g. gemini-3.6-flash"
                        value={aiForm.llm_model}
                        onChange={(e) =>
                          setAiForm({ ...aiForm, llm_model: e.target.value })
                        }
                        required
                      />
                    </div>

                    <div className="space-y-1">
                      <label className="text-[11px] font-medium text-slate-500 dark:text-slate-400">
                        LLM API Key (leave blank to keep current:{" "}
                        {aiSettings?.llm_api_key_masked || "not set"})
                      </label>
                      <Input
                        type="password"
                        placeholder="Paste new LLM API key..."
                        value={aiForm.llm_api_key}
                        onChange={(e) =>
                          setAiForm({ ...aiForm, llm_api_key: e.target.value })
                        }
                      />
                    </div>

                    <div className="space-y-1">
                      <label className="text-[11px] font-medium text-slate-500 dark:text-slate-400">
                        SIE Serverless API Key (leave blank to keep current:{" "}
                        {aiSettings?.sie_api_key_masked || "not set"})
                      </label>
                      <Input
                        type="password"
                        placeholder="Paste new SIE_API_KEY..."
                        value={aiForm.sie_api_key}
                        onChange={(e) =>
                          setAiForm({ ...aiForm, sie_api_key: e.target.value })
                        }
                      />
                    </div>

                    <Button type="submit" className="w-full">
                      Save &amp; Apply AI Config
                    </Button>
                  </form>
                </CardContent>
              </Card>

              <Card>
                <CardHeader>
                  <CardTitle>Active Runtime Configuration</CardTitle>
                </CardHeader>
                <CardContent className="space-y-3 text-xs">
                  <div className="p-3 rounded-xl border border-slate-200 dark:border-slate-800 space-y-1">
                    <div className="text-slate-500 dark:text-slate-400">Active LLM Model</div>
                    <div className="font-mono text-sm font-semibold text-amber-600 dark:text-amber-300">
                      {aiSettings?.llm_model || aiForm.llm_model}
                    </div>
                    <div className="text-[11px] text-slate-500 dark:text-slate-400 break-all">
                      Endpoint: {aiSettings?.llm_base_url || aiForm.llm_base_url}
                    </div>
                  </div>
                  <div className="grid grid-cols-2 gap-3">
                    <div className="p-3 rounded-xl border border-slate-200 dark:border-slate-800">
                      <div className="text-slate-500 dark:text-slate-400">LLM API Key</div>
                      <div className="mt-1 flex items-center gap-2">
                        <Badge variant={aiSettings?.llm_api_key_configured ? "emerald" : "rose"}>
                          {aiSettings?.llm_api_key_configured ? "ACTIVE" : "MISSING"}
                        </Badge>
                        {aiSettings?.llm_api_key_masked && (
                          <span className="font-mono text-[11px] text-slate-500">
                            {aiSettings.llm_api_key_masked}
                          </span>
                        )}
                      </div>
                    </div>
                    <div className="p-3 rounded-xl border border-slate-200 dark:border-slate-800">
                      <div className="text-slate-500 dark:text-slate-400">SIE Serverless Key</div>
                      <div className="mt-1 flex items-center gap-2">
                        <Badge variant={aiSettings?.sie_api_key_configured ? "emerald" : "rose"}>
                          {aiSettings?.sie_api_key_configured ? "ACTIVE" : "MISSING"}
                        </Badge>
                        {aiSettings?.sie_api_key_masked && (
                          <span className="font-mono text-[11px] text-slate-500">
                            {aiSettings.sie_api_key_masked}
                          </span>
                        )}
                      </div>
                    </div>
                  </div>
                  <div className="p-3.5 rounded-xl border border-emerald-200/80 bg-emerald-50/60 dark:border-emerald-500/30 dark:bg-emerald-500/10 space-y-1.5">
                    <div className="font-semibold text-emerald-900 dark:text-emerald-200">
                      How SIE Serverless &amp; Custom LLM Work Together
                    </div>
                    <p className="text-[11px] text-emerald-800/90 dark:text-emerald-200/80 leading-relaxed">
                      <strong>SIE Serverless (Primary Specialist Engine):</strong> Handles all multimodal perception, retrieval &amp; safety — Voice Transcription (<code>whisper-large-v3-turbo</code>), Serial-Plate &amp; Old-Part Vision (<code>Qwen3.5-4B</code>), PDF Parsing (<code>docling</code>), Embeddings (<code>BAAI/bge-m3</code>), Spare-Part Reranking (<code>Qwen3-Reranker-0.6B</code>), and Mandatory Outbound Safety Guard (<code>Qwen3Guard-Gen-4B</code>).
                    </p>
                    <p className="text-[11px] text-emerald-800/90 dark:text-emerald-200/80 leading-relaxed">
                      <strong>Custom LLM (Configurable Above):</strong> Used strictly for structured multi-clause reasoning, AMC clause extraction, and Hindi/Marathi/English reply translation.
                    </p>
                  </div>
                  <p className="text-[11px] text-slate-500 dark:text-slate-400 leading-relaxed">
                    Changes saved here take effect immediately in memory and are persisted in SQLite (<code>system_settings</code>) across backend restarts, overriding <code>.env</code> defaults without exposing raw keys.
                  </p>
                </CardContent>
              </Card>
            </div>
              )}

              {settingsSubTab === "security" && (
                <div className="grid lg:grid-cols-2 gap-6 items-start">
                  <Card>
                    <CardHeader className="flex flex-row items-center justify-between">
                      <div>
                        <CardTitle>WhatsApp Bridge &amp; Safe-Mode</CardTitle>
                        <p className="text-xs text-slate-500 dark:text-slate-400 mt-0.5">
                          Live bridge health and runtime outbound guardrail
                        </p>
                      </div>
                      <Button variant="secondary" size="sm" onClick={refreshAll}>
                        <RefreshCw className={`w-3.5 h-3.5 ${loading ? "animate-spin" : ""}`} />
                        Check
                      </Button>
                    </CardHeader>
                    <CardContent className="space-y-5 text-xs">
                      <div
                        className={`flex items-start justify-between gap-3 p-3.5 rounded-xl border ${
                          settingsStatus?.bridge_connected
                            ? "border-emerald-200/80 bg-emerald-50/50 dark:border-emerald-500/25 dark:bg-emerald-500/5"
                            : settingsStatus?.bridge_reachable
                              ? "border-amber-200/80 bg-amber-50/50 dark:border-amber-500/25 dark:bg-amber-500/5"
                              : "border-rose-200/80 bg-rose-50/40 dark:border-rose-500/25 dark:bg-rose-500/5"
                        }`}
                      >
                        <div className="flex items-start gap-2.5">
                          {settingsStatus?.bridge_connected ? (
                            <CheckCircle2 className="w-4 h-4 text-emerald-600 dark:text-emerald-400 mt-0.5 shrink-0" />
                          ) : settingsStatus?.bridge_reachable ? (
                            <AlertTriangle className="w-4 h-4 text-amber-600 dark:text-amber-400 mt-0.5 shrink-0" />
                          ) : (
                            <XCircle className="w-4 h-4 text-rose-500 dark:text-rose-400 mt-0.5 shrink-0" />
                          )}
                          <div>
                            <div className="font-semibold text-sm text-slate-900 dark:text-white">
                              Baileys WhatsApp Bridge
                            </div>
                            <div className="text-slate-600 dark:text-slate-400 mt-0.5 leading-relaxed">
                              {settingsStatus?.bridge_connected ? (
                                <>
                                  Linked as{" "}
                                  <span className="font-medium text-slate-900 dark:text-slate-200">
                                    {settingsStatus.bridge_user_name || "WhatsApp"}
                                  </span>{" "}
                                  <span className="font-mono text-[11px] opacity-80">
                                    ({settingsStatus.bridge_user_id || "active"})
                                  </span>
                                </>
                              ) : settingsStatus?.bridge_has_qr ? (
                                "Bridge waiting — scan QR code in Terminal 3"
                              ) : settingsStatus?.bridge_reachable ? (
                                "Bridge reachable — initializing session..."
                              ) : (
                                <>
                                  Not running — start Terminal 3 with{" "}
                                  <code className="px-1.5 py-0.5 rounded bg-slate-200/70 dark:bg-slate-800 font-mono text-[11px] text-slate-800 dark:text-slate-200">
                                    cd bridge &amp;&amp; npm start
                                  </code>
                                </>
                              )}
                            </div>
                          </div>
                        </div>
                        <Badge
                          variant={
                            settingsStatus?.bridge_connected
                              ? "emerald"
                              : settingsStatus?.bridge_reachable
                                ? "amber"
                                : "rose"
                          }
                        >
                          {settingsStatus?.bridge_connected
                            ? "CONNECTED"
                            : settingsStatus?.bridge_has_qr
                              ? "SCAN QR"
                              : settingsStatus?.bridge_reachable
                                ? "CONNECTING"
                                : "OFFLINE"}
                        </Badge>
                      </div>

                      <form
                        onSubmit={handleSaveWhatsappPolicy}
                        className="space-y-3.5 pt-4 border-t border-slate-200 dark:border-slate-800"
                      >
                        <div className="flex items-center justify-between gap-2">
                          <div>
                            <div className="font-semibold text-sm text-slate-900 dark:text-white">
                              Outbound Safe-Mode Policy
                            </div>
                            <div className="text-[11px] text-slate-500 dark:text-slate-400 mt-0.5">
                              No <code className="font-mono">.env</code> edit needed · Demo prefix{" "}
                              <code className="font-mono">{settingsStatus?.fail_safe_prefix || "+9100000..."}</code>{" "}
                              always muted
                            </div>
                          </div>
                          <div className="flex items-center gap-1.5">
                            {waPolicyForm.dirty && (
                              <Badge variant="default">Unsaved</Badge>
                            )}
                            <Badge
                              variant={
                                settingsStatus?.whatsapp_whitelist_mode === "whitelist_locked"
                                  ? "amber"
                                  : "emerald"
                              }
                            >
                              {settingsStatus?.whatsapp_whitelist_mode === "whitelist_locked"
                                ? `WHITELIST (${settingsStatus.whatsapp_allowed_count})`
                                : "PROD / OPEN"}
                            </Badge>
                          </div>
                        </div>

                        <div className="grid sm:grid-cols-2 gap-2.5">
                          <button
                            type="button"
                            onClick={() =>
                              setWaPolicyForm((prev) => ({
                                ...prev,
                                mode: "open_except_failsafe",
                                dirty: true,
                              }))
                            }
                            className={`rounded-xl border p-3 text-left transition cursor-pointer flex items-start gap-2.5 ${
                              waPolicyForm.mode === "open_except_failsafe"
                                ? "border-emerald-500 bg-emerald-50/80 text-emerald-950 ring-1 ring-emerald-500/30 dark:border-emerald-400 dark:bg-emerald-500/10 dark:text-emerald-100"
                                : "border-slate-200 bg-white text-slate-600 hover:border-slate-300 dark:border-slate-800 dark:bg-slate-900/50 dark:text-slate-300 dark:hover:border-slate-700"
                            }`}
                          >
                            <ShieldCheck
                              className={`w-4 h-4 mt-0.5 shrink-0 ${
                                waPolicyForm.mode === "open_except_failsafe"
                                  ? "text-emerald-600 dark:text-emerald-400"
                                  : "text-slate-400"
                              }`}
                            />
                            <div className="space-y-0.5">
                              <div className="font-semibold text-xs">Prod / Fail-Safe Open</div>
                              <div className="text-[11px] opacity-80 leading-snug">
                                Reply to any real WhatsApp number; keep demo placeholders blocked.
                              </div>
                            </div>
                          </button>

                          <button
                            type="button"
                            onClick={() =>
                              setWaPolicyForm((prev) => ({
                                ...prev,
                                mode: "whitelist_locked",
                                dirty: true,
                              }))
                            }
                            className={`rounded-xl border p-3 text-left transition cursor-pointer flex items-start gap-2.5 ${
                              waPolicyForm.mode === "whitelist_locked"
                                ? "border-amber-500 bg-amber-50/80 text-amber-950 ring-1 ring-amber-500/30 dark:border-amber-400 dark:bg-amber-500/10 dark:text-amber-100"
                                : "border-slate-200 bg-white text-slate-600 hover:border-slate-300 dark:border-slate-800 dark:bg-slate-900/50 dark:text-slate-300 dark:hover:border-slate-700"
                            }`}
                          >
                            <ShieldAlert
                              className={`w-4 h-4 mt-0.5 shrink-0 ${
                                waPolicyForm.mode === "whitelist_locked"
                                  ? "text-amber-600 dark:text-amber-400"
                                  : "text-slate-400"
                              }`}
                            />
                            <div className="space-y-0.5">
                              <div className="font-semibold text-xs">Strict Whitelist Only</div>
                              <div className="text-[11px] opacity-80 leading-snug">
                                Restrict live outbound WhatsApp messages to approved numbers only.
                              </div>
                            </div>
                          </button>
                        </div>

                        {waPolicyForm.mode === "whitelist_locked" ? (
                          <div className="space-y-1.5 p-3 rounded-xl bg-slate-50/80 border border-slate-200 dark:bg-slate-900/50 dark:border-slate-800">
                            <label className="block text-[11px] font-medium text-slate-600 dark:text-slate-300">
                              Allowed Numbers / LIDs (comma-separated)
                            </label>
                            <Input
                              className="font-mono text-xs"
                              placeholder="+917009518347, +9198..."
                              value={waPolicyForm.numbersText}
                              onChange={(e) =>
                                setWaPolicyForm((prev) => ({
                                  ...prev,
                                  numbersText: e.target.value,
                                  dirty: true,
                                }))
                              }
                            />
                            {waPolicyForm.numbersText.trim() && (
                              <div className="flex flex-wrap gap-1 pt-1">
                                {waPolicyForm.numbersText
                                  .split(",")
                                  .map((n) => n.trim())
                                  .filter(Boolean)
                                  .map((num, idx) => (
                                    <Badge key={`${num}-${idx}`} variant="amber">
                                      {num}
                                    </Badge>
                                  ))}
                              </div>
                            )}
                          </div>
                        ) : (
                          <div className="px-3 py-2 rounded-lg bg-emerald-50/60 border border-emerald-200/70 text-[11px] text-emerald-800 dark:bg-emerald-500/10 dark:border-emerald-500/20 dark:text-emerald-200">
                            Open mode: incoming real customers and registered phone numbers receive live WhatsApp replies immediately.
                          </div>
                        )}

                        <Button type="submit" className="w-full">
                          Apply Outbound Policy Live
                        </Button>
                      </form>
                    </CardContent>
                  </Card>

                  <Card>
                    <CardHeader>
                      <CardTitle>Supervisor Security &amp; Preferences</CardTitle>
                    </CardHeader>
                    <CardContent className="space-y-5">
                      <form onSubmit={handleChangePassword} className="space-y-3">
                        <div className="text-xs font-semibold text-slate-700 dark:text-slate-300">
                          Change Supervisor Password ({supervisor?.email})
                        </div>
                        <Input
                          type="password"
                          placeholder="Current password"
                          value={pwdForm.current}
                          onChange={(e) => setPwdForm({ ...pwdForm, current: e.target.value })}
                          required
                        />
                        <div className="grid grid-cols-2 gap-2.5">
                          <Input
                            type="password"
                            placeholder="New password (min 6 chars)"
                            value={pwdForm.next}
                            onChange={(e) => setPwdForm({ ...pwdForm, next: e.target.value })}
                            required
                          />
                          <Input
                            type="password"
                            placeholder="Confirm new password"
                            value={pwdForm.confirm}
                            onChange={(e) => setPwdForm({ ...pwdForm, confirm: e.target.value })}
                            required
                          />
                        </div>
                        <Button type="submit" className="w-full">
                          Update Password
                        </Button>
                      </form>

                      <div className="pt-4 border-t border-slate-200 dark:border-slate-800 flex flex-wrap gap-2">
                        <Button variant="secondary" size="sm" onClick={() => setTourOpen(true)}>
                          <HelpCircle className="w-3.5 h-3.5" /> Replay Guided Tour
                        </Button>
                        <Button variant="secondary" size="sm" onClick={toggleTheme}>
                          {darkMode ? <Sun className="w-3.5 h-3.5" /> : <Moon className="w-3.5 h-3.5" />}
                          Switch to {darkMode ? "Light" : "Dark"} Theme
                        </Button>
                      </div>
                    </CardContent>
                  </Card>
                </div>
              )}
            </div>
          )}
        </main>
      </div>

      {/* Slide-Over Ticket Inspector */}
      <TicketDrawer
        detail={selectedTicket}
        onClose={() => setSelectedTicket(null)}
        onApprove={handleApprove}
      />

      {/* Customer Detail / Asset Modal */}
      <Dialog
        open={!!selectedCustomer}
        onOpenChange={(open) => !open && setSelectedCustomer(null)}
      >
        <DialogContent className="space-y-5">
          {selectedCustomer && (
            <>
              <DialogTitle>{selectedCustomer.customer.company_name}</DialogTitle>
              <form onSubmit={handleUpdateCustomerProfile} className="space-y-3">
                <div className="grid grid-cols-2 gap-2.5">
                  <label className="text-xs font-medium text-slate-600 dark:text-slate-300 space-y-1">
                    <span>WhatsApp Phone</span>
                    <Input
                      value={editCustPhone}
                      onChange={(e) => setEditCustPhone(e.target.value)}
                      required
                    />
                  </label>
                  <label className="text-xs font-medium text-slate-600 dark:text-slate-300 space-y-1">
                    <span>Language</span>
                    <select
                      value={editCustLang}
                      onChange={(e) => setEditCustLang(e.target.value)}
                      className="w-full h-10 rounded-lg border border-slate-300 bg-white px-3 text-sm text-slate-900 dark:border-slate-700 dark:bg-slate-950 dark:text-white"
                    >
                      <option value="hi">Hindi (hi)</option>
                      <option value="mr">Marathi (mr)</option>
                      <option value="en">English (en)</option>
                    </select>
                  </label>
                </div>
                <div className="flex gap-2 items-end">
                  <label className="text-xs font-medium text-slate-600 dark:text-slate-300 flex-1 space-y-1">
                    <span>Credit Limit (INR)</span>
                    <Input
                      type="number"
                      value={editCredit}
                      onChange={(e) => setEditCredit(e.target.value)}
                    />
                  </label>
                  <Button type="submit">Save Profile</Button>
                </div>
              </form>

              {selectedCustomer.phone_history.length > 0 && (
                <div className="space-y-1.5">
                  <h4 className="text-xs font-semibold uppercase text-slate-500 dark:text-slate-400">
                    Previous Numbers ({selectedCustomer.phone_history.length})
                  </h4>
                  {selectedCustomer.phone_history.map((ph) => (
                    <div
                      key={ph.id}
                      className="text-xs px-3 py-2 rounded-lg bg-slate-50 border border-slate-200 dark:bg-slate-950 dark:border-slate-800 flex justify-between"
                    >
                      <span className="font-mono text-slate-600 dark:text-slate-400">
                        {ph.old_phone} → {ph.new_phone}
                      </span>
                      <span className="text-slate-400">
                        {new Date(ph.changed_at).toLocaleDateString()}
                      </span>
                    </div>
                  ))}
                </div>
              )}

              <div className="space-y-2">
                <h4 className="text-xs font-semibold uppercase text-slate-500 dark:text-slate-400">
                  Registered Assets ({selectedCustomer.assets.length})
                </h4>
                {selectedCustomer.assets.map((a) => (
                  <div
                    key={a.id}
                    className="p-3 rounded-lg bg-slate-50 border border-slate-200 dark:bg-slate-950 dark:border-slate-800 text-xs flex justify-between"
                  >
                    <span className="font-mono font-semibold text-amber-600 dark:text-amber-300">
                      {a.serial_no}
                    </span>
                    <span className="text-slate-700 dark:text-slate-300">
                      {a.model_code} ({a.equipment_type})
                    </span>
                  </div>
                ))}
              </div>

              <form
                onSubmit={handleAddAsset}
                className="grid grid-cols-2 gap-2.5 pt-4 border-t border-slate-200 dark:border-slate-800"
              >
                <Input
                  placeholder="Serial No (e.g. CH-9901)"
                  value={newAsset.serial_no}
                  onChange={(e) =>
                    setNewAsset({ ...newAsset, serial_no: e.target.value })
                  }
                  required
                />
                <Input
                  placeholder="Model Code"
                  value={newAsset.model_code}
                  onChange={(e) =>
                    setNewAsset({ ...newAsset, model_code: e.target.value })
                  }
                  required
                />
                <Input
                  list="equipment-presets"
                  placeholder="Equipment Type (e.g. Chiller, Boiler, CNC)"
                  value={newAsset.equipment_type}
                  onChange={(e) =>
                    setNewAsset({ ...newAsset, equipment_type: e.target.value })
                  }
                  required
                />
                <datalist id="equipment-presets">
                  <option value="Chiller" />
                  <option value="DG_Set" />
                  <option value="Compressor" />
                  <option value="HVAC" />
                  <option value="Boiler" />
                  <option value="Transformer" />
                </datalist>
                <Button type="submit" variant="success">
                  + Attach Asset
                </Button>
              </form>
            </>
          )}
        </DialogContent>
      </Dialog>

      {/* Technician Edit Modal */}
      <Dialog
        open={!!selectedTech}
        onOpenChange={(open) => !open && setSelectedTech(null)}
      >
        <DialogContent className="space-y-4">
          {selectedTech && (
            <>
              <DialogTitle>Edit Technician: {selectedTech.technician.name}</DialogTitle>
              <form onSubmit={handleUpdateTech} className="space-y-3">
                <label className="block text-xs font-medium text-slate-600 dark:text-slate-300 space-y-1">
                  <span>Technician Name</span>
                  <Input
                    value={editTechForm.name}
                    onChange={(e) =>
                      setEditTechForm({ ...editTechForm, name: e.target.value })
                    }
                    required
                  />
                </label>
                <label className="block text-xs font-medium text-slate-600 dark:text-slate-300 space-y-1">
                  <span>WhatsApp Phone</span>
                  <Input
                    value={editTechForm.phone}
                    onChange={(e) =>
                      setEditTechForm({ ...editTechForm, phone: e.target.value })
                    }
                    required
                  />
                </label>
                <div className="grid grid-cols-2 gap-2.5">
                  <label className="text-xs font-medium text-slate-600 dark:text-slate-300 space-y-1">
                    <span>Zone</span>
                    <Input
                      value={editTechForm.zone}
                      onChange={(e) =>
                        setEditTechForm({ ...editTechForm, zone: e.target.value })
                      }
                      required
                    />
                  </label>
                  <label className="text-xs font-medium text-slate-600 dark:text-slate-300 space-y-1">
                    <span>Language</span>
                    <select
                      value={editTechForm.preferred_language}
                      onChange={(e) =>
                        setEditTechForm({
                          ...editTechForm,
                          preferred_language: e.target.value,
                        })
                      }
                      className="w-full h-10 rounded-lg border border-slate-300 bg-white px-3 text-sm text-slate-900 dark:border-slate-700 dark:bg-slate-950 dark:text-white"
                    >
                      <option value="hi">Hindi (hi)</option>
                      <option value="mr">Marathi (mr)</option>
                      <option value="en">English (en)</option>
                    </select>
                  </label>
                </div>
                <label className="block text-xs font-medium text-slate-600 dark:text-slate-300 space-y-1">
                  <span>Skills (comma-separated)</span>
                  <Input
                    placeholder="Chiller, HVAC, DG_Set"
                    value={editTechForm.skills}
                    onChange={(e) =>
                      setEditTechForm({ ...editTechForm, skills: e.target.value })
                    }
                  />
                </label>
                <Button type="submit" className="w-full">
                  Save Technician Profile
                </Button>
              </form>
              {selectedTech.phone_history.length > 0 && (
                <div className="space-y-1.5 pt-2 border-t border-slate-200 dark:border-slate-800">
                  <h4 className="text-xs font-semibold uppercase text-slate-500 dark:text-slate-400">
                    Previous Numbers
                  </h4>
                  {selectedTech.phone_history.map((ph) => (
                    <div
                      key={ph.id}
                      className="text-xs px-3 py-2 rounded-lg bg-slate-50 border border-slate-200 dark:bg-slate-950 dark:border-slate-800 font-mono text-slate-600 dark:text-slate-400"
                    >
                      {ph.old_phone} → {ph.new_phone}
                    </div>
                  ))}
                </div>
              )}
            </>
          )}
        </DialogContent>
      </Dialog>

      {/* Vendor Edit Modal */}
      <Dialog
        open={!!selectedVendor}
        onOpenChange={(open) => !open && setSelectedVendor(null)}
      >
        <DialogContent className="space-y-4">
          {selectedVendor && (
            <>
              <DialogTitle>Edit Vendor: {selectedVendor.vendor.vendor_name}</DialogTitle>
              <form onSubmit={handleUpdateVendor} className="space-y-3">
                <label className="block text-xs font-medium text-slate-600 dark:text-slate-300 space-y-1">
                  <span>Vendor Name</span>
                  <Input
                    value={editVendorForm.vendor_name}
                    onChange={(e) =>
                      setEditVendorForm({
                        ...editVendorForm,
                        vendor_name: e.target.value,
                      })
                    }
                    required
                  />
                </label>
                <div className="grid grid-cols-2 gap-2.5">
                  <label className="text-xs font-medium text-slate-600 dark:text-slate-300 space-y-1">
                    <span>WhatsApp Phone</span>
                    <Input
                      value={editVendorForm.vendor_phone}
                      onChange={(e) =>
                        setEditVendorForm({
                          ...editVendorForm,
                          vendor_phone: e.target.value,
                        })
                      }
                      required
                    />
                  </label>
                  <label className="text-xs font-medium text-slate-600 dark:text-slate-300 space-y-1">
                    <span>Language</span>
                    <select
                      value={editVendorForm.vendor_language}
                      onChange={(e) =>
                        setEditVendorForm({
                          ...editVendorForm,
                          vendor_language: e.target.value,
                        })
                      }
                      className="w-full h-10 rounded-lg border border-slate-300 bg-white px-3 text-sm text-slate-900 dark:border-slate-700 dark:bg-slate-950 dark:text-white"
                    >
                      <option value="hi">Hindi (hi)</option>
                      <option value="mr">Marathi (mr)</option>
                      <option value="en">English (en)</option>
                    </select>
                  </label>
                </div>
                <Button type="submit" className="w-full">
                  Save Vendor Profile
                </Button>
              </form>
              {selectedVendor.phone_history.length > 0 && (
                <div className="space-y-1.5 pt-2 border-t border-slate-200 dark:border-slate-800">
                  <h4 className="text-xs font-semibold uppercase text-slate-500 dark:text-slate-400">
                    Previous Numbers
                  </h4>
                  {selectedVendor.phone_history.map((ph) => (
                    <div
                      key={ph.id}
                      className="text-xs px-3 py-2 rounded-lg bg-slate-50 border border-slate-200 dark:bg-slate-950 dark:border-slate-800 font-mono text-slate-600 dark:text-slate-400"
                    >
                      {ph.old_phone} → {ph.new_phone}
                    </div>
                  ))}
                </div>
              )}
            </>
          )}
        </DialogContent>
      </Dialog>

      {/* Old-Part Photo Proof Modal */}
      <Dialog
        open={!!photoPreview}
        onOpenChange={(open) => !open && closePhotoPreview()}
      >
        <DialogContent className="space-y-4">
          {photoPreview && (
            <>
              <DialogTitle className="font-mono text-amber-700 dark:text-amber-300">
                Old-Part Photo Proof · {photoPreview.ticketId}
              </DialogTitle>
              <div className="rounded-xl overflow-hidden border border-slate-200 dark:border-slate-800 bg-slate-100 dark:bg-slate-950 flex items-center justify-center max-h-[65vh]">
                {/* eslint-disable-next-line @next/next/no-img-element */}
                <img
                  src={photoPreview.url}
                  alt={`Old part photo proof for ${photoPreview.ticketId}`}
                  className="max-h-[65vh] w-auto object-contain"
                />
              </div>
              <div className="flex justify-end gap-2">
                <Button
                  type="button"
                  variant="secondary"
                  size="sm"
                  onClick={() => {
                    const tid = photoPreview.ticketId;
                    closePhotoPreview();
                    openTicket(tid);
                  }}
                >
                  Inspect Ticket
                </Button>
                <Button type="button" size="sm" onClick={closePhotoPreview}>
                  Close
                </Button>
              </div>
            </>
          )}
        </DialogContent>
      </Dialog>

      <GuidedTour open={tourOpen} onClose={closeTour} steps={tourSteps} />
    </div>
  );
}

function SideBtn({
  active,
  onClick,
  icon,
  badge,
  badgeVariant = "amber",
  dataTour,
  children,
}: {
  active: boolean;
  onClick: () => void;
  icon: React.ReactNode;
  badge?: number;
  badgeVariant?: "amber" | "rose";
  dataTour?: string;
  children: React.ReactNode;
}) {
  return (
    <button
      onClick={onClick}
      data-tour={dataTour}
      className={`w-full flex items-center justify-between px-3.5 py-2.5 rounded-lg text-sm font-medium transition cursor-pointer ${
        active
          ? "bg-amber-50 text-amber-800 border border-amber-300 dark:bg-amber-500/15 dark:text-amber-300 dark:border-amber-500/30"
          : "text-slate-600 hover:bg-slate-100 hover:text-slate-900 dark:text-slate-400 dark:hover:bg-slate-900 dark:hover:text-slate-200 border border-transparent"
      }`}
    >
      <span className="flex items-center gap-3">
        {icon}
        {children}
      </span>
      {badge !== undefined && (
        <Badge variant={badgeVariant} className="px-2 py-0 text-xs">
          {badge}
        </Badge>
      )}
    </button>
  );
}
