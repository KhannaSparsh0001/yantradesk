"use client";

import React from "react";
import { toast } from "sonner";
import { CheckCircle2, ShieldAlert, ShieldCheck, XCircle } from "lucide-react";
import { Dialog, DialogContent, DialogTitle } from "@/components/ui/dialog";
import { Button } from "@/components/ui/button";
import { Badge } from "@/components/ui/badge";
import { CostSplitPills, ConfidenceBar, StatusBadge } from "@/components/badges";
import { api, TicketDetail } from "@/lib/api";

export function TicketDrawer({
  detail,
  token,
  onClose,
  onApprove,
}: {
  detail: TicketDetail | null;
  token: string | null;
  onClose: () => void;
  onApprove: (ticketId: string, approved: boolean) => void;
}) {
  if (!detail) return null;
  const { ticket, messages, audit_logs, qc } = detail;

  return (
    <Dialog open={!!detail} onOpenChange={(open) => !open && onClose()}>
      <DialogContent side="right" className="space-y-6">
        <div className="space-y-2 pr-8">
          <div className="flex items-center gap-2.5">
            <DialogTitle className="font-mono text-amber-600 dark:text-amber-300">
              {ticket.id}
            </DialogTitle>
            <StatusBadge status={ticket.status} />
            <Badge variant={ticket.severity === "P1_SLA_RISK" ? "rose" : "default"}>
              {ticket.severity}
            </Badge>
          </div>
          <p className="text-xs text-slate-500 dark:text-slate-400">
            Warranty Decision:{" "}
            <span className="text-slate-900 dark:text-slate-200 font-medium">
              {ticket.warranty_decision || "Pending"}
            </span>
          </p>
        </div>

        {/* Financial Split & HITL Action */}
        <div className="p-4 rounded-xl border border-slate-200 bg-slate-50 dark:border-slate-800 dark:bg-slate-950/70 space-y-3">
          <div className="flex items-center justify-between">
            <span className="text-xs font-semibold uppercase text-slate-500 dark:text-slate-400">
              Cost Split Ledger
            </span>
            <CostSplitPills jsonStr={ticket.cost_split_json} />
          </div>
          {ticket.fault_summary && (
            <p className="text-xs text-slate-700 dark:text-slate-300 border-t border-slate-200 dark:border-slate-800 pt-2">
              {ticket.fault_summary}
            </p>
          )}
          {(ticket.status === "AWAITING_APPROVAL" || ticket.status === "BILL_DISPUTED") && (
            <div className="flex gap-2 pt-2 border-t border-slate-800">
              <Button
                variant="success"
                size="sm"
                onClick={() => onApprove(ticket.id, true)}
              >
                <CheckCircle2 className="w-3.5 h-3.5" /> Approve &amp; Execute
              </Button>
              <Button
                variant="destructive"
                size="sm"
                onClick={() => onApprove(ticket.id, false)}
              >
                <XCircle className="w-3.5 h-3.5" /> Reject
              </Button>
            </div>
          )}
        </div>

        {/* QC Summary if present */}
        {qc && (
          <div className="p-4 rounded-xl border border-rose-300 bg-rose-50 dark:border-rose-500/30 dark:bg-rose-950/10 space-y-1.5">
            <div className="flex justify-between items-center text-xs">
              <span className="font-semibold text-rose-700 dark:text-rose-300">
                3-Way QC: {qc.qc_status}
              </span>
              <span className="font-mono font-semibold text-rose-800 dark:text-rose-200">
                Discrepancy ₹{qc.discrepancy_amount.toLocaleString()}
              </span>
            </div>
            {qc.payment_hold_reason && (
              <p className="text-xs text-slate-700 dark:text-slate-300">
                {qc.payment_hold_reason}
              </p>
            )}
          </div>
        )}

        {/* WhatsApp Chat Thread */}
        <div className="space-y-3">
          <h4 className="text-xs font-semibold uppercase tracking-wider text-slate-400">
            WhatsApp Conversation ({messages.length})
          </h4>
          <div className="space-y-2.5">
            {messages.length === 0 && (
              <p className="text-xs text-slate-500">No WhatsApp messages logged.</p>
            )}
            {messages.map((m) => {
              const isOut = m.direction === "OUTBOUND";
              return (
                <div
                  key={m.id}
                  className={`flex flex-col ${isOut ? "items-end" : "items-start"}`}
                >
                  <div
                    className={`max-w-[88%] rounded-xl px-3.5 py-2.5 text-xs space-y-1 border ${
                      isOut
                        ? "bg-emerald-50 border-emerald-200 text-slate-900 dark:bg-emerald-950/40 dark:border-emerald-500/30 dark:text-slate-100"
                        : "bg-slate-100 border-slate-200 text-slate-900 dark:bg-slate-950 dark:border-slate-800 dark:text-slate-200"
                    }`}
                  >
                    <div className="flex items-center justify-between gap-3 text-[10px] text-slate-400">
                      <span className="font-semibold">
                        {m.sender_role} · {m.sender_phone}
                      </span>
                      {m.guard_status && m.guard_status !== "NOT_APPLICABLE" && (
                        <span
                          className={`flex items-center gap-0.5 font-semibold ${
                            m.guard_status === "PASS"
                              ? "text-emerald-400"
                              : "text-rose-400"
                          }`}
                        >
                          {m.guard_status === "PASS" ? (
                            <ShieldCheck className="w-3 h-3" />
                          ) : (
                            <ShieldAlert className="w-3 h-3" />
                          )}
                          GUARD {m.guard_status}
                        </span>
                      )}
                    </div>
                    <p className="leading-relaxed">
                      {m.translated_text || m.raw_text || "[Media Attachment]"}
                    </p>
                    {token && m.direction === "INBOUND" && m.media_path &&
                      (m.media_type === "image" || (m.media_type === "document" && /\.(jpe?g|png|webp)$/i.test(m.media_path))) && (
                      <Button size="sm" variant="secondary" onClick={async () => {
                        try {
                          const photo = await api.fetchTicketMessagePhoto(token, ticket.id, m.id);
                          const url = URL.createObjectURL(photo);
                          const link = document.createElement("a");
                          link.href = url;
                          link.download = `equipment-photo.${photo.type.split("/")[1] || "jpg"}`;
                          link.click();
                          setTimeout(() => URL.revokeObjectURL(url), 1000);
                        } catch (error) {
                          toast.error(error instanceof Error ? error.message : "Could not load this equipment photo.");
                        }
                      }}>Download equipment photo</Button>
                    )}
                  </div>
                </div>
              );
            })}
          </div>
        </div>

        {/* Chronological Audit Timeline */}
        <div className="space-y-3">
          <h4 className="text-xs font-semibold uppercase tracking-wider text-slate-400">
            Agent Decision &amp; SIE Audit Trail ({audit_logs.length})
          </h4>
          <div className="space-y-2 border-l-2 border-slate-800 pl-4">
            {audit_logs.map((a) => (
              <div key={a.id} className="space-y-1 text-xs">
                <div className="flex flex-wrap items-center gap-2">
                  <Badge variant="amber">{a.stage}</Badge>
                  {a.sie_model_used && (
                    <Badge variant="indigo">SIE: {a.sie_model_used}</Badge>
                  )}
                  <ConfidenceBar score={a.confidence_score} />
                </div>
                <p className="text-slate-800 dark:text-slate-200">{a.decision_summary}</p>
              </div>
            ))}
          </div>
        </div>
      </DialogContent>
    </Dialog>
  );
}
