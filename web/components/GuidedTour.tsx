"use client";

import { useEffect, useState } from "react";
import { ChevronLeft, ChevronRight, Sparkles, X } from "lucide-react";
import { Button } from "./ui/button";
import { Badge } from "./ui/badge";

export interface TourStep {
  id: string;
  selector: string;
  navSelector?: string;
  title: string;
  description: string;
  badge?: string;
  actionTip?: string;
  onEnter?: () => void;
}

interface Rect {
  top: number;
  left: number;
  width: number;
  height: number;
}

export function GuidedTour({
  open,
  onClose,
  steps,
}: {
  open: boolean;
  onClose: () => void;
  steps: TourStep[];
}) {
  const [index, setIndex] = useState(0);
  const [rect, setRect] = useState<Rect | null>(null);
  const [navRect, setNavRect] = useState<Rect | null>(null);

  const step = steps[index];

  useEffect(() => {
    if (!open) {
      setIndex(0);
      return;
    }
    step?.onEnter?.();
  }, [open, index]);

  useEffect(() => {
    if (!open || !step) return;

    const toRect = (sel?: string): Rect | null => {
      if (!sel) return null;
      const el = document.querySelector(sel) as HTMLElement | null;
      if (!el) return null;
      const r = el.getBoundingClientRect();
      const pad = 6;
      return {
        top: Math.max(8, r.top - pad),
        left: Math.max(8, r.left - pad),
        width: Math.min(window.innerWidth - 16, r.width + pad * 2),
        height: Math.min(window.innerHeight - 16, r.height + pad * 2),
      };
    };

    const measure = () => {
      const el = document.querySelector(step.selector) as HTMLElement | null;
      if (el) {
        el.scrollIntoView({ behavior: "smooth", block: "nearest" });
      }
      setRect(toRect(step.selector));
      setNavRect(toRect(step.navSelector));
    };

    const timer = window.setTimeout(measure, 90);
    window.addEventListener("resize", measure);
    window.addEventListener("scroll", measure, true);
    return () => {
      window.clearTimeout(timer);
      window.removeEventListener("resize", measure);
      window.removeEventListener("scroll", measure, true);
    };
  }, [open, step]);

  useEffect(() => {
    if (!open) return;
    const onKey = (e: KeyboardEvent) => {
      if (e.key === "Escape") onClose();
      if (e.key === "ArrowRight") {
        if (index < steps.length - 1) setIndex((i) => i + 1);
        else onClose();
      }
      if (e.key === "ArrowLeft" && index > 0) {
        setIndex((i) => i - 1);
      }
    };
    window.addEventListener("keydown", onKey);
    return () => window.removeEventListener("keydown", onKey);
  }, [open, index, steps.length, onClose]);

  if (!open || !step) return null;

  const isLast = index === steps.length - 1;
  const cardWidth = 376;
  const viewportW = typeof window !== "undefined" ? window.innerWidth : 1200;
  const viewportH = typeof window !== "undefined" ? window.innerHeight : 800;

  let cardTop: number | undefined = 96;
  let cardLeft: number | undefined = Math.max(16, (viewportW - cardWidth) / 2);
  let dockBottomRight = false;

  if (rect) {
    if (rect.height > viewportH * 0.62) {
      dockBottomRight = true;
      cardTop = undefined;
      cardLeft = undefined;
    } else {
      const spaceBelow = viewportH - (rect.top + rect.height);
      if (spaceBelow >= 260) {
        cardTop = rect.top + rect.height + 14;
      } else if (rect.top >= 260) {
        cardTop = Math.max(16, rect.top - 250);
      } else {
        dockBottomRight = true;
        cardTop = undefined;
        cardLeft = undefined;
      }
      if (!dockBottomRight) {
        cardLeft = Math.max(
          16,
          Math.min(viewportW - cardWidth - 16, rect.left)
        );
      }
    }
  }

  return (
    <div className="fixed inset-0 z-50">
      {/* Softer dual-cutout SVG overlay so both active sidebar menu & main panel stay 100% bright */}
      <svg
        className="fixed inset-0 h-full w-full cursor-pointer"
        onClick={onClose}
      >
        <defs>
          <mask id="yd-tour-mask">
            <rect x="0" y="0" width="100%" height="100%" fill="white" />
            {rect && (
              <rect
                x={rect.left}
                y={rect.top}
                width={rect.width}
                height={rect.height}
                rx="12"
                fill="black"
              />
            )}
            {navRect && (
              <rect
                x={navRect.left}
                y={navRect.top}
                width={navRect.width}
                height={navRect.height}
                rx="10"
                fill="black"
              />
            )}
          </mask>
        </defs>
        <rect
          x="0"
          y="0"
          width="100%"
          height="100%"
          fill="rgba(15, 23, 42, 0.36)"
          mask="url(#yd-tour-mask)"
        />
      </svg>

      {/* Main target highlight ring */}
      {rect && (
        <div
          className="pointer-events-none fixed rounded-xl ring-2 ring-amber-400 transition-all duration-200"
          style={{
            top: rect.top,
            left: rect.left,
            width: rect.width,
            height: rect.height,
          }}
        />
      )}

      {/* Active sidebar tab highlight ring */}
      {navRect && (
        <div
          className="pointer-events-none fixed rounded-lg ring-2 ring-amber-400 transition-all duration-200"
          style={{
            top: navRect.top,
            left: navRect.left,
            width: navRect.width,
            height: navRect.height,
          }}
        />
      )}

      {/* Floating Tour Popover */}
      <div
        className={`fixed z-10 w-[376px] max-w-[calc(100vw-32px)] rounded-2xl border border-slate-200 bg-white p-5 shadow-2xl dark:border-slate-700 dark:bg-slate-900 transition-all duration-200 ${
          dockBottomRight ? "bottom-6 right-6" : ""
        }`}
        style={dockBottomRight ? undefined : { top: cardTop, left: cardLeft }}
      >
        <div className="flex items-start justify-between gap-3">
          <div className="flex items-center gap-2">
            <Sparkles className="w-4 h-4 text-amber-500 shrink-0" />
            <span className="text-[11px] font-semibold uppercase tracking-wider text-amber-600 dark:text-amber-400">
              Step {index + 1} of {steps.length}
            </span>
            {step.badge && <Badge variant="amber">{step.badge}</Badge>}
          </div>
          <button
            type="button"
            onClick={onClose}
            aria-label="Close guided tour"
            className="rounded-lg p-1 text-slate-400 hover:bg-slate-100 hover:text-slate-700 dark:hover:bg-slate-800 dark:hover:text-white"
          >
            <X className="w-4 h-4" />
          </button>
        </div>

        <h3 className="mt-2.5 text-base font-semibold text-slate-900 dark:text-white">
          {step.title}
        </h3>
        <p className="mt-1.5 text-xs leading-relaxed text-slate-600 dark:text-slate-300">
          {step.description}
        </p>

        {step.actionTip && (
          <div className="mt-2.5 rounded-lg border border-amber-200/80 bg-amber-50/70 px-3 py-2 text-[11px] text-amber-900 dark:border-amber-500/30 dark:bg-amber-500/10 dark:text-amber-200">
            <span className="font-semibold">Try it:</span> {step.actionTip}
          </div>
        )}

        {/* Progress dots */}
        <div className="mt-4 flex items-center gap-1.5">
          {steps.map((s, i) => (
            <button
              key={s.id}
              type="button"
              onClick={() => setIndex(i)}
              aria-label={`Go to step ${i + 1}`}
              className={`h-1.5 rounded-full transition-all ${
                i === index
                  ? "w-6 bg-amber-500"
                  : i < index
                    ? "w-2 bg-emerald-500"
                    : "w-2 bg-slate-200 dark:bg-slate-700"
              }`}
            />
          ))}
        </div>

        <div className="mt-4 flex items-center justify-between gap-2 pt-3 border-t border-slate-100 dark:border-slate-800">
          <div className="flex items-center gap-2.5">
            <button
              type="button"
              onClick={onClose}
              className="text-xs font-medium text-slate-500 hover:text-slate-900 dark:text-slate-400 dark:hover:text-white"
            >
              Skip tour
            </button>
            <span className="text-[10px] text-slate-400 dark:text-slate-500">
              ← / → · Esc
            </span>
          </div>
          <div className="flex items-center gap-2">
            {index > 0 && (
              <Button
                type="button"
                variant="secondary"
                size="sm"
                onClick={() => setIndex((i) => i - 1)}
              >
                <ChevronLeft className="w-3.5 h-3.5" />
                Back
              </Button>
            )}
            <Button
              type="button"
              size="sm"
              onClick={() => {
                if (isLast) onClose();
                else setIndex((i) => i + 1);
              }}
            >
              {isLast ? "Finish" : "Next"}
              {!isLast && <ChevronRight className="w-3.5 h-3.5" />}
            </Button>
          </div>
        </div>
      </div>
    </div>
  );
}
