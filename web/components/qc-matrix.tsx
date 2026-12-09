"use client";

import React, { useState } from "react";
import {
  AlertTriangle,
  Camera,
  CheckCircle2,
  ExternalLink,
  Eye,
  ShieldCheck,
} from "lucide-react";
import { Card, CardContent, CardHeader, CardTitle } from "@/components/ui/card";
import { Badge } from "@/components/ui/badge";
import { Button } from "@/components/ui/button";
import { Input } from "@/components/ui/input";
import {
  Table,
  TableBody,
  TableCell,
  TableHead,
  TableHeader,
  TableRow,
} from "@/components/ui/table";
import { QcReconciliation, ServiceTicket } from "@/lib/api";

interface PartQty {
  sku: string;
  qty: number;
}

interface VendorItem {
  sku: string;
  qty: number;
  unit_rate: number;
}

export function QcMatrix({
  disputes,
  tickets,
  onResolve,
  onInspectTicket,
  onPreviewPhoto,
}: {
  disputes: QcReconciliation[];
  tickets: ServiceTicket[];
  onResolve?: (
    ticketId: string,
    resolution: "PASSED" | "WAIVED",
    reason: string
  ) => Promise<void>;
  onInspectTicket?: (ticketId: string) => void;
  onPreviewPhoto?: (ticketId: string) => void;
}) {
  const [activePrompt, setActivePrompt] = useState<{
    ticketId: string;
    resolution: "PASSED" | "WAIVED";
  } | null>(null);
  const [reason, setReason] = useState("");
  const [submitting, setSubmitting] = useState(false);

  async function submitResolve(e: React.FormEvent) {
    e.preventDefault();
    if (!activePrompt || !onResolve || !reason.trim()) return;
    setSubmitting(true);
    try {
      await onResolve(activePrompt.ticketId, activePrompt.resolution, reason.trim());
      setActivePrompt(null);
      setReason("");
    } finally {
      setSubmitting(false);
    }
  }

  if (disputes.length === 0) {
    return (
      <Card>
        <CardContent className="py-12 text-center text-sm text-slate-500">
          No active 3-way QC holds or vendor invoice disputes.
        </CardContent>
      </Card>
    );
  }

  return (
    <div className="space-y-4">
      {disputes.map((d) => {
        const ticket = tickets.find((t) => t.id === d.ticket_id);
        const approved: PartQty[] = safeJson(ticket?.approved_parts_json, []);
        const consumed: PartQty[] = safeJson(d.tech_consumed_parts_json, []);
        const billed: VendorItem[] = safeJson(d.vendor_billed_parts_json, []);

        const skus = Array.from(
          new Set([
            ...approved.map((x) => x.sku),
            ...consumed.map((x) => x.sku),
            ...billed.map((x) => x.sku),
          ])
        );

        return (
          <Card key={d.id} className="border-rose-500/35">
            <CardHeader className="flex flex-row flex-wrap items-center justify-between gap-3">
              <div className="space-y-0.5">
                <CardTitle className="flex flex-wrap items-center gap-2 font-mono text-amber-700 dark:text-amber-300">
                  <AlertTriangle className="w-4 h-4 text-rose-500 dark:text-rose-400" />
                  {onInspectTicket ? (
                    <button
                      type="button"
                      onClick={() => onInspectTicket(d.ticket_id)}
                      className="inline-flex items-center gap-1.5 hover:underline decoration-amber-500/70 underline-offset-4 cursor-pointer"
                      title={`Inspect ticket ${d.ticket_id}`}
                    >
                      <span>Ticket {d.ticket_id}</span>
                      <ExternalLink className="w-3.5 h-3.5 opacity-80" />
                    </button>
                  ) : (
                    <span>Ticket {d.ticket_id}</span>
                  )}
                  <span className="opacity-60">·</span>
                  <span>Invoice {d.vendor_invoice_no || "Pending"}</span>
                </CardTitle>
                <p className="text-xs text-rose-700 dark:text-rose-200/90">
                  {d.payment_hold_reason}
                </p>
              </div>
              <div className="flex items-center gap-2">
                {d.old_part_photo_path && onPreviewPhoto ? (
                  <button
                    type="button"
                    onClick={() => onPreviewPhoto(d.ticket_id)}
                    className="cursor-pointer rounded-full focus:outline-none focus:ring-2 focus:ring-emerald-500/40"
                    title="Click to preview old-part photo proof"
                  >
                    <Badge
                      variant="emerald"
                      className="hover:bg-emerald-500/20 transition"
                    >
                      <Camera className="w-3 h-3" />
                      Photo Proof Verified
                      <Eye className="w-3 h-3 ml-0.5 opacity-80" />
                    </Badge>
                  </button>
                ) : (
                  <Badge variant={d.old_part_photo_path ? "emerald" : "rose"}>
                    <Camera className="w-3 h-3" />
                    {d.old_part_photo_path ? "Photo Proof Verified" : "No Photo Proof"}
                  </Badge>
                )}
                <Badge variant="rose">
                  {d.qc_status} · Blocked ₹{d.discrepancy_amount.toLocaleString()}
                </Badge>
              </div>
            </CardHeader>
            <CardContent className="p-0">
              <Table>
                <TableHeader>
                  <TableRow>
                    <TableHead>Part SKU</TableHead>
                    <TableHead>Approved Qty</TableHead>
                    <TableHead>Tech Consumed</TableHead>
                    <TableHead>Vendor Billed Qty</TableHead>
                    <TableHead>Billed Unit Rate</TableHead>
                    <TableHead>Line Check</TableHead>
                  </TableRow>
                </TableHeader>
                <TableBody>
                  {skus.map((sku) => {
                    const appQ = approved.find((x) => x.sku === sku)?.qty ?? 0;
                    const techQ = consumed.find((x) => x.sku === sku)?.qty ?? 0;
                    const billItem = billed.find((x) => x.sku === sku);
                    const billQ = billItem?.qty ?? 0;
                    const qtyBad = billQ > techQ || techQ > appQ;

                    return (
                      <TableRow key={sku}>
                        <TableCell className="font-mono text-xs font-semibold text-amber-700 dark:text-amber-300">
                          {sku}
                        </TableCell>
                        <TableCell className="text-xs text-slate-800 dark:text-slate-200">{appQ}</TableCell>
                        <TableCell className="text-xs text-slate-800 dark:text-slate-200">{techQ}</TableCell>
                        <TableCell
                          className={`text-xs font-semibold ${
                            qtyBad
                              ? "text-rose-600 dark:text-rose-400"
                              : "text-slate-800 dark:text-slate-200"
                          }`}
                        >
                          {billQ}
                        </TableCell>
                        <TableCell className="text-xs font-mono">
                          {billItem ? `₹${billItem.unit_rate.toLocaleString()}` : "—"}
                        </TableCell>
                        <TableCell>
                          {qtyBad ? (
                            <Badge variant="rose">Mismatch</Badge>
                          ) : (
                            <Badge variant="emerald">
                              <CheckCircle2 className="w-3 h-3" /> OK
                            </Badge>
                          )}
                        </TableCell>
                      </TableRow>
                    );
                  })}
                </TableBody>
              </Table>
              {onResolve && (
                <div className="border-t border-slate-200 dark:border-slate-800/80 px-4 py-3 bg-slate-50/70 dark:bg-slate-900/40 flex flex-wrap items-center justify-between gap-3">
                  {activePrompt?.ticketId === d.ticket_id ? (
                    <form onSubmit={submitResolve} className="flex flex-wrap items-center gap-2 w-full">
                      <Badge variant={activePrompt.resolution === "PASSED" ? "emerald" : "amber"}>
                        {activePrompt.resolution}
                      </Badge>
                      <Input
                        className="flex-1 min-w-[220px] h-9 text-xs"
                        placeholder="Enter credit note ref or override reason (e.g. Credit note CN-2026-04 received)"
                        value={reason}
                        onChange={(e) => setReason(e.target.value)}
                        required
                      />
                      <Button type="submit" size="sm" disabled={submitting}>
                        {submitting ? "Settling..." : "Confirm & Close Ticket"}
                      </Button>
                      <Button
                        type="button"
                        variant="secondary"
                        size="sm"
                        onClick={() => {
                          setActivePrompt(null);
                          setReason("");
                        }}
                      >
                        Cancel
                      </Button>
                    </form>
                  ) : (
                    <>
                      <span className="text-[11px] text-slate-500 dark:text-slate-400">
                        Supervisor Override: settle once vendor credit note or field proof is verified.
                      </span>
                      <div className="flex items-center gap-2">
                        <Button
                          type="button"
                          size="sm"
                          onClick={() => {
                            setActivePrompt({ ticketId: d.ticket_id, resolution: "PASSED" });
                            setReason("");
                          }}
                        >
                          <ShieldCheck className="w-3.5 h-3.5" /> Approve Payout
                        </Button>
                        <Button
                          type="button"
                          variant="secondary"
                          size="sm"
                          onClick={() => {
                            setActivePrompt({ ticketId: d.ticket_id, resolution: "WAIVED" });
                            setReason("");
                          }}
                        >
                          Mark Settled / Waive
                        </Button>
                      </div>
                    </>
                  )}
                </div>
              )}
            </CardContent>
          </Card>
        );
      })}
    </div>
  );
}

function safeJson<T>(raw: string | undefined, fallback: T): T {
  if (!raw) return fallback;
  try {
    return JSON.parse(raw) as T;
  } catch {
    return fallback;
  }
}
