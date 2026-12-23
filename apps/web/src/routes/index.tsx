import "@web/assets/styles/main.css";
import { AppLayout } from "@web/components/Layout/AppLayout";
import { emptyDraft } from "@web/report/draft";
import HelpPage from "@web/routes/help/page";
import NotFoundPage from "@web/routes/not-found/page";
import path from "@web/routes/path";
import ReportPage from "@web/routes/report/page";
import { useState } from "react";
import { Route, Routes } from "react-router-dom";

export function AppRouter() {
  // Kept here so that a look at Get Help does not empty the form. Nothing is written to the device.
  const [draft, setDraft] = useState(emptyDraft);

  return (
    <Routes>
      <Route element={<AppLayout />}>
        <Route path={path.report} element={<ReportPage draft={draft} onDraftChange={setDraft} />} />
        <Route path={path.help} element={<HelpPage />} />
        <Route path={path.notFound} element={<NotFoundPage />} />
      </Route>
    </Routes>
  );
}
