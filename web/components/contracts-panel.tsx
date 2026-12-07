"use client";

import React, { useState } from "react";
import { FileText, PlusCircle } from "lucide-react";
import { toast } from "sonner";
import { Card, CardContent, CardHeader, CardTitle } from "@/components/ui/card";
import { Badge } from "@/components/ui/badge";
import { Button } from "@/components/ui/button";
import { api, ContractWithClauses } from "@/lib/api";

export function ContractsPanel({
  token,
  contracts,
  onIngested,
}: {
  token: string;
  contracts: ContractWithClauses[];
  onIngested: () => Promise<void>;
}) {
  const [selectedId, setSelectedId] = useState(
    contracts[0]?.contract.id || "amc-001"
  );
  const [rawText, setRawText] = useState("");
  const [submitting, setSubmitting] = useState(false);

  async function handleIngest(e: React.FormEvent) {
    e.preventDefault();
    if (!rawText.trim()) return;
    setSubmitting(true);
    try {
      const res = await api.ingestContract(token, selectedId, rawText);
      toast.success(`Indexed ${res.items_indexed} AMC clauses`);
      setRawText("");
      await onIngested();
    } catch (err: unknown) {
      toast.error(err instanceof Error ? err.message : "Failed to ingest clauses");
    } finally {
      setSubmitting(false);
    }
  }

  return (
    <div className="grid lg:grid-cols-3 gap-6">
      <div className="lg:col-span-2 space-y-4">
        {contracts.map(({ contract, clauses }) => (
          <Card key={contract.id}>
            <CardHeader className="flex flex-row items-center justify-between">
              <div>
                <CardTitle className="flex items-center gap-2">
                  <FileText className="w-4 h-4 text-amber-400" />
                  {contract.contract_no}
                </CardTitle>
                <p className="text-xs text-slate-400 mt-0.5">
                  SLA: {contract.sla_response_hours}h (₹{contract.sla_penalty_per_hr}/hr
                  penalty) · PM Interval: {contract.pm_interval_days} days
                </p>
              </div>
              <Badge variant="indigo">{clauses.length} Clauses</Badge>
            </CardHeader>
            <CardContent className="space-y-2">
              {clauses.map((cl) => (
                <div
                  key={cl.id}
                  className="p-3 rounded-lg bg-slate-50 border border-slate-200 dark:bg-slate-950/70 dark:border-slate-800 text-xs flex items-start gap-2.5"
                >
                  <Badge
                    variant={
                      cl.clause_type === "EXCLUDED"
                        ? "rose"
                        : cl.clause_type === "PM_CONDITION"
                        ? "amber"
                        : "emerald"
                    }
                  >
                    {cl.clause_type}
                  </Badge>
                  <span className="text-slate-700 dark:text-slate-200 leading-relaxed">
                    {cl.description}
                  </span>
                </div>
              ))}
            </CardContent>
          </Card>
        ))}
      </div>

      <Card className="h-fit">
        <CardHeader>
          <CardTitle className="flex items-center gap-2">
            <PlusCircle className="w-4 h-4 text-amber-400" />
            Ingest AMC Clauses
          </CardTitle>
        </CardHeader>
        <CardContent>
          <form onSubmit={handleIngest} className="space-y-3">
            <label className="block text-xs font-medium text-slate-700 dark:text-slate-300">
              Target Contract
              <select
                value={selectedId}
                onChange={(e) => setSelectedId(e.target.value)}
                className="mt-1 w-full h-10 rounded-lg border border-slate-300 bg-white px-3 text-sm text-slate-900 dark:border-slate-700 dark:bg-slate-950 dark:text-white"
              >
                {contracts.map(({ contract }) => (
                  <option key={contract.id} value={contract.id}>
                    {contract.contract_no} ({contract.id})
                  </option>
                ))}
              </select>
            </label>
            <label className="block text-xs font-medium text-slate-700 dark:text-slate-300">
              Contract Clauses / Text
              <textarea
                rows={6}
                placeholder="- Compressor motor covered&#10;- Refrigerant gas excluded&#10;- Quarterly PM mandatory within 90 days"
                value={rawText}
                onChange={(e) => setRawText(e.target.value)}
                className="mt-1 w-full rounded-lg border border-slate-300 bg-white p-3 text-sm text-slate-900 placeholder:text-slate-400 focus:border-amber-500 focus:outline-none dark:border-slate-700 dark:bg-slate-950 dark:text-white dark:placeholder:text-slate-500 dark:focus:border-amber-400"
                required
              />
            </label>
            <Button type="submit" className="w-full" disabled={submitting}>
              {submitting ? "Indexing with SIE..." : "Extract & Index Clauses"}
            </Button>
          </form>
        </CardContent>
      </Card>
    </div>
  );
}
