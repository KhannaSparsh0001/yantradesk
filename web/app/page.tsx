"use client";

import React, { useCallback, useEffect, useState } from "react";
import {
  Activity,
  AlertTriangle,
  CheckCircle2,
  ClipboardCheck,
  Cog,
  LogOut,
  RefreshCw,
  ShieldAlert,
  ShieldCheck,
  Users,
  Wrench,
  XCircle,
} from "lucide-react";
import {
  api,
  Asset,
  AuditLog,
  Customer,
  PartCatalogItem,
  QcReconciliation,
  ServiceTicket,
  SupervisorInfo,
  Technician,
  TicketDetail,
} from "../lib/api";

type Tab = "tickets" | "qc" | "customers" | "inventory" | "audit";

export default function YantraDeskConsole() {
  const [token, setToken] = useState<string | null>(null);
  const [supervisor, setSupervisor] = useState<SupervisorInfo | null>(null);
  const [email, setEmail] = useState("admin@yantradesk.in");
  const [password, setPassword] = useState("admin123");
  const [authError, setAuthError] = useState<string | null>(null);

  const [tab, setTab] = useState<Tab>("tickets");
  const [autoRefresh, setAutoRefresh] = useState(true);
  const [loading, setLoading] = useState(false);

  const [tickets, setTickets] = useState<ServiceTicket[]>([]);
  const [disputes, setDisputes] = useState<QcReconciliation[]>([]);
  const [customers, setCustomers] = useState<Customer[]>([]);
  const [auditFeed, setAuditFeed] = useState<AuditLog[]>([]);
  const [technicians, setTechnicians] = useState<Technician[]>([]);
  const [parts, setParts] = useState<PartCatalogItem[]>([]);

  const [selectedTicket, setSelectedTicket] = useState<TicketDetail | null>(null);
  const [selectedCustomer, setSelectedCustomer] = useState<{
    customer: Customer;
    assets: Asset[];
  } | null>(null);

  // Customer create form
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
  const [editCredit, setEditCredit] = useState("");

  useEffect(() => {
    const saved = localStorage.getItem("yd_token");
    const savedSup = localStorage.getItem("yd_sup");
    if (saved) setToken(saved);
    if (savedSup) setSupervisor(JSON.parse(savedSup));
  }, []);

  const refreshAll = useCallback(async () => {
    if (!token) return;
    setLoading(true);
    try {
      const [t, d, c, a, tech, p] = await Promise.all([
        api.listTickets(token),
        api.listQcDisputes(token),
        api.listCustomers(token),
        api.listAuditFeed(token),
        api.listTechnicians(token),
        api.listParts(token),
      ]);
      setTickets(t);
      setDisputes(d);
      setCustomers(c);
      setAuditFeed(a);
      setTechnicians(tech);
      setParts(p);
    } catch (err) {
      console.error("Refresh failed:", err);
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

  async function handleLogin(e: React.FormEvent) {
    e.preventDefault();
    setAuthError(null);
    try {
      const res = await api.login(email, password);
      localStorage.setItem("yd_token", res.token);
      localStorage.setItem("yd_sup", JSON.stringify(res.supervisor));
      setToken(res.token);
      setSupervisor(res.supervisor);
    } catch (err: unknown) {
      setAuthError(err instanceof Error ? err.message : "Login failed");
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
    await api.approveTicket(
      token,
      ticketId,
      approved,
      approved ? "Approved via Supervisor Console" : "Rejected via Supervisor Console"
    );
    await refreshAll();
    if (selectedTicket?.ticket.id === ticketId) {
      setSelectedTicket(await api.getTicketDetail(token, ticketId));
    }
  }

  async function openTicket(id: string) {
    if (!token) return;
    setSelectedTicket(await api.getTicketDetail(token, id));
  }

  async function openCustomer(id: string) {
    if (!token) return;
    const detail = await api.getCustomer(token, id);
    setSelectedCustomer(detail);
    setEditCredit(String(detail.customer.credit_limit));
  }

  async function handleCreateCustomer(e: React.FormEvent) {
    e.preventDefault();
    if (!token) return;
    await api.createCustomer(token, {
      ...newCust,
      credit_limit: Number(newCust.credit_limit) || 0,
    });
    setNewCust({
      name: "",
      company_name: "",
      phone: "",
      preferred_language: "hi",
      site_address: "",
      credit_limit: "100000",
    });
    await refreshAll();
  }

  async function handleUpdateCredit(e: React.FormEvent) {
    e.preventDefault();
    if (!token || !selectedCustomer) return;
    await api.updateCustomer(token, selectedCustomer.customer.id, {
      credit_limit: Number(editCredit) || 0,
    });
    await openCustomer(selectedCustomer.customer.id);
    await refreshAll();
  }

  async function handleAddAsset(e: React.FormEvent) {
    e.preventDefault();
    if (!token || !selectedCustomer) return;
    await api.createAsset(token, selectedCustomer.customer.id, newAsset);
    setNewAsset({
      serial_no: "",
      model_code: "",
      equipment_type: "Chiller",
      install_date: "2026-01-01",
    });
    await openCustomer(selectedCustomer.customer.id);
  }

  if (!token) {
    return (
      <div className="min-h-screen flex items-center justify-center p-6 bg-[#0b1120]">
        <form
          onSubmit={handleLogin}
          className="w-full max-w-md bg-slate-900 border border-slate-800 rounded-2xl p-8 shadow-2xl space-y-5"
        >
          <div className="flex items-center gap-3">
            <div className="p-2.5 rounded-xl bg-amber-500/10 border border-amber-500/30">
              <Cog className="w-7 h-7 text-amber-400" />
            </div>
            <div>
              <h1 className="text-xl font-bold tracking-tight text-white">
                YantraDesk Console
              </h1>
              <p className="text-xs text-slate-400">
                Supervisor Approvals · 3-Way Vendor QC · Agent Audit
              </p>
            </div>
          </div>

          {authError && (
            <div className="p-3 rounded-lg bg-rose-500/10 border border-rose-500/30 text-rose-300 text-sm">
              {authError}
            </div>
          )}

          <div className="space-y-3">
            <label className="block text-xs font-medium text-slate-300">
              Supervisor Email
              <input
                type="email"
                value={email}
                onChange={(e) => setEmail(e.target.value)}
                className="mt-1 w-full rounded-lg bg-slate-950 border border-slate-700 px-3 py-2 text-sm text-white focus:border-amber-400 focus:outline-none"
                required
              />
            </label>
            <label className="block text-xs font-medium text-slate-300">
              Password
              <input
                type="password"
                value={password}
                onChange={(e) => setPassword(e.target.value)}
                className="mt-1 w-full rounded-lg bg-slate-950 border border-slate-700 px-3 py-2 text-sm text-white focus:border-amber-400 focus:outline-none"
                required
              />
            </label>
          </div>

          <button
            type="submit"
            className="w-full py-2.5 rounded-lg bg-amber-500 hover:bg-amber-400 text-slate-950 font-semibold text-sm transition"
          >
            Sign In as Supervisor
          </button>
        </form>
      </div>
    );
  }

  const pendingApprovals = tickets.filter((t) => t.status === "AWAITING_APPROVAL");

  return (
    <div className="min-h-screen flex flex-col">
      {/* Top Bar */}
      <header className="border-b border-slate-800 bg-slate-900/80 backdrop-blur px-6 py-3 flex items-center justify-between">
        <div className="flex items-center gap-3">
          <Cog className="w-6 h-6 text-amber-400" />
          <span className="font-bold text-lg text-white">YantraDesk</span>
          <span className="text-xs px-2 py-0.5 rounded-full bg-emerald-500/15 text-emerald-300 border border-emerald-500/30">
            Admin &amp; QC Console
          </span>
        </div>

        <div className="flex items-center gap-4 text-xs">
          <label className="flex items-center gap-1.5 text-slate-300 cursor-pointer">
            <input
              type="checkbox"
              checked={autoRefresh}
              onChange={(e) => setAutoRefresh(e.target.checked)}
              className="accent-amber-400"
            />
            Live Poll (5s)
          </label>
          <button
            onClick={refreshAll}
            className="flex items-center gap-1 px-2.5 py-1.5 rounded-lg bg-slate-800 hover:bg-slate-700 text-slate-200"
          >
            <RefreshCw className={`w-3.5 h-3.5 ${loading ? "animate-spin" : ""}`} />
            Refresh
          </button>
          <span className="text-slate-400">{supervisor?.name}</span>
          <button
            onClick={handleLogout}
            className="flex items-center gap-1 px-2.5 py-1.5 rounded-lg bg-slate-800 hover:bg-rose-900/50 text-slate-200"
          >
            <LogOut className="w-3.5 h-3.5" />
            Logout
          </button>
        </div>
      </header>

      {/* KPI Strip */}
      <div className="grid grid-cols-2 md:grid-cols-4 gap-4 px-6 py-4 bg-slate-950/60 border-b border-slate-800/80">
        <StatCard label="Total Tickets" value={tickets.length} />
        <StatCard
          label="Awaiting Approval"
          value={pendingApprovals.length}
          accent="amber"
        />
        <StatCard label="QC / Vendor Disputes" value={disputes.length} accent="rose" />
        <StatCard label="Agent Audit Events" value={auditFeed.length} accent="emerald" />
      </div>

      {/* Navigation Tabs */}
      <nav className="px-6 pt-3 flex gap-2 border-b border-slate-800 bg-slate-900/40 overflow-x-auto">
        <TabBtn active={tab === "tickets"} onClick={() => setTab("tickets")} icon={<ClipboardCheck className="w-4 h-4" />}>
          Tickets &amp; Approvals ({pendingApprovals.length})
        </TabBtn>
        <TabBtn active={tab === "qc"} onClick={() => setTab("qc")} icon={<AlertTriangle className="w-4 h-4" />}>
          3-Way QC &amp; Disputes ({disputes.length})
        </TabBtn>
        <TabBtn active={tab === "customers"} onClick={() => setTab("customers")} icon={<Users className="w-4 h-4" />}>
          Customers &amp; Assets ({customers.length})
        </TabBtn>
        <TabBtn active={tab === "inventory"} onClick={() => setTab("inventory")} icon={<Wrench className="w-4 h-4" />}>
          Technicians &amp; Parts
        </TabBtn>
        <TabBtn active={tab === "audit"} onClick={() => setTab("audit")} icon={<Activity className="w-4 h-4" />}>
          Live Agent Activity ({auditFeed.length})
        </TabBtn>
      </nav>

      {/* Main Content */}
      <main className="flex-1 p-6 max-w-7xl w-full mx-auto space-y-6">
        {tab === "tickets" && (
          <div className="space-y-4">
            <h2 className="text-base font-semibold text-white">
              Service Tickets &amp; Human-in-the-Loop Approvals
            </h2>
            <div className="overflow-x-auto rounded-xl border border-slate-800 bg-slate-900">
              <table className="w-full text-left text-sm">
                <thead className="bg-slate-950/70 text-xs uppercase text-slate-400">
                  <tr>
                    <th className="px-4 py-3">Ticket</th>
                    <th className="px-4 py-3">Status</th>
                    <th className="px-4 py-3">Severity</th>
                    <th className="px-4 py-3">Warranty Rule</th>
                    <th className="px-4 py-3">Cost Split</th>
                    <th className="px-4 py-3">Actions</th>
                  </tr>
                </thead>
                <tbody className="divide-y divide-slate-800">
                  {tickets.length === 0 && (
                    <tr>
                      <td colSpan={6} className="px-4 py-8 text-center text-slate-500">
                        No tickets yet. Send an inbound message via WhatsApp or /orchestrator/inbound.
                      </td>
                    </tr>
                  )}
                  {tickets.map((t) => (
                    <tr key={t.id} className="hover:bg-slate-800/40">
                      <td className="px-4 py-3 font-mono text-xs text-amber-300">
                        {t.id}
                      </td>
                      <td className="px-4 py-3">
                        <StatusBadge status={t.status} />
                      </td>
                      <td className="px-4 py-3 text-xs">{t.severity}</td>
                      <td className="px-4 py-3 text-xs text-slate-300">
                        {t.warranty_decision || "—"}
                      </td>
                      <td className="px-4 py-3 font-mono text-xs text-slate-300">
                        {t.cost_split_json}
                      </td>
                      <td className="px-4 py-3 flex items-center gap-2">
                        <button
                          onClick={() => openTicket(t.id)}
                          className="px-2.5 py-1 rounded bg-slate-800 hover:bg-slate-700 text-xs text-white"
                        >
                          Inspect
                        </button>
                        {t.status === "AWAITING_APPROVAL" && (
                          <>
                            <button
                              onClick={() => handleApprove(t.id, true)}
                              className="px-2.5 py-1 rounded bg-emerald-600 hover:bg-emerald-500 text-xs text-white flex items-center gap-1"
                            >
                              <CheckCircle2 className="w-3.5 h-3.5" /> Approve
                            </button>
                            <button
                              onClick={() => handleApprove(t.id, false)}
                              className="px-2.5 py-1 rounded bg-rose-600 hover:bg-rose-500 text-xs text-white flex items-center gap-1"
                            >
                              <XCircle className="w-3.5 h-3.5" /> Reject
                            </button>
                          </>
                        )}
                      </td>
                    </tr>
                  ))}
                </tbody>
              </table>
            </div>
          </div>
        )}

        {tab === "qc" && (
          <div className="space-y-4">
            <h2 className="text-base font-semibold text-white">
              3-Way Quality Control &amp; Vendor Invoice Disputes
            </h2>
            <div className="grid gap-4">
              {disputes.length === 0 && (
                <div className="p-8 rounded-xl border border-slate-800 bg-slate-900 text-center text-slate-500">
                  No QC disputes or pending reconciliations.
                </div>
              )}
              {disputes.map((d) => (
                <div
                  key={d.id}
                  className="p-5 rounded-xl border border-rose-500/30 bg-slate-900 space-y-2"
                >
                  <div className="flex items-center justify-between">
                    <span className="font-mono text-sm text-amber-300">
                      Ticket {d.ticket_id} · Invoice {d.vendor_invoice_no || "N/A"}
                    </span>
                    <span className="px-2.5 py-0.5 rounded-full text-xs font-semibold bg-rose-500/20 text-rose-300 border border-rose-500/40">
                      {d.qc_status} · Discrepancy ₹{d.discrepancy_amount}
                    </span>
                  </div>
                  <p className="text-sm text-rose-200">{d.payment_hold_reason}</p>
                  <div className="grid md:grid-cols-2 gap-3 pt-2 text-xs font-mono">
                    <div className="p-3 rounded bg-slate-950 border border-slate-800">
                      <div className="text-slate-400 mb-1">Tech Consumed:</div>
                      {d.tech_consumed_parts_json}
                    </div>
                    <div className="p-3 rounded bg-slate-950 border border-slate-800">
                      <div className="text-slate-400 mb-1">Vendor Billed:</div>
                      {d.vendor_billed_parts_json}
                    </div>
                  </div>
                </div>
              ))}
            </div>
          </div>
        )}

        {tab === "customers" && (
          <div className="grid lg:grid-cols-3 gap-6">
            <div className="lg:col-span-2 space-y-4">
              <h2 className="text-base font-semibold text-white">
                Customer Profiles &amp; Equipment Assets
              </h2>
              <div className="rounded-xl border border-slate-800 bg-slate-900 divide-y divide-slate-800">
                {customers.map((c) => (
                  <div
                    key={c.id}
                    className="p-4 flex items-center justify-between hover:bg-slate-800/40"
                  >
                    <div>
                      <div className="font-semibold text-white">
                        {c.company_name}{" "}
                        <span className="text-xs font-mono text-slate-400">
                          ({c.id})
                        </span>
                      </div>
                      <div className="text-xs text-slate-400">
                        {c.name} · {c.phone} · Lang: {c.preferred_language.toUpperCase()} ·
                        Credit Limit: ₹{c.credit_limit.toLocaleString()}
                      </div>
                    </div>
                    <button
                      onClick={() => openCustomer(c.id)}
                      className="px-3 py-1.5 rounded-lg bg-slate-800 hover:bg-slate-700 text-xs text-amber-300"
                    >
                      Manage / Assets
                    </button>
                  </div>
                ))}
              </div>
            </div>

            <form
              onSubmit={handleCreateCustomer}
              className="p-5 rounded-xl border border-slate-800 bg-slate-900 space-y-3 h-fit"
            >
              <h3 className="font-semibold text-sm text-white">
                + Prepare New Customer Profile
              </h3>
              <input
                placeholder="Contact Name"
                value={newCust.name}
                onChange={(e) => setNewCust({ ...newCust, name: e.target.value })}
                className="w-full rounded bg-slate-950 border border-slate-700 px-3 py-2 text-xs text-white"
                required
              />
              <input
                placeholder="Company Name"
                value={newCust.company_name}
                onChange={(e) =>
                  setNewCust({ ...newCust, company_name: e.target.value })
                }
                className="w-full rounded bg-slate-950 border border-slate-700 px-3 py-2 text-xs text-white"
                required
              />
              <input
                placeholder="WhatsApp Phone (+91...)"
                value={newCust.phone}
                onChange={(e) => setNewCust({ ...newCust, phone: e.target.value })}
                className="w-full rounded bg-slate-950 border border-slate-700 px-3 py-2 text-xs text-white"
                required
              />
              <select
                value={newCust.preferred_language}
                onChange={(e) =>
                  setNewCust({ ...newCust, preferred_language: e.target.value })
                }
                className="w-full rounded bg-slate-950 border border-slate-700 px-3 py-2 text-xs text-white"
              >
                <option value="hi">Hindi (hi)</option>
                <option value="mr">Marathi (mr)</option>
                <option value="en">English (en)</option>
              </select>
              <input
                placeholder="Site Address"
                value={newCust.site_address}
                onChange={(e) =>
                  setNewCust({ ...newCust, site_address: e.target.value })
                }
                className="w-full rounded bg-slate-950 border border-slate-700 px-3 py-2 text-xs text-white"
                required
              />
              <input
                type="number"
                placeholder="Credit Limit (INR)"
                value={newCust.credit_limit}
                onChange={(e) =>
                  setNewCust({ ...newCust, credit_limit: e.target.value })
                }
                className="w-full rounded bg-slate-950 border border-slate-700 px-3 py-2 text-xs text-white"
              />
              <button
                type="submit"
                className="w-full py-2 rounded-lg bg-amber-500 hover:bg-amber-400 text-slate-950 font-semibold text-xs"
              >
                Create Customer
              </button>
            </form>
          </div>
        )}

        {tab === "inventory" && (
          <div className="grid md:grid-cols-2 gap-6">
            <div className="space-y-3">
              <h2 className="text-base font-semibold text-white">Field Technicians</h2>
              <div className="rounded-xl border border-slate-800 bg-slate-900 divide-y divide-slate-800">
                {technicians.map((t) => (
                  <div key={t.id} className="p-4 text-xs space-y-1">
                    <div className="font-semibold text-sm text-white">
                      {t.name} <span className="text-slate-400">({t.zone})</span>
                    </div>
                    <div className="text-slate-400">
                      {t.phone} · Lang: {t.preferred_language} · Skills: {t.skills_json}
                    </div>
                  </div>
                ))}
              </div>
            </div>

            <div className="space-y-3">
              <h2 className="text-base font-semibold text-white">Spare Parts Catalog</h2>
              <div className="rounded-xl border border-slate-800 bg-slate-900 divide-y divide-slate-800">
                {parts.map((p) => (
                  <div key={p.sku} className="p-4 text-xs space-y-1">
                    <div className="flex justify-between font-semibold text-sm text-white">
                      <span>{p.part_name}</span>
                      <span className="font-mono text-amber-300">{p.sku}</span>
                    </div>
                    <div className="text-slate-400">
                      Stock: {p.stock_qty} · MRP: ₹{p.customer_mrp} · Category: {p.category}
                    </div>
                  </div>
                ))}
              </div>
            </div>
          </div>
        )}

        {tab === "audit" && (
          <div className="space-y-4">
            <h2 className="text-base font-semibold text-white">
              Live Agent Activity &amp; SIE Telemetry (`audit_logs`)
            </h2>
            <div className="space-y-2">
              {auditFeed.map((a) => (
                <div
                  key={a.id}
                  className="p-4 rounded-xl border border-slate-800 bg-slate-900 text-xs space-y-1.5"
                >
                  <div className="flex flex-wrap items-center justify-between gap-2">
                    <div className="flex items-center gap-2">
                      <span className="px-2 py-0.5 rounded bg-slate-800 font-mono text-amber-300">
                        {a.stage}
                      </span>
                      {a.ticket_id && (
                        <span className="font-mono text-slate-400">{a.ticket_id}</span>
                      )}
                      {a.sie_model_used && (
                        <span className="px-2 py-0.5 rounded bg-indigo-500/20 text-indigo-300">
                          SIE: {a.sie_model_used}
                        </span>
                      )}
                      {a.confidence_score !== null && (
                        <span className="text-emerald-300">
                          conf: {a.confidence_score.toFixed(2)}
                        </span>
                      )}
                      {a.guard_passed !== null && (
                        <span
                          className={`flex items-center gap-1 px-2 py-0.5 rounded ${
                            a.guard_passed === 1
                              ? "bg-emerald-500/20 text-emerald-300"
                              : "bg-rose-500/20 text-rose-300"
                          }`}
                        >
                          {a.guard_passed === 1 ? (
                            <ShieldCheck className="w-3 h-3" />
                          ) : (
                            <ShieldAlert className="w-3 h-3" />
                          )}
                          {a.guard_passed === 1 ? "GUARD PASS" : "GUARD BLOCK"}
                        </span>
                      )}
                    </div>
                    <span className="text-slate-500">{a.timestamp}</span>
                  </div>
                  <p className="text-slate-200 text-sm">{a.decision_summary}</p>
                </div>
              ))}
            </div>
          </div>
        )}
      </main>

      {/* Ticket Detail Modal */}
      {selectedTicket && (
        <div className="fixed inset-0 bg-black/70 flex items-center justify-center p-4 z-50">
          <div className="bg-slate-900 border border-slate-700 rounded-2xl max-w-3xl w-full max-h-[85vh] overflow-y-auto p-6 space-y-4">
            <div className="flex justify-between items-center">
              <h3 className="font-bold text-white font-mono">
                Ticket {selectedTicket.ticket.id} ({selectedTicket.ticket.status})
              </h3>
              <button
                onClick={() => setSelectedTicket(null)}
                className="text-xs px-2.5 py-1 rounded bg-slate-800 text-slate-300"
              >
                Close
              </button>
            </div>
            <div className="text-xs space-y-1 text-slate-300">
              <div>Warranty Decision: {selectedTicket.ticket.warranty_decision || "—"}</div>
              <div>Cost Split: {selectedTicket.ticket.cost_split_json}</div>
              <div>Fault: {selectedTicket.ticket.fault_summary}</div>
            </div>

            <div className="space-y-2">
              <h4 className="text-xs font-semibold uppercase text-slate-400">
                WhatsApp Messages
              </h4>
              {selectedTicket.messages.map((m) => (
                <div
                  key={m.id}
                  className="p-3 rounded-lg bg-slate-950 border border-slate-800 text-xs"
                >
                  <div className="flex justify-between text-slate-400 mb-1">
                    <span>
                      {m.direction} · {m.sender_role} ({m.sender_phone})
                    </span>
                    <span>Guard: {m.guard_status}</span>
                  </div>
                  <div className="text-slate-200">{m.translated_text || m.raw_text}</div>
                </div>
              ))}
            </div>
          </div>
        </div>
      )}

      {/* Customer Detail / Edit Modal */}
      {selectedCustomer && (
        <div className="fixed inset-0 bg-black/70 flex items-center justify-center p-4 z-50">
          <div className="bg-slate-900 border border-slate-700 rounded-2xl max-w-2xl w-full max-h-[85vh] overflow-y-auto p-6 space-y-5">
            <div className="flex justify-between items-center">
              <h3 className="font-bold text-white">
                {selectedCustomer.customer.company_name}
              </h3>
              <button
                onClick={() => setSelectedCustomer(null)}
                className="text-xs px-2.5 py-1 rounded bg-slate-800 text-slate-300"
              >
                Close
              </button>
            </div>

            <form onSubmit={handleUpdateCredit} className="flex gap-2 items-end">
              <label className="text-xs text-slate-300 flex-1">
                Credit Limit (INR)
                <input
                  type="number"
                  value={editCredit}
                  onChange={(e) => setEditCredit(e.target.value)}
                  className="mt-1 w-full rounded bg-slate-950 border border-slate-700 px-3 py-1.5 text-xs text-white"
                />
              </label>
              <button
                type="submit"
                className="px-3 py-1.5 rounded bg-amber-500 text-slate-950 font-semibold text-xs"
              >
                Save Credit Limit
              </button>
            </form>

            <div className="space-y-2">
              <h4 className="text-xs font-semibold uppercase text-slate-400">
                Registered Assets ({selectedCustomer.assets.length})
              </h4>
              {selectedCustomer.assets.map((a) => (
                <div
                  key={a.id}
                  className="p-2.5 rounded bg-slate-950 border border-slate-800 text-xs flex justify-between"
                >
                  <span className="font-mono text-amber-300">{a.serial_no}</span>
                  <span className="text-slate-300">
                    {a.model_code} ({a.equipment_type})
                  </span>
                </div>
              ))}
            </div>

            <form onSubmit={handleAddAsset} className="grid grid-cols-2 gap-2 pt-2 border-t border-slate-800">
              <input
                placeholder="Serial No (e.g. CH-9901)"
                value={newAsset.serial_no}
                onChange={(e) =>
                  setNewAsset({ ...newAsset, serial_no: e.target.value })
                }
                className="rounded bg-slate-950 border border-slate-700 px-3 py-1.5 text-xs text-white"
                required
              />
              <input
                placeholder="Model Code"
                value={newAsset.model_code}
                onChange={(e) =>
                  setNewAsset({ ...newAsset, model_code: e.target.value })
                }
                className="rounded bg-slate-950 border border-slate-700 px-3 py-1.5 text-xs text-white"
                required
              />
              <select
                value={newAsset.equipment_type}
                onChange={(e) =>
                  setNewAsset({ ...newAsset, equipment_type: e.target.value })
                }
                className="rounded bg-slate-950 border border-slate-700 px-3 py-1.5 text-xs text-white"
              >
                <option value="Chiller">Chiller</option>
                <option value="DG_Set">DG_Set</option>
                <option value="Compressor">Compressor</option>
                <option value="HVAC">HVAC</option>
              </select>
              <button
                type="submit"
                className="rounded bg-emerald-600 hover:bg-emerald-500 text-white font-semibold text-xs py-1.5"
              >
                + Attach Asset
              </button>
            </form>
          </div>
        </div>
      )}
    </div>
  );
}

function StatCard({
  label,
  value,
  accent,
}: {
  label: string;
  value: number;
  accent?: "amber" | "rose" | "emerald";
}) {
  const color =
    accent === "amber"
      ? "text-amber-400"
      : accent === "rose"
      ? "text-rose-400"
      : accent === "emerald"
      ? "text-emerald-400"
      : "text-white";
  return (
    <div className="p-3.5 rounded-xl border border-slate-800 bg-slate-900/70">
      <div className="text-xs text-slate-400">{label}</div>
      <div className={`text-2xl font-bold mt-0.5 ${color}`}>{value}</div>
    </div>
  );
}

function TabBtn({
  active,
  onClick,
  icon,
  children,
}: {
  active: boolean;
  onClick: () => void;
  icon: React.ReactNode;
  children: React.ReactNode;
}) {
  return (
    <button
      onClick={onClick}
      className={`flex items-center gap-2 px-4 py-2.5 text-xs font-medium border-b-2 transition whitespace-nowrap ${
        active
          ? "border-amber-400 text-amber-300"
          : "border-transparent text-slate-400 hover:text-slate-200"
      }`}
    >
      {icon}
      {children}
    </button>
  );
}

function StatusBadge({ status }: { status: string }) {
  const styles: Record<string, string> = {
    AWAITING_APPROVAL: "bg-amber-500/20 text-amber-300 border-amber-500/40",
    DISPATCHED: "bg-indigo-500/20 text-indigo-300 border-indigo-500/40",
    BILL_DISPUTED: "bg-rose-500/20 text-rose-300 border-rose-500/40",
    NEEDS_CLARIFICATION: "bg-orange-500/20 text-orange-300 border-orange-500/40",
    CLOSED: "bg-emerald-500/20 text-emerald-300 border-emerald-500/40",
  };
  return (
    <span
      className={`px-2 py-0.5 rounded-full text-[11px] font-semibold border ${
        styles[status] || "bg-slate-800 text-slate-300 border-slate-700"
      }`}
    >
      {status}
    </span>
  );
}
