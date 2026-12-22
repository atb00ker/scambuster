import { QueryClientProvider } from "@tanstack/react-query";
import { queryClient } from "@web/api/query";
import { ErrorBoundary } from "@web/components/Error/ErrorBoundary";
import { DraftProvider } from "@web/report/DraftContext";
import { AppRouter } from "@web/routes";
import React from "react";
import ReactDOM from "react-dom/client";
import { BrowserRouter } from "react-router-dom";

const container = document.getElementById("root");
if (container) {
  ReactDOM.createRoot(container).render(
    <React.StrictMode>
      <QueryClientProvider client={queryClient}>
        <BrowserRouter>
          <ErrorBoundary>
            <DraftProvider>
              <AppRouter />
            </DraftProvider>
          </ErrorBoundary>
        </BrowserRouter>
      </QueryClientProvider>
    </React.StrictMode>
  );
}
