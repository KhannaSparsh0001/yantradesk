import type { Metadata } from "next";
import "./globals.css";

export const metadata: Metadata = {
  title: "YantraDesk — Operations & QC Console",
  description: "Supervisor Operations, 3-Way Vendor QC & Agent Audit Console",
};

export default function RootLayout({
  children,
}: {
  children: React.ReactNode;
}) {
  return (
    <html lang="en">
      <body className="min-h-screen bg-[#0b1120] text-slate-100 antialiased">
        {children}
      </body>
    </html>
  );
}
