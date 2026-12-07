"use client";

import React, { useState } from "react";
import { ExternalLink, FileCheck2, FileText, PlusCircle, Upload } from "lucide-react";
import { toast } from "sonner";
import { Card, CardContent, CardHeader, CardTitle } from "@/components/ui/card";
import { Badge } from "@/components/ui/badge";
import { Button } from "@/components/ui/button";
import { Input } from "@/components/ui/input";
import { api, ContractWithClauses, Customer } from "@/lib/api";

type ContractsSubTab = "list" | "create" | "append";

export function ContractsPanel({
  token,
  contracts,
  customers,
  onIngested,
}: {
  token: string;
  contracts: ContractWithClauses[];
  customers: Customer[];
  onIngested: () => Promise<void>;
}) {
  const [subTab, setSubTab] = useState<ContractsSubTab>("list");
  const [selectedId, setSelectedId] = useState(
    contracts[0]?.contract.id || "amc-001"
  );
  const [rawText, setRawText] = useState("");
  const [submittingText, setSubmittingText] = useState(false);

  const [newAmc, setNewAmc] = useState({
    contract_no: "",
    customer_id: customers[0]?.id || "cust-001",
    start_date: "2026-01-01",
    end_date: "2027-01-01",
    sla_response_hours: "4",
    sla_penalty_per_hr: "5000",
    pm_interval_days: "90",
  });
  const [pdfFile, setPdfFile] = useState<File | null>(null);
  const [submittingAmc, setSubmittingAmc] = useState(false);

  const activeEntry =
    contracts.find((c) => c.contract.id === selectedId) || contracts[0] || null;

  async function handleCreateDigitalAmc(e: React.FormEvent) {
    e.preventDefault();
    if (!pdfFile) {
      toast.error("Signed PDF hard copy is required");
      return;
    }
    setSubmittingAmc(true);
    try {
      const pdfBase64 = await fileToBase64(pdfFile);
      const res = await api.createDigitalAmc(token, {
        contract_no: newAmc.contract_no,
        customer_id: newAmc.customer_id,
        start_date: new Date(newAmc.start_date).toISOString(),
        end_date: new Date(newAmc.end_date).toISOString(),
        sla_response_hours: Number(newAmc.sla_response_hours) || 24,
        sla_penalty_per_hr: Number(newAmc.sla_penalty_per_hr) || 0,
        pm_interval_days: Number(newAmc.pm_interval_days) || 90,
        pdf_base64: pdfBase64,
      });
      toast.success(
        `Created AMC ${res.contract.contract_no} (${res.clauses_indexed} clauses indexed via SIE docling)`
      );
      setNewAmc({
        ...newAmc,
        contract_no: "",
      });
      setPdfFile(null);
      setSelectedId(res.contract.id);
      setSubTab("list");
      await onIngested();
    } catch (err: unknown) {
      toast.error(err instanceof Error ? err.message : "Failed to create digital AMC");
    } finally {
      setSubmittingAmc(false);
    }
  }

  async function handleIngest(e: React.FormEvent) {
    e.preventDefault();
    if (!rawText.trim()) return;
    setSubmittingText(true);
    try {
      const res = await api.ingestContract(token, selectedId, rawText);
      toast.success(`Indexed ${res.items_indexed} AMC clauses`);
      setRawText("");
      setSubTab("list");
      await onIngested();
    } catch (err: unknown) {
      toast.error(err instanceof Error ? err.message : "Failed to ingest clauses");
    } finally {
      setSubmittingText(false);
    }
  }

  return (
    <div className="space-y-5">
      {/* Sub-tab switcher */}
      <div className="flex flex-wrap items-center justify-between gap-3">
        <div className="inline-flex flex-wrap gap-1.5 rounded-xl border border-slate-200 bg-slate-100/80 p-1 dark:border-slate-800 dark:bg-slate-900/70">
          <button
            type="button"
            onClick={() => setSubTab("list")}
            className={`rounded-lg px-3.5 py-1.5 text-xs font-medium transition ${
              subTab === "list"
                ? "bg-white text-slate-900 shadow-sm dark:bg-slate-800 dark:text-white"
                : "text-slate-600 hover:text-slate-900 dark:text-slate-400 dark:hover:text-white"
            }`}
          >
            Contracts &amp; Clauses ({contracts.length})
          </button>
          <button
            type="button"
            onClick={() => setSubTab("create")}
            className={`rounded-lg px-3.5 py-1.5 text-xs font-medium transition ${
              subTab === "create"
                ? "bg-white text-slate-900 shadow-sm dark:bg-slate-800 dark:text-white"
                : "text-slate-600 hover:text-slate-900 dark:text-slate-400 dark:hover:text-white"
            }`}
          >
            + Create Digital AMC (PDF)
          </button>
          <button
            type="button"
            onClick={() => setSubTab("append")}
            className={`rounded-lg px-3.5 py-1.5 text-xs font-medium transition ${
              subTab === "append"
                ? "bg-white text-slate-900 shadow-sm dark:bg-slate-800 dark:text-white"
                : "text-slate-600 hover:text-slate-900 dark:text-slate-400 dark:hover:text-white"
            }`}
          >
            + Append Text Clauses
          </button>
        </div>
      </div>

      {/* Master-Detail Contracts & Clauses View */}
      {subTab === "list" && (
        <div className="grid lg:grid-cols-12 gap-6 items-start">
          <Card className="lg:col-span-5">
            <CardHeader>
              <CardTitle>Registered AMCs ({contracts.length})</CardTitle>
            </CardHeader>
            <CardContent className="p-0 divide-y divide-slate-200 dark:divide-slate-800/80">
              {contracts.map(({ contract, clauses }) => {
                const isSelected = activeEntry?.contract.id === contract.id;
                return (
                  <button
                    key={contract.id}
                    type="button"
                    onClick={() => setSelectedId(contract.id)}
                    className={`w-full text-left p-4 transition cursor-pointer ${
                      isSelected
                        ? "bg-amber-50/80 dark:bg-amber-500/10"
                        : "hover:bg-slate-50 dark:hover:bg-slate-800/30"
                    }`}
                  >
                    <div className="flex items-center justify-between gap-2">
                      <span className="font-semibold text-sm text-slate-900 dark:text-white flex items-center gap-2">
                        <FileText className="w-4 h-4 text-amber-500 shrink-0" />
                        {contract.contract_no}
                      </span>
                      <Badge variant="indigo">{clauses.length} Clauses</Badge>
                    </div>
                    <div className="mt-1 text-xs text-slate-500 dark:text-slate-400">
                      Customer: {contract.customer_id} · SLA {contract.sla_response_hours}h · PM{" "}
                      {contract.pm_interval_days}d
                    </div>
                    {contract.raw_pdf_path && (
                      <div className="mt-2">
                        <span
                          role="button"
                          tabIndex={0}
                          onClick={(e) => {
                            e.stopPropagation();
                            api
                              .openContractPdf(token, contract.id)
                              .catch((err) =>
                                toast.error(
                                  err instanceof Error ? err.message : "Failed to open PDF"
                                )
                              );
                          }}
                          onKeyDown={(e) => {
                            if (e.key === "Enter" || e.key === " ") {
                              e.preventDefault();
                              e.stopPropagation();
                              api.openContractPdf(token, contract.id).catch(() => {});
                            }
                          }}
                          className="inline-flex items-center gap-1.5 rounded-full border border-emerald-300 bg-emerald-50 px-2.5 py-0.5 text-[11px] font-medium text-emerald-700 hover:bg-emerald-100 dark:border-emerald-500/30 dark:bg-emerald-500/15 dark:text-emerald-300 dark:hover:bg-emerald-500/25 cursor-pointer"
                          title="Open signed PDF in new tab"
                        >
                          <FileCheck2 className="w-3 h-3" />
                          {contract.raw_pdf_path.split(/[/\\]/).pop() || `${contract.contract_no}.pdf`}
                          <ExternalLink className="w-2.5 h-2.5" />
                        </span>
                      </div>
                    )}
                  </button>
                );
              })}
            </CardContent>
          </Card>

          <Card className="lg:col-span-7">
            <CardHeader className="flex flex-row flex-wrap items-center justify-between gap-2">
              <div>
                <CardTitle>
                  {activeEntry ? activeEntry.contract.contract_no : "Select an AMC"}
                </CardTitle>
                {activeEntry && (
                  <p className="text-xs text-slate-500 dark:text-slate-400 mt-1">
                    Customer: {activeEntry.contract.customer_id} · SLA:{" "}
                    {activeEntry.contract.sla_response_hours}h (₹
                    {activeEntry.contract.sla_penalty_per_hr}/hr penalty) · PM Interval:{" "}
                    {activeEntry.contract.pm_interval_days} days
                  </p>
                )}
              </div>
              {activeEntry && (
                <div className="flex items-center gap-2">
                  {activeEntry.contract.raw_pdf_path && (
                    <Button
                      type="button"
                      variant="secondary"
                      size="sm"
                      onClick={() =>
                        api
                          .openContractPdf(token, activeEntry.contract.id)
                          .catch((err) =>
                            toast.error(
                              err instanceof Error ? err.message : "Failed to open PDF"
                            )
                          )
                      }
                    >
                      <FileCheck2 className="w-3.5 h-3.5 text-emerald-600 dark:text-emerald-400" />
                      {activeEntry.contract.raw_pdf_path.split(/[/\\]/).pop() || "Open PDF"}
                      <ExternalLink className="w-3 h-3" />
                    </Button>
                  )}
                  <Button
                    type="button"
                    variant="secondary"
                    size="sm"
                    onClick={() => setSubTab("append")}
                  >
                    <PlusCircle className="w-3.5 h-3.5" /> Add Clauses
                  </Button>
                </div>
              )}
            </CardHeader>
            <CardContent className="space-y-2.5">
              {!activeEntry || activeEntry.clauses.length === 0 ? (
                <div className="py-8 text-center text-xs text-slate-500 dark:text-slate-400">
                  No clauses indexed for this contract yet. Click <strong>Add Clauses</strong> or upload a Digital AMC PDF.
                </div>
              ) : (
                activeEntry.clauses.map((cl) => (
                  <div
                    key={cl.id}
                    className="p-3.5 rounded-xl bg-slate-50 border border-slate-200 dark:bg-slate-950/70 dark:border-slate-800 text-xs flex items-start gap-3"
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
                ))
              )}
            </CardContent>
          </Card>
        </div>
      )}

      {/* Spacious Digital AMC Creation Form */}
      {subTab === "create" && (
        <Card className="max-w-3xl">
          <CardHeader>
            <CardTitle className="flex items-center gap-2">
              <Upload className="w-4 h-4 text-amber-500 dark:text-amber-400" />
              Create Digital AMC (Signed PDF Required)
            </CardTitle>
          </CardHeader>
          <CardContent>
            <form onSubmit={handleCreateDigitalAmc} className="space-y-4">
              <div className="grid sm:grid-cols-2 gap-4">
                <label className="block text-xs font-medium text-slate-700 dark:text-slate-300 space-y-1.5">
                  <span>Customer Account</span>
                  <select
                    value={newAmc.customer_id}
                    onChange={(e) =>
                      setNewAmc({ ...newAmc, customer_id: e.target.value })
                    }
                    className="w-full h-10 rounded-lg border border-slate-300 bg-white px-3 text-sm text-slate-900 dark:border-slate-700 dark:bg-slate-950 dark:text-white"
                  >
                    {customers.map((c) => (
                      <option key={c.id} value={c.id}>
                        {c.company_name} ({c.id})
                      </option>
                    ))}
                  </select>
                </label>

                <label className="block text-xs font-medium text-slate-700 dark:text-slate-300 space-y-1.5">
                  <span>Contract Reference No</span>
                  <Input
                    placeholder="e.g. AMC-2026-NEW-04"
                    value={newAmc.contract_no}
                    onChange={(e) =>
                      setNewAmc({ ...newAmc, contract_no: e.target.value })
                    }
                    required
                  />
                </label>
              </div>

              <div className="grid sm:grid-cols-2 gap-4">
                <label className="block text-xs font-medium text-slate-700 dark:text-slate-300 space-y-1.5">
                  <span>Start Date</span>
                  <Input
                    type="date"
                    value={newAmc.start_date}
                    onChange={(e) =>
                      setNewAmc({ ...newAmc, start_date: e.target.value })
                    }
                    required
                  />
                </label>
                <label className="block text-xs font-medium text-slate-700 dark:text-slate-300 space-y-1.5">
                  <span>End Date</span>
                  <Input
                    type="date"
                    value={newAmc.end_date}
                    onChange={(e) =>
                      setNewAmc({ ...newAmc, end_date: e.target.value })
                    }
                    required
                  />
                </label>
              </div>

              <div className="grid sm:grid-cols-3 gap-4">
                <label className="block text-xs font-medium text-slate-700 dark:text-slate-300 space-y-1.5">
                  <span>SLA Response (hrs)</span>
                  <Input
                    type="number"
                    value={newAmc.sla_response_hours}
                    onChange={(e) =>
                      setNewAmc({
                        ...newAmc,
                        sla_response_hours: e.target.value,
                      })
                    }
                  />
                </label>
                <label className="block text-xs font-medium text-slate-700 dark:text-slate-300 space-y-1.5">
                  <span>SLA Penalty (₹/hr)</span>
                  <Input
                    type="number"
                    value={newAmc.sla_penalty_per_hr}
                    onChange={(e) =>
                      setNewAmc({
                        ...newAmc,
                        sla_penalty_per_hr: e.target.value,
                      })
                    }
                  />
                </label>
                <label className="block text-xs font-medium text-slate-700 dark:text-slate-300 space-y-1.5">
                  <span>PM Interval (days)</span>
                  <Input
                    type="number"
                    value={newAmc.pm_interval_days}
                    onChange={(e) =>
                      setNewAmc({ ...newAmc, pm_interval_days: e.target.value })
                    }
                  />
                </label>
              </div>

              <label className="block text-xs font-medium text-slate-700 dark:text-slate-300 space-y-1.5">
                <span>Signed Hard-Copy PDF (Required · Max 25 MB)</span>
                <div className="rounded-xl border border-dashed border-slate-300 dark:border-slate-700 bg-slate-50/70 dark:bg-slate-950/60 p-4">
                  <input
                    type="file"
                    accept="application/pdf,.pdf"
                    onChange={(e) => setPdfFile(e.target.files?.[0] || null)}
                    className="block w-full text-xs text-slate-600 dark:text-slate-300 file:mr-3 file:py-2 file:px-3.5 file:rounded-lg file:border-0 file:text-xs file:font-semibold file:bg-amber-50 file:text-amber-700 hover:file:bg-amber-100 dark:file:bg-amber-500/15 dark:file:text-amber-300"
                    required
                  />
                  <p className="mt-2 text-[11px] text-slate-500 dark:text-slate-400">
                    Parsed via SIE <code>docling</code> &amp; indexed with <code>BAAI/bge-m3</code>. Non-AMC PDFs (invoices, certificates) are automatically rejected.
                  </p>
                </div>
              </label>

              <Button type="submit" className="w-full" disabled={submittingAmc}>
                {submittingAmc
                  ? "Validating & Indexing via SIE docling..."
                  : "Upload PDF & Create Digital AMC"}
              </Button>
            </form>
          </CardContent>
        </Card>
      )}

      {/* Dedicated Append Text Clauses Form */}
      {subTab === "append" && (
        <Card className="max-w-2xl">
          <CardHeader>
            <CardTitle className="flex items-center gap-2">
              <PlusCircle className="w-4 h-4 text-amber-500 dark:text-amber-400" />
              Append Text Clauses to Existing AMC
            </CardTitle>
          </CardHeader>
          <CardContent>
            <form onSubmit={handleIngest} className="space-y-4">
              <label className="block text-xs font-medium text-slate-700 dark:text-slate-300 space-y-1.5">
                <span>Target Contract</span>
                <select
                  value={selectedId}
                  onChange={(e) => setSelectedId(e.target.value)}
                  className="w-full h-10 rounded-lg border border-slate-300 bg-white px-3 text-sm text-slate-900 dark:border-slate-700 dark:bg-slate-950 dark:text-white"
                >
                  {contracts.map(({ contract }) => (
                    <option key={contract.id} value={contract.id}>
                      {contract.contract_no} ({contract.id})
                    </option>
                  ))}
                </select>
              </label>
              <label className="block text-xs font-medium text-slate-700 dark:text-slate-300 space-y-1.5">
                <span>Extra Clauses</span>
                <textarea
                  rows={5}
                  placeholder="- Compressor motor covered&#10;- Refrigerant gas excluded"
                  value={rawText}
                  onChange={(e) => setRawText(e.target.value)}
                  className="w-full rounded-lg border border-slate-300 bg-white p-3 text-sm text-slate-900 placeholder:text-slate-400 focus:border-amber-500 focus:outline-none dark:border-slate-700 dark:bg-slate-950 dark:text-white dark:placeholder:text-slate-500 dark:focus:border-amber-400"
                  required
                />
              </label>
              <Button
                type="submit"
                className="w-full"
                disabled={submittingText}
              >
                {submittingText ? "Indexing..." : "Append & Index Clauses"}
              </Button>
            </form>
          </CardContent>
        </Card>
      )}
    </div>
  );
}

function fileToBase64(file: File): Promise<string> {
  return new Promise((resolve, reject) => {
    const reader = new FileReader();
    reader.onload = () => resolve(String(reader.result || ""));
    reader.onerror = reject;
    reader.readAsDataURL(file);
  });
}
