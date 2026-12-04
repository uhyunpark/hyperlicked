"use client";

import { ErrorBoundary, PageErrorFallback } from "./ui/ErrorBoundary";
import { ToastContainer } from "./ui/Toast";

export function Providers({ children }: { children: React.ReactNode }) {
  return (
    <ErrorBoundary fallback={<PageErrorFallback />}>
      {children}
      <ToastContainer />
    </ErrorBoundary>
  );
}
