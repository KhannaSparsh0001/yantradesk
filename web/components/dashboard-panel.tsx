"use client";

import React from "react";
import {
  Activity,
  AlertTriangle,
  CheckCircle2,
  ClipboardCheck,
  IndianRupee,
  ShieldCheck,
  Users,
} from "lucide-react";
import { Card, CardContent, CardHeader, CardTitle } from "@/components/ui/card";
import { Badge } from "@/components/ui/badge";
import { Button } from "@/components/ui/button";
import { StatusBadge } from "@/components/badges";
import { AuditLog, Customer, QcReconciliation, ServiceTicket } from "@/lib/api";

export function DashboardPanel({
  tickets,
  disputes,
  customers,
  auditFeed,
  onNavigate,
  onInspectTicket,
}: {
  tickets: ServiceTicket[];
  disputes: QcReconciliation[];
  customers: Customer[];
  auditFeed: AuditLog[];
  onNavigate: (tab: "tickets" | "qc" | "customers" | "audit") => void;
  onInspectTicket: (id: string) => void;
}) {
  const pendingApprovals = tickets.filter((t) => t.status === "AWAITING_APPROVAL");
  const totalBlockedInr = disputes.reduce(
    (sum, d) => sum + (d.discrepancy_amount || 0),
    0
  );
  const guardPasses = auditFeed.filter((a) => a.guard_passed === 1).length;

  return (
    <div className="space-y-6">
      {/* Primary KPI Grid */}
      <div className="grid grid-cols-1 sm:grid-cols-2 lg:grid-cols-4 gap-5">
        <KpiCard
          title="Total Service Tickets"
          value={tickets.length}
          subtitle={`${pendingApprovals.length} awaiting supervisor approval`}
          icon={<ClipboardCheck className="w-5 h-5 text-amber-500 dark:text-amber-400" />}
          accent="text-slate-900 dark:text-white"
        />
        <KpiCard
          title="Held for HITL Approval"
          value={pendingApprovals.length}
          subtitle="Financial commitments paused"
          icon={<CheckCircle2 className="w-5 h-5 text-amber-500 dark:text-amber-400" />}
          accent="text-amber-600 dark:text-amber-400"
        />
        <KpiCard
          title="Vendor Overbilling Blocked"
          value={`₹${totalBlockedInr.toLocaleString()}`}
          subtitle={`${disputes.length} active 3-way QC dispute(s)`}
          icon={<IndianRupee className="w-5 h-5 text-rose-500 dark:text-rose-400" />}
          accent="text-rose-600 dark:text-rose-400"
        />
        <KpiCard
          title="SIE Audit & Guard Events"
          value={auditFeed.length}
          subtitle={`${guardPasses} outbound Guard passes`}
          icon={<ShieldCheck className="w-5 h-5 text-emerald-600 dark:text-emerald-400" />}
          accent="text-emerald-600 dark:text-emerald-400"
        />
      </div>

      {/* Two-Column Overview */}
      <div className="grid lg:grid-cols-2 gap-6">
        <Card>
          <CardHeader className="flex flex-row items-center justify-between">
            <CardTitle className="flex items-center gap-2">
              <AlertTriangle className="w-4 h-4 text-amber-400" />
              Pending Approvals &amp; Recent Tickets
            </CardTitle>
            <Button
              variant="ghost"
              size="sm"
              onClick={() => onNavigate("tickets")}
            >
              View All
            </Button>
          </CardHeader>
          <CardContent className="space-y-3">
            {tickets.length === 0 ? (
              <p className="text-sm text-slate-500 py-4 text-center">
                No tickets yet. Send a WhatsApp message or run{" "}
                <code>.\scripts\verify_5_cases.ps1</code>.
              </p>
            ) : (
              tickets.slice(0, 5).map((t) => (
                <div
                  key={t.id}
                  className="flex items-center justify-between p-3 rounded-lg bg-slate-50 border border-slate-200 dark:bg-slate-950/70 dark:border-slate-800/80"
                >
                  <div className="space-y-1">
                    <div className="flex items-center gap-2">
                      <span className="font-mono text-sm font-semibold text-amber-700 dark:text-amber-300">
                        {t.id}
                      </span>
                      <StatusBadge status={t.status} />
                    </div>
                    <p className="text-xs text-slate-500 dark:text-slate-400">
                      {t.warranty_decision || "Evaluating"} · {t.severity}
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
              ))
            )}
          </CardContent>
        </Card>

        <Card>
          <CardHeader className="flex flex-row items-center justify-between">
            <CardTitle className="flex items-center gap-2">
              <Activity className="w-4 h-4 text-emerald-400" />
              Latest Agent Decisions
            </CardTitle>
            <Button
              variant="ghost"
              size="sm"
              onClick={() => onNavigate("audit")}
            >
              Full Feed
            </Button>
          </CardHeader>
          <CardContent className="space-y-3">
            {auditFeed.slice(0, 5).map((a) => (
              <div
                key={a.id}
                className="p-3 rounded-lg bg-slate-50 border border-slate-200 dark:bg-slate-950/70 dark:border-slate-800/80 space-y-1"
              >
                <div className="flex items-center justify-between gap-2">
                  <Badge variant="amber">{a.stage}</Badge>
                  {a.sie_model_used && (
                    <Badge variant="indigo">{a.sie_model_used}</Badge>
                  )}
                </div>
                <p className="text-sm text-slate-700 dark:text-slate-200">{a.decision_summary}</p>
              </div>
            ))}
          </CardContent>
        </Card>
      </div>

      {/* Active Customers Strip */}
      <Card>
        <CardHeader className="flex flex-row items-center justify-between">
          <CardTitle className="flex items-center gap-2">
            <Users className="w-4 h-4 text-indigo-400" />
            Registered B2B Accounts ({customers.length})
          </CardTitle>
          <Button
            variant="ghost"
            size="sm"
            onClick={() => onNavigate("customers")}
          >
            Manage Profiles
          </Button>
        </CardHeader>
        <CardContent className="grid sm:grid-cols-3 gap-4">
          {customers.slice(0, 3).map((c) => (
            <div
              key={c.id}
              className="p-3.5 rounded-lg bg-slate-50 border border-slate-200 dark:bg-slate-950/70 dark:border-slate-800 space-y-1"
            >
              <div className="font-semibold text-sm text-slate-900 dark:text-white">
                {c.company_name}
              </div>
              <div className="text-xs text-slate-500 dark:text-slate-400">
                {c.phone} · {c.preferred_language.toUpperCase()}
              </div>
              <div className="text-xs text-amber-600 dark:text-amber-300 font-mono pt-1">
                Credit Limit: ₹{c.credit_limit.toLocaleString()}
              </div>
            </div>
          ))}
        </CardContent>
      </Card>
    </div>
  );
}

function KpiCard({
  title,
  value,
  subtitle,
  icon,
  accent,
}: {
  title: string;
  value: string | number;
  subtitle: string;
  icon: React.ReactNode;
  accent: string;
}) {
  return (
    <Card>
      <CardContent className="p-5 space-y-2">
        <div className="flex items-center justify-between">
          <span className="text-sm font-medium text-slate-400">{title}</span>
          {icon}
        </div>
        <div className={`text-3xl font-bold tracking-tight ${accent}`}>
          {value}
        </div>
        <p className="text-xs text-slate-500">{subtitle}</p>
      </CardContent>
    </Card>
  );
}
