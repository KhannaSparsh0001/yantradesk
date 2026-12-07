import React from "react";
import { Badge } from "@/components/ui/badge";

export function StatusBadge({ status }: { status: string }) {
  const map: Record<
    string,
    "amber" | "indigo" | "rose" | "orange" | "emerald" | "default"
  > = {
    AWAITING_APPROVAL: "amber",
    DISPATCHED: "indigo",
    BILL_DISPUTED: "rose",
    NEEDS_CLARIFICATION: "orange",
    CLOSED: "emerald",
    QC_PENDING: "amber",
  };
  return <Badge variant={map[status] || "default"}>{status}</Badge>;
}

export function CostSplitPills({ jsonStr }: { jsonStr: string }) {
  try {
    const parsed = JSON.parse(jsonStr) as {
      oem_share?: number;
      amc_share?: number;
      customer_share?: number;
    };
    const amc = parsed.amc_share ?? 0;
    const cust = parsed.customer_share ?? 0;
    const oem = parsed.oem_share ?? 0;

    if (amc === 0 && cust === 0 && oem === 0) {
      return <Badge variant="emerald">₹0 (Callback / None)</Badge>;
    }

    return (
      <div className="flex flex-wrap gap-1">
        {amc > 0 && <Badge variant="indigo">AMC ₹{amc.toLocaleString()}</Badge>}
        {cust > 0 && <Badge variant="amber">Cust ₹{cust.toLocaleString()}</Badge>}
        {oem > 0 && <Badge variant="default">OEM ₹{oem.toLocaleString()}</Badge>}
      </div>
    );
  } catch {
    return <span className="font-mono text-xs text-slate-400">{jsonStr}</span>;
  }
}

export function ConfidenceBar({ score }: { score: number | null }) {
  if (score === null || score === undefined) return null;
  const pct = Math.max(0, Math.min(100, Math.round(score * 100)));
  const color =
    score >= 0.7
      ? "bg-emerald-500"
      : score >= 0.45
      ? "bg-amber-500"
      : "bg-rose-500";

  return (
    <div className="flex items-center gap-2">
      <div className="h-1.5 w-16 rounded-full bg-slate-200 dark:bg-slate-800 overflow-hidden">
        <div className={`h-full ${color}`} style={{ width: `${pct}%` }} />
      </div>
      <span className="font-mono text-[11px] font-medium text-slate-700 dark:text-slate-300">
        {score.toFixed(2)}
      </span>
    </div>
  );
}
