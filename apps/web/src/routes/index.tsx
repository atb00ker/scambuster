import "@web/assets/styles/main.css";
import { AppLayout } from "@web/components/Layout/AppLayout";
import ExamplesPage from "@web/routes/examples/page";
import HelpPage from "@web/routes/help/page";
import HomePage from "@web/routes/home/page";
import NotFoundPage from "@web/routes/not-found/page";
import path from "@web/routes/path";
import DetailsPage from "@web/routes/report/details/page";
import { ReportLayout } from "@web/routes/report/layout";
import MessagePage from "@web/routes/report/page";
import ReviewPage from "@web/routes/report/review/page";
import ScreenshotPage from "@web/routes/report/screenshot/page";
import { Route, Routes } from "react-router-dom";

export function AppRouter() {
  return (
    <Routes>
      <Route element={<AppLayout />}>
        <Route path={path.home} element={<HomePage />} />
        <Route element={<ReportLayout />}>
          <Route path={path.report} element={<MessagePage />} />
          <Route path={path.reportDetails} element={<DetailsPage />} />
          <Route path={path.reportScreenshot} element={<ScreenshotPage />} />
          <Route path={path.reportReview} element={<ReviewPage />} />
        </Route>
        <Route path={path.help} element={<HelpPage />} />
        <Route path={path.examples} element={<ExamplesPage />} />
        <Route path={path.notFound} element={<NotFoundPage />} />
      </Route>
    </Routes>
  );
}
