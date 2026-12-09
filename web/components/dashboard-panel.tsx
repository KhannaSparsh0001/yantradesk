"use client";

import React, { useMemo, useState } from "react";
import {
  Activity,
  AlertTriangle,
  BarChart3,
  Bot,
  CheckCircle2,
  ChevronDown,
  ChevronUp,
  ClipboardCheck,
  Clock,
  IndianRupee,
  Search,
  ShieldAlert,
  ShieldCheck,
  Timer,
  UserCheck,
  Users,
} from "lucide-react";
import { Card, CardContent, CardHeader, CardTitle } from "@/components/ui/card";
import { Badge } from "@/components/ui/badge";
import { Button } from "@/components/ui/button";
import { Input } from "@/components/ui/input";
import { ConfidenceBar, StatusBadge } from "@/components/badges";
import {
  AuditLog,
  ContractWithClauses,
  Customer,
  PmWatchlistItem,
  QcReconciliation,
  ServiceTicket,
  Technician,
} from "@/lib/api";

type TimePeriod = "all" | "today" | "week" | "month";
type DashboardSubTab = "overview" | "analytics" | "accounts";
type TicketFilter = "urgent" | "awaiting" | "p1" | "disputed" | "all";
type AuditOutcomeFilter = "all" | "autonomous" | "human" | "guard_blocked";

export function DashboardPanel({
  tickets,
  disputes,
  customers,
  auditFeed,
  technicians = [],
  contracts = [],
  pmWatchlist = [],
  onNavigate,
  onInspectTicket,
  onInspectCustomer,
}: {
  tickets: ServiceTicket[];
  disputes: QcReconciliation[];
  customers: Customer[];
  auditFeed: AuditLog[];
  technicians?: Technician[];
  contracts?: ContractWithClauses[];
  pmWatchlist?: PmWatchlistItem[];
  onNavigate: (tab: "tickets" | "qc" | "customers" | "audit") => void;
  onInspectTicket: (id: string) => void;
  onInspectCustomer?: (id: string) => void;
}) {
  const [period, setPeriod] = useState<TimePeriod>("all");
  const [subTab, setSubTab] = useState<DashboardSubTab>("overview");
  const [ticketFilter, setTicketFilter] = useState<TicketFilter>("urgent");
  const [ticketSearch, setTicketSearch] = useState("");
  const [auditOutcome, setAuditOutcome] = useState<AuditOutcomeFilter>("all");
  const [auditStage, setAuditStage] = useState<string>("ALL");
  const [expandedAuditId, setExpandedAuditId] = useState<string | null>(null);
  const [accountSearch, setAccountSearch] = useState("");
  const [accountAlertOnly, setAccountAlertOnly] = useState(false);

  const customerMap = useMemo(
    () => new Map(customers.map((c) => [c.id, c])),
    [customers]
  );
  const techMap = useMemo(
    () => new Map(technicians.map((t) => [t.id, t])),
    [technicians]
  );
  const contractByCustomer = useMemo(() => {
    const map = new Map<string, ContractWithClauses["contract"]>();
    for (const item of contracts) {
      if (!map.has(item.contract.customer_id)) {
        map.set(item.contract.customer_id, item.contract);
      }
    }
    return map;
  }, [contracts]);

  // Period filtering + prior comparable window for honest deltas
  const { periodTickets, prevTickets, periodDisputes, periodAudit, prevAudit } =
    useMemo(() => {
      if (period === "all") {
        return {
          periodTickets: tickets,
          prevTickets: [] as ServiceTicket[],
          periodDisputes: disputes,
          periodAudit: auditFeed,
          prevAudit: [] as AuditLog[],
        };
      }
      const now = Date.now();
      const dayMs = 86_400_000;
      const windowMs =
        period === "today" ? dayMs : period === "week" ? 7 * dayMs : 30 * dayMs;
      const curStart = now - windowMs;
      const prevStart = now - 2 * windowMs;

      const inCur = (iso: string) => {
        const ts = Date.parse(iso);
        return !Number.isNaN(ts) && ts >= curStart;
      };
      const inPrev = (iso: string) => {
        const ts = Date.parse(iso);
        return !Number.isNaN(ts) && ts >= prevStart && ts < curStart;
      };

      return {
        periodTickets: tickets.filter((t) => inCur(t.created_at)),
        prevTickets: tickets.filter((t) => inPrev(t.created_at)),
        periodDisputes: disputes.filter((d) => inCur(d.updated_at)),
        periodAudit: auditFeed.filter((a) => inCur(a.timestamp)),
        prevAudit: auditFeed.filter((a) => inPrev(a.timestamp)),
      };
    }, [period, tickets, disputes, auditFeed]);

  const pendingApprovals = periodTickets.filter(
    (t) => t.status === "AWAITING_APPROVAL"
  );
  const prevPendingApprovals = prevTickets.filter(
    (t) => t.status === "AWAITING_APPROVAL"
  );
  const totalBlockedInr = periodDisputes.reduce(
    (sum, d) => sum + (d.discrepancy_amount || 0),
    0
  );
  const guardPasses = periodAudit.filter((a) => a.guard_passed === 1).length;
  const guardBlocks = periodAudit.filter((a) => a.guard_passed === 0).length;

  const ticketSpark = useMemo(
    () => buildDailySparkline(tickets.map((t) => t.created_at), 7),
    [tickets]
  );
  const approvalSpark = useMemo(
    () =>
      buildDailySparkline(
        tickets
          .filter((t) => t.status === "AWAITING_APPROVAL")
          .map((t) => t.created_at),
        7
      ),
    [tickets]
  );
  const disputeSpark = useMemo(
    () => buildDailySparkline(disputes.map((d) => d.updated_at), 7),
    [disputes]
  );
  const auditSpark = useMemo(
    () => buildDailySparkline(auditFeed.map((a) => a.timestamp), 7),
    [auditFeed]
  );

  // Enrich tickets with priority, SLA remaining, customer & technician info
  const enrichedTickets = useMemo(() => {
    const now = Date.now();
    return tickets.map((t) => {
      const cust = customerMap.get(t.customer_id);
      const tech = t.assigned_tech_id ? techMap.get(t.assigned_tech_id) : undefined;
      const contract = contractByCustomer.get(t.customer_id);
      const slaHours = contract?.sla_response_hours ?? 4;
      const penaltyPerHr = contract?.sla_penalty_per_hr ?? 0;
      const createdMs = Date.parse(t.created_at);
      const isClosed = t.status === "CLOSED" || t.status === "REJECTED";
      const remainingMs = Number.isNaN(createdMs)
        ? null
        : createdMs + slaHours * 3_600_000 - now;

      let priority: "Critical" | "High" | "Medium" | "Low" = "Medium";
      if (isClosed) {
        priority = "Low";
      } else if (
        t.severity === "P1_SLA_RISK" ||
        (remainingMs !== null && remainingMs <= 2 * 3_600_000)
      ) {
        priority = "Critical";
      } else if (
        t.status === "AWAITING_APPROVAL" ||
        t.status === "BILL_DISPUTED"
      ) {
        priority = "High";
      }

      const urgencyScore =
        (isClosed ? 0 : 100) +
        (priority === "Critical"
          ? 40
          : priority === "High"
            ? 25
            : priority === "Medium"
              ? 10
              : 0) +
        (t.status === "AWAITING_APPROVAL" ? 15 : 0) +
        (remainingMs !== null && remainingMs < 0 && !isClosed ? 20 : 0);

      return {
        ticket: t,
        customerName: cust?.company_name || t.customer_id,
        techName: tech?.name || null,
        slaHours,
        penaltyPerHr,
        remainingMs,
        isClosed,
        priority,
        urgencyScore,
      };
    });
  }, [tickets, customerMap, techMap, contractByCustomer]);

  const filteredTickets = useMemo(() => {
    const q = ticketSearch.trim().toLowerCase();
    return enrichedTickets
      .filter((item) => {
        const t = item.ticket;
        if (ticketFilter === "awaiting" && t.status !== "AWAITING_APPROVAL") {
          return false;
        }
        if (ticketFilter === "p1" && t.severity !== "P1_SLA_RISK") {
          return false;
        }
        if (ticketFilter === "disputed" && t.status !== "BILL_DISPUTED") {
          return false;
        }
        if (q) {
          const hay = `${t.id} ${item.customerName} ${item.techName || ""} ${
            t.fault_summary || ""
          } ${t.warranty_decision || ""}`.toLowerCase();
          if (!hay.includes(q)) return false;
        }
        return true;
      })
      .sort((a, b) => {
        if (ticketFilter === "urgent") {
          return b.urgencyScore - a.urgencyScore;
        }
        return Date.parse(b.ticket.created_at) - Date.parse(a.ticket.created_at);
      });
  }, [enrichedTickets, ticketFilter, ticketSearch]);

  const auditStages = useMemo(() => {
    const set = new Set(auditFeed.map((a) => a.stage));
    return ["ALL", ...Array.from(set)];
  }, [auditFeed]);

  const filteredAudit = useMemo(() => {
    return auditFeed.filter((a) => {
      if (auditStage !== "ALL" && a.stage !== auditStage) return false;
      if (auditOutcome === "autonomous" && a.actor_id) return false;
      if (auditOutcome === "human" && !a.actor_id) return false;
      if (auditOutcome === "guard_blocked" && a.guard_passed !== 0) return false;
      return true;
    });
  }, [auditFeed, auditStage, auditOutcome]);

  // Rule-Based SLA Risk Monitor (open tickets only)
  const slaRisks = useMemo(() => {
    return enrichedTickets
      .filter((item) => !item.isClosed && item.remainingMs !== null)
      .sort((a, b) => (a.remainingMs ?? 0) - (b.remainingMs ?? 0))
      .slice(0, 5);
  }, [enrichedTickets]);

  // Operational Analytics derived strictly from live arrays
  const analytics = useMemo(() => {
    const total = tickets.length;
    const closed = tickets.filter((t) => t.status === "CLOSED").length;
    const dispatched = tickets.filter((t) => t.status === "DISPATCHED").length;
    const awaiting = tickets.filter((t) => t.status === "AWAITING_APPROVAL").length;
    const clarification = tickets.filter(
      (t) => t.status === "NEEDS_CLARIFICATION"
    ).length;
    const disputed = tickets.filter((t) => t.status === "BILL_DISPUTED").length;
    const rejected = tickets.filter((t) => t.status === "REJECTED").length;
    const repeatFaults = tickets.filter(
      (t) => t.warranty_decision === "REPEAT_FAULT_CALLBACK"
    ).length;

    const closedDurationsMs = tickets
      .filter((t) => t.status === "CLOSED")
      .map((t) => Date.parse(t.updated_at) - Date.parse(t.created_at))
      .filter((d) => !Number.isNaN(d) && d >= 0);
    const avgResolutionMs =
      closedDurationsMs.length > 0
        ? closedDurationsMs.reduce((s, x) => s + x, 0) / closedDurationsMs.length
        : null;

    const techWorkload = technicians.map((tech) => {
      const assigned = tickets.filter((t) => t.assigned_tech_id === tech.id);
      const active = assigned.filter(
        (t) => t.status !== "CLOSED" && t.status !== "REJECTED"
      ).length;
      const completed = assigned.filter((t) => t.status === "CLOSED").length;
      return { tech, active, completed, total: assigned.length };
    });

    return {
      total,
      closed,
      dispatched,
      awaiting,
      clarification,
      disputed,
      rejected,
      repeatFaults,
      avgResolutionMs,
      techWorkload,
    };
  }, [tickets, technicians]);

  // Enriched B2B accounts
  const enrichedCustomers = useMemo(() => {
    const q = accountSearch.trim().toLowerCase();
    return customers
      .map((c) => {
        const activeTickets = tickets.filter(
          (t) =>
            t.customer_id === c.id &&
            t.status !== "CLOSED" &&
            t.status !== "REJECTED"
        ).length;
        const contract = contractByCustomer.get(c.id);
        const pmOverdue = pmWatchlist.filter(
          (p) => p.customer_id === c.id && p.pm_status === "OVERDUE"
        ).length;
        const pmDueSoon = pmWatchlist.filter(
          (p) => p.customer_id === c.id && p.pm_status === "DUE_SOON"
        ).length;
        return {
          customer: c,
          activeTickets,
          contract,
          pmOverdue,
          pmDueSoon,
        };
      })
      .filter((row) => {
        if (
          accountAlertOnly &&
          row.activeTickets === 0 &&
          row.pmOverdue === 0 &&
          row.pmDueSoon === 0
        ) {
          return false;
        }
        if (q) {
          const hay = `${row.customer.company_name} ${row.customer.name} ${row.customer.phone}`.toLowerCase();
          if (!hay.includes(q)) return false;
        }
        return true;
      });
  }, [customers, tickets, contractByCustomer, pmWatchlist, accountSearch, accountAlertOnly]);

  const openTicketCount = tickets.filter(
    (t) => t.status !== "CLOSED" && t.status !== "REJECTED"
  ).length;
  const closedTicketCount = tickets.filter((t) => t.status === "CLOSED").length;

  return (
    <div className="space-y-6">
      {/* Period Selector & Live Intelligence Header */}
      <div className="flex flex-wrap items-center justify-between gap-3">
        <div>
          <h2 className="text-sm font-semibold text-slate-900 dark:text-white">
            Operational KPIs &amp; Priority Queue
          </h2>
          <p className="text-xs text-slate-500 dark:text-slate-400">
            Click any KPI card to jump straight to its operational workspace
          </p>
        </div>
        <div className="inline-flex rounded-xl border border-slate-200 bg-white p-1 dark:border-slate-800 dark:bg-slate-900">
          {(
            [
              { id: "all", label: "All Time" },
              { id: "today", label: "Today" },
              { id: "week", label: "This Week" },
              { id: "month", label: "This Month" },
            ] as const
          ).map((opt) => (
            <button
              key={opt.id}
              type="button"
              onClick={() => setPeriod(opt.id)}
              className={`px-3 py-1 rounded-lg text-xs font-medium transition cursor-pointer ${
                period === opt.id
                  ? "bg-amber-500 text-slate-950 shadow-xs"
                  : "text-slate-600 hover:text-slate-900 dark:text-slate-400 dark:hover:text-white"
              }`}
            >
              {opt.label}
            </button>
          ))}
        </div>
      </div>

      {/* §2 Primary KPI Intelligence Grid */}
      <div className="grid grid-cols-1 sm:grid-cols-2 lg:grid-cols-4 gap-5">
        <KpiCard
          title="Total Service Tickets"
          tooltip="All breakdown & maintenance tickets ingested in the selected window."
          value={periodTickets.length}
          delta={computeDelta(periodTickets.length, prevTickets.length, period)}
          deltaPositiveIsGood={false}
          subtitle={`${openTicketCount} active · ${closedTicketCount} closed`}
          spark={ticketSpark}
          sparkColor="#f59e0b"
          icon={<ClipboardCheck className="w-5 h-5 text-amber-500 dark:text-amber-400" />}
          accent="text-slate-900 dark:text-white"
          onClick={() => onNavigate("tickets")}
        />
        <KpiCard
          title="Held for HITL Approval"
          tooltip="Out-of-warranty or PM-voided tickets paused awaiting supervisor sign-off."
          value={pendingApprovals.length}
          delta={computeDelta(
            pendingApprovals.length,
            prevPendingApprovals.length,
            period
          )}
          deltaPositiveIsGood={false}
          subtitle="Financial commitments paused"
          spark={approvalSpark}
          sparkColor="#d97706"
          icon={<CheckCircle2 className="w-5 h-5 text-amber-500 dark:text-amber-400" />}
          accent="text-amber-600 dark:text-amber-400"
          onClick={() => onNavigate("tickets")}
        />
        <KpiCard
          title="Vendor Overbilling Blocked"
          tooltip="Active 3-way QC invoice discrepancies held pending vendor credit note or override."
          value={`₹${totalBlockedInr.toLocaleString()}`}
          delta={null}
          deltaPositiveIsGood={false}
          subtitle={`${periodDisputes.length} active 3-way QC dispute(s)`}
          spark={disputeSpark}
          sparkColor="#f43f5e"
          icon={<IndianRupee className="w-5 h-5 text-rose-500 dark:text-rose-400" />}
          accent="text-rose-600 dark:text-rose-400"
          onClick={() => onNavigate("qc")}
        />
        <KpiCard
          title="SIE Audit & Guard Events"
          tooltip="Immutable SIE model evaluations and Qwen3Guard-Gen-4B outbound safety checks."
          value={periodAudit.length}
          delta={computeDelta(periodAudit.length, prevAudit.length, period)}
          deltaPositiveIsGood={true}
          subtitle={`${guardPasses} Guard pass · ${guardBlocks} block`}
          spark={auditSpark}
          sparkColor="#10b981"
          icon={<ShieldCheck className="w-5 h-5 text-emerald-600 dark:text-emerald-400" />}
          accent="text-emerald-600 dark:text-emerald-400"
          onClick={() => onNavigate("audit")}
        />
      </div>

      {/* Segmented Dashboard Sub-Tabs */}
      <div className="inline-flex flex-wrap gap-1 rounded-xl border border-slate-200 bg-white p-1 dark:border-slate-800 dark:bg-slate-900">
        <button
          type="button"
          onClick={() => setSubTab("overview")}
          className={`px-3.5 py-1.5 rounded-lg text-xs font-medium transition cursor-pointer ${
            subTab === "overview"
              ? "bg-slate-100 text-slate-900 font-semibold shadow-xs dark:bg-slate-800 dark:text-white"
              : "text-slate-600 hover:text-slate-900 dark:text-slate-400 dark:hover:text-white"
          }`}
        >
          Queue &amp; AI Decisions ({filteredTickets.length})
        </button>
        <button
          type="button"
          onClick={() => setSubTab("analytics")}
          className={`px-3.5 py-1.5 rounded-lg text-xs font-medium transition cursor-pointer ${
            subTab === "analytics"
              ? "bg-slate-100 text-slate-900 font-semibold shadow-xs dark:bg-slate-800 dark:text-white"
              : "text-slate-600 hover:text-slate-900 dark:text-slate-400 dark:hover:text-white"
          }`}
        >
          SLA Risk &amp; Analytics ({slaRisks.length})
        </button>
        <button
          type="button"
          onClick={() => setSubTab("accounts")}
          className={`px-3.5 py-1.5 rounded-lg text-xs font-medium transition cursor-pointer ${
            subTab === "accounts"
              ? "bg-slate-100 text-slate-900 font-semibold shadow-xs dark:bg-slate-800 dark:text-white"
              : "text-slate-600 hover:text-slate-900 dark:text-slate-400 dark:hover:text-white"
          }`}
        >
          B2B Accounts ({customers.length})
        </button>
      </div>

      {/* §3 Actionable Ticket Management + §4 AI Agent Decision Intelligence */}
      {subTab === "overview" && (
      <div className="grid lg:grid-cols-2 gap-6 items-start">
        <Card>
          <CardHeader className="space-y-3">
            <div className="flex items-center justify-between gap-2">
              <CardTitle className="flex items-center gap-2">
                <AlertTriangle className="w-4 h-4 text-amber-500" />
                Actionable Ticket Queue ({filteredTickets.length})
              </CardTitle>
              <Button variant="ghost" size="sm" onClick={() => onNavigate("tickets")}>
                View All
              </Button>
            </div>
            <div className="flex flex-wrap items-center gap-1.5">
              {(
                [
                  { id: "urgent", label: "Urgent First" },
                  { id: "awaiting", label: "Awaiting Approval" },
                  { id: "p1", label: "P1 SLA Risk" },
                  { id: "disputed", label: "Bill Disputed" },
                  { id: "all", label: "All" },
                ] as const
              ).map((f) => (
                <button
                  key={f.id}
                  type="button"
                  onClick={() => setTicketFilter(f.id)}
                  className={`px-2.5 py-1 rounded-full text-[11px] font-medium transition cursor-pointer ${
                    ticketFilter === f.id
                      ? "bg-amber-500 text-slate-950"
                      : "bg-slate-100 text-slate-600 hover:bg-slate-200 dark:bg-slate-800 dark:text-slate-300 dark:hover:bg-slate-700"
                  }`}
                >
                  {f.label}
                </button>
              ))}
              <div className="relative flex-1 min-w-[140px]">
                <Search className="w-3.5 h-3.5 text-slate-400 absolute left-2.5 top-1/2 -translate-y-1/2" />
                <Input
                  value={ticketSearch}
                  onChange={(e) => setTicketSearch(e.target.value)}
                  placeholder="Filter ticket, customer..."
                  className="h-7 pl-7 text-xs"
                />
              </div>
            </div>
          </CardHeader>
          <CardContent className="space-y-2.5">
            {filteredTickets.length === 0 ? (
              <p className="text-sm text-slate-500 py-6 text-center">
                No matching tickets. Send a WhatsApp message or run{" "}
                <code>.\scripts\verify_5_cases.ps1</code>.
              </p>
            ) : (
              filteredTickets.slice(0, 6).map((item) => {
                const t = item.ticket;
                const priorityVariant =
                  item.priority === "Critical"
                    ? "rose"
                    : item.priority === "High"
                      ? "amber"
                      : item.priority === "Medium"
                        ? "indigo"
                        : "default";

                return (
                  <div
                    key={t.id}
                    className="flex items-start justify-between gap-3 p-3 rounded-xl bg-slate-50 border border-slate-200 dark:bg-slate-950/70 dark:border-slate-800/80"
                  >
                    <div className="space-y-1 min-w-0">
                      <div className="flex flex-wrap items-center gap-1.5">
                        <span className="font-mono text-xs font-semibold text-amber-700 dark:text-amber-300">
                          {t.id}
                        </span>
                        <StatusBadge status={t.status} />
                        <Badge variant={priorityVariant}>{item.priority}</Badge>
                        {!item.isClosed && item.remainingMs !== null && (
                          <span
                            className={`inline-flex items-center gap-1 text-[11px] font-mono px-1.5 py-0.5 rounded ${
                              item.remainingMs < 0
                                ? "bg-rose-500/10 text-rose-600 dark:text-rose-400"
                                : item.remainingMs < 2 * 3_600_000
                                  ? "bg-amber-500/10 text-amber-700 dark:text-amber-300"
                                  : "text-slate-500 dark:text-slate-400"
                            }`}
                          >
                            <Timer className="w-3 h-3" />
                            {formatSlaDelta(item.remainingMs)}
                          </span>
                        )}
                      </div>
                      <div className="text-xs font-medium text-slate-800 dark:text-slate-200 truncate">
                        {item.customerName}
                        {item.techName ? ` · Tech: ${item.techName}` : " · Unassigned"}
                      </div>
                      <p className="text-[11px] text-slate-500 dark:text-slate-400 line-clamp-1">
                        {t.warranty_decision || "Evaluating"} ·{" "}
                        {t.fault_summary || "Breakdown intake"} ·{" "}
                        {formatRelativeAge(t.created_at)}
                      </p>
                    </div>
                    <Button
                      variant="secondary"
                      size="sm"
                      onClick={() => onInspectTicket(t.id)}
                    >
                      Inspect
                    </Button>
                  </div>
                );
              })
            )}
          </CardContent>
        </Card>

        <Card>
          <CardHeader className="space-y-3">
            <div className="flex items-center justify-between gap-2">
              <CardTitle className="flex items-center gap-2">
                <Activity className="w-4 h-4 text-emerald-500" />
                AI Agent Decision Intelligence
              </CardTitle>
              <Button variant="ghost" size="sm" onClick={() => onNavigate("audit")}>
                Full Feed
              </Button>
            </div>
            <div className="flex flex-wrap items-center gap-1.5">
              {(
                [
                  { id: "all", label: "All" },
                  { id: "autonomous", label: "Autonomous" },
                  { id: "human", label: "Human Approved" },
                  { id: "guard_blocked", label: "Guard Blocked" },
                ] as const
              ).map((opt) => (
                <button
                  key={opt.id}
                  type="button"
                  onClick={() => setAuditOutcome(opt.id)}
                  className={`px-2.5 py-1 rounded-full text-[11px] font-medium transition cursor-pointer ${
                    auditOutcome === opt.id
                      ? "bg-emerald-600 text-white"
                      : "bg-slate-100 text-slate-600 hover:bg-slate-200 dark:bg-slate-800 dark:text-slate-300 dark:hover:bg-slate-700"
                  }`}
                >
                  {opt.label}
                </button>
              ))}
              <select
                value={auditStage}
                onChange={(e) => setAuditStage(e.target.value)}
                aria-label="Filter by decision stage"
                className="h-7 rounded-lg border border-slate-200 bg-white px-2 text-[11px] text-slate-700 dark:border-slate-700 dark:bg-slate-900 dark:text-slate-200"
              >
                {auditStages.map((s) => (
                  <option key={s} value={s}>
                    {s === "ALL" ? "All Stages" : s}
                  </option>
                ))}
              </select>
            </div>
          </CardHeader>
          <CardContent className="space-y-2.5">
            {filteredAudit.length === 0 ? (
              <p className="text-sm text-slate-500 py-6 text-center">
                No audit events match the selected filter.
              </p>
            ) : (
              filteredAudit.slice(0, 6).map((a) => {
                const expanded = expandedAuditId === a.id;
                const isHuman = Boolean(a.actor_id);
                return (
                  <div
                    key={a.id}
                    className="p-3 rounded-xl bg-slate-50 border border-slate-200 dark:bg-slate-950/70 dark:border-slate-800/80 space-y-1.5"
                  >
                    <button
                      type="button"
                      onClick={() => setExpandedAuditId(expanded ? null : a.id)}
                      className="w-full text-left cursor-pointer space-y-1"
                    >
                      <div className="flex flex-wrap items-center justify-between gap-1.5">
                        <div className="flex flex-wrap items-center gap-1.5">
                          <Badge variant="amber">{a.stage}</Badge>
                          <Badge variant={isHuman ? "indigo" : "default"}>
                            {isHuman ? (
                              <>
                                <UserCheck className="w-3 h-3" /> Human
                              </>
                            ) : (
                              <>
                                <Bot className="w-3 h-3" /> Autonomous
                              </>
                            )}
                          </Badge>
                          {a.sie_model_used && (
                            <Badge variant="indigo">{a.sie_model_used}</Badge>
                          )}
                          {a.guard_passed === 1 && (
                            <Badge variant="emerald">PASS</Badge>
                          )}
                          {a.guard_passed === 0 && (
                            <Badge variant="rose">BLOCKED</Badge>
                          )}
                        </div>
                        <span className="inline-flex items-center gap-1 text-[11px] text-slate-400">
                          {formatRelativeAge(a.timestamp)}
                          {expanded ? (
                            <ChevronUp className="w-3.5 h-3.5" />
                          ) : (
                            <ChevronDown className="w-3.5 h-3.5" />
                          )}
                        </span>
                      </div>
                      <p className="text-xs text-slate-800 dark:text-slate-200 leading-relaxed">
                        {a.decision_summary}
                      </p>
                    </button>

                    {expanded && (
                      <div className="pt-2 mt-1.5 border-t border-slate-200 dark:border-slate-800 space-y-2 text-[11px]">
                        <div className="flex flex-wrap items-center gap-3 text-slate-500 dark:text-slate-400">
                          <span>
                            Audit: <code className="font-mono">{a.id}</code>
                          </span>
                          {a.rule_evaluated && (
                            <span>
                              Rule: <code className="font-mono">{a.rule_evaluated}</code>
                            </span>
                          )}
                          {a.actor_id && (
                            <span>
                              Actor: <code className="font-mono">{a.actor_id}</code>
                            </span>
                          )}
                          <span>{new Date(a.timestamp).toLocaleString()}</span>
                        </div>
                        {a.confidence_score !== null && (
                          <div className="max-w-xs">
                            <ConfidenceBar score={a.confidence_score} />
                          </div>
                        )}
                        {a.ticket_id && (
                          <div>
                            <button
                              type="button"
                              onClick={() => onInspectTicket(a.ticket_id!)}
                              className="text-amber-600 dark:text-amber-300 font-mono hover:underline cursor-pointer"
                            >
                              Inspect Ticket {a.ticket_id} →
                            </button>
                          </div>
                        )}
                        <pre className="p-2 rounded-lg bg-slate-100 dark:bg-slate-900 border border-slate-200 dark:border-slate-800 overflow-x-auto text-[10px] text-slate-700 dark:text-slate-300 max-h-36">
                          {formatJsonPretty(a.raw_json_payload)}
                        </pre>
                      </div>
                    )}
                  </div>
                );
              })
            )}
          </CardContent>
        </Card>
      </div>
      )}

      {/* §8 Rule-Based SLA Risk Monitor + §5 Operational Analytics */}
      {subTab === "analytics" && (
      <div className="grid lg:grid-cols-2 gap-6 items-start">
        <Card>
          <CardHeader className="flex flex-row items-center justify-between gap-2">
            <div>
              <CardTitle className="flex items-center gap-2">
                <Clock className="w-4 h-4 text-rose-500" />
                Rule-Based SLA Risk Monitor
              </CardTitle>
              <p className="text-[11px] text-slate-500 dark:text-slate-400 mt-0.5">
                Deterministic countdown from ticket creation + AMC <code>sla_response_hours</code>
              </p>
            </div>
            <Badge variant={slaRisks.some((r) => (r.remainingMs ?? 0) < 0) ? "rose" : "emerald"}>
              {slaRisks.filter((r) => (r.remainingMs ?? 0) < 0).length} Breached
            </Badge>
          </CardHeader>
          <CardContent className="space-y-2.5">
            {slaRisks.length === 0 ? (
              <p className="text-xs text-slate-500 py-6 text-center">
                All tickets are closed or no active SLA timers are running.
              </p>
            ) : (
              slaRisks.map((item) => {
                const rem = item.remainingMs ?? 0;
                const breached = rem < 0;
                const atRisk = !breached && rem < 2 * 3_600_000;
                return (
                  <div
                    key={item.ticket.id}
                    className="p-3 rounded-xl border border-slate-200 bg-slate-50 dark:border-slate-800 dark:bg-slate-950/70 flex items-start justify-between gap-3"
                  >
                    <div className="space-y-1 min-w-0">
                      <div className="flex flex-wrap items-center gap-1.5">
                        <button
                          type="button"
                          onClick={() => onInspectTicket(item.ticket.id)}
                          className="font-mono text-xs font-semibold text-amber-700 dark:text-amber-300 hover:underline cursor-pointer"
                        >
                          {item.ticket.id}
                        </button>
                        <Badge
                          variant={breached ? "rose" : atRisk ? "amber" : "emerald"}
                        >
                          {breached ? "BREACHED" : atRisk ? "AT RISK" : "ON TRACK"} ·{" "}
                          {formatSlaDelta(rem)}
                        </Badge>
                        {item.penaltyPerHr > 0 && (
                          <span className="text-[11px] font-mono text-rose-600 dark:text-rose-400">
                            ₹{item.penaltyPerHr.toLocaleString()}/hr
                          </span>
                        )}
                      </div>
                      <div className="text-xs text-slate-700 dark:text-slate-300">
                        {item.customerName} · Bottleneck:{" "}
                        <span className="font-semibold">{item.ticket.status}</span>
                        {item.techName ? ` · ${item.techName}` : " · Unassigned"}
                      </div>
                      <div className="text-[11px] text-slate-500 dark:text-slate-400">
                        Recommended: {recommendAction(item.ticket.status)}
                      </div>
                    </div>
                  </div>
                );
              })
            )}
          </CardContent>
        </Card>

        <Card>
          <CardHeader>
            <CardTitle className="flex items-center gap-2">
              <BarChart3 className="w-4 h-4 text-amber-500" />
              Operational Analytics
            </CardTitle>
          </CardHeader>
          <CardContent className="space-y-4 text-xs">
            {/* Ticket Status Distribution */}
            <div className="space-y-1.5">
              <div className="flex items-center justify-between text-[11px] font-medium text-slate-600 dark:text-slate-300">
                <span>Ticket Status Breakdown ({analytics.total})</span>
                <span className="text-slate-400">
                  Avg Resolution:{" "}
                  {analytics.avgResolutionMs !== null
                    ? formatDurationShort(analytics.avgResolutionMs)
                    : "—"}
                </span>
              </div>
              <div className="h-2.5 w-full rounded-full bg-slate-200 dark:bg-slate-800 overflow-hidden flex">
                {analytics.total > 0 && (
                  <>
                    <div
                      style={{ width: `${(analytics.closed / analytics.total) * 100}%` }}
                      className="bg-emerald-500"
                      title={`Closed: ${analytics.closed}`}
                    />
                    <div
                      style={{
                        width: `${(analytics.dispatched / analytics.total) * 100}%`,
                      }}
                      className="bg-indigo-500"
                      title={`Dispatched: ${analytics.dispatched}`}
                    />
                    <div
                      style={{ width: `${(analytics.awaiting / analytics.total) * 100}%` }}
                      className="bg-amber-500"
                      title={`Awaiting Approval: ${analytics.awaiting}`}
                    />
                    <div
                      style={{
                        width: `${
                          ((analytics.clarification + analytics.disputed) /
                            analytics.total) *
                          100
                        }%`,
                      }}
                      className="bg-rose-500"
                      title={`Clarification / Disputed: ${
                        analytics.clarification + analytics.disputed
                      }`}
                    />
                  </>
                )}
              </div>
              <div className="flex flex-wrap gap-3 text-[11px] text-slate-500 dark:text-slate-400">
                <span className="inline-flex items-center gap-1">
                  <span className="w-2 h-2 rounded-full bg-emerald-500" /> Closed (
                  {analytics.closed})
                </span>
                <span className="inline-flex items-center gap-1">
                  <span className="w-2 h-2 rounded-full bg-indigo-500" /> Dispatched (
                  {analytics.dispatched})
                </span>
                <span className="inline-flex items-center gap-1">
                  <span className="w-2 h-2 rounded-full bg-amber-500" /> HITL Hold (
                  {analytics.awaiting})
                </span>
                <span className="inline-flex items-center gap-1">
                  <span className="w-2 h-2 rounded-full bg-rose-500" /> Disputed/Clarify (
                  {analytics.clarification + analytics.disputed})
                </span>
              </div>
            </div>

            {/* Key Counts Strip */}
            <div className="grid grid-cols-3 gap-2.5 pt-1">
              <div className="p-2.5 rounded-lg border border-slate-200 dark:border-slate-800">
                <div className="text-[11px] text-slate-500 dark:text-slate-400">
                  Repeat Faults
                </div>
                <div className="text-base font-bold text-slate-900 dark:text-white">
                  {analytics.repeatFaults}
                </div>
              </div>
              <div className="p-2.5 rounded-lg border border-slate-200 dark:border-slate-800">
                <div className="text-[11px] text-slate-500 dark:text-slate-400">
                  Rejected HITL
                </div>
                <div className="text-base font-bold text-slate-900 dark:text-white">
                  {analytics.rejected}
                </div>
              </div>
              <div className="p-2.5 rounded-lg border border-slate-200 dark:border-slate-800">
                <div className="text-[11px] text-slate-500 dark:text-slate-400">
                  Active QC Holds
                </div>
                <div className="text-base font-bold text-rose-600 dark:text-rose-400">
                  {disputes.length}
                </div>
              </div>
            </div>

            {/* Technician Workload Bars */}
            {analytics.techWorkload.length > 0 && (
              <div className="space-y-2 pt-2 border-t border-slate-200 dark:border-slate-800">
                <div className="text-[11px] font-medium text-slate-600 dark:text-slate-300">
                  Technician Workload (Active / Completed)
                </div>
                {analytics.techWorkload.map(({ tech, active, completed, total }) => {
                  const maxRef = Math.max(
                    1,
                    ...analytics.techWorkload.map((w) => w.total)
                  );
                  return (
                    <div key={tech.id} className="space-y-1">
                      <div className="flex justify-between text-[11px]">
                        <span className="font-medium text-slate-800 dark:text-slate-200">
                          {tech.name}{" "}
                          <span className="text-slate-400">({tech.zone})</span>
                        </span>
                        <span className="font-mono text-slate-500 dark:text-slate-400">
                          {active} active · {completed} done
                        </span>
                      </div>
                      <div className="h-1.5 w-full rounded-full bg-slate-200 dark:bg-slate-800 overflow-hidden flex">
                        <div
                          style={{ width: `${(active / maxRef) * 100}%` }}
                          className="bg-amber-500"
                        />
                        <div
                          style={{ width: `${(completed / maxRef) * 100}%` }}
                          className="bg-emerald-500"
                        />
                      </div>
                    </div>
                  );
                })}
              </div>
            )}
          </CardContent>
        </Card>
      </div>
      )}

      {/* §9 Registered B2B Accounts */}
      {subTab === "accounts" && (
      <Card>
        <CardHeader className="flex flex-row flex-wrap items-center justify-between gap-3">
          <CardTitle className="flex items-center gap-2">
            <Users className="w-4 h-4 text-indigo-400" />
            Registered B2B Accounts ({enrichedCustomers.length})
          </CardTitle>
          <div className="flex flex-wrap items-center gap-2">
            <div className="relative">
              <Search className="w-3.5 h-3.5 text-slate-400 absolute left-2.5 top-1/2 -translate-y-1/2" />
              <Input
                value={accountSearch}
                onChange={(e) => setAccountSearch(e.target.value)}
                placeholder="Search account or phone..."
                className="h-8 pl-7 text-xs w-48"
              />
            </div>
            <button
              type="button"
              onClick={() => setAccountAlertOnly((v) => !v)}
              className={`px-2.5 py-1.5 rounded-lg text-[11px] font-medium transition cursor-pointer ${
                accountAlertOnly
                  ? "bg-amber-500 text-slate-950"
                  : "border border-slate-200 bg-white text-slate-600 dark:border-slate-700 dark:bg-slate-900 dark:text-slate-300"
              }`}
            >
              Alerts / Active Only
            </button>
            <Button variant="ghost" size="sm" onClick={() => onNavigate("customers")}>
              Manage Profiles
            </Button>
          </div>
        </CardHeader>
        <CardContent className="grid sm:grid-cols-2 lg:grid-cols-3 gap-4">
          {enrichedCustomers.map(
            ({ customer: c, activeTickets, contract, pmOverdue, pmDueSoon }) => (
              <button
                key={c.id}
                type="button"
                onClick={() =>
                  onInspectCustomer
                    ? onInspectCustomer(c.id)
                    : onNavigate("customers")
                }
                className="text-left p-3.5 rounded-xl bg-slate-50 border border-slate-200 hover:border-amber-400/70 transition dark:bg-slate-950/70 dark:border-slate-800 dark:hover:border-amber-500/40 space-y-2 cursor-pointer"
              >
                <div className="flex items-start justify-between gap-2">
                  <div className="font-semibold text-sm text-slate-900 dark:text-white">
                    {c.company_name}
                  </div>
                  <Badge variant={contract ? "emerald" : "default"}>
                    {contract ? "AMC Active" : "No AMC"}
                  </Badge>
                </div>
                <div className="text-xs text-slate-500 dark:text-slate-400">
                  {c.name} · {c.phone} · {c.preferred_language.toUpperCase()}
                </div>
                <div className="flex flex-wrap items-center justify-between gap-2 pt-1 text-xs">
                  <span className="text-amber-600 dark:text-amber-300 font-mono">
                    Credit: ₹{c.credit_limit.toLocaleString()}
                    {c.outstanding_balance > 0
                      ? ` · Bal ₹${c.outstanding_balance.toLocaleString()}`
                      : ""}
                  </span>
                  <div className="flex items-center gap-1">
                    {activeTickets > 0 && (
                      <Badge variant="amber">{activeTickets} active</Badge>
                    )}
                    {pmOverdue > 0 && (
                      <Badge variant="rose">
                        <ShieldAlert className="w-3 h-3" /> {pmOverdue} PM overdue
                      </Badge>
                    )}
                    {pmOverdue === 0 && pmDueSoon > 0 && (
                      <Badge variant="amber">{pmDueSoon} PM due</Badge>
                    )}
                  </div>
                </div>
              </button>
            )
          )}
        </CardContent>
      </Card>
      )}
    </div>
  );
}

function KpiCard({
  title,
  tooltip,
  value,
  delta,
  deltaPositiveIsGood,
  subtitle,
  spark,
  sparkColor,
  icon,
  accent,
  onClick,
}: {
  title: string;
  tooltip: string;
  value: string | number;
  delta: number | null;
  deltaPositiveIsGood: boolean;
  subtitle: string;
  spark: number[];
  sparkColor: string;
  icon: React.ReactNode;
  accent: string;
  onClick?: () => void;
}) {
  const deltaGood =
    delta !== null &&
    ((delta >= 0 && deltaPositiveIsGood) || (delta <= 0 && !deltaPositiveIsGood));

  return (
    <Card
      onClick={onClick}
      title={tooltip}
      className={
        onClick
          ? "cursor-pointer hover:border-amber-400/70 dark:hover:border-amber-500/40 transition"
          : undefined
      }
    >
      <CardContent className="p-5 space-y-2">
        <div className="flex items-center justify-between gap-2">
          <span className="text-xs font-medium text-slate-500 dark:text-slate-400">
            {title}
          </span>
          {icon}
        </div>
        <div className="flex items-end justify-between gap-2">
          <div>
            <div className="flex items-baseline gap-2">
              <div className={`text-3xl font-bold tracking-tight ${accent}`}>
                {value}
              </div>
              {delta !== null && (
                <span
                  className={`text-[11px] font-semibold ${
                    deltaGood
                      ? "text-emerald-600 dark:text-emerald-400"
                      : "text-rose-600 dark:text-rose-400"
                  }`}
                >
                  {delta >= 0 ? `+${delta}%` : `${delta}%`}
                </span>
              )}
            </div>
            <p className="text-xs text-slate-500 mt-1">{subtitle}</p>
          </div>
          <Sparkline points={spark} color={sparkColor} />
        </div>
      </CardContent>
    </Card>
  );
}

function Sparkline({ points, color }: { points: number[]; color: string }) {
  const max = Math.max(1, ...points);
  const w = 64;
  const h = 24;
  const step = points.length > 1 ? w / (points.length - 1) : w;
  const coords = points
    .map((v, i) => `${(i * step).toFixed(1)},${(h - (v / max) * (h - 4) - 2).toFixed(1)}`)
    .join(" ");

  return (
    <svg width={w} height={h} viewBox={`0 0 ${w} ${h}`} className="shrink-0 opacity-85">
      <polyline
        fill="none"
        stroke={color}
        strokeWidth="1.75"
        strokeLinecap="round"
        strokeLinejoin="round"
        points={coords}
      />
    </svg>
  );
}

function buildDailySparkline(timestamps: string[], days: number): number[] {
  const counts = new Array(days).fill(0);
  const now = Date.now();
  const dayMs = 86_400_000;
  for (const iso of timestamps) {
    const ts = Date.parse(iso);
    if (Number.isNaN(ts)) continue;
    const diffDays = Math.floor((now - ts) / dayMs);
    if (diffDays >= 0 && diffDays < days) {
      counts[days - 1 - diffDays] += 1;
    }
  }
  return counts;
}

function computeDelta(current: number, previous: number, period: TimePeriod): number | null {
  if (period === "all" || previous <= 0) return null;
  return Math.round(((current - previous) / previous) * 100);
}

function formatSlaDelta(remainingMs: number): string {
  const absMins = Math.max(1, Math.round(Math.abs(remainingMs) / 60_000));
  const hrs = Math.floor(absMins / 60);
  const mins = absMins % 60;
  const text = hrs > 0 ? `${hrs}h ${mins}m` : `${mins}m`;
  return remainingMs < 0 ? `${text} overdue` : `${text} left`;
}

function formatRelativeAge(iso: string): string {
  const ts = Date.parse(iso);
  if (Number.isNaN(ts)) return iso;
  const diffMins = Math.max(0, Math.round((Date.now() - ts) / 60_000));
  if (diffMins < 60) return `${diffMins}m ago`;
  const hrs = Math.floor(diffMins / 60);
  if (hrs < 24) return `${hrs}h ago`;
  return `${Math.floor(hrs / 24)}d ago`;
}

function formatDurationShort(ms: number): string {
  const mins = Math.max(1, Math.round(ms / 60_000));
  if (mins < 60) return `${mins}m`;
  const hrs = Math.floor(mins / 60);
  const rem = mins % 60;
  return rem > 0 ? `${hrs}h ${rem}m` : `${hrs}h`;
}

function recommendAction(status: string): string {
  switch (status) {
    case "AWAITING_APPROVAL":
      return "Review cost split & approve/reject in HITL drawer";
    case "NEEDS_CLARIFICATION":
      return "Follow up on WhatsApp for asset serial plate";
    case "BILL_DISPUTED":
      return "Verify vendor credit note or settle in 3-Way QC Matrix";
    case "DISPATCHED":
      return "Monitor technician completion & old-part photo proof";
    default:
      return "Inspect ticket details";
  }
}

function formatJsonPretty(raw: string): string {
  try {
    return JSON.stringify(JSON.parse(raw), null, 2);
  } catch {
    return raw;
  }
}
